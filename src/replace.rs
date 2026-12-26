//! Cross-unit visual equivalence replacement pass (`replace`, R1–R4).
//!
//! Runs once in [`crate::shaper::canonical_units`] after compound-unit expansion
//! (`crate::duplicates::expand`, E1–E9) and before control canonicalization
//! (`crate::controls::canonical_controls`):
//!
//! ```text
//! Shaping (src/shaper.rs):
//!     raw ─► 1. expand (E1–E9, src/duplicates.rs)
//!         ─► 2. replace (R1–R4, src/replace.rs)
//!         ─► 3. canonical_controls (src/controls.rs)
//! Normalization (src/normalize.rs):
//!     shape ─► contract (C1–C5, src/duplicates.rs) ─► encode & verify (MNG.normalize.json)
//! ```
//!
//! | Rule | Source | Rewrites to | Condition | Witness |
//! |---|---|---|---|---|
//! | R1 | Lone `B` (`[B]`, `[B Zwj+]`, `[Zwj+ B Zwj+]`) | `U` | Lone `B` in its segment (bounded by word edge / `Mvs` / `Zwnj`, never a letter or `Nirugu`; keeps tailed `[Zwj+ B]` as `B:fina` and joined `B:init`/`B:medi`) | `ᠪ` / `ᠪ‍` / `‍ᠪ‍` / `ᠤ᠋` |
//! | R2 | Lone `G` (`[G]`, `[G Zwj+]`, `[Zwj+ G Zwj+]`) | `I` | Lone `G` in its segment (bounded by word edge / `Mvs` / `Zwnj`, never a letter or `Nirugu`; `[Zwj+ G]` already expanded to `I Aa` via E6; keeps joined `G:init`/`G:medi`) | `ᠭ᠌` / `ᠬ᠌` / `ᠭ᠌‍` / `‍ᠭ᠌‍` / `ᠢ᠋` |
//! | R3 | `Zr` at `isol` / `init` / `medi` | `Hr` | All non-final positions; `Hr` is a full 4-position canonical unit (`isol`/`init`/`medi` = short hook, `fina` = long curved tail) | `ᡁ` / `‍ᠾ‍`, `ᡁᠠ` / `‍ᠾᠠ`, `ᠠᡁᠠ` / `ᠠᠾᠠ` |
//! | R4 | `Zr` at `fina` | `Hr Zwj` | Final position (after a letter, `Nirugu`, or leading `Zwj`); keeps medial short-hook ink distinct from long-tailed `Hr:fina`, and `canonical_controls` folds lone `Zwj Hr Zwj` → `Hr` | `ᠠᡁ` / `ᠠᠾ‍`, `᠊ᡁ` / `᠊ᠾ‍`, `‍ᡁ` / `ᡁ` |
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

/// Whether `unit` terminates a cursive segment the way the word boundary does (`Mvs` or `Zwnj`).
pub(crate) fn is_segment_edge(unit: WrittenUnit) -> bool {
    matches!(unit, WrittenUnit::Mvs | WrittenUnit::Zwnj)
}

/// Target unit for lone-segment cross-unit replacement (R1–R2):
/// - lone `B` (`[B]`, `[B, Zwj+]`, `[Zwj+, B, Zwj+]`) → `U` (keeping tailed `[Zwj+, B]`),
/// - lone `G` (`[G]`, `[G, Zwj+]`, `[Zwj+, G, Zwj+]`) → `I` (`[Zwj+, G]` is already `I Aa` via E6).
fn lone_unit_target(unit: WrittenUnit) -> Option<WrittenUnit> {
    match unit {
        WrittenUnit::B => Some(WrittenUnit::U),
        WrittenUnit::G => Some(WrittenUnit::I),
        _ => None,
    }
}

/// Apply all four cross-unit visual equivalence replacement rules (R1–R4) in a single pass.
pub(crate) fn replace(shape: &[WrittenUnit]) -> Vec<WrittenUnit> {
    replace_items(shape)
}

