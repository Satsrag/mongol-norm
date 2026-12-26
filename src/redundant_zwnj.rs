//! Redundant ZWNJ (U+200C): remove breaks whose affected letters keep equivalent positions,
//! while keeping any break between a bowed written unit and a chain-final `Aa` (Z-Keep guard, so
//! removing the break never triggers the tooth-bearing `<bowed> + Aa:fina` ligature).
//! Each call scans left to right once; the control policy repeats complete rounds until stable.

use crate::duplicates::is_bowed;
use crate::generated::enums::WrittenUnit;
use crate::normalize::{is_joiner, slot_position};
use crate::shaper::UnitItem;
use crate::tables::Position;
use WrittenUnit::{
    Aa, Ch, Gx, Hr, Hx, Mvs, Rh, Sh, Zwj, Zwnj, B, C, D, F, G, H, I, K, K2, L, M, N, O, P, R, S, T,
    U, W, Y, Z,
};

/// Right neighbor `… Zwnj U X…` → `… U X…` (`U:init` → `U:medi`).
pub(crate) const INIT_TO_MEDI: &[WrittenUnit] = &[
    B, C, Ch, D, F, G, Gx, Hr, I, K, K2, O, P, R, Rh, S, Sh, T, W, Y, Z,
];

/// Left neighbor `…X U Zwnj …` → `…X U …` (`U:fina` → `U:medi`).
pub(crate) const FINA_TO_MEDI: &[WrittenUnit] = &[O];

/// Right neighbor `… Zwnj U` with `U` alone on the right → `… U` (`U:isol` → `U:fina`).
pub(crate) const ISOL_TO_FINA: &[WrittenUnit] = &[Aa, I, U];

/// Left neighbor `U Zwnj …` with `U` alone on the left → `U …` (`U:isol` → `U:init`).
///
/// Intentionally omits `B` and `G` (unlike `redundant_zwj::INIT_TO_ISOL`): `drop_zwnj` runs in
/// Step 4 (`canonical_controls`) *after* Step 3 (`replace`, R1–R2) has already rewritten
/// `B:isol`/`G:isol` to `U`/`I`, and `U`/`I` are not in `ISOL_TO_INIT`.
pub(crate) const ISOL_TO_INIT: &[WrittenUnit] = &[
    C, Ch, D, F, Gx, H, Hr, Hx, K, K2, L, M, N, P, R, Rh, S, Sh, T, W, Y, Z,
];

/// Remove redundant `Zwnj` units in one left-to-right scan, without revisiting kept breaks.
#[cfg(test)]
pub(crate) fn drop_redundant_zwnj(shape: &[WrittenUnit]) -> Vec<WrittenUnit> {
    drop_redundant_zwnj_items(shape)
}

/// Remove redundant `Zwnj` units in one left-to-right scan while preserving per-unit metadata.
///
/// Adjacent `Zwnj` runs (which can become contiguous after `drop_redundant_zwj_items` removes an
/// intervening `Zwj`) are collapsed up front keeping the earliest item, mirroring
/// `drop_redundant_zwj_items`: in the plain unit stream any earlier `Zwnj` immediately followed by
/// another `Zwnj` is unconditionally redundant, so pre-dedup keeps the resulting `WrittenUnit`
/// sequence identical while preserving first-token attribution for [`crate::Shaper::shape_detailed`].
pub(crate) fn drop_redundant_zwnj_items<T: UnitItem>(shape: &[T]) -> Vec<T> {
    let mut units: Vec<T> = Vec::with_capacity(shape.len());
    for &item in shape {
        if item.unit() == Zwnj && units.last().is_some_and(|last| last.unit() == Zwnj) {
            continue;
        }
        units.push(item);
    }
    let mut index = 0;
    while index < units.len() {
        if units[index].unit() == Zwnj && is_redundant(&units, index) {
            units.remove(index);
        } else {
            index += 1;
        }
    }
    units
}

