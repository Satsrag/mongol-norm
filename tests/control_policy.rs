//! Integration contract for complete control-processing rounds, after single-pass duplicate expansion.

mod common;

use common::mgl;
use mongol_norm::{
    Error, Locale, Position, PositionedWrittenUnit, Shaper, UnitPosition, WrittenUnit,
};

fn assert_units(shaper: &Shaper, input: &str, expected: &str) -> String {
    let input = shaper.parse_written_units(input).unwrap();
    let expected = shaper.parse_written_units(expected).unwrap();
    let normalized = shaper.normalize_written_units(&input).unwrap();
    assert_eq!(shaper.shape(&normalized).unwrap(), expected, "{input:?}");
    assert_eq!(shaper.normalize(&normalized).unwrap(), normalized);
    assert_eq!(
        shaper.normalize_written_units(&expected).unwrap(),
        normalized
    );
    assert_eq!(shaper.normalize_text(&normalized).unwrap(), normalized);
    normalized
}

#[test]
fn all_ordered_control_pairs_alone_and_between_letters() {
    let shaper = Shaper::new(Locale::Mng);
    // P:isol ↔ init and I:isol ↔ fina are both reviewed equivalences. They let the
    // same pair exercise letter-position checks as well as the control-only rules.
    for (pair, alone, between) in [
        ("Zwj+Zwj", "Zwj", "P+I"),
        ("Zwj+Zwnj", "Zwnj", "P+I"),
        ("Zwj+Mvs", "Mvs", "P+Mvs+I"),
        ("Zwj+Nirugu", "Nirugu", "P+Nirugu+I"),
        ("Zwnj+Zwj", "Zwnj", "P+I"),
        ("Zwnj+Zwnj", "Zwnj", "P+I"),
        ("Zwnj+Mvs", "Mvs", "P+Mvs+I"),
        ("Zwnj+Nirugu", "Nirugu", "P+Nirugu+I"),
        ("Mvs+Zwj", "Mvs", "P+Mvs+I"),
        ("Mvs+Zwnj", "Mvs", "P+Mvs+I"),
        ("Mvs+Mvs", "Mvs", "P+Mvs+I"),
        ("Mvs+Nirugu", "Mvs+Nirugu", "P+Mvs+Nirugu+I"),
        ("Nirugu+Zwj", "Nirugu", "P+Nirugu+I"),
        ("Nirugu+Zwnj", "Nirugu", "P+Nirugu+I"),
        ("Nirugu+Mvs", "Nirugu+Mvs", "P+Nirugu+Mvs+I"),
        ("Nirugu+Nirugu", "Nirugu+Nirugu", "P+Nirugu+Nirugu+I"),
    ] {
        assert_units(&shaper, pair, alone);
        assert_units(&shaper, &format!("P+{pair}+I"), between);
    }
}

#[test]
fn later_round_revisits_earlier_breaks_and_new_control_runs() {
    let shaper = Shaper::new(Locale::Mng);
    for (input, expected) in [
        ("N+Zwnj+P+Zwnj+I", "N+P+I"),
        ("N+Zwnj+B+Zwnj+I", "N+B+I"),
        ("Mvs+Zwnj+Mvs", "Mvs"),
        ("Mvs+Zwj+Zwnj+Mvs+Mvs", "Mvs"),
        ("Zwj+Zwnj+Zwj", "Zwnj"),
        ("Nirugu+Zwnj+Nirugu", "Nirugu+Nirugu"),
        ("A+O+Zwnj+O+A", "A+O+O+A"),
        ("A+N+Zwnj+A+A", "A+N+Zwnj+A+A"),
        ("N+Zwnj+Nirugu", "N+Nirugu"),
        ("A+Zwnj+Nirugu", "A+Aa+Zwnj+Nirugu"),
    ] {
        assert_units(&shaper, input, expected);
    }
}

