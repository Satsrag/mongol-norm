//! Canonical control policy: after compound-unit expansion (`expand`, E1–E9), pre-replacement
//! ZWJ stripping ([`crate::redundant_zwj::drop_redundant_zwj`]), and pure single-position
//! cross-unit visual equivalence replacement (`replace`, R1–R4), merge identical runs, apply the
//! complete ZWJ filter, then scan ZWNJ once. Repeat complete rounds until unchanged. This is a
//! pure control-only written-unit transform, shared by both shaping backends and all encoders.

use crate::generated::enums::WrittenUnit;
use crate::redundant_zwj::drop_redundant_zwj_items;
use crate::redundant_zwnj::drop_redundant_zwnj_items;
use crate::shaper::UnitItem;
use WrittenUnit::{Mvs, Zwj, Zwnj};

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
