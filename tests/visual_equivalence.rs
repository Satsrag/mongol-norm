//! Regression tests for cross-unit visual equivalence unifications:
//!
//! 1. Lone `B` (`B:isol`, lone `B + Zwj`, lone `Zwj + B + Zwj`) → `U` (unifying
//!    `U:isol | B:init | B:medi | U:fina` while keeping joined `B:init`/`B:medi` and tailed
//!    `B:fina` untouched).
//! 2. Lone `G` (`G:isol`, lone `G + Zwj`, lone `Zwj + G + Zwj`) → `I` (unifying
//!    `I:isol | G:init | G:medi | I:fina` with zero collision with `[I, Zwj]` from `ᠵ`/`ᠶ᠋`,
//!    while keeping joined `G:init`/`G:medi` as `G` and `G:fina` expanding to `I + Aa`).
//! 3. `Zr:medi` → `Hr` and `Zr:fina` → `Hr + Zwj` (matching `hudum.otf`'s medial-hook `Hr`,
//!    distinct from long-tailed `Hr:fina`, while keeping `Zr:isol` and `Zr:init` as `Zr`).

use mongol_norm::{Locale, PositionedWrittenUnit, Shaper, UnitPosition, WrittenUnit};
use WrittenUnit::{Aa, Hr, Mvs, Nirugu, Zr, Zwj, Zwnj, A, B, G, I, O, U};

fn shaper() -> Shaper {
    Shaper::new(Locale::Mng)
}

fn rec(unit: WrittenUnit, position: UnitPosition) -> PositionedWrittenUnit {
    PositionedWrittenUnit::new(unit, position)
}

#[test]
fn lone_b_merges_into_u_while_joined_and_final_b_stay_b() {
    let s = shaper();

    // All standalone / ZWJ-lone closed round-bowl spellings unify to [U] -> "ᠤ\u{180B}".
    for input in [
        "\u{182A}",                 // ᠪ
        "\u{182A}\u{180B}",         // ᠪ᠋ (invalid FVS1 ignored)
        "\u{182A}\u{200D}",         // ᠪ‍
        "\u{200D}\u{182A}\u{200D}", // ‍ᠪ‍
        "\u{1824}\u{180B}",         // ᠤ᠋
        "\u{1826}\u{180C}",         // ᠥ᠌
        "\u{200D}\u{1823}\u{180C}", // ‍ᠣ᠌ (U:fina)
    ] {
        assert_eq!(s.shape(input).unwrap(), [U], "shape({input:?})");
        assert_eq!(
            s.normalize(input).unwrap(),
            "\u{1824}\u{180B}",
            "normalize({input:?})"
        );
        assert!(s.same_shape(input, "\u{1824}\u{180B}").unwrap());
    }
    // Pre-expansion shape_raw keeps UTN #57 raw B untouched.
    assert_eq!(s.shape_raw("\u{182A}").unwrap(), [B]);

    // ZWNJ / NNBSP / MVS-isolated B unifies identically to U:isol.
    let equivalent_pairs: &[(&str, &str, &[WrittenUnit], &str)] = &[
        (
            "\u{182A}\u{200C}\u{1820}",
            "\u{1824}\u{180B}\u{200C}\u{1820}",
            &[U, Zwnj, A, A],
            "\u{1824}\u{180B}\u{200C}\u{1820}\u{180B}\u{1820}\u{180C}",
        ),
        (
            "\u{1820}\u{200C}\u{182A}",
            "\u{1820}\u{200C}\u{1824}\u{180B}",
            &[A, A, Zwnj, U],
            "\u{1820}\u{180B}\u{1820}\u{180C}\u{200C}\u{1824}\u{180B}",
        ),
        (
            "\u{182A}\u{202F}\u{1824}\u{1828}",
            "\u{1824}\u{180B}\u{202F}\u{1824}\u{1828}",
            &[U, Mvs, O, A],
            "\u{1824}\u{180B}\u{180E}\u{1824}\u{180B}\u{1820}\u{180C}",
        ),
        (
            "\u{182A}\u{200C}\u{1820}\u{180C}",
            "\u{1824}\u{180B}\u{200C}\u{1820}\u{180C}",
            &[U, Zwnj, Aa],
            "\u{1824}\u{180B}\u{200C}\u{1820}\u{180C}",
        ),
        (
            "\u{1828}\u{200C}\u{182A}",
            "\u{1828}\u{200C}\u{1824}\u{180B}",
            &[WrittenUnit::N, U],
            "\u{1828}\u{1823}\u{180C}",
        ),
        (
            "\u{180A}\u{200C}\u{182A}",
            "\u{180A}\u{200C}\u{1824}\u{180B}",
            &[Nirugu, U],
            "\u{180A}\u{1823}\u{180C}",
        ),
    ];
    for &(b_form, u_form, expected_shape, expected_norm) in equivalent_pairs {
        assert_eq!(
            s.shape(b_form).unwrap(),
            expected_shape,
            "shape({b_form:?})"
        );
        assert_eq!(
            s.shape(u_form).unwrap(),
            expected_shape,
            "shape({u_form:?})"
        );
        assert!(s.same_shape(b_form, u_form).unwrap());
        assert_eq!(s.normalize(b_form).unwrap(), expected_norm);
        assert_eq!(s.normalize(u_form).unwrap(), expected_norm);
    }

    // Joined B:init, B:medi, and tailed B:fina stay B untouched.
    assert_eq!(s.shape("\u{182A}\u{1820}").unwrap(), [B, A, Aa]);
    assert_eq!(
        s.shape("\u{1820}\u{182A}\u{1820}").unwrap(),
        [A, A, B, A, Aa]
    );
    assert_eq!(s.shape("\u{1820}\u{182A}").unwrap(), [A, A, B]);
    assert_eq!(s.shape("\u{200D}\u{182A}").unwrap(), [Zwj, B]);
    assert_eq!(s.normalize("\u{200D}\u{182A}").unwrap(), "\u{200D}\u{182A}");
    assert_eq!(s.shape("\u{182A}\u{180A}").unwrap(), [B, Nirugu]);
    assert_eq!(s.shape("\u{180A}\u{182A}").unwrap(), [Nirugu, B]);
}