#[test]
fn mvs_merging_preserves_jw_chachlag_targets_and_required_breaks() {
    let shaper = Shaper::new(Locale::Mng);
    for unit in ["J", "W"] {
        for input in [
            format!("A+{unit}+Mvs+Mvs+Aa"),
            format!("A+{unit}+Mvs+Mvs+Zwnj+Aa"),
            format!("A+{unit}+Zwnj+Mvs+Aa"),
        ] {
            let normalized = assert_units(&shaper, &input, &format!("A+{unit}+Mvs+Aa"));
            assert_eq!(normalized.matches('\u{180E}').count(), 1);
            assert!(normalized.ends_with("\u{180E}\u{1820}\u{180C}"));
        }
        let units = format!("A+{unit}+Zwnj+Nirugu+Mvs+Aa");
        let normalized = assert_units(&shaper, &units, &units);
        assert_eq!(normalized.matches('\u{200C}').count(), 1);
        assert_eq!(normalized.matches('\u{180A}').count(), 1);
    }
    assert_units(&shaper, "A+N+Mvs+Mvs+Aa", "A+N+Mvs+Aa");
    assert_eq!(assert_units(&shaper, "Mvs+Mvs+Aa", "Mvs+Aa"), mgl("mvs a"));
}

#[test]
fn raw_units_and_positions_precede_control_canonicalization() {
    use WrittenUnit::{Aa, Mvs, Zwnj, B, U};
    let shaper = Shaper::new(Locale::Mng);
    let text = mgl("zwnj b zwnj zwnj mvs mvs a");
    assert_eq!(
        shaper.shape_raw(&text).unwrap(),
        [Zwnj, B, Zwnj, Zwnj, Mvs, Mvs, Aa]
    );
    assert_eq!(shaper.shape(&text).unwrap(), [U, Mvs, Aa]);
    assert_eq!(shaper.trace(&text).unwrap().shape, [U, Mvs, Aa]);
    let details = shaper.shape_detailed(&text).unwrap();
    assert_eq!(details.len(), 7);
    assert_eq!(details[1].position, Position::Isol);
    assert_eq!(
        details.iter().filter(|unit| unit.cp == '\u{200C}').count(),
        3
    );
    assert_eq!(
        details
            .iter()
            .map(|detail| detail.written.as_slice())
            .collect::<Vec<_>>(),
        vec![
            &[][..],
            &[U][..],
            &[][..],
            &[][..],
            &[Mvs][..],
            &[][..],
            &[Aa][..],
        ]
    );
    let raw_details = shaper.shape_detailed_raw(&text).unwrap();
    assert_eq!(
        raw_details
            .iter()
            .map(|detail| detail.written.as_slice())
            .collect::<Vec<_>>(),
        vec![
            &[Zwnj][..],
            &[B][..],
            &[Zwnj][..],
            &[Zwnj][..],
            &[Mvs][..],
            &[Mvs][..],
            &[Aa][..],
        ]
    );
}

#[test]
fn positioned_records_are_validated_before_redundant_controls_disappear() {
    let shaper = Shaper::new(Locale::Mng);
    let rec = PositionedWrittenUnit::new;
    // Explicit zero-width controls are rejected up front; repeated MVS controls or an
    // implicit sub-chain boundary will be merged/dropped later, so per-record validation
    // must still report the original record index.
    assert_eq!(
        shaper.normalize_positioned_written_units(&[
            rec(WrittenUnit::Zwnj, UnitPosition::Control),
            rec(WrittenUnit::F, UnitPosition::Isol),
        ]),
        Err(Error::ExplicitZwnj)
    );
    assert_eq!(
        shaper.normalize_positioned_written_units(&[
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::F, UnitPosition::Isol),
        ]),
        Err(Error::UnsupportedPositionedUnit {
            index: 2,
            unit: WrittenUnit::F,
            position: UnitPosition::Isol,
        })
    );
    assert_eq!(
        shaper.normalize_positioned_written_units(&[
            rec(WrittenUnit::N, UnitPosition::Init),
            rec(WrittenUnit::F, UnitPosition::Isol),
        ]),
        Err(Error::UnsupportedPositionedUnit {
            index: 1,
            unit: WrittenUnit::F,
            position: UnitPosition::Isol,
        })
    );
    assert_eq!(
        shaper.normalize_positioned_written_units(&[
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::N, UnitPosition::Init),
            rec(WrittenUnit::B, UnitPosition::Init),
            rec(WrittenUnit::I, UnitPosition::Fina),
        ]),
        Err(Error::ChainPositionMismatch)
    );
    let records = [
        rec(WrittenUnit::Mvs, UnitPosition::Control),
        rec(WrittenUnit::N, UnitPosition::Init),
        rec(WrittenUnit::B, UnitPosition::Init),
        rec(WrittenUnit::I, UnitPosition::Fina),
    ];
    let normalized = shaper.normalize_positioned_written_units(&records).unwrap();
    assert_eq!(
        normalized,
        assert_units(&shaper, "Mvs+N+Zwnj+B+I", "Mvs+N+B+I")
    );
}

