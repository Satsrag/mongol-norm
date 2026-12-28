//! Regression tests for borrowed positional glyph forms (`form != joining` in `hudum.otf` /
//! `MNG.json`).
//!
//! Covers all four borrowed-form families whose visual outline differs from their joining slot:
//! 1. Isolated `ᠨ\u{180B}` (`u1828.A.init._isol`) -> `[A, Zwj]` (`"\u{1820}\u{180B}\u{200D}"`)
//! 2. Isolated `ᠵ` (`u1835.I.init._isol`) and `ᠶ\u{180B}` (`u1836.I.init._isol`) -> `[I, Zwj]`
//!    (`"\u{1822}\u{180B}\u{200D}"`)
//! 3. Word-initial `ᠩ` (`u1829.AG.medi._init`) and isolated `ᠩ` (`u1829.AG.medi._isol`) ->
//!    leading `Zwj` (`[Zwj, A, G, …]`) and both leading/trailing `Zwj` (`[Zwj, A, G, Zwj]`)
//! 4. Isolated `ᠾ` (`u183E.AHr.init._isol`), isolated `ᡀ` (`u1840.LHr.init._isol`), and
//!    word-final `ᡀ` (`u1840.LHr.medi._fina`) -> trailing `Zwj` (`[A, Hr, Zwj]`, `[L, Hr, Zwj]`,
//!    `[…, L, Hr, Zwj]`)
//!
//! Also verifies that single-unit consonant `init._isol` glyphs (`B`, `G`, `N`, …), `Zr`, and `Cr`
//! do not gain stray `Zwj`, and checks `Shaper` / `FontShaper` parity, idempotency across
//! `ZWNJ`/`ZWJ`/`NNBSP`/`MVS`/punctuation, `shape_detailed`, positioned written-unit alignment,
//! and visual glyph round-trip on `hudum.otf`.

use mongol_norm::{Locale, PositionedWrittenUnit, Shaper, UnitPosition, WrittenUnit};
use WrittenUnit::{
    Aa, Ch, Gx, Hr, Hx, Mvs, Nirugu, Rh, Sh, Zwj, A, C, D, F, G, H, I, K, K2, L, M, N, O, P, R, S,
    T, U, W, Y, Z,
};

fn shaper() -> Shaper {
    Shaper::new(Locale::Mng)
}

fn rec(unit: WrittenUnit, position: UnitPosition) -> PositionedWrittenUnit {
    PositionedWrittenUnit::new(unit, position)
}