/// Generic single-pass replacement (R1–R4) that preserves per-unit metadata carried by `T`.
///
/// Every rewritten unit inherits the metadata (e.g. source token index) of the unit that was
/// replaced.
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

        // R1 / R2: lone-segment `B` → `U` and lone-segment `G` → `I`.
        // Covers `[B]`/`[G]` (`isol`), `[B Zwj+]`/`[G Zwj+]` (lone `init`, including borrowed-form
        // padding from `u182A.B.init._isol` / `u182C/D.G.init._isol`), and
        // `[Zwj+ B Zwj+]`/`[Zwj+ G Zwj+]` (lone `medi`), bounded on both outer sides by word edges,
        // `Mvs`, or `Zwnj` (never a letter or `Nirugu`). Leaves `[Zwj+ B]` untouched as tailed
        // `B:fina`.
        if chain.len() == 1 {
            if let Some(target) = lone_unit_target(chain[0].unit()) {
                let mut left_idx = start;
                while left_idx > 0 && shape[left_idx - 1].unit() == WrittenUnit::Zwj {
                    left_idx -= 1;
                }
                let mut right_idx = end;
                while right_idx < shape.len() && shape[right_idx].unit() == WrittenUnit::Zwj {
                    right_idx += 1;
                }
                let has_left_zwj = left_idx < start;
                let has_right_zwj = right_idx > end;
                let left_is_edge = left_idx == 0 || is_segment_edge(shape[left_idx - 1].unit());
                let right_is_edge =
                    right_idx == shape.len() || is_segment_edge(shape[right_idx].unit());

                if left_is_edge && right_is_edge && (!has_left_zwj || has_right_zwj) {
                    let left_zwj_count = start - left_idx;
                    debug_assert!(out[out.len() - left_zwj_count..]
                        .iter()
                        .all(|item| item.unit() == WrittenUnit::Zwj));
                    out.truncate(out.len() - left_zwj_count);
                    out.push(chain[0].with_unit(target));
                    start = right_idx;
                    continue;
                }
            }
        }

        // R3 / R4: unify all `Zr` into `Hr`:
        // - R3: `Zr` at `isol` / `init` / `medi` → `Hr`,
        // - R4: `Zr` at `fina` → `Hr + Zwj` (medial short hook, distinct from long-tailed `Hr:fina`).
        let pad_left = usize::from(start > 0 && is_joiner(shape[start - 1].unit()));
        let pad_right = usize::from(end < shape.len() && is_joiner(shape[end].unit()));
        for (index, &item) in chain.iter().enumerate() {
            if item.unit() == WrittenUnit::Zr {
                match chain_position(index, chain.len(), pad_left, pad_right) {
                    Position::Fina => {
                        out.push(item.with_unit(WrittenUnit::Hr));
                        out.push(item.with_unit(WrittenUnit::Zwj));
                    }
                    Position::Isol | Position::Init | Position::Medi => {
                        out.push(item.with_unit(WrittenUnit::Hr));
                    }
                }
            } else {
                out.push(item);
            }
        }
        start = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use WrittenUnit::{Aa, Hr, Mvs, Nirugu, Zr, Zwj, Zwnj, A, B, G, I, N, U};

    #[test]
    fn replace_covers_r1_through_r4() {
        // R1: lone-segment B → U (keeps joined B and tailed Zwj+B)
        assert_eq!(replace(&[B]), [U]);
        assert_eq!(replace(&[B, Zwj]), [U]);
        assert_eq!(replace(&[Zwj, B, Zwj]), [U]);
        assert_eq!(replace(&[Zwj, B]), [Zwj, B]);
        assert_eq!(replace(&[B, A]), [B, A]);
        assert_eq!(replace(&[A, B]), [A, B]);
        assert_eq!(replace(&[B, Nirugu]), [B, Nirugu]);
        assert_eq!(replace(&[Nirugu, B]), [Nirugu, B]);
        assert_eq!(replace(&[B, Zwnj, Aa]), [U, Zwnj, Aa]);
        assert_eq!(replace(&[N, Zwnj, B, Zwnj, I]), [N, Zwnj, U, Zwnj, I]);
        assert_eq!(replace(&[B, Mvs, A]), [U, Mvs, A]);

        // R2: lone-segment G → I (keeps joined G; Zwj+G is already expanded by E6 before replace)
        assert_eq!(replace(&[G]), [I]);
        assert_eq!(replace(&[G, Zwj]), [I]);
        assert_eq!(replace(&[Zwj, G, Zwj]), [I]);
        assert_eq!(replace(&[G, A]), [G, A]);
        assert_eq!(replace(&[G, Nirugu]), [G, Nirugu]);
        assert_eq!(replace(&[G, Zwnj, Aa]), [I, Zwnj, Aa]);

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
