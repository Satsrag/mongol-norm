//! Redundant ZWJ (U+200D): joiner tokens that change no glyph and are therefore dropped from
//! the public shape (issue #33).
//!
//! UTN #57 v4 treats ZWJ purely as a cursive joining control: it forces the neighbouring letters
//! into their joined (`init` / `medi` / `fina`) forms. Where the neighbours already join, or
//! where the joined form is the same ink as the unjoined one, the ZWJ is invisible. Keeping it as
//! a `Zwj` unit would break the crate's one promise — same ink ⟹ same `shape` — because the token
//! also stops duplicate unification from crossing it: ᠯᠢᠡ᠋ is `L I Aa`, ᠯᠢ+ZWJ+ᠡ᠋ was
//! `L I Zwj Aa` (and ᠪ‍ᠠ᠋ was `B Zwj Aa` instead of `B A Aa`).
//!
//! The filter runs on the written-unit sequence — after the rules resolved every letter and
//! all nine duplicate encodings expanded ([`crate::duplicates::expand`]) — so it has the same
//! view of the word whether the units came from `shape` or were handed in through
//! `normalize_written_units`. FVS marks are already bound to their letters at this point, so
//! removing the token can never re-attach a selector to a different letter.
//!
//! # Rules (left to right, repeated until nothing changes)
//!
//! Everything here is about written units: a "letter unit" is any unit other than the structural
//! `Mvs`, `Nirugu`, `Zwj` and `Zwnj` ([`WrittenUnit::is_structural`]), and `U` names one such
//! unit. A segment edge is the start or end of the word, an `Mvs` or a `Zwnj` — the three places
//! the position assignment breaks the joining chain.
//!
//! | ZWJ context | result |
//! |---|---|
//! | `Zwj Zwj` | one copy survives (then judged like a single one) |
//! | next to a `Nirugu`, on either side | dropped — the nirugu already joins |
//! | between two letter units (segment interior) | dropped |
//! | segment-initial (start of word or directly after an `Mvs`/`Zwnj`), before a letter unit `U` | dropped iff `U:init` is accepted as the same shape as `U:medi` |
//! | segment-initial, before a lone letter unit `U` | dropped iff `U:isol` is accepted as the same shape as `U:fina` |
//! | segment-final (end of word or directly before an `Mvs`/`Zwnj`), after a letter unit `U` | dropped iff `U:fina` is accepted as the same shape as `U:medi` |
//! | segment-final, after a lone letter unit `U` | dropped iff `U:isol` is accepted as the same shape as `U:init` |
//! | no letter unit on either side (`Zwj Mvs…`, `…Mvs Zwj`, `Mvs Zwj Mvs`, `Zwj Zwnj…`) | dropped — it has nothing to join |
//! | a lone `Zwj` | kept (it is the whole shape) |
//!
//! The four edge tables are the maintainer's reviewed equivalence classes for Hudum, selected on
//! issue #33 from an ink comparison of every unit on the reference font (mongfontbuilder
//! `hudum.otf`): each listed pair was encoded with `normalize_written_units`, rendered with
//! HarfBuzz, and compared outline-against-outline. "Lone" means the unit is the only letter of
//! its segment: nothing, an `Mvs` or a `Zwnj` on the far side.
//!
//! An `Mvs` splits segments exactly as the position assignment splits them, and the reference
//! font agrees on both sides: the letter before an MVS takes its `fina` (or `isol`) form and the
//! letter after it its `init` (or `isol`) form, so a ZWJ next to an MVS asks the same question as
//! one at the word edge and uses the same lists. Every after-MVS pair differs from its
//! word-initial twin only in how the MVS itself is drawn: with a joiner after it the font shows
//! its dashed "MVS" placeholder box, without one a plain gap. That box marks an MVS the font
//! has no rule for, not text ink, so it does not count (`ᠠ᠎‍ᠶᠢᠨ` = `ᠠ᠎ᠶ᠌ᠢᠨ`, while `ᠲᠠᠯ᠎‍ᠠ`
//! keeps its `Zwj`: `A:fina` is not the suffix `a`). Examples before an MVS: `ᠠᠣ‍᠎ᠠ` = `ᠠᠣ᠋᠎ᠠ`,
//! `ᠪ‍᠎ᠠ` = `ᠪ᠎ᠠ`. A ZWJ whose only neighbours are MVS or the word boundary joins nothing: on the
//! reference font every such pair renders the same glyphs at the same positions, MVS included.
//!
//! A `Zwnj` is a segment edge on both sides for the same reason an `Mvs` is: the letter before it
//! takes its `fina` (or `isol`) form and the letter after it its `init` (or `isol`) form, so a
//! ZWJ beside it asks the word-edge question.
//!
//! The pass is a fixed point of left-to-right single removals, so `Zwj B Zwj` first loses the
//! leading joiner (`B:medi` ≡ `B:init`), then — now a lone `B:init` — the trailing one
//! (`B:init` ≡ `B:isol`). Applying the filter to its own output changes nothing, which is what
//! `normalize`'s verification (`shape(candidate) == target`) relies on.