#[test]
fn borrowed_form_families_shape_normalize_and_align_detailed() {
    let s = shaper();
    let cases: &[(&str, &[WrittenUnit], &[WrittenUnit], &str)] = &[
        // 1. Isolated ᠨ\u{180B} (u1828.A.init._isol)
        (
            "\u{1828}\u{180B}",
            &[A],
            &[A, Zwj],
            "\u{1820}\u{180B}\u{200D}",
        ),
        // 2. Isolated ᠵ (u1835.I.init._isol) and ᠶ\u{180B} (u1836.I.init._isol)
        ("\u{1835}", &[I], &[I, Zwj], "\u{1822}\u{180B}\u{200D}"),
        (
            "\u{1836}\u{180B}",
            &[I],
            &[I, Zwj],
            "\u{1822}\u{180B}\u{200D}",
        ),
        // Native isolated I (u1835.I.isol via FVS1 or chachlag onset) stays [I] without Zwj
        ("\u{1835}\u{180B}", &[I], &[I], "\u{1822}\u{180B}"),
        (
            "\u{1835}\u{180E}\u{1820}",
            &[I, Mvs, Aa],
            &[I, Mvs, Aa],
            "\u{1822}\u{180B}\u{180E}\u{1820}",
        ),
        // 3. Word-initial and isolated ᠩ (u1829.AG.medi._init / u1829.AG.medi._isol)
        (
            "\u{1829}\u{1820}",
            &[A, G, A],
            &[Zwj, A, G, A],
            "\u{200D}\u{1820}\u{182D}\u{180C}\u{1821}\u{180C}",
        ),
        (
            "\u{1829}",
            &[A, G],
            &[Zwj, A, I],
            "\u{200D}\u{1820}\u{1822}",
        ),
        (
            "\u{1829}\u{200D}",
            &[A, G, Zwj],
            &[Zwj, A, I],
            "\u{200D}\u{1820}\u{1822}",
        ),
        (
            "\u{1829}\u{180A}",
            &[A, G, Nirugu],
            &[Zwj, A, G, Nirugu],
            "\u{200D}\u{1820}\u{182D}\u{180C}\u{180A}",
        ),
        // Native final ᠩ (u1829.AG.fina) keeps A:medi + G:fina (-> I Aa) without trailing Zwj
        (
            "\u{200D}\u{1829}",
            &[Zwj, A, G],
            &[Zwj, A, I, Aa],
            "\u{200D}\u{1820}\u{182D}\u{180C}",
        ),
        // 4. Isolated ᠾ (u183E.AHr.init._isol), isolated ᡀ (u1840.LHr.init._isol),
        //    and word-final ᡀ (u1840.LHr.medi._fina)
        (
            "\u{183E}",
            &[A, Hr],
            &[A, Hr, Zwj],
            "\u{1820}\u{180B}\u{183E}\u{200D}",
        ),
        (
            "\u{1840}",
            &[L, Hr],
            &[L, Hr, Zwj],
            "\u{182F}\u{183E}\u{200D}",
        ),
        (
            "\u{1820}\u{1840}",
            &[A, A, L, Hr],
            &[A, A, L, Hr, Zwj],
            "\u{1820}\u{180B}\u{1820}\u{182F}\u{183E}\u{200D}",
        ),
        (
            "\u{200D}\u{1840}",
            &[Zwj, L, Hr],
            &[Zwj, L, Hr, Zwj],
            "\u{200D}\u{182F}\u{183E}\u{200D}",
        ),
        (
            "\u{180A}\u{1840}",
            &[Nirugu, L, Hr],
            &[Nirugu, L, Hr, Zwj],
            "\u{180A}\u{182F}\u{183E}\u{200D}",
        ),
        // Native final ᠾ (u183E.Hr.fina) stays Hr:fina without trailing Zwj
        (
            "\u{1820}\u{183E}",
            &[A, A, Hr],
            &[A, A, Hr],
            "\u{1820}\u{180B}\u{1820}\u{183E}",
        ),
    ];

    for &(input, expected_raw, expected_shape, expected_norm) in cases {
        assert_eq!(
            s.shape_raw(input).unwrap(),
            expected_raw,
            "shape_raw({input:?})"
        );
        assert_eq!(s.shape(input).unwrap(), expected_shape, "shape({input:?})");
        let norm = s.normalize(input).unwrap();
        assert_eq!(norm, expected_norm, "normalize({input:?})");
        assert_eq!(
            s.shape(&norm).unwrap(),
            expected_shape,
            "shape(normalize({input:?}))"
        );
        assert_eq!(
            s.normalize(&norm).unwrap(),
            norm,
            "normalize idempotency({input:?})"
        );
        assert!(s.same_shape(input, &norm).unwrap(), "same_shape({input:?})");

        let detailed = s.shape_detailed(input).unwrap();
        let detailed_flat: Vec<WrittenUnit> = detailed
            .iter()
            .flat_map(|d| d.written.iter().copied())
            .collect();
        assert_eq!(detailed_flat, expected_shape, "shape_detailed({input:?})");

        let detailed_raw = s.shape_detailed_raw(input).unwrap();
        let detailed_raw_flat: Vec<WrittenUnit> = detailed_raw
            .iter()
            .flat_map(|d| d.written.iter().copied())
            .collect();
        assert_eq!(
            detailed_raw_flat, expected_raw,
            "shape_detailed_raw({input:?})"
        );

        let trace = s.trace(input).unwrap();
        assert_eq!(trace.shape, expected_shape, "trace.shape({input:?})");
    }
}

