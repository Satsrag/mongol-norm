//! Unit and integration tests for `Shaper::diagnose` (and, under feature `font`, direct
//! cross-verification against `FontShaper::diagnose` across every unsupported Mongolian-block
//! code point and targeted FVS/MVS/NNBSP edge cases).

mod common;

use common::{all_corpus_words, mgl};
use mongol_norm::{Diagnostic, DiagnosticKind, Error, Locale, Shaper};

#[test]
fn diagnostic_kind_names_and_display() {
    assert_eq!(
        DiagnosticKind::ALL,
        [
            DiagnosticKind::InvalidFvs,
            DiagnosticKind::InvalidMvs,
            DiagnosticKind::UnsupportedChar,
        ]
    );
    assert_eq!(DiagnosticKind::InvalidFvs.as_str(), "invalid_fvs");
    assert_eq!(DiagnosticKind::InvalidMvs.as_str(), "invalid_mvs");
    assert_eq!(DiagnosticKind::UnsupportedChar.as_str(), "unsupported_char");
    for kind in DiagnosticKind::ALL {
        assert_eq!(kind.to_string(), kind.as_str());
    }
}

#[test]
fn empty_and_clean_utn57_words_produce_no_diagnostics() {
    let shaper = Shaper::new(Locale::Mng);
    let clean_words = [
        "",
        "ᠰᠠᠢᠨ",
        "ᠮᠣᠩᠭᠣᠯ",
        "ᠲᠠᠯ\u{180E}ᠠ",
        "ᠲᠠᠯ\u{202F}ᠠ",
        "ᠠ\u{180E}ᠪ",
        "ᠠ\u{202F}ᠪ",
        "ᠠ\u{180E}ᠶᠢᠨ",
        "ᠠ\u{202F}ᠶᠢᠨ",
        "\u{180E}ᠠ",
        "\u{202F}ᠠ",
        "\u{180E}ᠨ",
        "\u{180E}\u{180A}",
        "\u{202F}\u{180A}",
        "ᠠ\u{180B}",
        "ᠠ\u{180C}",
        "ᠠ\u{180D}",
        "ᠠᠪᠤ\u{180E}ᠠ\u{180D}",
        "ᠠ\u{180E}\u{200C}ᠠ",
        "ᠠ\u{180E}\u{200C}ᠢ",
        "ᠠ\u{180E}\u{200C}ᠶᠢᠨ",
        "ᠠ\u{180E}\u{200C}ᠳ\u{200D}\u{200C}\u{200D}ᠤ",
        "\u{180A}",
        "\u{200D}",
        "\u{200C}",
    ];
    for word in clean_words {
        assert_eq!(shaper.diagnose(word), Ok(Vec::new()), "word: {word:?}");
    }
}

#[test]
fn non_mongolian_input_is_rejected_like_shape() {
    let shaper = Shaper::new(Locale::Mng);
    assert_eq!(
        shaper.diagnose("Hello"),
        Err(Error::NonMongolianChar { ch: 'H', index: 0 })
    );
    assert_eq!(
        shaper.diagnose("ᠰᠠ ᠢᠨ"),
        Err(Error::NonMongolianChar { ch: ' ', index: 2 })
    );
    for ch in ['\u{1800}', '\u{1807}', '\u{1810}'] {
        let text = ch.to_string();
        assert_eq!(
            shaper.diagnose(&text),
            Err(Error::NonMongolianChar { ch, index: 0 })
        );
    }
}

