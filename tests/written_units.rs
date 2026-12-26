//! Public written-unit normalization API — port of
//! `python/tests/test_written_units_api.py::TestNormalizeWrittenUnits`.

mod common;

use common::unit_names;
use mongol_norm::{Error, Locale, Shaper, WrittenUnit};

fn shaper() -> Shaper {
    Shaper::new(Locale::Mng)
}

#[test]
fn test_shape_outputs_pascal_case_controls() {
    let shaper = shaper();
    assert_eq!(unit_names(&shaper.shape("\u{180E}").unwrap()), ["Mvs"]);
    assert_eq!(
        unit_names(&shaper.shape("\u{180A}\u{1823}").unwrap()),
        ["Nirugu", "U"]
    );
    // A ZWJ that changes the ink is a control too: `N:medi` is not `N:init`.
    assert_eq!(
        unit_names(&shaper.shape("\u{200D}\u{1828}\u{1820}").unwrap()),
        ["Zwj", "N", "A"]
    );
    // `Dd` is folded out of the public shape, and so is a redundant ZWJ: ZWJ + `d` is `O A`.
    assert_eq!(
        unit_names(&shaper.shape("\u{200D}\u{1833}").unwrap()),
        ["O", "A"]
    );
}

#[test]
fn test_does_not_insert_unrequested_zwj() {
    // O has connected-position encodings but no isolated encoding. The API must not invent a
    // surrounding ZWJ to make this singleton encodable.
    let error = shaper()
        .normalize_written_units(&[WrittenUnit::O])
        .unwrap_err();
    assert_eq!(error, Error::NoCanonicalEncoding);
    assert!(error.to_string().contains("no canonical MNG encoding"));
}

#[test]
fn test_empty_sequence_encodes_as_empty_text() {
    assert_eq!(shaper().normalize_written_units(&[]).unwrap(), "");
}

#[test]
fn test_shape_output_is_accepted_directly() {
    let shaper = shaper();
    let nominal = "\u{1832}\u{1820}\u{182F}\u{180E}\u{1820}";
    let units = shaper.shape(nominal).unwrap();
    assert_eq!(
        shaper.normalize_written_units(&units).unwrap(),
        shaper.normalize(nominal).unwrap()
    );
}

/// Duplicate encodings and redundant ZWJs are still *accepted* as input and unified before
/// encoding, so written-unit data captured from either raw engine output or an older `shape()`
/// keeps working across all nine rules (E1–E9).
#[test]
fn duplicate_encodings_are_accepted_as_input_and_unified() {
    use WrittenUnit::{Aa, Cr, Dd, Nirugu, Zwj, A, B, B2, G, I, L, O};
    let shaper = shaper();
    for (spelled, unified) in [
        (vec![Zwj, Dd], vec![O, A]),
        (vec![L, I, Zwj, Aa], vec![L, I, Aa]),
        (vec![L, G], vec![L, I, Aa]),
        (vec![Cr, Nirugu], vec![O, O, Nirugu]),
        (vec![A], vec![A, Aa]),
        (vec![B, Aa], vec![B, A, Aa]),
        (vec![Nirugu, B2], vec![Nirugu, O, Aa]),
        (vec![Nirugu, G], vec![Nirugu, I, Aa]),
        (vec![Zwj, B2], vec![O, Aa]),
        (vec![Zwj, G], vec![I, Aa]),
    ] {
        let text = shaper
            .normalize_written_units(&spelled)
            .unwrap_or_else(|e| panic!("{:?} failed to encode: {e}", unit_names(&spelled)));
        assert_eq!(
            shaper.normalize_written_units(&unified).unwrap(),
            text,
            "{:?} and {:?} must encode alike",
            unit_names(&spelled),
            unit_names(&unified)
        );
        assert_eq!(shaper.shape(&text).unwrap(), unified);
    }
}

#[test]
fn test_existing_velar_feminine_refinement_is_reused() {
    let shaper = shaper();
    let nominal = "\u{182C}\u{180C}\u{1826}"; // h+FVS2 + ue -> G Ue
    let units = shaper.shape(nominal).unwrap();
    let result = shaper.normalize_written_units(&units).unwrap();
    assert_eq!(result, shaper.normalize(nominal).unwrap());
    assert_eq!(shaper.shape(&result).unwrap(), units);
}

#[test]
fn test_pascal_case_controls_reuse_structural_chain_encoding() {
    let shaper = shaper();
    for nominal in [
        "\u{1832}\u{1820}\u{182F}\u{180E}\u{1820}", // tal + MVS + a
        "\u{180A}\u{1823}",                         // nirugu + o
        "\u{200D}\u{1823}",                         // ZWJ + o
    ] {
        let units = shaper.shape(nominal).unwrap();
        let result = shaper.normalize_written_units(&units).unwrap();
        assert_eq!(result, shaper.normalize(nominal).unwrap());
        assert_eq!(shaper.shape(&result).unwrap(), units);
    }
}

