//! Canonical control policy: pure control-only passes shared by both shaping backends and all
//! encoders.
//!
//! - [`drop_zwj_fixed_point`] (Step 2 of `canonical_units`, between `expand` and `replace`):
//!   deduplicates consecutive `Zwj` runs and drops redundant `Zwj` controls to fixed point,
//!   without merging `Mvs`/`Zwnj` or dropping `Zwnj`.
//! - [`canonical_controls`] (Step 4 of `canonical_units`, after `replace`): merges identical
//!   `Zwj`/`Zwnj`/`Mvs` runs, applies the complete ZWJ filter, then scans ZWNJ once, repeating
//!   complete rounds until unchanged.

use crate::generated::enums::WrittenUnit;
use crate::redundant_zwj::drop_redundant_zwj_items;
use crate::redundant_zwnj::drop_redundant_zwnj_items;
use crate::shaper::UnitItem;
use WrittenUnit::{Mvs, Zwj, Zwnj};

/// Step 2 pre-replacement ZWJ pass: deduplicate consecutive `Zwj` runs and drop redundant `Zwj`
/// controls to fixed point (no `Zwnj` dropping and no `Mvs`/`Zwnj` run merging).
pub(crate) fn drop_zwj_fixed_point(input: &[WrittenUnit]) -> Vec<WrittenUnit> {
    drop_zwj_fixed_point_items(input)
}

/// Metadata-preserving twin of [`drop_zwj_fixed_point`] for [`crate::Shaper::shape_detailed`].
pub(crate) fn drop_zwj_fixed_point_items<T: UnitItem>(input: &[T]) -> Vec<T> {
    // `drop_redundant_zwj_items` deduplicates consecutive `Zwj` runs (retaining the earliest
    // token) and iterates redundant-`Zwj` removals to fixed point without touching `Mvs` or `Zwnj`.
    drop_redundant_zwj_items(input)
}

pub(crate) fn canonical_controls(input: &[WrittenUnit]) -> Vec<WrittenUnit> {
    canonical_controls_items(input)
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
        // Every operation only removes units. Equal lengths therefore mean equal sequences;
        // each changing round strictly decreases the finite number of control units.
        if units.len() == before {
            return units;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use WrittenUnit::{Aa, Nirugu, A, B, I, N, O, P};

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