#[test]
fn duplicate_units_next_to_controls_keep_public_encoding_idempotent() {
    let shaper = Shaper::new(Locale::Mng);
    let mut successes = 0;
    for unit in ["Dd", "H", "Hx", "Cr", "I", "Aa"] {
        for left in ["Zwj", "Zwnj", "Mvs", "Nirugu"] {
            for right in ["Zwj", "Zwnj", "Mvs", "Nirugu"] {
                for input in [
                    format!("{left}+{unit}+{right}"),
                    format!("B+{left}+{unit}+{right}+I"),
                ] {
                    let units = shaper.parse_written_units(&input).unwrap();
                    match shaper.normalize_written_units(&units) {
                        Ok(text) => {
                            successes += 1;
                            let canonical = shaper.shape(&text).unwrap();
                            assert_eq!(shaper.normalize(&text).unwrap(), text, "{input}");
                            assert_eq!(
                                shaper.normalize_written_units(&canonical).unwrap(),
                                text,
                                "{input}"
                            );
                        }
                        Err(Error::NoCanonicalEncoding) => {}
                        Err(error) => panic!("{input}: {error}"),
                    }
                }
            }
        }
    }
    assert!(successes > 150, "only {successes} encodable probes");
}

#[cfg(feature = "font")]
#[test]
fn both_shapers_share_control_processing() {
    let shaper = Shaper::new(Locale::Mng);
    let font = mongol_norm::FontShaper::new();
    for aliases in [
        "zwnj b zwnj zwnj mvs mvs a",
        "n zwnj b zwnj i fvs1",
        "a fvs1 j mvs mvs a fvs2",
        "a fvs1 w zwnj nirugu mvs a fvs2",
        "nirugu zwnj nirugu",
        "zwj zwnj zwj",
        // Issue #79: surviving interior Zwnj before chain-final Aa unifies to Mvs on both backends
        "b zwnj a fvs2",
        "t a l zwnj a fvs2",
        "l i zwnj e fvs1",
        "p zwnj a fvs2",
        "a n fvs1 zwnj a fvs2",
        "a g fvs3 zwnj a fvs2",
        "a j zwnj a fvs2",
        "a w zwnj a fvs2",
        "t a l zwnj a fvs2 zwnj a fvs2",
    ] {
        let text = mgl(aliases);
        assert_eq!(
            font.shape(&text).unwrap(),
            shaper.shape(&text).unwrap(),
            "{aliases}"
        );
    }
}

