//! Unified positional and cross-unit visual equivalence table for Hudum.
//!
//! Shared single source of truth consulted by both [`crate::redundant_zwj`] (joined → unjoined)
//! and [`crate::redundant_zwnj`] (unjoined → joined):
//!
//! - The four symmetric same-unit position-equivalence tables (`INIT_MEDI`, `FINA_MEDI`,
//!   `ISOL_FINA`, `ISOL_INIT`), selected from an outline-against-outline comparison on the
//!   reference font (`hudum.otf`).
//! - The two cross-unit visual equivalence classes (`CROSS_UNIT_CLASSES`):
//!   - Closed round bowl: `(U:isol | U:fina | B:init | B:medi)`
//!   - Right-open bow: `(I:isol | I:fina | G:init | G:medi)`
//!
//! Checking `CROSS_UNIT_CLASSES` by `(unit, from)` pair first ensures that right-open-bow `I`
//! (`I:isol` / `I:fina`) maps cleanly to/from `G:init` / `G:medi`, while diagonal-shin `I`
//! (`I:init` / `I:medi`) never matches the bow class and falls through to same-unit `INIT_MEDI`.

use crate::generated::enums::WrittenUnit;
use crate::tables::Position;
use Position::{Fina, Init, Isol, Medi};
use WrittenUnit::{
    Aa, Ch, Gx, Hr, Hx, Rh, Sh, B, C, D, F, G, H, I, K, K2, L, M, N, O, P, R, S, T, U, W, Y, Z,
};

/// Same-unit `init ↔ medi` equivalence (21 units).
pub(crate) const INIT_MEDI: &[WrittenUnit] = &[
    B, C, Ch, D, F, G, Gx, Hr, I, K, K2, O, P, R, Rh, S, Sh, T, W, Y, Z,
];

/// Same-unit `fina ↔ medi` equivalence (1 unit).
pub(crate) const FINA_MEDI: &[WrittenUnit] = &[O];

/// Same-unit `isol ↔ fina` equivalence (3 units).
pub(crate) const ISOL_FINA: &[WrittenUnit] = &[Aa, I, U];

/// Same-unit `isol ↔ init` equivalence (22 units; excludes `B` and `G`, which map cross-unit to
/// `U:isol` and `I:isol` via [`CROSS_UNIT_CLASSES`]).
pub(crate) const ISOL_INIT: &[WrittenUnit] = &[
    C, Ch, D, F, Gx, H, Hr, Hx, K, K2, L, M, N, P, R, Rh, S, Sh, T, W, Y, Z,
];

/// Cross-unit visual equivalence classes across all four positions.
///
/// Each slice lists the exact `(WrittenUnit, Position)` members that render the same visual
/// letterform in `hudum.otf`:
/// - Closed round bowl: `U:isol ≡ U:fina ≡ B:init ≡ B:medi`
/// - Right-open bow: `I:isol ≡ I:fina ≡ G:init ≡ G:medi`
pub(crate) const CROSS_UNIT_CLASSES: &[&[(WrittenUnit, Position)]] = &[
    &[(U, Isol), (U, Fina), (B, Init), (B, Medi)],
    &[(I, Isol), (I, Fina), (G, Init), (G, Medi)],
];

/// Whether `unit` at `from` is directly equivalent to the same `unit` at `to` in one of the four
/// symmetric same-unit tables.
///
/// Single-control `ZWJ` and `ZWNJ` removals only ever flip one joining side at a time (a single
/// edge); multi-control sequences such as `N+Zwnj+P+Zwnj+Nirugu` converge across outer
/// [`crate::controls::canonical_controls`] rounds.
fn same_unit_equivalent(unit: WrittenUnit, from: Position, to: Position) -> bool {
    match (from, to) {
        (Init, Medi) | (Medi, Init) => INIT_MEDI.contains(&unit),
        (Fina, Medi) | (Medi, Fina) => FINA_MEDI.contains(&unit),
        (Isol, Fina) | (Fina, Isol) => ISOL_FINA.contains(&unit),
        (Isol, Init) | (Init, Isol) => ISOL_INIT.contains(&unit),
        _ => false,
    }
}

