//! Redundant ZWNJ (U+200C): remove breaks whose affected letters keep visually equivalent
//! forms via [`crate::equivalence::equivalent_unit`] (including cross-unit `U:isol/fina → B:init/medi`
//! and `I:isol/fina → G:init/medi`), while keeping any break between a bowed written unit (or a
//! unit that would rewrite into one) and a chain-final `Aa` (`Z-Keep` guard, so removing the break
//! never triggers the tooth-bearing `<bowed> + Aa:fina` ligature).
//!
//! Each call scans left to right once; the control policy repeats complete rounds until stable.

use crate::duplicates::is_bowed;
use crate::equivalence::equivalent_unit;
use crate::generated::enums::WrittenUnit;
use crate::normalize::{is_joiner, slot_position};
use crate::shaper::UnitItem;
use crate::tables::Position;
use WrittenUnit::{Aa, Mvs, Zwj, Zwnj};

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
///
/// When dropping a `Zwnj` preserves the ink via a cross-unit equivalence in
/// [`crate::equivalence::CROSS_UNIT_CLASSES`] (`U:isol → B:init`, `U:fina → B:medi`,
/// `I:isol → G:init`, `I:fina → G:medi`), the rewritten neighbor is updated via
/// [`UnitItem::with_unit`] before removing the `Zwnj`, preserving its source token index.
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
        if units[index].unit() == Zwnj {
            if let Some(drop) = check_redundant(&units, index) {
                if let Some(target) = drop.left_rewrite {
                    units[index - 1] = units[index - 1].with_unit(target);
                }
                if let Some(target) = drop.right_rewrite {
                    units[index + 1] = units[index + 1].with_unit(target);
                }
                units.remove(index);
                continue;
            }
        }
        index += 1;
    }
    units
}

struct ZwnjDrop {
    left_rewrite: Option<WrittenUnit>,
    right_rewrite: Option<WrittenUnit>,
}

/// The only letters whose positions can change are the immediate neighbors of this ZWNJ, plus
/// the tooth-forming `<bowed> + Aa:fina` ligature across zero or more `Zwj`s.
/// A structural neighbor stays in place, so any letter beyond it retains its joining context.
fn check_redundant<T: UnitItem>(units: &[T], index: usize) -> Option<ZwnjDrop> {
    if units.len() == 1 {
        return None;
    }
    let left = index.checked_sub(1).map(|i| units[i].unit());
    let right = units.get(index + 1).map(|item| item.unit());
    if left == Some(Mvs) || right == Some(Mvs) {
        return Some(ZwnjDrop {
            left_rewrite: None,
            right_rewrite: None,
        });
    }

    let left_target = if let Some(unit) = left.filter(|u| !u.is_structural()) {
        let outer = index.checked_sub(2).map(|i| units[i].unit());
        Some(equivalent_unit(
            unit,
            position(outer, Some(Zwnj)),
            position(outer, right),
        )?)
    } else {
        None
    };

    let right_target = if let Some(unit) = right.filter(|u| !u.is_structural()) {
        let outer = units.get(index + 2).map(|item| item.unit());
        Some(equivalent_unit(
            unit,
            position(Some(Zwnj), outer),
            position(left, outer),
        )?)
    } else {
        None
    };

    // Z-Keep guard: preserve a break separating a bowed unit (or a unit whose removal-time
    // cross-unit target is bowed, such as U→B or I→G) from a chain-final `Aa` (skipping any
    // adjacent `Zwj*`), because dropping it would trigger the required `<bowed> + Aa:fina`
    // ligature and grow an extra tooth.
    let effective_prev_non_zwj = left_target.or_else(|| {
        units[..index]
            .iter()
            .rev()
            .map(|item| item.unit())
            .find(|&unit| unit != Zwj)
    });
    let next_non_zwj_idx = (index + 1..units.len()).find(|&i| units[i].unit() != Zwj);
    if effective_prev_non_zwj.is_some_and(is_bowed)
        && next_non_zwj_idx.is_some_and(|j| {
            units[j].unit() == Aa
                && units
                    .get(j + 1)
                    .is_none_or(|item| matches!(item.unit(), Mvs | Zwnj))
        })
    {
        return None;
    }

    Some(ZwnjDrop {
        left_rewrite: left_target.filter(|&target| Some(target) != left),
        right_rewrite: right_target.filter(|&target| Some(target) != right),
    })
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

#[cfg(test)]
mod tests {
    use super::*;
    use WrittenUnit::{Aa, Gx, Hr, Nirugu, Zwj, A, B, F, G, I, J, K, K2, N, O, P, S, U};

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
            // Cross-unit ZWNJ drops: U:isol/fina → B:init/medi and I:isol/fina → G:init/medi.
            (&[U, Zwnj, Nirugu], &[B, Nirugu]),
            (&[U, Zwnj, S, A], &[B, S, A]),
            (&[U, Zwnj, U], &[B, U]),
            (&[A, U, Zwnj, Nirugu], &[A, B, Nirugu]),
            (&[A, U, Zwnj, S, A], &[A, B, S, A]),
            (&[A, U, Zwnj, U], &[A, B, U]),
            (&[I, Zwnj, Nirugu], &[G, Nirugu]),
            (&[I, Zwnj, S, A], &[G, S, A]),
            (&[I, Zwnj, I], &[G, I]),
            (&[A, I, Zwnj, Nirugu], &[A, G, Nirugu]),
            (&[A, I, Zwnj, S, A], &[A, G, S, A]),
            // I already at Init (via Zwj) drops Zwnj without rewriting I to G.
            (&[I, Zwj, Zwnj, Nirugu], &[I, Zwj, Nirugu]),
            // Tailed B:fina stays distinct and keeps Zwnj.
            (&[A, B, Zwnj, Nirugu], &[A, B, Zwnj, Nirugu]),
            // Next to Mvs, Zwnj drops without rewriting U.
            (&[U, Zwnj, Mvs, A], &[U, Mvs, A]),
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
        // Cross-unit bowl/bow targets (U→B, I→G) also trigger Z-Keep before chain-final Aa.
        for bowl_or_bow in [U, I] {
            assert_eq!(
                drop_redundant_zwnj(&[bowl_or_bow, Zwnj, Aa]),
                [bowl_or_bow, Zwnj, Aa]
            );
            assert_eq!(
                drop_redundant_zwnj(&[A, bowl_or_bow, Zwnj, Aa]),
                [A, bowl_or_bow, Zwnj, Aa]
            );
            assert_eq!(
                drop_redundant_zwnj(&[bowl_or_bow, Zwnj, Zwj, Aa]),
                [bowl_or_bow, Zwnj, Zwj, Aa]
            );
            assert_eq!(
                drop_redundant_zwnj(&[A, bowl_or_bow, Zwnj, Zwj, Aa]),
                [A, bowl_or_bow, Zwnj, Zwj, Aa]
            );
            assert_eq!(
                drop_redundant_zwnj(&[bowl_or_bow, Zwnj, Aa, Mvs, A]),
                [bowl_or_bow, Zwnj, Aa, Mvs, A]
            );
        }
        // Non-bowed unit before Zwnj + Aa still drops the redundant break.
        assert_eq!(drop_redundant_zwnj(&[N, Zwnj, Aa]), [N, Aa]);
    }
}