#[test]
fn issue_79_zwnj_before_chain_final_aa_unifies_with_mvs_aa() {
    use WrittenUnit::{Aa, Mvs, Nirugu, Zwj, Zwnj, A, I, L, P, U};

    let shaper = Shaper::new(Locale::Mng);

    // Every surviving Zwnj + chain-final Aa unifies with Mvs + Aa in shape, same_shape, and normalize.
    let equivalent_pairs: &[(&str, &str, &str)] = &[
        ("b zwnj a fvs2", "b mvs a", "U+Mvs+Aa"),
        ("b zwnj zwj a", "b mvs a", "U+Mvs+Aa"),
        ("u fvs1 zwnj a fvs2", "u fvs1 mvs a", "U+Mvs+Aa"),
        ("t a l zwnj a fvs2", "t a l mvs a", "T+A+L+Mvs+Aa"),
        ("l i zwnj e fvs1", "l i mvs a", "L+I+Mvs+Aa"),
        ("p zwnj a fvs2", "p mvs a", "P+Mvs+Aa"),
        ("g fvs2 zwnj a fvs2", "g fvs2 mvs a", "I+Mvs+Aa"),
        ("i fvs1 zwnj a fvs2", "i fvs1 mvs a", "I+Mvs+Aa"),
        ("a n fvs1 zwnj a fvs2", "a n mvs a", "A+A+N+Mvs+Aa"),
        ("a g fvs3 zwnj a fvs2", "a g mvs a", "A+A+Hx+Mvs+Aa"),
        ("a j zwnj a fvs2", "a j mvs a fvs2", "A+A+J+Mvs+Aa"),
        ("a w zwnj a fvs2", "a w mvs a fvs2", "A+A+W+Mvs+Aa"),
        (
            "t a l zwnj a fvs2 zwnj a fvs2",
            "t a l mvs a mvs a",
            "T+A+L+Mvs+Aa+Mvs+Aa",
        ),
    ];
    for &(zwnj_aliases, mvs_aliases, expected_shape) in equivalent_pairs {
        let z_text = mgl(zwnj_aliases);
        let m_text = mgl(mvs_aliases);
        assert_eq!(
            shaper.shape_str(&z_text).unwrap(),
            expected_shape,
            "shape({zwnj_aliases})"
        );
        assert_eq!(
            shaper.shape_str(&m_text).unwrap(),
            expected_shape,
            "shape({mvs_aliases})"
        );
        assert!(
            shaper.same_shape(&z_text, &m_text).unwrap(),
            "same_shape({zwnj_aliases}, {mvs_aliases})"
        );
        let z_norm = shaper.normalize(&z_text).unwrap();
        let m_norm = shaper.normalize(&m_text).unwrap();
        assert_eq!(z_norm, m_norm, "normalize({zwnj_aliases} vs {mvs_aliases})");
        assert_eq!(shaper.shape_str(&z_norm).unwrap(), expected_shape);
        assert_eq!(
            shaper.trace(&z_text).unwrap().shape,
            shaper.shape(&z_text).unwrap()
        );
        let detailed_flat: Vec<WrittenUnit> = shaper
            .shape_detailed(&z_text)
            .unwrap()
            .into_iter()
            .flat_map(|d| d.written)
            .collect();
        assert_eq!(detailed_flat, shaper.shape(&z_text).unwrap());
    }

    // shape_detailed attributes the promoted [Mvs] to the originating ZWNJ token index.
    let details = shaper.shape_detailed(&mgl("t a l zwnj a fvs2")).unwrap();
    assert_eq!(details[3].cp, '\u{200C}');
    assert_eq!(details[3].written, [Mvs]);

    // Positioned API already inserts implicit Mvs before Aa:isol and aligns identically.
    let rec = PositionedWrittenUnit::new;
    let pos_records = [
        rec(WrittenUnit::T, UnitPosition::Init),
        rec(A, UnitPosition::Medi),
        rec(L, UnitPosition::Fina),
        rec(Aa, UnitPosition::Isol),
    ];
    assert_eq!(
        shaper.canonical_positioned_units(&pos_records).unwrap(),
        shaper.shape(&mgl("t a l zwnj a fvs2")).unwrap()
    );
    assert_eq!(
        shaper
            .normalize_positioned_written_units(&pos_records)
            .unwrap(),
        shaper.normalize(&mgl("t a l zwnj a fvs2")).unwrap()
    );

    // Standalone [Zwnj, Aa] drops Zwnj -> [Aa] (never promoted to [Mvs, Aa]).
    assert_eq!(shaper.canonical_units(&[Zwnj, Aa]), [Aa]);
    assert_eq!(shaper.shape_str(&mgl("zwnj a fvs2")).unwrap(), "Aa");
    assert_eq!(shaper.shape_str(&mgl("mvs a")).unwrap(), "Mvs+Aa");
    assert!(!shaper
        .same_shape(&mgl("zwnj a fvs2"), &mgl("mvs a"))
        .unwrap());

    // Non-chain-final Aa stays untouched in canonical_units.
    assert_eq!(
        shaper.canonical_units(&[A, L, Zwnj, Aa, A]),
        [A, L, Zwnj, Aa, A]
    );
    assert_eq!(
        shaper.canonical_units(&[A, L, Zwnj, Aa, Nirugu]),
        [A, L, Zwnj, Aa, Nirugu]
    );
    assert_eq!(
        shaper.canonical_units(&[A, L, Zwnj, Aa, Zwj]),
        [A, L, Zwnj, Aa, Zwj]
    );

    // Cross-unit and bowed medi+Zwj cases before Zwnj + Aa.
    assert_units(&shaper, "A+B+Zwj+Zwnj+Aa", "A+U+Mvs+Aa");
    assert_units(&shaper, "A+G+Zwj+Zwnj+Aa", "A+I+Mvs+Aa");
    assert_units(&shaper, "A+P+Zwj+Zwnj+Aa", "A+P+Zwj+Mvs+Aa");
    assert_eq!(
        shaper.canonical_units(&[A, P, Zwj, Zwnj, Aa]),
        [A, P, Zwj, Mvs, Aa]
    );
    assert_eq!(shaper.canonical_units(&[U, Zwnj, Aa]), [U, Mvs, Aa]);
    assert_eq!(shaper.canonical_units(&[I, Zwnj, Aa]), [I, Mvs, Aa]);
}