/// Return the canonical [`WrittenUnit`] that draws the same visual glyph at `to` as `unit` draws
/// at `from`, or `None` if moving from `from` to `to` changes the ink.
///
/// - When `from == to`, returns `Some(unit)`.
/// - Checks [`CROSS_UNIT_CLASSES`] by `(unit, from)` first so cross-unit pairs
///   (`U:isol/fina ↔ B:init/medi`, `I:isol/fina ↔ G:init/medi`) rewrite cleanly without touching
///   diagonal-shin `I:init/medi` or tailed `B:fina`.
/// - Otherwise falls back to a direct single-edge lookup in [`same_unit_equivalent`].
pub(crate) fn equivalent_unit(
    unit: WrittenUnit,
    from: Position,
    to: Position,
) -> Option<WrittenUnit> {
    if from == to {
        return Some(unit);
    }
    for class in CROSS_UNIT_CLASSES {
        if class.contains(&(unit, from)) {
            return class
                .iter()
                .find(|&&(_, pos)| pos == to)
                .map(|&(target, _)| target);
        }
    }
    same_unit_equivalent(unit, from, to).then_some(unit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::canonical_controls;
    use WrittenUnit::{Dd, Nirugu, Zr, Zwnj, A};

    #[test]
    fn cross_unit_classes_map_all_four_positions_without_contamination() {
        // Closed round bowl: (U, Isol) | (U, Fina) | (B, Init) | (B, Medi)
        assert_eq!(equivalent_unit(B, Init, Isol), Some(U));
        assert_eq!(equivalent_unit(B, Medi, Fina), Some(U));
        assert_eq!(equivalent_unit(B, Init, Medi), Some(B));
        assert_eq!(equivalent_unit(B, Medi, Init), Some(B));
        assert_eq!(equivalent_unit(U, Isol, Init), Some(B));
        assert_eq!(equivalent_unit(U, Fina, Medi), Some(B));
        assert_eq!(equivalent_unit(U, Isol, Fina), Some(U));
        assert_eq!(equivalent_unit(U, Fina, Isol), Some(U));

        // Tailed B:fina and non-existent U:init/medi never enter the bowl class.
        assert_eq!(equivalent_unit(B, Fina, Isol), None);
        assert_eq!(equivalent_unit(B, Fina, Medi), None);
        assert_eq!(equivalent_unit(U, Init, Isol), None);
        assert_eq!(equivalent_unit(U, Medi, Fina), None);

        // Right-open bow: (I, Isol) | (I, Fina) | (G, Init) | (G, Medi)
        assert_eq!(equivalent_unit(G, Init, Isol), Some(I));
        assert_eq!(equivalent_unit(G, Medi, Fina), Some(I));
        assert_eq!(equivalent_unit(G, Init, Medi), Some(G));
        assert_eq!(equivalent_unit(G, Medi, Init), Some(G));
        assert_eq!(equivalent_unit(I, Isol, Init), Some(G));
        assert_eq!(equivalent_unit(I, Fina, Medi), Some(G));
        assert_eq!(equivalent_unit(I, Isol, Fina), Some(I));
        assert_eq!(equivalent_unit(I, Fina, Isol), Some(I));

        // Diagonal shin I:init/medi stays same-unit and never contaminates the bow class.
        assert_eq!(equivalent_unit(I, Init, Medi), Some(I));
        assert_eq!(equivalent_unit(I, Medi, Init), Some(I));
        assert_eq!(equivalent_unit(I, Init, Isol), None);
        assert_eq!(equivalent_unit(I, Medi, Fina), None);
        assert_eq!(equivalent_unit(G, Fina, Isol), None);
        assert_eq!(equivalent_unit(G, Fina, Medi), None);
    }

    #[test]
    fn same_unit_direct_edges_and_multi_round_convergence() {
        // Single-hop symmetric edges pass in both directions.
        assert_eq!(equivalent_unit(P, Isol, Init), Some(P));
        assert_eq!(equivalent_unit(P, Init, Isol), Some(P));
        assert_eq!(equivalent_unit(P, Init, Medi), Some(P));
        assert_eq!(equivalent_unit(P, Medi, Init), Some(P));
        assert_eq!(equivalent_unit(Hr, Isol, Init), Some(Hr)); // short hook: isol ≡ init
        assert_eq!(equivalent_unit(Hr, Init, Medi), Some(Hr)); // short hook: init ≡ medi
        assert_eq!(equivalent_unit(O, Fina, Medi), Some(O));
        assert_eq!(equivalent_unit(O, Medi, Fina), Some(O));
        assert_eq!(equivalent_unit(Aa, Isol, Fina), Some(Aa));
        assert_eq!(equivalent_unit(Aa, Fina, Isol), Some(Aa));

        // Direct single-edge lookup does not synthesize 2-hop non-cross-unit paths.
        assert_eq!(equivalent_unit(P, Isol, Medi), None);
        assert_eq!(equivalent_unit(P, Medi, Isol), None);
        assert_eq!(equivalent_unit(Hr, Isol, Medi), None);
        assert_eq!(equivalent_unit(Hr, Medi, Isol), None);

        // Missing edges and eliminated units return None; identity returns Some(unit).
        assert_eq!(equivalent_unit(Hr, Isol, Fina), None); // Hr:fina is long curved tail
        assert_eq!(equivalent_unit(Hr, Fina, Medi), None);
        assert_eq!(equivalent_unit(Zr, Isol, Init), None); // Zr eliminated by replace (R3/R4)
        assert_eq!(equivalent_unit(Zr, Init, Medi), None);
        assert_eq!(equivalent_unit(Zr, Isol, Fina), None);
        assert_eq!(equivalent_unit(N, Isol, Medi), None); // N lacks init -> medi
        assert_eq!(equivalent_unit(A, Isol, Init), None);
        assert_eq!(equivalent_unit(A, Isol, Isol), Some(A));
        assert_eq!(equivalent_unit(Dd, Init, Medi), None);
        assert_eq!(equivalent_unit(Dd, Isol, Fina), None);

        // Multi-control sequences still converge across outer `canonical_controls` rounds.
        assert_eq!(
            canonical_controls(&[N, Zwnj, P, Zwnj, Nirugu]),
            [N, P, Nirugu]
        );
        assert_eq!(
            canonical_controls(&[N, Zwnj, Hr, Zwnj, Nirugu]),
            [N, Hr, Nirugu]
        );
    }
}