#[test]
fn lone_g_merges_into_i_with_zero_collision_against_i_init() {
    let s = shaper();

    // All standalone / ZWJ-lone right-open bow spellings unify to [I] -> "ᠢ\u{180B}".
    for input in [
        "\u{182C}\u{180C}",                 // ᠬ᠌
        "\u{182D}\u{180C}",                 // ᠭ᠌
        "\u{182C}\u{180C}\u{200D}",         // ᠬ᠌‍
        "\u{182D}\u{180C}\u{200D}",         // ᠭ᠌‍
        "\u{200D}\u{182D}\u{180C}\u{200D}", // ‍ᠭ᠌‍
        "\u{1822}\u{180B}",                 // ᠢ᠋
        "\u{1835}\u{180B}",                 // ᠵ᠋
        "\u{200D}\u{1822}",                 // ‍ᠢ (I:fina)
    ] {
        assert_eq!(s.shape(input).unwrap(), [I], "shape({input:?})");
        assert_eq!(
            s.normalize(input).unwrap(),
            "\u{1822}\u{180B}",
            "normalize({input:?})"
        );
        assert!(s.same_shape(input, "\u{1822}\u{180B}").unwrap());
    }
    // Pre-expansion shape_raw keeps UTN #57 raw G untouched.
    assert_eq!(s.shape_raw("\u{182C}\u{180C}").unwrap(), [G]);
    assert_eq!(s.shape_raw("\u{182D}\u{180C}").unwrap(), [G]);

    // Zero collision with diagonal shin `I:init` (`ᠵ` / `ᠶ᠋` -> [I, Zwj]).
    for shin in ["\u{1835}", "\u{1836}\u{180B}"] {
        assert_eq!(s.shape(shin).unwrap(), [I, Zwj]);
        assert!(!s.same_shape(shin, "\u{182D}\u{180C}").unwrap());
        assert!(!s.same_shape(shin, "\u{1822}\u{180B}").unwrap());
    }

    // ZWNJ / NNBSP-isolated G unifies identically to I:isol.
    let equivalent_pairs: &[(&str, &str, &[WrittenUnit], &str)] = &[
        (
            "\u{182D}\u{180C}\u{200C}\u{1820}",
            "\u{1822}\u{180B}\u{200C}\u{1820}",
            &[I, Zwnj, A, A],
            "\u{1822}\u{180B}\u{200C}\u{1820}\u{180B}\u{1820}\u{180C}",
        ),
        (
            "\u{182C}\u{180C}\u{200C}\u{1820}",
            "\u{1822}\u{180B}\u{200C}\u{1820}",
            &[I, Zwnj, A, A],
            "\u{1822}\u{180B}\u{200C}\u{1820}\u{180B}\u{1820}\u{180C}",
        ),
        (
            "\u{1820}\u{200C}\u{182D}\u{180C}",
            "\u{1820}\u{200C}\u{1822}\u{180B}",
            &[A, A, Zwnj, I],
            "\u{1820}\u{180B}\u{1820}\u{180C}\u{200C}\u{1822}\u{180B}",
        ),
        (
            "\u{182D}\u{180C}\u{202F}\u{1824}\u{1828}",
            "\u{1822}\u{180B}\u{202F}\u{1824}\u{1828}",
            &[I, Mvs, O, A],
            "\u{1822}\u{180B}\u{180E}\u{1824}\u{180B}\u{1820}\u{180C}",
        ),
        (
            "\u{182D}\u{180C}\u{200C}\u{1820}\u{180C}",
            "\u{1822}\u{180B}\u{200C}\u{1820}\u{180C}",
            &[I, Zwnj, Aa],
            "\u{1822}\u{180B}\u{200C}\u{1820}\u{180C}",
        ),
        (
            "\u{1828}\u{200C}\u{182D}\u{180C}",
            "\u{1828}\u{200C}\u{1822}\u{180B}",
            &[WrittenUnit::N, I],
            "\u{1828}\u{1822}",
        ),
        (
            "\u{180A}\u{200C}\u{182D}\u{180C}",
            "\u{180A}\u{200C}\u{1822}\u{180B}",
            &[Nirugu, I],
            "\u{180A}\u{1822}",
        ),
    ];
    for &(g_form, i_form, expected_shape, expected_norm) in equivalent_pairs {
        assert_eq!(
            s.shape(g_form).unwrap(),
            expected_shape,
            "shape({g_form:?})"
        );
        assert_eq!(
            s.shape(i_form).unwrap(),
            expected_shape,
            "shape({i_form:?})"
        );
        assert!(s.same_shape(g_form, i_form).unwrap());
        assert_eq!(s.normalize(g_form).unwrap(), expected_norm);
        assert_eq!(s.normalize(i_form).unwrap(), expected_norm);
    }

    // Joined G:init and G:medi stay G; G:fina expands to I + Aa (E6).
    assert_eq!(s.shape("\u{182D}\u{180C}\u{1821}").unwrap(), [G, A, Aa]);
    assert_eq!(
        s.shape("\u{1821}\u{182D}\u{180C}\u{1821}").unwrap(),
        [A, G, A, Aa]
    );
    assert_eq!(s.shape("\u{200D}\u{182D}\u{180C}").unwrap(), [I, Aa]);
    assert_eq!(s.shape("\u{182D}\u{180C}\u{180A}").unwrap(), [G, Nirugu]);
}