/// The only letters whose positions can change are the immediate neighbors of this ZWNJ, plus
/// the tooth-forming `<bowed> + Aa:fina` ligature across zero or more `Zwj`s.
/// A structural neighbor stays in place, so any letter beyond it retains its joining context.
fn is_redundant<T: UnitItem>(units: &[T], index: usize) -> bool {
    if units.len() == 1 {
        return false;
    }
    let left = index.checked_sub(1).map(|i| units[i].unit());
    let right = units.get(index + 1).map(|item| item.unit());
    if left == Some(Mvs) || right == Some(Mvs) {
        return true;
    }
    // Z-Keep guard: preserve a break separating a bowed unit from a chain-final `Aa` (skipping
    // any adjacent `Zwj*`), because dropping it would trigger the required `<bowed> + Aa:fina`
    // ligature and grow an extra tooth.
    let prev_non_zwj = units[..index]
        .iter()
        .rev()
        .map(|item| item.unit())
        .find(|&unit| unit != Zwj);
    let next_non_zwj_idx = (index + 1..units.len()).find(|&i| units[i].unit() != Zwj);
    if prev_non_zwj.is_some_and(is_bowed)
        && next_non_zwj_idx.is_some_and(|j| {
            units[j].unit() == Aa
                && units
                    .get(j + 1)
                    .is_none_or(|item| matches!(item.unit(), Mvs | Zwnj))
        })
    {
        return false;
    }
    if let Some(unit) = left.filter(|u| !u.is_structural()) {
        let outer = index.checked_sub(2).map(|i| units[i].unit());
        if !equivalent(unit, position(outer, Some(Zwnj)), position(outer, right)) {
            return false;
        }
    }
    if let Some(unit) = right.filter(|u| !u.is_structural()) {
        let outer = units.get(index + 2).map(|item| item.unit());
        if !equivalent(unit, position(Some(Zwnj), outer), position(left, outer)) {
            return false;
        }
    }
    true
}

/// Use the encoder's position convention. Only immediate neighbors supply connections;
/// neither an MVS nor another ZWNJ is skipped to find a letter or a joiner farther away.
fn position(left: Option<WrittenUnit>, right: Option<WrittenUnit>) -> Position {
    let joins = |unit: Option<WrittenUnit>| {
        usize::from(unit.is_some_and(|u| !u.is_structural() || is_joiner(u)))
    };
    let left = joins(left);
    slot_position(left, 1, left + 1 + joins(right))
}

const fn mask(position: Position) -> u8 {
    match position {
        Position::Isol => 1,
        Position::Init => 2,
        Position::Medi => 4,
        Position::Fina => 8,
    }
}