#[test]
fn non_broken_borrowed_consonants_zr_and_cr_keep_no_stray_zwj() {
    let s = shaper();
    // Single-unit consonant `init._isol` glyphs: isolated consonants must NOT add stray Zwj.
    // Isolated `B` unifies into `U` ("ᠤ\u{180B}") and isolated `G` unifies into `I` ("ᠢ\u{180B}").
    let single_consonants: &[(&str, WrittenUnit, &str)] = &[
        ("\u{1828}", N, "\u{1828}"),
        ("\u{182A}", U, "\u{1824}\u{180B}"),
        ("\u{182B}", P, "\u{182B}"),
        ("\u{182C}", H, "\u{182C}"),
        ("\u{182C}\u{180B}", Hx, "\u{182C}\u{180B}"),
        ("\u{182C}\u{180C}", I, "\u{1822}\u{180B}"),
        ("\u{182C}\u{180F}", Gx, "\u{182C}\u{180F}"),
        ("\u{182D}", Hx, "\u{182C}\u{180B}"),
        ("\u{182D}\u{180B}", H, "\u{182C}"),
        ("\u{182D}\u{180C}", I, "\u{1822}\u{180B}"),
        ("\u{182D}\u{180F}", Gx, "\u{182C}\u{180F}"),
        ("\u{182E}", M, "\u{182E}"),
        ("\u{182F}", L, "\u{182F}"),
        ("\u{1830}", S, "\u{1830}"),
        ("\u{1831}", Sh, "\u{1831}"),
        ("\u{1831}\u{180B}", S, "\u{1830}"),
        ("\u{1832}", T, "\u{1832}"),
        ("\u{1833}", D, "\u{1833}"),
        ("\u{1833}\u{180B}", T, "\u{1832}"),
        ("\u{1834}", Ch, "\u{1834}"),
        ("\u{1836}", Y, "\u{1836}"),
        ("\u{1837}", R, "\u{1837}"),
        ("\u{1838}", W, "\u{1838}"),
        ("\u{1839}", F, "\u{1839}"),
        ("\u{183A}", K2, "\u{183A}"),
        ("\u{183B}", K, "\u{183B}"),
        ("\u{183C}", C, "\u{183C}"),
        ("\u{183D}", Z, "\u{183D}"),
        ("\u{183F}", Rh, "\u{183F}"),
    ];
    for &(input, unit, expected_norm) in single_consonants {
        assert_eq!(s.shape(input).unwrap(), [unit], "shape({input:?})");
        assert_eq!(
            s.normalize(input).unwrap(),
            expected_norm,
            "normalize({input:?})"
        );
    }

    // All `Zr` forms unify into `Hr` (`isol`/`init`/`medi` = short hook, `fina` = long curved tail):
    // isolated, initial, and segment-initial short hooks shape to `[Hr]` / `[Hr, A]` without stray
    // Zwj; medial `Zr` merges into `Hr` without Zwj; final `Zr` after a letter/Nirugu merges into
    // medial-hook `Hr + Zwj` (distinct from long-tailed `Hr:fina`).
    for (input, expected_shape, expect_zwj) in [
        ("\u{1841}", &[Hr][..], false),
        ("\u{1841}\u{1820}", &[Hr, A][..], false),
        ("\u{200D}\u{1841}", &[Hr][..], false),
        ("\u{200D}\u{1841}\u{200D}", &[Hr][..], false),
        ("\u{200D}\u{183E}\u{200D}", &[Hr][..], false),
        ("\u{200D}\u{1841}\u{1820}", &[Hr, A][..], false),
        ("\u{200D}\u{183E}\u{1820}", &[Hr, A][..], false),
        ("\u{200D}\u{183E}", &[Zwj, Hr][..], true),
        ("\u{1820}\u{1841}\u{1820}", &[A, A, Hr, A][..], false),
        ("\u{1820}\u{1841}", &[A, A, Hr, Zwj][..], true),
    ] {
        assert_eq!(s.shape(input).unwrap(), expected_shape, "shape({input:?})");
        let norm = s.normalize(input).unwrap();
        assert_eq!(
            norm.contains('\u{200D}'),
            expect_zwj,
            "ZWJ expectation for {input:?} -> {norm:?}"
        );
        assert_eq!(s.shape(&norm).unwrap(), expected_shape);
    }

    // `Cr` expands to `O O` across all four positions without stray Zwj.
    for (input, expected_shape) in [
        ("\u{1842}", &[O, O][..]),
        ("\u{1842}\u{1820}", &[O, O, A][..]),
        ("\u{1820}\u{1842}\u{1820}", &[A, A, O, O, A][..]),
        ("\u{1820}\u{1842}", &[A, A, O, O][..]),
    ] {
        assert_eq!(s.shape(input).unwrap(), expected_shape, "shape({input:?})");
        let norm = s.normalize(input).unwrap();
        assert!(!norm.contains('\u{200D}'), "stray ZWJ in {norm:?}");
        assert_eq!(s.shape(&norm).unwrap(), expected_shape);
    }
}