use crate::equivalence::equivalent_unit;
use crate::generated::enums::WrittenUnit;
use crate::shaper::UnitItem;
use crate::tables::Position;

use WrittenUnit::{Mvs, Nirugu, Zwj, Zwnj};

/// Remove every redundant `Zwj` from a written-unit sequence (see the module docs).
#[cfg(test)]
pub(crate) fn drop_redundant_zwj(shape: &[WrittenUnit]) -> Vec<WrittenUnit> {
    drop_redundant_zwj_items(shape)
}

/// Remove every redundant `Zwj` while preserving any per-unit metadata carried by `T`.
///
/// When dropping an edge `Zwj` preserves the ink via a cross-unit equivalence in
/// [`crate::equivalence::CROSS_UNIT_CLASSES`] (`B:init → U:isol`, `B:medi → U:fina`,
/// `G:init → I:isol`, `G:medi → I:fina`), the adjacent unit is rewritten via
/// [`UnitItem::with_unit`] before the `Zwj` is removed, preserving its source token index.
pub(crate) fn drop_redundant_zwj_items<T: UnitItem>(shape: &[T]) -> Vec<T> {
    let mut units: Vec<T> = Vec::with_capacity(shape.len());
    for &item in shape {
        if item.unit() == Zwj && units.last().is_some_and(|last| last.unit() == Zwj) {
            continue;
        }
        units.push(item);
    }
    loop {
        let before = units.len();
        let mut index = 0;
        while index < units.len() {
            if units[index].unit() == Zwj {
                if let Some(action) = check_redundant(&units, index) {
                    if let ZwjDrop::RewriteAndDrop { neighbor, target } = action {
                        units[neighbor] = units[neighbor].with_unit(target);
                    }
                    units.remove(index);
                    continue;
                }
            }
            index += 1;
        }
        if units.len() == before {
            return units;
        }
    }
}

enum ZwjDrop {
    DropOnly,
    RewriteAndDrop {
        neighbor: usize,
        target: WrittenUnit,
    },
}

fn is_letter(unit: WrittenUnit) -> bool {
    !unit.is_structural()
}

/// Does `unit` end a segment the way the word boundary does — an `Mvs` or a `Zwnj`?
fn is_edge(unit: WrittenUnit) -> bool {
    matches!(unit, Mvs | Zwnj)
}