/// Reviewed per-unit positional equivalences for removing a ZWNJ break.
/// Paths may compose only for the same unit.
fn equivalent(unit: WrittenUnit, from: Position, to: Position) -> bool {
    use Position::{Fina, Init, Isol, Medi};
    let edges = [
        (Init, Medi, INIT_TO_MEDI),
        (Fina, Medi, FINA_TO_MEDI),
        (Isol, Fina, ISOL_TO_FINA),
        (Isol, Init, ISOL_TO_INIT),
    ];
    let mut reached = mask(from);
    loop {
        if reached & mask(to) != 0 {
            return true;
        }
        let before = reached;
        for (a, b, table) in edges {
            let pair = mask(a) | mask(b);
            if reached & pair != 0 && table.contains(&unit) {
                reached |= pair;
            }
        }
        if reached == before {
            return false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WrittenUnit::{Aa, Gx, Nirugu, Zwj, A, B, F, G, I, J, K, K2, N, O, P};

    #[test]
    fn reviewed_single_scan_examples() {
        let cases: &[(&[WrittenUnit], &[WrittenUnit])] = &[
            (&[Zwnj, B, Aa], &[B, Aa]),
            (&[B, Aa, Zwnj], &[B, Aa]),
            (&[A, O, Zwnj, O, A], &[A, O, O, A]),
            (&[A, N, Zwnj, A, A], &[A, N, Zwnj, A, A]),
            (&[P, Zwnj, I], &[P, I]),
            (&[P, Zwnj, A], &[P, Zwnj, A]),
            (&[A, Zwj, Zwnj, I], &[A, Zwj, I]),
            (&[A, Zwj, Zwnj, A], &[A, Zwj, Zwnj, A]),
            (&[P, Zwnj, Zwj, A], &[P, Zwj, A]),
            (&[A, Zwnj, Zwj, A], &[A, Zwnj, Zwj, A]),
            (&[N, Zwnj, Nirugu], &[N, Nirugu]),
            (&[A, Zwnj, Nirugu], &[A, Zwnj, Nirugu]),
            (&[Nirugu, Zwnj, I], &[Nirugu, I]),
            (&[Nirugu, Zwnj, B], &[Nirugu, Zwnj, B]),
            (&[A, J, Zwnj, Mvs, Aa], &[A, J, Mvs, Aa]),
            (&[A, J, Mvs, Zwnj, Aa], &[A, J, Mvs, Aa]),
            (
                &[A, J, Zwnj, Nirugu, Mvs, Aa],
                &[A, J, Zwnj, Nirugu, Mvs, Aa],
            ),
            (&[Zwnj], &[Zwnj]),
            (&[Mvs, Zwnj, Mvs], &[Mvs, Mvs]),
            (&[Nirugu, Zwnj, Nirugu], &[Nirugu, Nirugu]),
            (&[N, Zwnj, P, Zwnj, I], &[N, Zwnj, P, I]),
            (&[Nirugu, Zwnj, Zwj, A], &[Nirugu, Zwj, A]),
            (&[A, Zwj, Zwnj, Nirugu], &[A, Zwj, Nirugu]),
            (&[Hr, Zwnj, I], &[Hr, I]),
            (&[N, Zwnj, Hr, A], &[N, Hr, A]),
            (&[N, Zwnj, Hr], &[N, Zwnj, Hr]),
            (&[A, Hr, Zwnj, A], &[A, Hr, Zwnj, A]),
        ];
        for &(input, expected) in cases {
            let actual = drop_redundant_zwnj(input);
            assert_eq!(actual, expected, "{input:?}");
        }
    }

    #[test]
    fn z_keep_guard_preserves_break_before_bowed_ligature_aa() {
        for bowed in [B, P, F, G, Gx, K, K2] {
            // Direct bowed + Zwnj + Aa:fina (at word end, before Mvs, or before another Zwnj).
            assert_eq!(drop_redundant_zwnj(&[bowed, Zwnj, Aa]), [bowed, Zwnj, Aa]);
            assert_eq!(
                drop_redundant_zwnj(&[bowed, Zwnj, Aa, Mvs, A]),
                [bowed, Zwnj, Aa, Mvs, A]
            );
            assert_eq!(
                drop_redundant_zwnj(&[bowed, Zwnj, Aa, Zwnj, I]),
                [bowed, Zwnj, Aa, Zwnj, I]
            );
            // Across Zwj* on either or both sides.
            assert_eq!(
                drop_redundant_zwnj(&[A, bowed, Zwj, Zwnj, Aa]),
                [A, bowed, Zwj, Zwnj, Aa]
            );
            assert_eq!(
                drop_redundant_zwnj(&[bowed, Zwnj, Zwj, Aa]),
                [bowed, Zwnj, Zwj, Aa]
            );
            assert_eq!(
                drop_redundant_zwnj(&[A, bowed, Zwj, Zwj, Zwnj, Zwj, Aa]),
                [A, bowed, Zwj, Zwj, Zwnj, Zwj, Aa]
            );
            // Nirugu blocks the bowed unit from reaching Zwnj; Mvs already separates.
            assert_eq!(
                drop_redundant_zwnj(&[bowed, Nirugu, Zwnj, Aa]),
                [bowed, Nirugu, Aa]
            );
            assert_eq!(
                drop_redundant_zwnj(&[bowed, Mvs, Zwnj, Aa]),
                [bowed, Mvs, Aa]
            );
        }
        // Non-bowed unit before Zwnj + Aa still drops the redundant break.
        assert_eq!(drop_redundant_zwnj(&[N, Zwnj, Aa]), [N, Aa]);
    }

    #[test]
    fn equivalent_paths_are_per_letter_and_do_not_guess_missing_edges() {
        use Position::{Fina, Init, Isol, Medi};
        assert!(equivalent(P, Isol, Medi)); // isol -> init -> medi
        assert!(equivalent(B, Init, Medi));
        assert!(!equivalent(B, Isol, Init)); // B:isol handled in replace (R1)
        assert!(!equivalent(G, Isol, Init)); // G:isol handled in replace (R2)
        assert!(equivalent(Hr, Isol, Init)); // short hook: isol ≡ init ≡ medi
        assert!(equivalent(Hr, Init, Medi));
        assert!(equivalent(Hr, Isol, Medi));
        assert!(!equivalent(Hr, Isol, Fina)); // Hr:fina is long curved tail
        assert!(!equivalent(Hr, Fina, Medi));
        assert!(!equivalent(WrittenUnit::Zr, Isol, Init)); // Zr eliminated by replace (R3/R4)
        assert!(!equivalent(WrittenUnit::Zr, Init, Medi));
        assert!(!equivalent(WrittenUnit::Zr, Isol, Fina));
        assert!(!equivalent(N, Isol, Medi)); // N lacks init -> medi
        assert!(!equivalent(A, Isol, Init));
        assert!(equivalent(A, Isol, Isol));
        assert!(!equivalent(WrittenUnit::Dd, Init, Medi));
        assert!(!equivalent(WrittenUnit::Dd, Isol, Fina));
    }
}