#[test]
fn test_the_table_knows_every_written_unit() {
    // Every unit, including the structural Zwnj, belongs to the encoding vocabulary.
    let mut all: Vec<WrittenUnit> = WrittenUnit::ALL.to_vec();
    all.sort_by_key(|unit| unit.as_str());
    assert_eq!(shaper().known_written_units().unwrap(), all);
}

#[test]
fn test_rejects_old_control_spellings() {
    // Python calls `normalize_written_units(["MVS"])` — untypeable against a `WrittenUnit` enum,
    // so this goes through `parse_written_units` instead. Differentially verified against
    // `shaper.py::_parse_written_units`: four spellings are outright unknown, while `NIRUGU` and
    // `ZWJ` happen to have a unique compact segmentation into ordinary single-letter units. The
    // property the Python test guards holds either way — no old spelling names a control unit.
    let shaper = shaper();
    for control in ["MVS", "mvs", "nirugu", "zwj"] {
        let error = shaper.parse_written_units(control).unwrap_err();
        assert_eq!(
            error,
            Error::UnknownWrittenUnit {
                index: 0,
                unit: control.to_owned()
            },
            "{control}"
        );
        assert!(error.to_string().contains("is unknown"));
    }
    assert_eq!(
        shaper.parse_written_units("NIRUGU").unwrap(),
        [
            WrittenUnit::N,
            WrittenUnit::I,
            WrittenUnit::R,
            WrittenUnit::U,
            WrittenUnit::G,
            WrittenUnit::U
        ]
    );
    assert_eq!(
        shaper.parse_written_units("ZWJ").unwrap(),
        [WrittenUnit::Z, WrittenUnit::W, WrittenUnit::J]
    );
    for control in ["MVS", "mvs", "NIRUGU", "nirugu", "ZWJ", "zwj"] {
        let parsed = shaper.parse_written_units(control).unwrap_or_default();
        assert!(
            !parsed.iter().any(|unit| unit.is_structural()),
            "{control} parsed to a control unit: {:?}",
            unit_names(&parsed)
        );
    }
}

#[test]
fn test_plain_units_encode_to_canonical_unicode() {
    let shaper = shaper();
    let result = shaper
        .normalize_written_units(&[WrittenUnit::B, WrittenUnit::Aa])
        .unwrap();
    assert_eq!(result, "\u{182A}\u{1820}\u{180B}");
    assert_eq!(
        shaper.shape(&result).unwrap(),
        [WrittenUnit::B, WrittenUnit::A, WrittenUnit::Aa]
    );
}

#[test]
fn test_parse_written_units_forms() {
    let shaper = shaper();
    let parse = |text: &str| shaper.parse_written_units(text);
    assert_eq!(parse("").unwrap(), Vec::<WrittenUnit>::new());
    assert_eq!(parse("B+Aa").unwrap(), [WrittenUnit::B, WrittenUnit::Aa]);
    assert_eq!(parse("B+Aa\n").unwrap(), [WrittenUnit::B, WrittenUnit::Aa]);
    assert_eq!(parse("BZwj").unwrap(), [WrittenUnit::B, WrittenUnit::Zwj]);
    assert_eq!(
        parse("AAaBZwj").unwrap(),
        [
            WrittenUnit::A,
            WrittenUnit::Aa,
            WrittenUnit::B,
            WrittenUnit::Zwj
        ]
    );
    assert_eq!(
        parse("Unknown").unwrap_err(),
        Error::UnknownWrittenUnit {
            index: 0,
            unit: "Unknown".to_owned()
        }
    );
    assert_eq!(
        parse("B+Unknown").unwrap_err(),
        Error::UnknownWrittenUnit {
            index: 1,
            unit: "Unknown".to_owned()
        }
    );
    for bad in ["B++Aa", " B+Aa", "B+Aa ", "\tB+Aa", "A A", "A A+B"] {
        let error = parse(bad).unwrap_err();
        assert!(
            matches!(error, Error::InvalidUnitSpec(_)),
            "{bad:?}: {error:?}"
        );
        assert!(error.to_string().contains("whitespace"), "{bad:?}: {error}");
    }
}

/// Python rejects the FIRST name outside the table, so `parse_written_units` must report that
/// index, not a later offender's (`E` — a Todo unit the crate no longer knows — and `Unknown`
/// are both outside it). Differentially verified against `shaper.py::_parse_written_units` +
/// `normalize_written_units`.
#[test]
fn test_parse_rejects_units_outside_this_locales_table_at_pythons_index() {
    let shaper = shaper();
    for (spec, index, unit) in [
        ("E", 0, "E"),
        ("B+E", 1, "E"),
        ("E+B", 0, "E"),
        ("E+Unknown", 0, "E"),
        ("Unknown+E", 0, "Unknown"),
        ("B+E+Unknown", 1, "E"),
    ] {
        assert_eq!(
            shaper.parse_written_units(spec).unwrap_err(),
            Error::UnknownWrittenUnit {
                index,
                unit: unit.to_owned()
            },
            "{spec}"
        );
    }
}

