//! Canonical control policy: after compound-unit expansion (`expand`, E1–E9) and pure
//! single-position cross-unit visual equivalence replacement (`replace`, R1–R4), merge identical
//! runs, apply the complete ZWJ filter, scan ZWNJ once (both consulting the unified same-unit
//! and cross-unit visual equivalence table in [`crate::equivalence`]), and promote any surviving
//! interior `Zwnj` immediately before a chain-final `Aa` to `Mvs` (issue #79). Repeat complete
//! rounds until unchanged. Shared by both shaping backends and all encoders.

use crate::generated::enums::WrittenUnit;
use crate::redundant_zwj::drop_redundant_zwj_items;
use crate::redundant_zwnj::drop_redundant_zwnj_items;
use crate::shaper::UnitItem;
use WrittenUnit::{Aa, Mvs, Zwj, Zwnj};

pub(crate) fn canonical_controls(input: &[WrittenUnit]) -> Vec<WrittenUnit> {
    canonical_controls_items(input)
}

/// Promote every surviving interior `Zwnj` immediately before a chain-final `Aa` (followed by
/// end-of-word, `Mvs`, or `Zwnj`) to `Mvs`, preserving per-unit metadata via
/// [`UnitItem::with_unit`].
///
/// Standalone leading `[Zwnj, Aa]` is already stripped to `[Aa]` by `drop_redundant_zwnj_items`,
/// and `index > 0` guarantees a leading `Zwnj` is never turned into `Mvs`. Non-chain-final `Aa`
/// (`[…, Zwnj, Aa, A]`, `[…, Zwnj, Aa, Nirugu]`, `[…, Zwnj, Aa, Zwj]`) stays untouched.
fn promote_zwnj_before_final_aa_items<T: UnitItem>(units: &mut [T]) -> bool {
    let mut changed = false;
    for index in 1..units.len() {
        if units[index].unit() == Zwnj
            && units.get(index + 1).is_some_and(|item| item.unit() == Aa)
            && units
                .get(index + 2)
                .is_none_or(|item| matches!(item.unit(), Mvs | Zwnj))
        {
            units[index] = units[index].with_unit(Mvs);
            changed = true;
        }
    }
    changed
}

