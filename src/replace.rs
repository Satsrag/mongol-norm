//! Cross-unit visual equivalence replacement pass (`replace`, R1–R4).
//!
//! Runs in [`crate::shaper::canonical_units`] after compound-unit expansion
//! (`crate::duplicates::expand`, E1–E9) and before control canonicalization
//! (`crate::controls::canonical_controls`):
//!
//! ```text
//! Shaping (src/shaper.rs):
//!     raw ─► 1. expand (E1–E9, src/duplicates.rs)
//!         ─► 2. replace (R1–R4, src/replace.rs)
//!         ─► 3. canonical_controls (src/controls.rs + src/equivalence.rs)
//! Normalization (src/normalize.rs):
//!     shape ─► contract (C1–C5, src/duplicates.rs) ─► encode & verify (MNG.normalize.json)
//! ```
//!
//! `replace` is a 100% pure single-position `(unit, position)` rewrite with zero `Zwj` deletion;
//! Step 3 (`canonical_controls`) then consults [`crate::equivalence::equivalent_unit`] to drop
//! redundant ZWJ/ZWNJ controls across both same-unit and cross-unit pairs (`B:init/medi ↔ U:isol/fina`,
//! `G:init/medi ↔ I:isol/fina`):
//!
//! | Rule | Source | Rewrites to | Condition | Witness |
//! |---|---|---|---|---|
//! | R1 | `B:isol` | `U` | Isolated `B` (and Step 3 maps `B:init/medi` + `Zwj` → `U:isol/fina` via `CROSS_UNIT_CLASSES`; keeps tailed `[Zwj+ B]`) | `ᠪ` / `ᠪ‍` / `‍ᠪ‍` / `ᠤ᠋` |
//! | R2 | `G:isol` | `I` | Isolated `G` (and Step 3 maps `G:init/medi` + `Zwj` → `I:isol/fina` via `CROSS_UNIT_CLASSES`; `[Zwj+ G]` already expanded via E6) | `ᠭ᠌` / `ᠬ᠌` / `ᠭ᠌‍` / `‍ᠭ᠌‍` / `ᠢ᠋` |
//! | R3 | `Zr` at `isol` / `init` / `medi` | `Hr` | All non-final positions; `Hr` is a full 4-position canonical unit (`isol`/`init`/`medi` = short hook, `fina` = long curved tail) | `ᡁ` / `‍ᠾ‍`, `ᡁᠠ` / `‍ᠾᠠ`, `ᠠᡁᠠ` / `ᠠᠾᠠ` |
//! | R4 | `Zr` at `fina` | `Hr Zwj` | Final position (after a letter, `Nirugu`, or leading `Zwj`); keeps medial short-hook ink distinct from long-tailed `Hr:fina`, and Step 3 folds lone `Zwj Hr Zwj` → `Hr` | `ᠠᡁ` / `ᠠᠾ‍`, `᠊ᡁ` / `᠊ᠾ‍`, `‍ᡁ` / `ᡁ` |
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

        // Combined with Step 3 (canonical_controls + CROSS_UNIT_CLASSES), canonical_units folds
        // ZWJ-padded B/G into U/I across both isol and fina positions:
        assert_eq!(canonical_units(&[B, Zwj]), [U]);
        assert_eq!(canonical_units(&[Zwj, B, Zwj]), [U]);
        assert_eq!(canonical_units(&[A, B, Zwj]), [A, U]);
        assert_eq!(canonical_units(&[Nirugu, B, Zwj]), [Nirugu, U]);
        assert_eq!(canonical_units(&[Zwj, B]), [Zwj, B]);
        assert_eq!(canonical_units(&[G, Zwj]), [I]);
        assert_eq!(canonical_units(&[Zwj, G, Zwj]), [I]);
        assert_eq!(canonical_units(&[A, G, Zwj]), [A, I]);
        assert_eq!(canonical_units(&[Nirugu, G, Zwj]), [Nirugu, I]);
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