#[test]
fn medial_and_final_zr_merge_into_hr_while_isol_and_init_stay_zr() {
    let s = shaper();

    // Segment-initial short hooks (`ᡁ`, `ᡁ‍`, `‍ᡁ`, `‍ᡁ‍`, `‍ᠾ‍`) all unify to `[Zr]` (`"ᡁ"`),
    // and segment-initial short hook + following letter/Nirugu (`ᡁᠠ`, `‍ᡁᠠ`, `‍ᠾᠠ`, `ᡁ᠊`, `‍ᡁ᠊`, `‍ᠾ᠊`)
    // unify to `[Zr, <rest>...]` without leading Zwj.
    for (input, expected_shape, expected_norm) in [
        ("\u{1841}", &[Zr][..], "\u{1841}"),
        ("\u{1841}\u{200D}", &[Zr][..], "\u{1841}"),
        ("\u{200D}\u{1841}", &[Zr][..], "\u{1841}"),
        ("\u{200D}\u{1841}\u{200D}", &[Zr][..], "\u{1841}"),
        ("\u{200D}\u{183E}\u{200D}", &[Zr][..], "\u{1841}"),
        ("\u{1841}\u{1820}", &[Zr, A][..], "\u{1841}\u{1820}\u{180C}"),
        (
            "\u{200D}\u{1841}\u{1820}",
            &[Zr, A][..],
            "\u{1841}\u{1820}\u{180C}",
        ),
        (
            "\u{200D}\u{183E}\u{1820}",
            &[Zr, A][..],
            "\u{1841}\u{1820}\u{180C}",
        ),
        ("\u{1841}\u{180A}", &[Zr, Nirugu][..], "\u{1841}\u{180A}"),
        (
            "\u{200D}\u{1841}\u{180A}",
            &[Zr, Nirugu][..],
            "\u{1841}\u{180A}",
        ),
        (
            "\u{200D}\u{183E}\u{180A}",
            &[Zr, Nirugu][..],
            "\u{1841}\u{180A}",
        ),
        // Zwnj / Mvs segment-edge boundaries trigger the same E14 unification.
        (
            "\u{1820}\u{200C}\u{200D}\u{183E}\u{200D}",
            &[A, A, Zwnj, Zr][..],
            "\u{1820}\u{180B}\u{1820}\u{180C}\u{200C}\u{1841}",
        ),
        (
            "\u{1820}\u{200C}\u{200D}\u{183E}\u{1820}",
            &[A, A, Zwnj, Zr, A][..],
            "\u{1820}\u{180B}\u{1820}\u{180C}\u{200C}\u{1841}\u{1820}\u{180C}",
        ),
        (
            "\u{1820}\u{202F}\u{200D}\u{183E}\u{200D}",
            &[A, A, Mvs, Zr][..],
            "\u{1820}\u{180B}\u{1820}\u{180C}\u{180E}\u{1841}",
        ),
        (
            "\u{200D}\u{183E}\u{200D}\u{200C}\u{1822}\u{180B}",
            &[Zr, I][..],
            "\u{1841}\u{1822}",
        ),
    ] {
        assert_eq!(s.shape(input).unwrap(), expected_shape, "shape({input:?})");
        assert_eq!(
            s.normalize(input).unwrap(),
            expected_norm,
            "normalize({input:?})"
        );
    }
    assert!(!s.same_shape("\u{1841}", "\u{183E}").unwrap());
    assert!(!s
        .same_shape("\u{1841}\u{1820}", "\u{183E}\u{1820}")
        .unwrap());
    // CRITICAL EXCLUSION: lone `\u{200D}ᠾ` draws long-tailed `Hr:fina` and stays `[Zwj, Hr]`.
    assert_eq!(s.shape("\u{200D}\u{183E}").unwrap(), [Zwj, Hr]);
    assert_eq!(s.normalize("\u{200D}\u{183E}").unwrap(), "\u{200D}\u{183E}");
    assert!(!s.same_shape("\u{200D}\u{183E}", "\u{1841}").unwrap());
    assert_eq!(
        s.shape("\u{1820}\u{200C}\u{200D}\u{183E}").unwrap(),
        [A, A, Zwnj, Zwj, Hr]
    );
    assert_eq!(
        s.normalize("\u{1820}\u{200C}\u{200D}\u{183E}").unwrap(),
        "\u{1820}\u{180B}\u{1820}\u{180C}\u{200C}\u{200D}\u{183E}"
    );

    // Medial Zr after a letter or Nirugu merges into Hr.
    for (zr_form, hr_form, expected_shape, expected_norm) in [
        (
            "\u{1820}\u{1841}\u{1820}",
            "\u{1820}\u{183E}\u{1820}",
            &[A, A, Hr, A][..],
            "\u{1820}\u{180B}\u{1820}\u{183E}\u{1820}\u{180C}",
        ),
        (
            "\u{180A}\u{1841}\u{180A}",
            "\u{180A}\u{183E}\u{180A}",
            &[Nirugu, Hr, Nirugu][..],
            "\u{180A}\u{183E}\u{180A}",
        ),
        (
            "\u{180A}\u{1841}\u{1820}",
            "\u{180A}\u{183E}\u{1820}",
            &[Nirugu, Hr, A][..],
            "\u{180A}\u{183E}\u{1820}\u{180C}",
        ),
        (
            "\u{180A}\u{200D}\u{183E}\u{1820}",
            "\u{180A}\u{183E}\u{1820}",
            &[Nirugu, Hr, A][..],
            "\u{180A}\u{183E}\u{1820}\u{180C}",
        ),
    ] {
        assert_eq!(
            s.shape(zr_form).unwrap(),
            expected_shape,
            "shape({zr_form:?})"
        );
        assert_eq!(
            s.shape(hr_form).unwrap(),
            expected_shape,
            "shape({hr_form:?})"
        );
        assert!(s.same_shape(zr_form, hr_form).unwrap());
        assert_eq!(s.normalize(zr_form).unwrap(), expected_norm);
        assert_eq!(s.normalize(hr_form).unwrap(), expected_norm);
    }

    // Final Zr after a letter or Nirugu merges into medial-hook Hr + Zwj (distinct from long-tailed Hr:fina).
    for (zr_form, hr_form, expected_shape, expected_norm) in [
        (
            "\u{1820}\u{1841}",
            "\u{1820}\u{183E}\u{200D}",
            &[A, A, Hr, Zwj][..],
            "\u{1820}\u{180B}\u{1820}\u{183E}\u{200D}",
        ),
        (
            "\u{180A}\u{1841}",
            "\u{180A}\u{183E}\u{200D}",
            &[Nirugu, Hr, Zwj][..],
            "\u{180A}\u{183E}\u{200D}",
        ),
        (
            "\u{180A}\u{200D}\u{183E}\u{200D}",
            "\u{180A}\u{183E}\u{200D}",
            &[Nirugu, Hr, Zwj][..],
            "\u{180A}\u{183E}\u{200D}",
        ),
    ] {
        assert_eq!(
            s.shape(zr_form).unwrap(),
            expected_shape,
            "shape({zr_form:?})"
        );
        assert_eq!(
            s.shape(hr_form).unwrap(),
            expected_shape,
            "shape({hr_form:?})"
        );
        assert!(s.same_shape(zr_form, hr_form).unwrap());
        assert_eq!(s.normalize(zr_form).unwrap(), expected_norm);
        assert_eq!(s.normalize(hr_form).unwrap(), expected_norm);
    }
    // Distinct from long-tailed `Hr:fina`.
    assert_eq!(s.shape("\u{1820}\u{183E}").unwrap(), [A, A, Hr]);
    assert!(!s
        .same_shape("\u{1820}\u{1841}", "\u{1820}\u{183E}")
        .unwrap());
    // Pre-expansion shape_raw keeps UTN #57 raw Zr untouched.
    assert_eq!(
        s.shape_raw("\u{1820}\u{1841}\u{1820}").unwrap(),
        [A, A, Zr, A]
    );
    assert_eq!(s.shape_raw("\u{1820}\u{1841}").unwrap(), [A, A, Zr]);
}