#[test]
fn borrowed_form_matches_positioned_written_units_api() {
    let s = shaper();
    let cases: &[(&[PositionedWrittenUnit], &str)] = &[
        (&[rec(A, UnitPosition::Init)], "\u{1828}\u{180B}"),
        (&[rec(I, UnitPosition::Init)], "\u{1835}"),
        (&[rec(I, UnitPosition::Init)], "\u{1836}\u{180B}"),
        (
            &[rec(A, UnitPosition::Medi), rec(G, UnitPosition::Medi)],
            "\u{1829}",
        ),
        (
            &[
                rec(A, UnitPosition::Medi),
                rec(G, UnitPosition::Medi),
                rec(A, UnitPosition::Fina),
            ],
            "\u{1829}\u{1820}",
        ),
        (
            &[rec(A, UnitPosition::Init), rec(Hr, UnitPosition::Medi)],
            "\u{183E}",
        ),
        (
            &[rec(L, UnitPosition::Init), rec(Hr, UnitPosition::Medi)],
            "\u{1840}",
        ),
        (
            &[rec(L, UnitPosition::Medi), rec(Hr, UnitPosition::Medi)],
            "\u{200D}\u{1840}",
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(A, UnitPosition::Medi),
                rec(L, UnitPosition::Medi),
                rec(Hr, UnitPosition::Medi),
            ],
            "\u{1820}\u{1840}",
        ),
    ];

    for &(records, text) in cases {
        assert_eq!(
            s.canonical_positioned_units(records).unwrap(),
            s.shape(text).unwrap(),
            "canonical_positioned_units vs shape({text:?})"
        );
        assert_eq!(
            s.normalize_positioned_written_units(records).unwrap(),
            s.normalize(text).unwrap(),
            "normalize_positioned_written_units vs normalize({text:?})"
        );
    }
}

