//! Cross-unit visual equivalence replacement pass (`replace`, R1–R4).
//!
//! Runs in [`crate::shaper::canonical_units`] after compound-unit expansion
//! (`crate::duplicates::expand`, E1–E9) and the pre-replacement ZWJ pass
//! (`crate::redundant_zwj::drop_redundant_zwj`), and before full control canonicalization
//! (`crate::controls::canonical_controls`):
//!
//! ```text
//! Shaping (src/shaper.rs):
//!     raw ─► 1. expand (E1–E9, src/duplicates.rs)
//!         ─► 2. drop_redundant_zwj (src/redundant_zwj.rs)
//!         ─► 3. replace (R1–R4, src/replace.rs)
//!         ─► 4. canonical_controls (src/controls.rs)
//! Normalization (src/normalize.rs):
//!     shape ─► contract (C1–C5, src/duplicates.rs) ─► encode & verify (MNG.normalize.json)
//! ```
//!
//! Because Step 2 already collapses redundant `Zwj` controls (including `[B Zwj]` / `[Zwj B Zwj]`
//! → `[B]` and `[G Zwj]` / `[Zwj G Zwj]` → `[G]` via `B, G ∈ INIT_TO_ISOL ∩ MEDI_TO_INIT`),
//! `replace` is a 100% pure single-position `(unit, position)` rewrite with zero `Zwj` deletion:
//!
//! | Rule | Source | Rewrites to | Condition | Witness |
//! |---|---|---|---|---|
//! | R1 | `B:isol` | `U` | Isolated `B` (after Step 2 folds lone `[B Zwj+]` / `[Zwj+ B Zwj+]` → `B:isol`; keeps tailed `[Zwj+ B]` and joined `B:init`/`B:medi`) | `ᠪ` / `ᠪ‍` / `‍ᠪ‍` / `ᠤ᠋` |
//! | R2 | `G:isol` | `I` | Isolated `G` (after Step 2 folds lone `[G Zwj+]` / `[Zwj+ G Zwj+]` → `G:isol`; `[Zwj+ G]` already expanded to `I Aa` via E6; keeps joined `G:init`/`G:medi`) | `ᠭ᠌` / `ᠬ᠌` / `ᠭ᠌‍` / `‍ᠭ᠌‍` / `ᠢ᠋` |
//! | R3 | `Zr` at `isol` / `init` / `medi` | `Hr` | All non-final positions; `Hr` is a full 4-position canonical unit (`isol`/`init`/`medi` = short hook, `fina` = long curved tail) | `ᡁ` / `‍ᠾ‍`, `ᡁᠠ` / `‍ᠾᠠ`, `ᠠᡁᠠ` / `ᠠᠾᠠ` |
//! | R4 | `Zr` at `fina` | `Hr Zwj` | Final position (after a letter, `Nirugu`, or leading `Zwj`); keeps medial short-hook ink distinct from long-tailed `Hr:fina`, and Step 4 folds lone `Zwj Hr Zwj` → `Hr` | `ᠠᡁ` / `ᠠᠾ‍`, `᠊ᡁ` / `᠊ᠾ‍`, `‍ᡁ` / `ᡁ` |
//!
//! Because R3 and R4 eliminate `Zr` across all four positions before `canonical_controls`, `Zr`
//! never appears in [`crate::Shaper::shape`] (alongside `B2`, `Cr`, and `Dd`), and
//! `canonical_controls` stays purely control-only without any letter rewriting.

use crate::generated::enums::WrittenUnit;
use crate::normalize::{is_joiner, slot_position};
use crate::shaper::UnitItem;
use crate::tables::Position;

/// Position of element `index` in a letter chain of length `chain_len` with joiner padding
/// (`0` or `1`) on each side.
fn chain_position(index: usize, chain_len: usize, pad_left: usize, pad_right: usize) -> Position {
    slot_position(index + pad_left, 1, chain_len + pad_left + pad_right)
}

/// Apply all four pure single-position cross-unit replacement rules (R1–R4) in a single pass.
pub(crate) fn replace(shape: &[WrittenUnit]) -> Vec<WrittenUnit> {
    replace_items(shape)
}