pub(crate) fn canonical_controls_items<T: UnitItem>(input: &[T]) -> Vec<T> {
    let mut units = input.to_vec();
    loop {
        let before = units.len();
        // `Vec::dedup_by` passes `(later, earlier)` and removes the first argument when the
        // predicate returns `true`, so the earliest control token in a run is always retained.
        units.dedup_by(|a, b| a.unit() == b.unit() && matches!(a.unit(), Zwj | Zwnj | Mvs));
        units = drop_redundant_zwj_items(&units);
        units = drop_redundant_zwnj_items(&units);
        let promoted = promote_zwnj_before_final_aa_items(&mut units);
        // Every deletion strictly decreases `units.len()`, and promotion strictly decreases the
        // number of `Zwnj` tokens while preserving length, so `(units.len(), zwnj_count)`
        // decreases lexicographically on every changing round.
        if units.len() == before && !promoted {
            return units;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WrittenUnit::{Aa, Nirugu, A, B, I, L, N, O, P};

    #[test]
    fn complete_rounds_revisit_kept_breaks_and_new_runs() {
        assert_eq!(canonical_controls(&[N, Zwnj, P, Zwnj, I]), [N, P, I]);
        assert_eq!(canonical_controls(&[Mvs, Zwnj, Mvs]), [Mvs]);
        assert_eq!(canonical_controls(&[Zwj, Zwnj, Zwj]), [Zwnj]);
        assert_eq!(
            canonical_controls(&[Nirugu, Zwnj, Nirugu]),
            [Nirugu, Nirugu]
        );
        assert_eq!(canonical_controls(&[]), []);
    }

    #[test]
    fn sourced_merges_always_retain_first_token_index() {
        use crate::shaper::SourcedUnit;
        let sourced = |units: &[WrittenUnit]| -> Vec<SourcedUnit> {
            units
                .iter()
                .enumerate()
                .map(|(token_idx, &unit)| SourcedUnit { unit, token_idx })
                .collect()
        };
        let kept = |units: &[WrittenUnit]| -> Vec<(WrittenUnit, usize)> {
            canonical_controls_items(&sourced(units))
                .into_iter()
                .map(|item| (item.unit, item.token_idx))
                .collect()
        };

        assert_eq!(kept(&[Mvs, Mvs, Mvs]), vec![(Mvs, 0)]);
        assert_eq!(kept(&[Zwj, Zwj]), vec![(Zwj, 0)]);
        assert_eq!(kept(&[Zwnj, Zwnj]), vec![(Zwnj, 0)]);
        assert_eq!(kept(&[Nirugu, Nirugu]), vec![(Nirugu, 0), (Nirugu, 1)]);
        // Dropping intervening controls brings identical controls together; earliest survives.
        assert_eq!(kept(&[Mvs, Zwnj, Mvs]), vec![(Mvs, 0)]);
        assert_eq!(kept(&[Zwnj, Zwj, Zwnj]), vec![(Zwnj, 0)]);
        assert_eq!(kept(&[Zwj, Zwnj, Zwj]), vec![(Zwnj, 1)]);
        assert_eq!(
            kept(&[A, N, Zwnj, Zwj, Zwnj, A, A]),
            vec![(A, 0), (N, 1), (Zwnj, 2), (A, 5), (A, 6)]
        );
        // Zwnj promoted to Mvs before chain-final Aa retains its source token index.
        assert_eq!(
            kept(&[A, L, Zwnj, Aa]),
            vec![(A, 0), (L, 1), (Mvs, 2), (Aa, 3)]
        );
        assert_eq!(
            kept(&[A, L, Zwnj, Zwnj, Aa]),
            vec![(A, 0), (L, 1), (Mvs, 2), (Aa, 4)]
        );
        assert_eq!(kept(&[P, Zwnj, Zwj, Aa]), vec![(P, 0), (Mvs, 1), (Aa, 3)]);
    }

    #[test]
    fn zwnj_before_chain_final_aa_promotes_to_mvs_and_respects_boundaries() {
        use WrittenUnit::{Gx, Hx, F, G, J, K, K2, L, U, W};

        // Surviving interior Zwnj before chain-final Aa promotes to Mvs across all left units.
        for (input, expected) in [
            (&[P, Zwnj, Aa][..], &[P, Mvs, Aa][..]),
            (&[U, Zwnj, Aa][..], &[U, Mvs, Aa][..]),
            (&[I, Zwnj, Aa][..], &[I, Mvs, Aa][..]),
            (&[A, L, Zwnj, Aa][..], &[A, L, Mvs, Aa][..]),
            (&[A, N, Zwnj, Aa][..], &[A, N, Mvs, Aa][..]),
            (&[A, Hx, Zwnj, Aa][..], &[A, Hx, Mvs, Aa][..]),
            (&[A, J, Zwnj, Aa][..], &[A, J, Mvs, Aa][..]),
            (&[A, W, Zwnj, Aa][..], &[A, W, Mvs, Aa][..]),
            (&[A, F, Zwj, Zwnj, Aa][..], &[A, F, Zwj, Mvs, Aa][..]),
            (&[A, P, Zwj, Zwnj, Aa][..], &[A, P, Zwj, Mvs, Aa][..]),
            (&[A, Gx, Zwj, Zwnj, Aa][..], &[A, Gx, Zwj, Mvs, Aa][..]),
            (&[A, K, Zwj, Zwnj, Aa][..], &[A, K, Zwj, Mvs, Aa][..]),
            (&[A, K2, Zwj, Zwnj, Aa][..], &[A, K2, Zwj, Mvs, Aa][..]),
            (&[A, B, Zwj, Zwnj, Aa][..], &[A, U, Mvs, Aa][..]),
            (&[A, G, Zwj, Zwnj, Aa][..], &[A, I, Mvs, Aa][..]),
            // Zwnj + Zwj + Aa drops Zwj first, then promotes Zwnj → Mvs.
            (&[P, Zwnj, Zwj, Aa][..], &[P, Mvs, Aa][..]),
            (&[A, L, Zwnj, Zwj, Aa][..], &[A, L, Mvs, Aa][..]),
            // Chained breaks: Aa followed by Zwnj or Mvs is chain-final.
            (
                &[A, L, Zwnj, Aa, Zwnj, Aa][..],
                &[A, L, Mvs, Aa, Mvs, Aa][..],
            ),
            (&[P, Zwnj, Aa, Zwnj, I][..], &[P, Mvs, Aa, Zwnj, I][..]),
            (&[P, Zwnj, Aa, Mvs, A][..], &[P, Mvs, Aa, Mvs, A][..]),
            // Standalone leading [Zwnj, Aa] drops Zwnj → [Aa], never [Mvs, Aa].
            (&[Zwnj, Aa][..], &[Aa][..]),
            (&[Zwnj, Zwnj, Aa][..], &[Aa][..]),
            (&[Zwnj, Zwj, Aa][..], &[Aa][..]),
            // Non-chain-final Aa stays untouched.
            (&[A, L, Zwnj, Aa, A][..], &[A, L, Zwnj, Aa, A][..]),
            (&[A, L, Zwnj, Aa, Nirugu][..], &[A, L, Zwnj, Aa, Nirugu][..]),
            (&[A, L, Zwnj, Aa, Zwj][..], &[A, L, Zwnj, Aa, Zwj][..]),
            // Non-bowed isol consonant drops Zwnj before promotion runs.
            (&[N, Zwnj, Aa][..], &[N, Aa][..]),
            // O:fina drops Zwnj via FINA_MEDI before promotion runs.
            (&[A, O, Zwnj, Aa][..], &[A, O, Aa][..]),
        ] {
            let actual = canonical_controls(input);
            assert_eq!(actual, expected, "{input:?}");
            assert_eq!(canonical_controls(&actual), actual, "idempotent {input:?}");
        }
    }

    #[test]
    fn complete_canonicalization_is_idempotent_around_duplicate_units() {
        use crate::shaper::canonical_units;
        use WrittenUnit::{Cr, Dd, Hx, H};
        let alphabet = [Zwj, Zwnj, Mvs, Nirugu, Dd, H, Hx, Cr, I, Aa, B, N, A, O];
        // Enumerate short unit inputs independently of whether a Unicode encoding
        // exists, including duplicates whose expansion can affect adjacent controls.
        for length in 0..=4 {
            for mut index in 0..alphabet.len().pow(length) {
                let input: Vec<_> = (0..length)
                    .map(|_| {
                        let unit = alphabet[index % alphabet.len()];
                        index /= alphabet.len();
                        unit
                    })
                    .collect();
                let canonical = canonical_units(&input);
                assert_eq!(canonical_units(&canonical), canonical, "{input:?}");
            }
        }
    }
}