#[test]
fn positioned_written_units_match_cross_unit_equivalences() {
    let s = shaper();
    let cases: &[(&[PositionedWrittenUnit], &[WrittenUnit], &str)] = &[
        // B and U: (U:isol | B:init | B:medi | U:fina) -> [U] / "ᠤ\u{180B}"
        (&[rec(B, UnitPosition::Init)], &[U], "\u{1824}\u{180B}"),
        (&[rec(B, UnitPosition::Medi)], &[U], "\u{1824}\u{180B}"),
        (&[rec(U, UnitPosition::Isol)], &[U], "\u{1824}\u{180B}"),
        (&[rec(U, UnitPosition::Fina)], &[U], "\u{1824}\u{180B}"),
        (&[rec(B, UnitPosition::Fina)], &[Zwj, B], "\u{200D}\u{182A}"),
        (
            &[rec(B, UnitPosition::Init), rec(A, UnitPosition::Fina)],
            &[B, A],
            "\u{182A}\u{1820}\u{180C}",
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(B, UnitPosition::Medi),
                rec(A, UnitPosition::Fina),
            ],
            &[A, B, A],
            "\u{1820}\u{180B}\u{182A}\u{1820}\u{180C}",
        ),
        (
            &[rec(A, UnitPosition::Init), rec(B, UnitPosition::Fina)],
            &[A, B],
            "\u{1820}\u{180B}\u{182A}",
        ),
        // G and I: (I:isol | G:init | G:medi | I:fina) -> [I] / "ᠢ\u{180B}"
        (&[rec(G, UnitPosition::Init)], &[I], "\u{1822}\u{180B}"),
        (&[rec(G, UnitPosition::Medi)], &[I], "\u{1822}\u{180B}"),
        (&[rec(I, UnitPosition::Isol)], &[I], "\u{1822}\u{180B}"),
        (&[rec(I, UnitPosition::Fina)], &[I], "\u{1822}\u{180B}"),
        // I:init and I:medi stay [I, Zwj] (distinct diagonal shin)
        (
            &[rec(I, UnitPosition::Init)],
            &[I, Zwj],
            "\u{1822}\u{180B}\u{200D}",
        ),
        (
            &[rec(I, UnitPosition::Medi)],
            &[I, Zwj],
            "\u{1822}\u{180B}\u{200D}",
        ),
        // G:fina expands to [I, Aa] and normalizes to "‍ᠭ᠌"
        (
            &[rec(G, UnitPosition::Fina)],
            &[I, Aa],
            "\u{200D}\u{182D}\u{180C}",
        ),
        (
            &[rec(G, UnitPosition::Init), rec(A, UnitPosition::Fina)],
            &[G, A],
            "\u{182D}\u{180C}\u{1821}\u{180C}",
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(G, UnitPosition::Medi),
                rec(A, UnitPosition::Fina),
            ],
            &[A, G, A],
            "\u{1820}\u{180B}\u{182D}\u{180C}\u{1821}\u{180C}",
        ),
        // Zr and Hr
        (&[rec(Zr, UnitPosition::Init)], &[Zr], "\u{1841}"),
        (
            &[rec(Zr, UnitPosition::Init), rec(A, UnitPosition::Fina)],
            &[Zr, A],
            "\u{1841}\u{1820}\u{180C}",
        ),
        (&[rec(Hr, UnitPosition::Medi)], &[Zr], "\u{1841}"),
        (
            &[rec(Mvs, UnitPosition::Control), rec(Hr, UnitPosition::Medi)],
            &[Mvs, Zr],
            "\u{180E}\u{1841}",
        ),
        (
            &[
                rec(Nirugu, UnitPosition::Control),
                rec(Hr, UnitPosition::Medi),
            ],
            &[Nirugu, Hr, Zwj],
            "\u{180A}\u{183E}\u{200D}",
        ),
        (
            &[rec(Hr, UnitPosition::Fina)],
            &[Zwj, Hr],
            "\u{200D}\u{183E}",
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(Hr, UnitPosition::Medi),
                rec(A, UnitPosition::Fina),
            ],
            &[A, Hr, A],
            "\u{1820}\u{180B}\u{183E}\u{1820}\u{180C}",
        ),
        (
            &[rec(A, UnitPosition::Init), rec(Hr, UnitPosition::Medi)],
            &[A, Hr, Zwj],
            "\u{1820}\u{180B}\u{183E}\u{200D}",
        ),
        (
            &[rec(A, UnitPosition::Init), rec(Hr, UnitPosition::Fina)],
            &[A, Hr],
            "\u{1820}\u{180B}\u{183E}",
        ),
    ];

    for &(records, expected_shape, expected_norm) in cases {
        let canonical = s.canonical_positioned_units(records).unwrap();
        assert_eq!(canonical, expected_shape, "canonical({records:?})");
        assert_eq!(s.canonical_units(&canonical), canonical);
        let norm = s.normalize_positioned_written_units(records).unwrap();
        assert_eq!(norm, expected_norm, "normalize({records:?})");
        assert_eq!(s.shape(&norm).unwrap(), expected_shape);
    }
}