/// Generic single-pass pure replacement (R1–R4) that preserves per-unit metadata carried by `T`.
///
/// Every rewritten unit inherits the metadata (e.g. source token index) of the unit that was
/// replaced. Never inspects or deletes `Zwj` controls.
pub(crate) fn replace_items<T: UnitItem>(shape: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(shape.len() + 2);
    let mut start = 0;
    while start < shape.len() {
        if shape[start].unit().is_structural() {
            out.push(shape[start]);
            start += 1;
            continue;
        }
        let mut end = start;
        while end < shape.len() && !shape[end].unit().is_structural() {
            end += 1;
        }
        let chain = &shape[start..end];
        let pad_left = usize::from(start > 0 && is_joiner(shape[start - 1].unit()));
        let pad_right = usize::from(end < shape.len() && is_joiner(shape[end].unit()));
        for (index, &item) in chain.iter().enumerate() {
            match (
                item.unit(),
                chain_position(index, chain.len(), pad_left, pad_right),
            ) {
                (WrittenUnit::B, Position::Isol) => out.push(item.with_unit(WrittenUnit::U)),
                (WrittenUnit::G, Position::Isol) => out.push(item.with_unit(WrittenUnit::I)),
                (WrittenUnit::Zr, Position::Isol | Position::Init | Position::Medi) => {
                    out.push(item.with_unit(WrittenUnit::Hr));
                }
                (WrittenUnit::Zr, Position::Fina) => {
                    out.push(item.with_unit(WrittenUnit::Hr));
                    out.push(item.with_unit(WrittenUnit::Zwj));
                }
                _ => out.push(item),
            }
        }
        start = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaper::canonical_units;
    use WrittenUnit::{Aa, Hr, Mvs, Nirugu, Zr, Zwj, Zwnj, A, B, G, I, N, U};

    #[test]
    fn replace_covers_r1_through_r4() {
        // R1: pure (B, Isol) → U (never strips Zwj itself; non-isol B stays B).
        assert_eq!(replace(&[B]), [U]);
        assert_eq!(replace(&[B, Zwj]), [B, Zwj]);
        assert_eq!(replace(&[Zwj, B, Zwj]), [Zwj, B, Zwj]);
        assert_eq!(replace(&[Zwj, B]), [Zwj, B]);
        assert_eq!(replace(&[B, A]), [B, A]);
        assert_eq!(replace(&[A, B]), [A, B]);
        assert_eq!(replace(&[B, Nirugu]), [B, Nirugu]);
        assert_eq!(replace(&[Nirugu, B]), [Nirugu, B]);
        assert_eq!(replace(&[B, Zwnj, Aa]), [U, Zwnj, Aa]);
        assert_eq!(replace(&[N, Zwnj, B, Zwnj, I]), [N, Zwnj, U, Zwnj, I]);
        assert_eq!(replace(&[B, Mvs, A]), [U, Mvs, A]);

        // R2: pure (G, Isol) → I (never strips Zwj itself; non-isol G stays G).
        assert_eq!(replace(&[G]), [I]);
        assert_eq!(replace(&[G, Zwj]), [G, Zwj]);
        assert_eq!(replace(&[Zwj, G, Zwj]), [Zwj, G, Zwj]);
        assert_eq!(replace(&[G, A]), [G, A]);
        assert_eq!(replace(&[G, Nirugu]), [G, Nirugu]);
        assert_eq!(replace(&[G, Zwnj, Aa]), [I, Zwnj, Aa]);

        // Combined with Step 2 (drop_redundant_zwj), canonical_units folds lone ZWJ-padded B/G:
        assert_eq!(canonical_units(&[B, Zwj]), [U]);
        assert_eq!(canonical_units(&[Zwj, B, Zwj]), [U]);
        assert_eq!(canonical_units(&[Zwj, B]), [Zwj, B]);
        assert_eq!(canonical_units(&[G, Zwj]), [I]);
        assert_eq!(canonical_units(&[Zwj, G, Zwj]), [I]);
        assert_eq!(canonical_units(&[Zwj, G]), [I, Aa]);

        // R3: Zr at isol / init / medi → Hr
        assert_eq!(replace(&[Zr]), [Hr]);
        assert_eq!(replace(&[Zr, Zwj]), [Hr, Zwj]);
        assert_eq!(replace(&[Zr, A]), [Hr, A]);
        assert_eq!(replace(&[Zr, Nirugu]), [Hr, Nirugu]);
        assert_eq!(replace(&[A, Zr, A]), [A, Hr, A]);
        assert_eq!(replace(&[Zwj, Zr, A]), [Zwj, Hr, A]);
        assert_eq!(replace(&[Zwj, Zr, Zwj]), [Zwj, Hr, Zwj]);
        assert_eq!(replace(&[Nirugu, Zr, Nirugu]), [Nirugu, Hr, Nirugu]);

        // R4: Zr at fina → Hr + Zwj
        assert_eq!(replace(&[A, Zr]), [A, Hr, Zwj]);
        assert_eq!(replace(&[Nirugu, Zr]), [Nirugu, Hr, Zwj]);
        assert_eq!(replace(&[Zwj, Zr]), [Zwj, Hr, Zwj]);
        assert_eq!(replace(&[Zr, Zr]), [Hr, Hr, Zwj]);

        // Existing Hr is left untouched by replace.
        assert_eq!(replace(&[Zwj, Hr]), [Zwj, Hr]);
        assert_eq!(replace(&[Zwj, Hr, Zwj]), [Zwj, Hr, Zwj]);
        assert_eq!(replace(&[A, Hr]), [A, Hr]);
    }
}