#[test]
fn fvs_diagnostics_cover_invalid_duplicate_leading_and_post_control() {
    let shaper = Shaper::new(Locale::Mng);

    // Unsupported-at-position FVS: isolated `a` supports FVS1-3, not FVS4; initial `a` supports
    // FVS1-2, not FVS3; medial `a` supports FVS1 only; isolated `o` supports none.
    assert_eq!(
        shaper.diagnose("ᠠ\u{180F}").unwrap(),
        vec![Diagnostic::new(1, '\u{180F}', DiagnosticKind::InvalidFvs)]
    );
    assert_eq!(
        shaper.diagnose("ᠠ\u{180D}ᠪ").unwrap(),
        vec![Diagnostic::new(1, '\u{180D}', DiagnosticKind::InvalidFvs)]
    );
    assert_eq!(
        shaper.diagnose("ᠪᠠ\u{180C}ᠪ").unwrap(),
        vec![Diagnostic::new(2, '\u{180C}', DiagnosticKind::InvalidFvs)]
    );
    for fvs in ['\u{180B}', '\u{180C}', '\u{180D}', '\u{180F}'] {
        assert_eq!(
            shaper.diagnose(&format!("ᠣ{fvs}")).unwrap(),
            vec![Diagnostic::new(1, fvs, DiagnosticKind::InvalidFvs)]
        );
    }

    // Duplicate FVS: the first may be valid or invalid; every subsequent FVS is invalid.
    assert_eq!(
        shaper.diagnose("ᠠ\u{180B}\u{180C}").unwrap(),
        vec![Diagnostic::new(2, '\u{180C}', DiagnosticKind::InvalidFvs)]
    );
    assert_eq!(
        shaper.diagnose("ᠠ\u{180F}\u{180B}").unwrap(),
        vec![
            Diagnostic::new(1, '\u{180F}', DiagnosticKind::InvalidFvs),
            Diagnostic::new(2, '\u{180B}', DiagnosticKind::InvalidFvs),
        ]
    );
    // EAC XIM11-662: sh + fvs3 + fvs1 — both FVSes draw error boxes.
    assert_eq!(
        shaper.diagnose(&mgl("sh fvs3 fvs1")).unwrap(),
        vec![
            Diagnostic::new(1, '\u{180D}', DiagnosticKind::InvalidFvs),
            Diagnostic::new(2, '\u{180B}', DiagnosticKind::InvalidFvs),
        ]
    );

    // Leading FVS and FVS after controls (MVS, NNBSP, nirugu, ZWJ, ZWNJ).
    assert_eq!(
        shaper.diagnose("\u{180B}").unwrap(),
        vec![Diagnostic::new(0, '\u{180B}', DiagnosticKind::InvalidFvs)]
    );
    assert_eq!(
        shaper.diagnose("\u{180C}ᠠ").unwrap(),
        vec![Diagnostic::new(0, '\u{180C}', DiagnosticKind::InvalidFvs)]
    );
    assert_eq!(
        shaper.diagnose("ᠠ\u{180A}\u{180B}").unwrap(),
        vec![Diagnostic::new(2, '\u{180B}', DiagnosticKind::InvalidFvs)]
    );
    assert_eq!(
        shaper.diagnose("ᠠ\u{200D}\u{180B}").unwrap(),
        vec![Diagnostic::new(2, '\u{180B}', DiagnosticKind::InvalidFvs)]
    );
    assert_eq!(
        shaper.diagnose("ᠠ\u{200C}\u{180B}").unwrap(),
        vec![Diagnostic::new(2, '\u{180B}', DiagnosticKind::InvalidFvs)]
    );
}