#[test]
fn borrowed_form_controls_mvs_nnbsp_zwnj_and_punctuation_round_trip() {
    let s = shaper();
    let words = [
        // With MVS and NNBSP
        "\u{1828}\u{180B}\u{180E}\u{1820}",
        "\u{1828}\u{180B}\u{202F}\u{1820}",
        "\u{1820}\u{180E}\u{1828}\u{180B}",
        "\u{1835}\u{180E}",
        "\u{1835}\u{180E}\u{1820}\u{180B}",
        "\u{1836}\u{180B}\u{180E}\u{1820}",
        "\u{1820}\u{180E}\u{1835}",
        "\u{1829}\u{180E}\u{1820}",
        "\u{1829}\u{202F}\u{1820}",
        "\u{1820}\u{180E}\u{1829}",
        "\u{1820}\u{180E}\u{1829}\u{1820}",
        "\u{183E}\u{180E}\u{1820}",
        "\u{183E}\u{202F}\u{1820}",
        "\u{1820}\u{180E}\u{183E}",
        "\u{1840}\u{180E}\u{1820}",
        "\u{1820}\u{1840}\u{180E}\u{1820}",
        "\u{1820}\u{1840}\u{202F}\u{1820}",
        // With ZWNJ (including Z-Keep after bowed G in ᠩ)
        "\u{1828}\u{180B}\u{200C}\u{182A}",
        "\u{1828}\u{180B}\u{200C}\u{1820}\u{180C}",
        "\u{1835}\u{200C}\u{182A}",
        "\u{1836}\u{180B}\u{200C}\u{182A}",
        "\u{1829}\u{200C}\u{1820}\u{180C}",
        "\u{1829}\u{200C}\u{1820}",
        "\u{1829}\u{200C}\u{182A}",
        "\u{1829}\u{200C}\u{182A}\u{1820}",
        "\u{182A}\u{200C}\u{1829}",
        "\u{1820}\u{200C}\u{1829}",
        "\u{183E}\u{200C}\u{182A}",
        "\u{183E}\u{200C}\u{1820}\u{180C}",
        "\u{182A}\u{200C}\u{183E}",
        "\u{1840}\u{200C}\u{182A}",
        "\u{1820}\u{1840}\u{200C}\u{182A}",
        // With ZWJ and Nirugu
        "\u{1828}\u{180B}\u{200D}",
        "\u{1835}\u{200D}",
        "\u{1836}\u{180B}\u{200D}",
        "\u{1829}\u{200D}",
        "\u{200D}\u{1829}\u{200D}",
        "\u{183E}\u{200D}",
        "\u{1840}\u{200D}",
        "\u{200D}\u{1840}\u{200D}",
        "\u{180A}\u{1840}",
        "\u{1829}\u{180A}",
    ];

    for word in words {
        let shape = s.shape(word).unwrap();
        let norm = s.normalize(word).unwrap();
        assert_eq!(s.shape(&norm).unwrap(), shape, "shape round-trip({word:?})");
        assert_eq!(s.normalize(&norm).unwrap(), norm, "idempotent({word:?})");

        let detailed_flat: Vec<WrittenUnit> = s
            .shape_detailed(word)
            .unwrap()
            .into_iter()
            .flat_map(|d| d.written)
            .collect();
        assert_eq!(detailed_flat, shape, "shape_detailed({word:?})");
    }

    // Mixed-script / punctuation text via normalize_text
    let sentence = "(\u{1828}\u{180B}, \u{1835}, \u{1836}\u{180B}, \u{1829}, \u{1829}\u{1820}, \u{183E}, \u{1840}, \u{1820}\u{1840})!";
    let norm_sentence = s.normalize_text(sentence).unwrap();
    assert_eq!(s.normalize_text(&norm_sentence).unwrap(), norm_sentence);
    assert_eq!(
        norm_sentence,
        "(\u{1820}\u{180B}\u{200D}, \u{1822}\u{180B}\u{200D}, \u{1822}\u{180B}\u{200D}, \u{200D}\u{1820}\u{1822}, \u{200D}\u{1820}\u{182D}\u{180C}\u{1821}\u{180C}, \u{1820}\u{180B}\u{183E}\u{200D}, \u{182F}\u{183E}\u{200D}, \u{1820}\u{180B}\u{1820}\u{182F}\u{183E}\u{200D})!"
    );

    // Explicit Z-Keep + Zwnj→Mvs promotion for ᠩ + ZWNJ + Aa:isol (G:medi + Zwj → I:fina, ZWNJ kept by Z-Keep then promoted to Mvs)
    assert_eq!(
        s.shape("\u{1829}\u{200C}\u{1820}\u{180C}").unwrap(),
        [Zwj, A, I, Mvs, Aa]
    );
}