#[cfg(feature = "font")]
#[test]
fn font_shaper_matches_rule_engine_on_all_cross_unit_cases() {
    use mongol_norm::FontShaper;

    let engine = shaper();
    let font = FontShaper::new();

    for word in [
        "\u{182A}",
        "\u{182A}\u{200D}",
        "\u{200D}\u{182A}\u{200D}",
        "\u{200D}\u{182A}",
        "\u{182A}\u{200C}\u{1820}",
        "\u{1820}\u{200C}\u{182A}",
        "\u{182A}\u{202F}\u{1824}\u{1828}",
        "\u{182A}\u{200C}\u{1820}\u{180C}",
        "\u{182C}\u{180C}",
        "\u{182D}\u{180C}",
        "\u{182D}\u{180C}\u{200D}",
        "\u{200D}\u{182D}\u{180C}\u{200D}",
        "\u{182D}\u{180C}\u{200C}\u{1820}",
        "\u{1820}\u{200C}\u{182D}\u{180C}",
        "\u{182D}\u{180C}\u{202F}\u{1824}\u{1828}",
        "\u{182D}\u{180C}\u{200C}\u{1820}\u{180C}",
        "\u{1835}",
        "\u{1836}\u{180B}",
        "\u{1841}",
        "\u{1841}\u{200D}",
        "\u{1841}\u{1820}",
        "\u{1820}\u{1841}\u{1820}",
        "\u{1820}\u{1841}",
        "\u{1820}\u{1841}\u{200D}",
        "\u{200D}\u{1841}",
        "\u{200D}\u{1841}\u{200D}",
        "\u{200D}\u{1841}\u{1820}",
        "\u{200D}\u{1841}\u{180A}",
        "\u{200D}\u{183E}",
        "\u{200D}\u{183E}\u{200D}",
        "\u{200D}\u{183E}\u{1820}",
        "\u{200D}\u{183E}\u{180A}",
        "\u{1820}\u{200C}\u{200D}\u{183E}\u{200D}",
        "\u{1820}\u{200C}\u{200D}\u{183E}\u{1820}",
        "\u{1820}\u{200C}\u{200D}\u{183E}",
        "\u{1820}\u{202F}\u{200D}\u{183E}\u{200D}",
        "\u{180A}\u{1841}",
        "\u{180A}\u{1841}\u{1820}",
        "\u{180A}\u{1841}\u{180A}",
        "\u{180A}\u{200D}\u{183E}\u{200D}",
        "\u{180A}\u{200D}\u{183E}\u{1820}",
        "\u{1841}\u{1841}",
        "\u{1820}\u{183E}",
        "\u{1820}\u{183E}\u{200D}",
    ] {
        let e = engine.shape(word).unwrap();
        let f = font.shape(word).unwrap();
        assert_eq!(f, e, "parity({word:?})");
        let norm = engine.normalize(word).unwrap();
        assert_eq!(font.shape(&norm).unwrap(), e, "font round-trip({word:?})");
        let detailed_flat: Vec<WrittenUnit> = engine
            .shape_detailed(word)
            .unwrap()
            .into_iter()
            .flat_map(|d| d.written)
            .collect();
        assert_eq!(detailed_flat, e, "shape_detailed({word:?})");
        assert_eq!(engine.trace(word).unwrap().shape, e, "trace({word:?})");
    }
}