#[test]
fn mvs_and_nnbsp_diagnostics_match_hudum_rules() {
    let shaper = Shaper::new(Locale::Mng);

    // Standalone and trailing MVS / NNBSP preserve the raw input char.
    assert_eq!(
        shaper.diagnose("\u{180E}").unwrap(),
        vec![Diagnostic::new(0, '\u{180E}', DiagnosticKind::InvalidMvs)]
    );
    assert_eq!(
        shaper.diagnose("\u{202F}").unwrap(),
        vec![Diagnostic::new(0, '\u{202F}', DiagnosticKind::InvalidMvs)]
    );
    assert_eq!(
        shaper.diagnose("ᠲᠠᠨ\u{180E}").unwrap(),
        vec![Diagnostic::new(3, '\u{180E}', DiagnosticKind::InvalidMvs)]
    );
    assert_eq!(
        shaper.diagnose("ᠲᠠᠨ\u{202F}").unwrap(),
        vec![Diagnostic::new(3, '\u{202F}', DiagnosticKind::InvalidMvs)]
    );

    // Doubled / consecutive separators: every unconsumed separator is flagged.
    assert_eq!(
        shaper.diagnose(&mgl("s a r mvs mvs mvs a")).unwrap(),
        vec![
            Diagnostic::new(3, '\u{180E}', DiagnosticKind::InvalidMvs),
            Diagnostic::new(4, '\u{180E}', DiagnosticKind::InvalidMvs),
        ]
    );
    assert_eq!(
        shaper.diagnose(&mgl("mvs nnbsp e j i")).unwrap(),
        vec![Diagnostic::new(0, '\u{180E}', DiagnosticKind::InvalidMvs)]
    );

    // MVS / NNBSP followed by FVS, ZWJ, or ZWNJ.
    // Lookup 45 skips FVS -> `mvs + fvs1 + a` consumes MVS as `mvs.narrow` (only FVS is invalid).
    assert_eq!(
        shaper.diagnose("\u{180E}\u{180B}ᠠ").unwrap(),
        vec![Diagnostic::new(1, '\u{180B}', DiagnosticKind::InvalidFvs)]
    );
    // Lookup 46 does NOT revert when an FVS sits between MVS and `a`: `mvs + fvs1 + a + fvs2`.
    assert_eq!(
        shaper.diagnose("\u{180E}\u{180B}ᠠ\u{180C}").unwrap(),
        vec![Diagnostic::new(1, '\u{180B}', DiagnosticKind::InvalidFvs)]
    );
    // Lookup 46 DOES revert `mvs/nnbsp + zwnj + a + fvs1`, and Lookup 68 fails on ZWNJ.
    assert_eq!(
        shaper.diagnose("\u{180E}\u{200C}ᠠ\u{180B}").unwrap(),
        vec![Diagnostic::new(0, '\u{180E}', DiagnosticKind::InvalidMvs)]
    );
    assert_eq!(
        shaper.diagnose("\u{202F}\u{200C}ᠠ\u{180B}").unwrap(),
        vec![Diagnostic::new(0, '\u{202F}', DiagnosticKind::InvalidMvs)]
    );
    // `mvs + fvs1 + n`: neither L45 nor L67 nor L68 matches -> both MVS and FVS are flagged.
    assert_eq!(
        shaper.diagnose("\u{180E}\u{180B}ᠨ").unwrap(),
        vec![
            Diagnostic::new(0, '\u{180E}', DiagnosticKind::InvalidMvs),
            Diagnostic::new(1, '\u{180B}', DiagnosticKind::InvalidFvs),
        ]
    );
    // `mvs + zwj + a`: ZWJ makes `a` final (not isolated), so L45/L67/L68 all fail.
    assert_eq!(
        shaper.diagnose("\u{180E}\u{200D}ᠠ").unwrap(),
        vec![Diagnostic::new(0, '\u{180E}', DiagnosticKind::InvalidMvs)]
    );
    // `mvs + zwnj + n`: not a particle and L68 fails on ZWNJ.
    assert_eq!(
        shaper.diagnose("\u{180E}\u{200C}ᠨ").unwrap(),
        vec![Diagnostic::new(0, '\u{180E}', DiagnosticKind::InvalidMvs)]
    );
    // `mvs + zwnj + i + fvs1`: L67 ignore rule blocks particle on trailing FVS -> InvalidMvs.
    assert_eq!(
        shaper.diagnose("\u{180E}\u{200C}ᠢ\u{180B}").unwrap(),
        vec![Diagnostic::new(0, '\u{180E}', DiagnosticKind::InvalidMvs)]
    );
}