/// Check whether the `Zwj` at `units[index]` is redundant (and whether dropping it requires a
/// cross-unit rewrite of its adjacent letter). `units` holds no repeated `Zwj`.
fn check_redundant<T: UnitItem>(units: &[T], index: usize) -> Option<ZwjDrop> {
    let prev = index.checked_sub(1).map(|i| units[i].unit());
    let next = units.get(index + 1).map(|item| item.unit());
    match (prev, next) {
        (Some(Nirugu), _) | (_, Some(Nirugu)) => Some(ZwjDrop::DropOnly),
        (Some(p), Some(n)) if is_letter(p) && is_letter(n) => Some(ZwjDrop::DropOnly),
        (None | Some(Mvs | Zwnj), Some(n)) if is_letter(n) => {
            // An MVS or ZWNJ starts the segment like the start of the word: `n` is `init` (or
            // `isol`). The far side of `n`: another letter or a joiner keeps `n` joined onward,
            // so dropping the ZWJ turns `n:medi` into `n:init`; nothing (or an edge) leaves a
            // lone `n`, `fina` → `isol`.
            let alone = units.get(index + 2).is_none_or(|item| is_edge(item.unit()));
            let (from, to) = if alone {
                (Position::Fina, Position::Isol)
            } else {
                (Position::Medi, Position::Init)
            };
            equivalent_unit(n, from, to).map(|target| {
                if target == n {
                    ZwjDrop::DropOnly
                } else {
                    ZwjDrop::RewriteAndDrop {
                        neighbor: index + 1,
                        target,
                    }
                }
            })
        }
        (Some(p), None | Some(Mvs | Zwnj)) if is_letter(p) => {
            // An MVS or ZWNJ ends the segment like the end of the word: `p` is `fina` (or
            // `isol`) either way.
            let alone = index < 2 || is_edge(units[index - 2].unit());
            let (from, to) = if alone {
                (Position::Init, Position::Isol)
            } else {
                (Position::Medi, Position::Fina)
            };
            equivalent_unit(p, from, to).map(|target| {
                if target == p {
                    ZwjDrop::DropOnly
                } else {
                    ZwjDrop::RewriteAndDrop {
                        neighbor: index - 1,
                        target,
                    }
                }
            })
        }
        // A lone `Zwj` is the whole shape.
        (None, None) => None,
        // Only edges or the word boundary around it: the joiner has nothing to join.
        _ => Some(ZwjDrop::DropOnly),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WrittenUnit::{Aa, Hr, A, B, G, I, L, N, O, P, R, S, U, Y};

    fn drop(shape: &[WrittenUnit]) -> Vec<WrittenUnit> {
        drop_redundant_zwj(shape)
    }

    #[test]
    fn interior_zwj_between_letters_is_dropped() {
        assert_eq!(drop(&[L, I, Zwj, Aa]), [L, I, Aa]);
        assert_eq!(drop(&[A, A, R, A, Zwj, O, A]), [A, A, R, A, O, A]);
        assert_eq!(
            drop(&[L, A, L, A, Zwj, P, O, O, A]),
            [L, A, L, A, P, O, O, A]
        );
    }

    #[test]
    fn zwj_next_to_a_nirugu_is_dropped_anywhere() {
        assert_eq!(drop(&[A, L, Zwj, Nirugu]), [A, L, Nirugu]);
        assert_eq!(drop(&[Nirugu, Zwj, L, A]), [Nirugu, L, A]);
        assert_eq!(drop(&[A, L, Nirugu, Zwj]), [A, L, Nirugu]);
        assert_eq!(drop(&[Zwj, Nirugu, L, A]), [Nirugu, L, A]);
        assert_eq!(drop(&[A, L, Nirugu, Zwj, Mvs, Aa]), [A, L, Nirugu, Mvs, Aa]);
    }

    #[test]
    fn repeated_zwj_keeps_one() {
        assert_eq!(drop(&[Zwj, Zwj, N, A]), [Zwj, N, A]);
        assert_eq!(drop(&[A, A, Zwj, Zwj]), [A, A, Zwj]);
        assert_eq!(drop(&[Zwj, Zwj, Zwj]), [Zwj]);
        assert_eq!(drop(&[L, I, Zwj, Zwj, Aa]), [L, I, Aa]);
    }

    #[test]
    fn zwj_after_mvs_is_segment_initial() {
        assert_eq!(drop(&[A, Mvs, Zwj, B, Aa]), [A, Mvs, B, Aa]); // B:medi ≡ B:init
        assert_eq!(drop(&[A, Mvs, Zwj, Y, I, A]), [A, Mvs, Y, I, A]); // Y:medi ≡ Y:init
        assert_eq!(drop(&[A, Mvs, Zwj, N, A]), [A, Mvs, Zwj, N, A]); // N:medi ≠ N:init
        assert_eq!(drop(&[A, Mvs, Zwj, Aa]), [A, Mvs, Aa]); // lone: Aa:fina ≡ Aa:isol
        assert_eq!(drop(&[A, Mvs, Zwj, A]), [A, Mvs, Zwj, A]); // lone: A:fina ≠ the suffix a
        assert_eq!(drop(&[A, Mvs, Zwj, P, Zwj, Mvs, Aa]), [A, Mvs, P, Mvs, Aa]);
        // fixed point
    }

    #[test]
    fn zwj_with_no_letter_on_either_side_is_dropped() {
        assert_eq!(drop(&[Zwj, Mvs, Aa]), [Mvs, Aa]);
        assert_eq!(drop(&[A, Mvs, Zwj]), [A, Mvs]);
        assert_eq!(drop(&[A, Mvs, Zwj, Mvs, Aa]), [A, Mvs, Mvs, Aa]);
        assert_eq!(drop(&[Mvs, Zwj]), [Mvs]);
        assert_eq!(drop(&[Zwj, Mvs]), [Mvs]);
    }

    #[test]
    fn zwj_before_mvs_is_segment_final() {
        assert_eq!(drop(&[A, L, Zwj, Mvs, Aa]), [A, L, Zwj, Mvs, Aa]); // L:medi ≠ L:fina
        assert_eq!(drop(&[A, O, Zwj, Mvs, Aa]), [A, O, Mvs, Aa]); // O:medi ≡ O:fina
        assert_eq!(drop(&[P, Zwj, Mvs, Aa]), [P, Mvs, Aa]); // lone: P:init ≡ P:isol
        assert_eq!(drop(&[A, Zwj, Mvs, Aa]), [A, Zwj, Mvs, Aa]); // lone: A:init ≠ A:isol
        assert_eq!(drop(&[Mvs, P, Zwj, Mvs, Aa]), [Mvs, P, Mvs, Aa]); // lone between two MVS
        assert_eq!(drop(&[Zwj, P, Zwj, Mvs, Aa]), [P, Mvs, Aa]); // fixed point, as at a word end
    }

    #[test]
    fn lone_zwj_is_the_whole_shape() {
        assert_eq!(drop(&[Zwj]), [Zwj]);
        assert_eq!(drop(&[]), []);
    }

    #[test]
    fn word_initial_zwj_follows_the_reviewed_table() {
        assert_eq!(drop(&[Zwj, B, Aa]), [B, Aa]); // B:medi ≡ B:init
        assert_eq!(drop(&[Zwj, S, A]), [S, A]); // accepted near-equivalent
        assert_eq!(drop(&[Zwj, N, A]), [Zwj, N, A]); // N:medi ≠ N:init
        assert_eq!(drop(&[Zwj, A, A]), [Zwj, A, A]);
        assert_eq!(drop(&[Zwj, I]), [I]); // lone: I:fina ≡ I:isol
        assert_eq!(drop(&[Zwj, B]), [Zwj, B]); // lone: B:fina ≠ B:isol
        assert_eq!(drop(&[Zwj, B, Mvs, Aa]), [Zwj, B, Mvs, Aa]); // lone before MVS
        assert_eq!(drop(&[Zwj, U, Mvs, Aa]), [U, Mvs, Aa]);
        assert_eq!(drop(&[Zwj, Hr, A]), [Hr, A]); // Hr:medi ≡ Hr:init (short hook)
        assert_eq!(drop(&[Zwj, Hr, Nirugu]), [Hr, Nirugu]);
        assert_eq!(drop(&[Zwj, Hr]), [Zwj, Hr]); // lone: Hr:fina (long tail) ≠ Hr:isol (short hook)
        assert_eq!(drop(&[Zwj, B, Nirugu]), [B, Nirugu]); // joined onward by the nirugu
    }

    #[test]
    fn word_final_zwj_follows_the_reviewed_table() {
        assert_eq!(drop(&[A, A, Zwj]), [A, A, Zwj]); // A:medi ≠ A:fina
        assert_eq!(drop(&[A, O, Zwj]), [A, O]); // O:medi ≡ O:fina
        assert_eq!(drop(&[A, Hr, Zwj]), [A, Hr, Zwj]); // Hr:medi (short hook) ≠ Hr:fina (long tail)
        assert_eq!(drop(&[P, Zwj]), [P]); // lone: P:init ≡ P:isol
        assert_eq!(drop(&[Hr, Zwj]), [Hr]); // lone: Hr:init ≡ Hr:isol (short hook)
        assert_eq!(drop(&[B, Zwj]), [U]); // cross-unit: B:init ≡ U:isol
        assert_eq!(drop(&[G, Zwj]), [I]); // cross-unit: G:init ≡ I:isol
        assert_eq!(drop(&[A, B, Zwj]), [A, U]); // cross-unit: B:medi ≡ U:fina
        assert_eq!(drop(&[A, G, Zwj]), [A, I]); // cross-unit: G:medi ≡ I:fina
        assert_eq!(drop(&[Nirugu, B, Zwj]), [Nirugu, U]); // cross-unit: B:medi ≡ U:fina
        assert_eq!(drop(&[Nirugu, G, Zwj]), [Nirugu, I]); // cross-unit: G:medi ≡ I:fina
        assert_eq!(drop(&[U, Zwj]), [U, Zwj]); // U has no init form
        assert_eq!(drop(&[A, U, Zwj]), [A, U, Zwj]); // U has no medi form
        assert_eq!(drop(&[I, Zwj]), [I, Zwj]); // diagonal shin I:init ≠ bow I:isol
        assert_eq!(drop(&[A, I, Zwj]), [A, I, Zwj]); // diagonal shin I:medi ≠ bow I:fina
        assert_eq!(drop(&[A, Zwj]), [A, Zwj]); // lone: A:init ≠ A:isol
        assert_eq!(drop(&[Mvs, P, Zwj]), [Mvs, P]); // lone after MVS
    }

    #[test]
    fn both_edges_resolve_to_a_fixed_point() {
        // Leading joiner first (P:medi ≡ P:init), then the trailing one (P:init ≡ P:isol).
        assert_eq!(drop(&[Zwj, P, Zwj]), [P]);
        // B and G: leading drops (medi ≡ init), then trailing drops cross-unit to U / I.
        assert_eq!(drop(&[Zwj, B, Zwj]), [U]);
        assert_eq!(drop(&[Zwj, G, Zwj]), [I]);
        // Hr: leading drops (Hr:medi ≡ Hr:init), then trailing drops (Hr:init ≡ Hr:isol).
        assert_eq!(drop(&[Zwj, Hr, Zwj]), [Hr]);
        // A keeps both.
        assert_eq!(drop(&[Zwj, A, Zwj]), [Zwj, A, Zwj]);
        // O: leading drops (O:medi ≡ O:init); then `O Zwj` is a lone O:init, not equivalent.
        assert_eq!(drop(&[Zwj, O, Zwj]), [O, Zwj]);
    }

    #[test]
    fn zwnj_is_a_segment_edge_for_the_zwj_rules() {
        // Before a ZWNJ: the word-final question.
        assert_eq!(drop(&[P, Zwj, Zwnj, A, A]), [P, Zwnj, A, A]); // lone: P:init ≡ P:isol
        assert_eq!(drop(&[A, Zwj, Zwnj, B]), [A, Zwj, Zwnj, B]); // lone: A:init ≠ A:isol
        assert_eq!(drop(&[A, O, Zwj, Zwnj, B]), [A, O, Zwnj, B]); // O:medi ≡ O:fina
        assert_eq!(drop(&[A, L, Zwj, Zwnj, B]), [A, L, Zwj, Zwnj, B]); // L:medi ≠ L:fina
                                                                       // After a ZWNJ: the word-initial question.
        assert_eq!(drop(&[A, Zwnj, Zwj, B, Aa]), [A, Zwnj, B, Aa]); // B:medi ≡ B:init
        assert_eq!(drop(&[A, Zwnj, Zwj, N, A]), [A, Zwnj, Zwj, N, A]); // N:medi ≠ N:init
        assert_eq!(drop(&[A, Zwnj, Zwj, Aa]), [A, Zwnj, Aa]); // lone: Aa:fina ≡ Aa:isol
        assert_eq!(drop(&[A, Zwnj, Zwj, A]), [A, Zwnj, Zwj, A]); // lone: A:fina ≠ the suffix a
                                                                 // A ZWNJ counts as the far edge when deciding "alone".
        assert_eq!(drop(&[Zwnj, P, Zwj, Zwnj]), [Zwnj, P, Zwnj]); // lone P between two breaks
        assert_eq!(drop(&[Zwj, B, Zwnj, A]), [Zwj, B, Zwnj, A]); // lone: B:fina ≠ B:isol
                                                                 // No letter beside it.
        assert_eq!(drop(&[Zwj, Zwnj, N, A]), [Zwnj, N, A]);
        assert_eq!(drop(&[N, A, Zwnj, Zwj]), [N, A, Zwnj]);
        assert_eq!(drop(&[Zwnj, Zwj, Zwnj]), [Zwnj, Zwnj]);
        assert_eq!(drop(&[Mvs, Zwj, Zwnj]), [Mvs, Zwnj]);
    }

    #[test]
    fn idempotent() {
        for shape in [
            vec![Zwj, B, Zwj],
            vec![Zwj, N, A, Zwj],
            vec![L, I, Zwj, Aa],
            vec![A, L, Zwj, Mvs, Aa],
            vec![Zwj, Zwj, Nirugu, Zwj],
        ] {
            let once = drop(&shape);
            assert_eq!(drop(&once), once, "{shape:?}");
        }
    }
}