#[test]
fn test_canonical_units_public_api() {
    use WrittenUnit::{
        Aa, Cr, Dd, Hx, Mvs, Nirugu, Zwj, Zwnj, A, B, B2, G, H, I, L, N, O, R, S, T,
    };

    let shaper = shaper();
    assert_eq!(shaper.canonical_units(&[]), Vec::<WrittenUnit>::new());

    let cases: &[(&[WrittenUnit], &[WrittenUnit])] = &[
        // Single-pass expanding duplicates (E1–E9)
        (&[A, A, R, A, Dd], &[A, A, R, A, O, A]),
        (&[B, A, H, S, A], &[B, A, A, A, S, A]),
        (&[A, A, R, Hx, A, L], &[A, A, R, N, N, A, L]),
        (&[Cr, Nirugu], &[O, O, Nirugu]),
        // Non-medial H stays unexpanded (final before Mvs)
        (&[T, A, H, Mvs, Aa], &[T, A, H, Mvs, Aa]),
        (&[A], &[A, Aa]),
        (&[A, Aa], &[A, Aa]),
        (&[B, Aa], &[B, A, Aa]),
        (&[B, A, Aa], &[B, A, Aa]),
        (&[N, A, Aa], &[N, A, Aa]),
        (&[A, B2], &[A, O, Aa]),
        (&[Nirugu, B2], &[Nirugu, O, Aa]),
        (&[B, G], &[B, I, Aa]),
        (&[Nirugu, G], &[Nirugu, I, Aa]),
        // Lone Zwj+G / Zwj+B2 expand unconditionally and drop the now-redundant leading Zwj
        (&[Zwj, G], &[I, Aa]),
        (&[Zwj, B2], &[O, Aa]),
        // Control canonicalization + duplicate interaction + cross-unit merges + Z-Keep guard
        (&[L, I, Zwj, Aa], &[L, I, Aa]),
        (&[B, Zwj, Aa], &[B, A, Aa]),
        (&[B, Zwnj, Aa], &[WrittenUnit::U, Zwnj, Aa]),
        (&[G, Zwnj, Aa], &[I, Zwnj, Aa]),
        (&[A, B, Zwj, Zwnj, Aa], &[A, B, Zwj, Zwnj, Aa]),
        (&[B, Zwnj, Zwj, Aa], &[WrittenUnit::U, Zwnj, Aa]),
        (&[N, Zwnj, B, Zwnj, I], &[N, WrittenUnit::U, Zwnj, I]),
        (&[Mvs, Zwnj, Mvs], &[Mvs]),
        (&[B], &[WrittenUnit::U]),
        (&[B, Zwj], &[WrittenUnit::U]),
        (&[Zwj, B, Zwj], &[WrittenUnit::U]),
        (&[Zwj, B], &[Zwj, B]),
        (&[G], &[I]),
        (&[G, Zwj], &[I]),
        (&[Zwj, G, Zwj], &[I]),
        (&[WrittenUnit::Zr], &[WrittenUnit::Hr]),
        (&[WrittenUnit::Zr, Zwj], &[WrittenUnit::Hr]),
        (&[A, WrittenUnit::Zr, A], &[A, WrittenUnit::Hr, A]),
        (&[A, WrittenUnit::Zr], &[A, WrittenUnit::Hr, Zwj]),
        (&[Zwj, WrittenUnit::Zr], &[WrittenUnit::Hr]),
        (&[Zwj, WrittenUnit::Zr, Zwj], &[WrittenUnit::Hr]),
        (&[Zwj, WrittenUnit::Hr, Zwj], &[WrittenUnit::Hr]),
        (&[Zwj, WrittenUnit::Hr, A], &[WrittenUnit::Hr, A]),
        (&[Zwj, WrittenUnit::Zr, A], &[WrittenUnit::Hr, A]),
        (&[Zwj, WrittenUnit::Hr], &[Zwj, WrittenUnit::Hr]),
    ];

    for &(raw, expected) in cases {
        let canonical = shaper.canonical_units(raw);
        assert_eq!(canonical, expected, "raw={raw:?}");
        assert_eq!(
            shaper.canonical_units(&canonical),
            canonical,
            "idempotence on {raw:?}"
        );
    }

    // Matches `shape()` on raw engine output word for word.
    for word in [
        "ᠰᠠᠢᠨ",
        "ᠠᠷᠠᠳ",
        "ᠪᠠᠭᠰᠢ",
        "ᠠᠷᠭᠠᠯ",
        "ᠤᠠ\u{180B}",
        "ᠯᠢ\u{200D}ᠡ\u{180B}",
    ] {
        let raw = shaper.shape_raw(word).unwrap();
        assert_eq!(
            shaper.canonical_units(&raw),
            shaper.shape(word).unwrap(),
            "word={word:?}"
        );
    }
}