#[cfg(feature = "font")]
#[test]
fn font_shaper_parity_and_visual_form_round_trip_on_hudum_otf() {
    use mongol_norm::{FontShaper, Position};

    let engine = shaper();
    let font = FontShaper::new();

    // Expected visual `(units, form)` sequence drawn by `hudum.otf` after normalization.
    type VisualGlyph = (&'static [WrittenUnit], Position);
    let cases: &[(&str, &[VisualGlyph])] = &[
        ("\u{1828}\u{180B}", &[(&[A], Position::Init)]),
        ("\u{1835}", &[(&[I], Position::Init)]),
        ("\u{1836}\u{180B}", &[(&[I], Position::Init)]),
        ("\u{1835}\u{180B}", &[(&[I], Position::Isol)]),
        (
            "\u{1829}",
            &[(&[A], Position::Medi), (&[I], Position::Fina)],
        ),
        (
            "\u{1829}\u{1820}",
            &[
                (&[A], Position::Medi),
                (&[G], Position::Medi),
                (&[A], Position::Fina),
            ],
        ),
        (
            "\u{183E}",
            &[(&[A], Position::Init), (&[Hr], Position::Medi)],
        ),
        (
            "\u{1840}",
            &[(&[L], Position::Init), (&[Hr], Position::Medi)],
        ),
        (
            "\u{1820}\u{1840}",
            &[
                (&[A], Position::Init),
                (&[A], Position::Medi),
                (&[L], Position::Medi),
                (&[Hr], Position::Medi),
            ],
        ),
        (
            "\u{200D}\u{1840}",
            &[(&[L], Position::Medi), (&[Hr], Position::Medi)],
        ),
        // Cross-unit visual merges: isolated B -> U:isol, isolated G -> I:isol,
        // medial/final Zr -> Hr:medi, while isolated Zr stays Zr:init.
        ("\u{182A}", &[(&[U], Position::Isol)]),
        ("\u{182D}\u{180C}", &[(&[I], Position::Isol)]),
        ("\u{182C}\u{180C}", &[(&[I], Position::Isol)]),
        ("\u{1841}", &[(&[WrittenUnit::Zr], Position::Init)]),
        (
            "\u{1820}\u{1841}\u{1820}",
            &[
                (&[A], Position::Init),
                (&[A], Position::Medi),
                (&[Hr], Position::Medi),
                (&[A], Position::Fina),
            ],
        ),
        (
            "\u{1820}\u{1841}",
            &[
                (&[A], Position::Init),
                (&[A], Position::Medi),
                (&[Hr], Position::Medi),
            ],
        ),
        ("\u{200D}\u{1841}", &[(&[WrittenUnit::Zr], Position::Init)]),
        (
            "\u{200D}\u{183E}\u{200D}",
            &[(&[WrittenUnit::Zr], Position::Init)],
        ),
        ("\u{200D}\u{183E}", &[(&[Hr], Position::Fina)]),
    ];

    for &(input, expected_visual_glyphs) in cases {
        let engine_shape = engine.shape(input).unwrap();
        let font_shape = font.shape(input).unwrap();
        assert_eq!(font_shape, engine_shape, "parity({input:?})");

        let norm = engine.normalize(input).unwrap();
        assert_eq!(font.shape(&norm).unwrap(), font_shape, "font rt({input:?})");

        let rendered: Vec<(&[WrittenUnit], Position)> = font
            .shape_glyphs(&norm)
            .unwrap()
            .into_iter()
            .filter_map(|g| g.form.map(|form| (g.units, form)))
            .collect();
        assert_eq!(
            rendered, expected_visual_glyphs,
            "visual glyph forms for normalize({input:?}) = {norm:?}"
        );
    }

    // Parity across control combinations around borrowed-form inputs.
    for word in [
        "\u{1828}\u{180B}\u{180E}\u{1820}",
        "\u{1828}\u{180B}\u{200C}\u{182A}",
        "\u{1828}\u{180B}\u{200C}\u{1820}\u{180C}",
        "\u{1835}\u{180E}\u{1820}",
        "\u{1835}\u{180E}\u{1820}\u{180B}",
        "\u{1836}\u{180B}\u{200C}\u{182A}",
        "\u{1829}\u{180E}\u{1820}",
        "\u{1829}\u{202F}\u{1820}",
        "\u{1829}\u{200C}\u{1820}\u{180C}",
        "\u{1829}\u{200C}\u{182A}\u{1820}",
        "\u{182A}\u{200C}\u{1829}",
        "\u{183E}\u{180E}\u{1820}",
        "\u{183E}\u{200C}\u{1820}\u{180C}",
        "\u{1840}\u{180E}\u{1820}",
        "\u{1820}\u{1840}\u{180E}\u{1820}",
        "\u{1820}\u{1840}\u{200C}\u{182A}",
    ] {
        assert_eq!(
            font.shape(word).unwrap(),
            engine.shape(word).unwrap(),
            "font vs engine parity on {word:?}"
        );
    }
}