#[test]
fn unsupported_mongolian_block_characters_and_joining() {
    let shaper = Shaper::new(Locale::Mng);

    for ch in [
        '\u{181A}', '\u{181F}', '\u{1843}', '\u{1844}', '\u{185D}', '\u{1873}', '\u{1878}',
        '\u{1879}', '\u{1880}', '\u{1885}', '\u{1887}', '\u{18A9}', '\u{18AA}', '\u{18AF}',
    ] {
        assert_eq!(
            shaper.diagnose(&format!("ᠰ{ch}ᠠ")).unwrap(),
            vec![Diagnostic::new(1, ch, DiagnosticKind::UnsupportedChar)],
            "U+{:04X}",
            ch as u32
        );
    }

    // MVS immediately before an unsupported char is also invalid (`.notdef` is not in L68).
    assert_eq!(
        shaper.diagnose("\u{180E}\u{1843}").unwrap(),
        vec![
            Diagnostic::new(0, '\u{180E}', DiagnosticKind::InvalidMvs),
            Diagnostic::new(1, '\u{1843}', DiagnosticKind::UnsupportedChar),
        ]
    );

    // Joining interaction: U+181A (unassigned, Non_Joining) leaves preceding `a` isolated
    // (where FVS3 is valid), whereas U+1843 (Todo, Dual_Joining) makes preceding `a` initial
    // (where FVS3 is invalid).
    assert_eq!(
        shaper.diagnose("ᠠ\u{180D}\u{181A}").unwrap(),
        vec![Diagnostic::new(
            2,
            '\u{181A}',
            DiagnosticKind::UnsupportedChar
        )]
    );
    assert_eq!(
        shaper.diagnose("ᠠ\u{180D}\u{1843}").unwrap(),
        vec![
            Diagnostic::new(1, '\u{180D}', DiagnosticKind::InvalidFvs),
            Diagnostic::new(2, '\u{1843}', DiagnosticKind::UnsupportedChar),
        ]
    );
}

#[test]
fn normalized_corpus_words_have_no_fvs_or_unsupported_diagnostics() {
    let shaper = Shaper::new(Locale::Mng);
    let mut words = all_corpus_words();
    words.sort();
    words.dedup();
    assert!(words.len() > 3000);
    for word in &words {
        let normalized = shaper.normalize(word).unwrap();
        let diags = shaper.diagnose(&normalized).unwrap();
        if normalized.ends_with('\u{180E}') {
            // Conformance corpora include deliberate trailing-MVS cases (e.g. MNZ41-2) whose
            // shape ends with `WrittenUnit::Mvs`; normalize() preserves that trailing MVS, and
            // diagnose() flags only it — never an FVS or unsupported char.
            let last_index = normalized.chars().count() - 1;
            assert_eq!(
                diags,
                vec![Diagnostic::new(
                    last_index,
                    '\u{180E}',
                    DiagnosticKind::InvalidMvs
                )],
                "normalized {word:?} -> {normalized:?} produced unexpected diagnostics"
            );
        } else {
            assert!(
                diags.is_empty(),
                "normalized {word:?} -> {normalized:?} produced {diags:?}"
            );
        }
    }
}

#[cfg(feature = "font")]
#[test]
fn every_unsupported_mongolian_block_codepoint_matches_font_backend() {
    use mongol_norm::FontShaper;

    let engine = Shaper::new(Locale::Mng);
    let font = FontShaper::new();

    // Non-Mongolian rejection parity.
    assert_eq!(
        font.diagnose("Hello"),
        Err(Error::NonMongolianChar { ch: 'H', index: 0 })
    );
    assert_eq!(font.diagnose(""), Ok(Vec::new()));

    // Every single unsupported code point accepted by `is_mongolian_word_char`:
    // U+181A..=U+181F and U+1843..=U+18AF (115 code points).
    let unsupported: Vec<char> = (0x181A..=0x181F)
        .chain(0x1843..=0x18AF)
        .map(|cp| char::from_u32(cp).unwrap())
        .collect();
    for ch in unsupported {
        let samples = [
            format!("{ch}"),
            format!("ᠠ\u{180D}{ch}"),
            format!("{ch}ᠠ\u{180D}"),
            format!("ᠠ{ch}ᠠ\u{180D}"),
            format!("ᠠ{ch}\u{180B}"),
            format!("\u{180E}{ch}"),
            format!("{ch}\u{180E}ᠠ"),
            format!("\u{180E}{ch}ᠠ"),
        ];
        for sample in samples {
            assert_eq!(
                engine.diagnose(&sample),
                font.diagnose(&sample),
                "disagreement on U+{:04X} in {sample:?}",
                ch as u32
            );
        }
    }
}
