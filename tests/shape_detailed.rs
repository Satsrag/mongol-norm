//! Comprehensive contract tests for `Shaper::shape_detailed` and hidden `Shaper::shape_detailed_raw`.
//!
//! Verifies the two core alignment invariants:
//! 1. `shape_detailed(text).flat_map(|d| d.written) == shape(text)`
//! 2. `shape_detailed_raw(text).flat_map(|d| d.written) == shape_raw(text)`
//!
//! Covers all bundled corpora, every E1–E9 expansion rule, structural control merges/drops,
//! multi-unit letters, unmapped code points, FVS edge cases, error parity, and control-heavy
//! randomized sequences.

mod common;

use common::{aliases_to_words, all_corpus_words, load_tsv, mgl};
use mongol_norm::{
    Alias, Condition, Error, Fvs, Locale, Position, Shaper, TokenDetail, WrittenUnit,
};
use WrittenUnit::{
    Aa, Ch, Cr, Dd, Gx, Hx, Mvs, Nirugu, Zwj, Zwnj, A, B, B2, F, G, H, I, K, K2, L, M, N, O, P, T,
    U,
};

fn flatten_details(details: &[TokenDetail]) -> Vec<WrittenUnit> {
    details
        .iter()
        .flat_map(|detail| detail.written.iter().copied())
        .collect()
}

fn written_groups(details: &[TokenDetail]) -> Vec<Vec<WrittenUnit>> {
    details
        .iter()
        .map(|detail| detail.written.clone())
        .collect()
}

fn assert_aligned(shaper: &Shaper, text: &str) -> (Vec<TokenDetail>, Vec<TokenDetail>) {
    let shape = shaper
        .shape(text)
        .unwrap_or_else(|e| panic!("shape({text:?}) failed: {e}"));
    let raw_shape = shaper
        .shape_raw(text)
        .unwrap_or_else(|e| panic!("shape_raw({text:?}) failed: {e}"));
    let detailed = shaper
        .shape_detailed(text)
        .unwrap_or_else(|e| panic!("shape_detailed({text:?}) failed: {e}"));
    let detailed_raw = shaper
        .shape_detailed_raw(text)
        .unwrap_or_else(|e| panic!("shape_detailed_raw({text:?}) failed: {e}"));

    assert_eq!(
        flatten_details(&detailed),
        shape,
        "shape_detailed drifted from shape on {text:?} ({})",
        common::hex(text)
    );
    assert_eq!(
        flatten_details(&detailed_raw),
        raw_shape,
        "shape_detailed_raw drifted from shape_raw on {text:?} ({})",
        common::hex(text)
    );
    assert_eq!(
        detailed.len(),
        detailed_raw.len(),
        "token count mismatch on {text:?}"
    );
    for (idx, (d, r)) in detailed.iter().zip(&detailed_raw).enumerate() {
        assert_eq!(
            (d.cp, d.alias, d.position, d.fvs, d.condition),
            (r.cp, r.alias, r.position, r.fvs, r.condition),
            "metadata mismatch at token {idx} on {text:?}"
        );
    }
    (detailed, detailed_raw)
}

#[test]
fn all_corpora_and_goldens_align_exact() {
    let shaper = Shaper::new(Locale::Mng);

    // 1. All words extracted from core-hud.tsv and eac-hud.tsv (including UTN-xfail rows).
    let mut checked = 0usize;
    for path in ["data/core-hud.tsv", "data/eac-hud.tsv"] {
        for (_id, aliases, _expected) in load_tsv(path) {
            for word in aliases_to_words(&aliases) {
                if word.is_empty() {
                    continue;
                }
                assert_aligned(&shaper, &word);
                checked += 1;
            }
        }
    }
    assert!(checked > 3_500, "unexpectedly small TSV corpus: {checked}");

    // 2. Deduplicated corpus word list used by canonical golden generation.
    for word in all_corpus_words() {
        assert_aligned(&shaper, &word);
    }

    // 3. All 1,988 canonical golden vectors (`mng-canonical-v1.jsonl`).
    let canonical_text = common::read_fixture("golden/mng-canonical-v1.jsonl");
    let mut golden_count = 0usize;
    for line in canonical_text.lines().filter(|l| !l.trim().is_empty()) {
        let record = common::json::Json::parse(line);
        if record.index("type").as_str() != "vector" {
            continue;
        }
        let word: String = record
            .index("input_cps")
            .as_array()
            .iter()
            .map(|cp| char::from_u32(cp.as_u64() as u32).unwrap())
            .collect();
        let (detailed, _) = assert_aligned(&shaper, &word);
        assert_eq!(
            common::unit_names(&flatten_details(&detailed)),
            record.index("shape").strings(),
            "canonical golden {}",
            record.index("id").as_str()
        );
        golden_count += 1;
    }
    assert_eq!(golden_count, 1985);

    // 4. All 15 phase-trace golden vectors (`mng-phase-trace-v1.json`).
    let trace_golden =
        common::json::Json::parse(&common::read_fixture("golden/mng-phase-trace-v1.json"));
    for vector in trace_golden.index("vectors").as_array() {
        let word: String = vector
            .index("input_cps")
            .as_array()
            .iter()
            .map(|cp| char::from_u32(cp.as_u64() as u32).unwrap())
            .collect();
        assert_aligned(&shaper, &word);
    }
}

#[test]
fn structural_controls_kept_and_dropped() {
    let shaper = Shaper::new(Locale::Mng);

    // MVS (U+180E) and NNBSP (U+202F -> folded to U+180E): emit [Mvs].
    let (mvs_d, mvs_r) = assert_aligned(&shaper, "\u{1832}\u{1820}\u{182F}\u{180E}\u{1820}");
    let (nnbsp_d, nnbsp_r) = assert_aligned(&shaper, "\u{1832}\u{1820}\u{182F}\u{202F}\u{1820}");
    assert_eq!(mvs_d, nnbsp_d);
    assert_eq!(mvs_r, nnbsp_r);
    assert_eq!(
        written_groups(&mvs_d),
        vec![vec![T], vec![A], vec![L], vec![Mvs], vec![Aa]]
    );
    assert_eq!(mvs_d[3].cp, '\u{180E}');
    assert_eq!(mvs_d[3].alias, None);
    assert_eq!(mvs_d[3].position, Position::Isol);

    // Nirugu: every token keeps [Nirugu], never merges.
    let (nir_word, _) = assert_aligned(&shaper, "\u{180A}\u{1823}\u{180A}");
    assert_eq!(
        written_groups(&nir_word),
        vec![vec![Nirugu], vec![O], vec![Nirugu]]
    );
    let (nir_pair, nir_pair_raw) = assert_aligned(&shaper, "\u{180A}\u{180A}");
    assert_eq!(written_groups(&nir_pair), vec![vec![Nirugu], vec![Nirugu]]);
    assert_eq!(nir_pair, nir_pair_raw);

    // ZWJ dropped: lone Zwj+G, interior Zwj, Zwj+Zwnj in ᠯᠠᠯᠠ‍‌ᠫᠦᠳ.
    let (zwj_g, zwj_g_raw) = assert_aligned(&shaper, "\u{200D}\u{182D}");
    assert_eq!(written_groups(&zwj_g), vec![vec![], vec![I, Aa]]);
    assert_eq!(written_groups(&zwj_g_raw), vec![vec![Zwj], vec![G]]);
    assert_eq!(zwj_g[1].position, Position::Fina);

    let (int_zwj, int_zwj_raw) =
        assert_aligned(&shaper, "\u{182F}\u{1822}\u{200D}\u{1821}\u{180B}");
    assert_eq!(
        written_groups(&int_zwj),
        vec![vec![L], vec![I], vec![], vec![Aa]]
    );
    assert_eq!(
        written_groups(&int_zwj_raw),
        vec![vec![L], vec![I], vec![Zwj], vec![Aa]]
    );

    let (lalapued, lalapued_raw) = assert_aligned(
        &shaper,
        "\u{182F}\u{1820}\u{182F}\u{1820}\u{200D}\u{200C}\u{182B}\u{1826}\u{1833}",
    );
    assert_eq!(
        written_groups(&lalapued),
        vec![
            vec![L],
            vec![A],
            vec![L],
            vec![A],
            vec![],
            vec![],
            vec![P],
            vec![O, I],
            vec![O, A],
        ]
    );
    assert_eq!(
        written_groups(&lalapued_raw),
        vec![
            vec![L],
            vec![A],
            vec![L],
            vec![A],
            vec![Zwj],
            vec![Zwnj],
            vec![P],
            vec![O, I],
            vec![Dd],
        ]
    );

    // ZWJ kept: word-initial before N, word-final after lone A, lone ZWJ.
    let (zwj_na, _) = assert_aligned(&shaper, "\u{200D}\u{1828}\u{1820}");
    assert_eq!(written_groups(&zwj_na), vec![vec![Zwj], vec![N], vec![A]]);
    let (a_zwj, _) = assert_aligned(&shaper, "\u{1820}\u{200D}");
    assert_eq!(written_groups(&a_zwj), vec![vec![A, A], vec![Zwj]]);
    let (lone_zwj, _) = assert_aligned(&shaper, "\u{200D}");
    assert_eq!(written_groups(&lone_zwj), vec![vec![Zwj]]);

    // ZWNJ kept (lone B -> U keeps break because U is not in ISOL_TO_INIT; Z-Keep guard on joined
    // bowed units; positional non-equivalence) and dropped.
    let (zkeep_plain, _) = assert_aligned(&shaper, "\u{182A}\u{200C}\u{1820}\u{180C}");
    assert_eq!(
        written_groups(&zkeep_plain),
        vec![vec![U], vec![Zwnj], vec![Aa]]
    );
    let (zkeep_zwj, zkeep_zwj_raw) = assert_aligned(&shaper, "\u{182A}\u{200C}\u{200D}\u{1820}");
    assert_eq!(
        written_groups(&zkeep_zwj),
        vec![vec![U], vec![Zwnj], vec![], vec![Aa]]
    );
    assert_eq!(
        written_groups(&zkeep_zwj_raw),
        vec![vec![B], vec![Zwnj], vec![Zwj], vec![Aa]]
    );
    let (zkeep_both, zkeep_both_raw) =
        assert_aligned(&shaper, "\u{1820}\u{182A}\u{200D}\u{200C}\u{200D}\u{1820}");
    assert_eq!(
        written_groups(&zkeep_both),
        vec![vec![A, A], vec![B], vec![Zwj], vec![Zwnj], vec![], vec![Aa]]
    );
    assert_eq!(
        written_groups(&zkeep_both_raw),
        vec![
            vec![A, A],
            vec![B],
            vec![Zwj],
            vec![Zwnj],
            vec![Zwj],
            vec![Aa]
        ]
    );
    let (zwnj_drop, zwnj_drop_raw) = assert_aligned(&shaper, "\u{182B}\u{200C}\u{1822}\u{180B}");
    assert_eq!(written_groups(&zwnj_drop), vec![vec![P], vec![], vec![I]]);
    assert_eq!(
        written_groups(&zwnj_drop_raw),
        vec![vec![P], vec![Zwnj], vec![I]]
    );
    let (zwnj_b_i, _) = assert_aligned(&shaper, "\u{182A}\u{200C}\u{1822}\u{180B}");
    assert_eq!(
        written_groups(&zwnj_b_i),
        vec![vec![U], vec![Zwnj], vec![I]]
    );
    let (zwnj_pos, _) = assert_aligned(&shaper, "\u{1820}\u{1828}\u{200C}\u{1820}");
    assert_eq!(
        written_groups(&zwnj_pos),
        vec![vec![A, A], vec![A], vec![Zwnj], vec![A, A]]
    );
}

#[test]
fn repeated_and_mixed_controls_keep_first_merged_token() {
    let shaper = Shaper::new(Locale::Mng);

    // MVS+MVS and NNBSP+MVS: first token retains [Mvs], later duplicates get [].
    let (mvs2, mvs2_raw) = assert_aligned(&shaper, "\u{1820}\u{180E}\u{180E}\u{1820}");
    assert_eq!(
        written_groups(&mvs2),
        vec![vec![A, A], vec![Mvs], vec![], vec![Aa]]
    );
    assert_eq!(
        written_groups(&mvs2_raw),
        vec![vec![A, A], vec![Mvs], vec![Mvs], vec![Aa]]
    );
    let (nnbsp_mvs, _) = assert_aligned(&shaper, "\u{1820}\u{202F}\u{180E}\u{1820}");
    assert_eq!(
        written_groups(&nnbsp_mvs),
        vec![vec![A, A], vec![Mvs], vec![], vec![Aa]]
    );

    // MVS + ZWNJ + MVS: round 1 drops ZWNJ, round 2 merges MVS+MVS keeping token 0.
    let (mvs_zwnj_mvs, mvs_zwnj_mvs_raw) = assert_aligned(&shaper, "\u{180E}\u{200C}\u{180E}");
    assert_eq!(
        written_groups(&mvs_zwnj_mvs),
        vec![vec![Mvs], vec![], vec![]]
    );
    assert_eq!(
        written_groups(&mvs_zwnj_mvs_raw),
        vec![vec![Mvs], vec![Zwnj], vec![Mvs]]
    );

    // ZWJ+ZWJ: first ZWJ retains [Zwj], second gets [].
    let (zwj2_na, zwj2_na_raw) = assert_aligned(&shaper, "\u{200D}\u{200D}\u{1828}\u{1820}");
    assert_eq!(
        written_groups(&zwj2_na),
        vec![vec![Zwj], vec![], vec![N], vec![A]]
    );
    assert_eq!(
        written_groups(&zwj2_na_raw),
        vec![vec![Zwj], vec![Zwj], vec![N], vec![A]]
    );
    let (zwj2, _) = assert_aligned(&shaper, "\u{200D}\u{200D}");
    assert_eq!(written_groups(&zwj2), vec![vec![Zwj], vec![]]);

    // ZWNJ+ZWNJ: first ZWNJ retains [Zwnj], second gets [].
    let (zwnj2_zkeep, zwnj2_zkeep_raw) =
        assert_aligned(&shaper, "\u{182A}\u{200C}\u{200C}\u{1820}\u{180C}");
    assert_eq!(
        written_groups(&zwnj2_zkeep),
        vec![vec![U], vec![Zwnj], vec![], vec![Aa]]
    );
    assert_eq!(
        written_groups(&zwnj2_zkeep_raw),
        vec![vec![B], vec![Zwnj], vec![Zwnj], vec![Aa]]
    );
    let (zwnj2, _) = assert_aligned(&shaper, "\u{200C}\u{200C}");
    assert_eq!(written_groups(&zwnj2), vec![vec![Zwnj], vec![]]);

    // ZWNJ + ZWJ + ZWNJ: ZWJ drops first, leaving two adjacent ZWNJs; first ZWNJ survives.
    let (zwnj_zwj_zwnj, zwnj_zwj_zwnj_raw) = assert_aligned(&shaper, "\u{200C}\u{200D}\u{200C}");
    assert_eq!(
        written_groups(&zwnj_zwj_zwnj),
        vec![vec![Zwnj], vec![], vec![]]
    );
    assert_eq!(
        written_groups(&zwnj_zwj_zwnj_raw),
        vec![vec![Zwnj], vec![Zwj], vec![Zwnj]]
    );
    let (an_zwnj_zwj_zwnj_a, _) =
        assert_aligned(&shaper, "\u{1820}\u{1828}\u{200C}\u{200D}\u{200C}\u{1820}");
    assert_eq!(
        written_groups(&an_zwnj_zwj_zwnj_a),
        vec![vec![A, A], vec![A], vec![Zwnj], vec![], vec![], vec![A, A]]
    );

    // ZWJ + ZWNJ + ZWJ:
    // - Alone: both ZWJs drop, ZWNJ survives.
    let (zwj_zwnj_zwj, _) = assert_aligned(&shaper, "\u{200D}\u{200C}\u{200D}");
    assert_eq!(
        written_groups(&zwj_zwnj_zwj),
        vec![vec![], vec![Zwnj], vec![]]
    );
    // - Between letters (`a l zwj zwnj zwj n a`): round 1 keeps both ZWJs and drops ZWNJ;
    //   round 2 merges ZWJ+ZWJ then drops the now-interior ZWJ.
    let (merge_then_drop, merge_then_drop_raw) = assert_aligned(
        &shaper,
        "\u{1820}\u{182F}\u{200D}\u{200C}\u{200D}\u{1828}\u{1820}",
    );
    assert_eq!(
        written_groups(&merge_then_drop),
        vec![
            vec![A, A],
            vec![L],
            vec![],
            vec![],
            vec![],
            vec![N],
            vec![A]
        ]
    );
    assert_eq!(
        written_groups(&merge_then_drop_raw),
        vec![
            vec![A, A],
            vec![L],
            vec![Zwj],
            vec![Zwnj],
            vec![Zwj],
            vec![N],
            vec![A]
        ]
    );
}

#[test]
fn expand_rules_e1_through_e9_attribute_units_to_source_token() {
    let shaper = Shaper::new(Locale::Mng);

    // E1: Dd:medi -> O A (ᠣᠳᠪᠣ)
    let (e1, e1_raw) = assert_aligned(&shaper, "\u{1823}\u{1833}\u{182A}\u{1823}");
    assert_eq!(e1[1].position, Position::Medi);
    assert_eq!(e1[1].written, vec![O, A]);
    assert_eq!(e1_raw[1].written, vec![Dd]);

    // E2: Dd:fina -> O A (ᠠᠷᠠᠳ)
    let (e2, e2_raw) = assert_aligned(&shaper, "\u{1820}\u{1837}\u{1820}\u{1833}");
    assert_eq!(e2[3].position, Position::Fina);
    assert_eq!(e2[3].written, vec![O, A]);
    assert_eq!(e2_raw[3].written, vec![Dd]);

    // E3: H:medi -> A A (ᠪᠠᠭᠰᠢ); H:init (ᠬᠣᠳᠠ) and H:fina (ᠲᠠᠬ) stay [H].
    let (e3, e3_raw) = assert_aligned(&shaper, "\u{182A}\u{1820}\u{182D}\u{1830}\u{1822}");
    assert_eq!(e3[2].position, Position::Medi);
    assert_eq!(e3[2].written, vec![A, A]);
    assert_eq!(e3_raw[2].written, vec![H]);
    let (h_init, _) = assert_aligned(&shaper, "\u{182C}\u{1823}\u{1833}\u{1820}");
    assert_eq!(h_init[0].written, vec![H]);
    let (h_fina, _) = assert_aligned(&shaper, "\u{1832}\u{1820}\u{182C}");
    assert_eq!(h_fina[2].written, vec![H]);

    // E4: Hx:medi -> N N (ᠠᠷᠭᠠᠯ); Hx:init (ᠭᠠᠷ) and Hx:fina (ᠠᠨᠠᠭ᠍) stay [Hx].
    let (e4, e4_raw) = assert_aligned(&shaper, "\u{1820}\u{1837}\u{182D}\u{1820}\u{182F}");
    assert_eq!(e4[2].position, Position::Medi);
    assert_eq!(e4[2].written, vec![N, N]);
    assert_eq!(e4_raw[2].written, vec![Hx]);
    let (hx_init, _) = assert_aligned(&shaper, "\u{182D}\u{1820}\u{1837}");
    assert_eq!(hx_init[0].written, vec![Hx]);
    let (hx_fina, _) = assert_aligned(&shaper, "\u{1820}\u{1828}\u{1820}\u{182D}\u{180D}");
    assert_eq!(hx_fina[3].written, vec![Hx]);

    // E5: Cr -> O O across all four positions (isol / init / medi / fina).
    for (text, cr_idx, expected_pos) in [
        ("\u{1842}", 0, Position::Isol),
        ("\u{1842}\u{180A}", 0, Position::Init),
        ("\u{180A}\u{1842}\u{180A}", 1, Position::Medi),
        ("\u{180A}\u{1842}", 1, Position::Fina),
    ] {
        let (d, r) = assert_aligned(&shaper, text);
        assert_eq!(d[cr_idx].position, expected_pos);
        assert_eq!(d[cr_idx].written, vec![O, O]);
        assert_eq!(r[cr_idx].written, vec![Cr]);
    }

    // E6: G:fina -> I Aa, including lone Zwj+G and multi-unit final ng ([A, G] -> [A, I, Aa]).
    let (e6, e6_raw) = assert_aligned(&shaper, "\u{182F}\u{182D}\u{180C}");
    assert_eq!(written_groups(&e6), vec![vec![L], vec![I, Aa]]);
    assert_eq!(written_groups(&e6_raw), vec![vec![L], vec![G]]);

    let (e6_ng, e6_ng_raw) = assert_aligned(&shaper, "\u{1820}\u{1829}");
    assert_eq!(e6_ng[1].alias, Some(Alias::Ng));
    assert_eq!(e6_ng[1].position, Position::Fina);
    assert_eq!(e6_ng[1].written, vec![A, I, Aa]);
    assert_eq!(e6_ng_raw[1].written, vec![A, G]);

    let (g_isol, g_isol_raw) = assert_aligned(&shaper, "\u{182D}\u{180C}");
    assert_eq!(written_groups(&g_isol), vec![vec![I]]);
    assert_eq!(written_groups(&g_isol_raw), vec![vec![G]]);

    let (b_isol, b_isol_raw) = assert_aligned(&shaper, "\u{182A}");
    assert_eq!(written_groups(&b_isol), vec![vec![U]]);
    assert_eq!(written_groups(&b_isol_raw), vec![vec![B]]);

    let (zr_medi, zr_medi_raw) = assert_aligned(&shaper, "\u{1820}\u{1841}\u{1820}");
    assert_eq!(
        written_groups(&zr_medi),
        vec![vec![A, A], vec![WrittenUnit::Hr], vec![A]]
    );
    assert_eq!(
        written_groups(&zr_medi_raw),
        vec![vec![A, A], vec![WrittenUnit::Zr], vec![A]]
    );

    let (zr_fina, zr_fina_raw) = assert_aligned(&shaper, "\u{1820}\u{1841}");
    assert_eq!(
        written_groups(&zr_fina),
        vec![vec![A, A], vec![WrittenUnit::Hr, Zwj]]
    );
    assert_eq!(
        written_groups(&zr_fina_raw),
        vec![vec![A, A], vec![WrittenUnit::Zr]]
    );

    // E7: B2 -> O Aa in all positions (including lone Zwj+B2 and medial B2).
    let (e7_nir, e7_nir_raw) = assert_aligned(&shaper, "\u{180A}\u{182A}\u{180B}");
    assert_eq!(written_groups(&e7_nir), vec![vec![Nirugu], vec![O, Aa]]);
    assert_eq!(written_groups(&e7_nir_raw), vec![vec![Nirugu], vec![B2]]);

    let (e7_zwj, e7_zwj_raw) = assert_aligned(&shaper, "\u{200D}\u{182A}\u{180B}");
    assert_eq!(written_groups(&e7_zwj), vec![vec![], vec![O, Aa]]);
    assert_eq!(written_groups(&e7_zwj_raw), vec![vec![Zwj], vec![B2]]);

    // E8: <bowed> [Zwj*] Aa:fina -> <bowed> [Zwj*] A Aa across all 7 bowed consonants.
    // Bare `b + a` also verifies `Condition::PostBowed` stays on the vowel token.
    let (ba, ba_raw) = assert_aligned(&shaper, "\u{182A}\u{1820}");
    assert_eq!(written_groups(&ba), vec![vec![B], vec![A, Aa]]);
    assert_eq!(written_groups(&ba_raw), vec![vec![B], vec![Aa]]);
    assert_eq!(ba[1].condition, Some(Condition::PostBowed));

    let bowed_spellings: &[(WrittenUnit, &str)] = &[
        (B, "\u{182A}"),
        (P, "\u{182B}"),
        (F, "\u{1839}"),
        (G, "\u{182D}\u{180C}"),
        (Gx, "\u{182C}\u{180F}"),
        (K, "\u{183B}"),
        (K2, "\u{183A}"),
    ];
    for &(bowed_unit, bowed_str) in bowed_spellings {
        // Direct: <bowed> + a+FVS1 (raw Aa -> expanded A Aa attributed to `a`).
        let direct = format!("{bowed_str}\u{1820}\u{180B}");
        let (d, r) = assert_aligned(&shaper, &direct);
        assert_eq!(written_groups(&d), vec![vec![bowed_unit], vec![A, Aa]]);
        assert_eq!(written_groups(&r), vec![vec![bowed_unit], vec![Aa]]);

        // With intervening ZWJ: <bowed> + ZWJ + a+FVS1 (ZWJ dropped, Aa -> A Aa on `a`).
        let with_zwj = format!("{bowed_str}\u{200D}\u{1820}\u{180B}");
        let (d, r) = assert_aligned(&shaper, &with_zwj);
        assert_eq!(
            written_groups(&d),
            vec![vec![bowed_unit], vec![], vec![A, Aa]]
        );
        assert_eq!(
            written_groups(&r),
            vec![vec![bowed_unit], vec![Zwj], vec![Aa]]
        );

        // With double ZWJ: <bowed> + ZWJ + ZWJ + a+FVS1.
        let with_zwj2 = format!("{bowed_str}\u{200D}\u{200D}\u{1820}\u{180B}");
        let (d, r) = assert_aligned(&shaper, &with_zwj2);
        assert_eq!(
            written_groups(&d),
            vec![vec![bowed_unit], vec![], vec![], vec![A, Aa]]
        );
        assert_eq!(
            written_groups(&r),
            vec![vec![bowed_unit], vec![Zwj], vec![Zwj], vec![Aa]]
        );
    }

    // E9: A:isol -> A Aa (standalone `e` and after ZWNJ), while joined `e+nirugu` stays [A].
    let (e9, e9_raw) = assert_aligned(&shaper, "\u{1821}");
    assert_eq!(e9[0].position, Position::Isol);
    assert_eq!(written_groups(&e9), vec![vec![A, Aa]]);
    assert_eq!(written_groups(&e9_raw), vec![vec![A]]);

    let (e9_after_zwnj, e9_after_zwnj_raw) = assert_aligned(&shaper, "\u{182A}\u{200C}\u{1821}");
    assert_eq!(
        written_groups(&e9_after_zwnj),
        vec![vec![U], vec![Zwnj], vec![A, Aa]]
    );
    assert_eq!(
        written_groups(&e9_after_zwnj_raw),
        vec![vec![B], vec![Zwnj], vec![A]]
    );

    let (a_joined, _) = assert_aligned(&shaper, "\u{1821}\u{180A}");
    assert_eq!(written_groups(&a_joined), vec![vec![A], vec![Nirugu]]);
}

#[test]
fn multi_unit_unmapped_fvs_empty_and_error_edge_cases() {
    let shaper = Shaper::new(Locale::Mng);

    // Multi-unit letters: `m n oe g e` (oe -> [O, I], e -> [A, Aa] via E8).
    let (mno, mno_raw) = assert_aligned(&shaper, &mgl("m n oe g e"));
    assert_eq!(
        written_groups(&mno),
        vec![vec![M], vec![N], vec![O, I], vec![G], vec![A, Aa]]
    );
    assert_eq!(
        written_groups(&mno_raw),
        vec![vec![M], vec![N], vec![O, I], vec![G], vec![Aa]]
    );
    assert_eq!(mno[2].condition, Some(Condition::Marked));
    assert_eq!(mno[4].condition, Some(Condition::PostBowed));

    // `b i ch i g` (multi-unit final G -> I Aa).
    let (bichig, bichig_raw) = assert_aligned(&shaper, "\u{182A}\u{1822}\u{1834}\u{1822}\u{182D}");
    assert_eq!(
        written_groups(&bichig),
        vec![vec![B], vec![I], vec![Ch], vec![I], vec![I, Aa]]
    );
    assert_eq!(
        written_groups(&bichig_raw),
        vec![vec![B], vec![I], vec![Ch], vec![I], vec![G]]
    );

    // Non-Hudum / unmapped Mongolian code points: written = [] in both detailed and raw.
    for text in ["\u{181A}", "\u{1843}", "\u{1820}\u{181A}\u{1820}"] {
        let (d, r) = assert_aligned(&shaper, text);
        let unmapped = d.iter().find(|tok| tok.alias.is_none()).unwrap();
        assert!(unmapped.written.is_empty());
        assert!(r
            .iter()
            .find(|tok| tok.alias.is_none())
            .unwrap()
            .written
            .is_empty());
    }

    // Word-initial orphan FVS (dropped by tokenizer).
    let (only_fvs, _) = assert_aligned(&shaper, "\u{180B}");
    assert!(only_fvs.is_empty());
    let (lead_fvs, _) = assert_aligned(&shaper, "\u{180B}\u{1820}");
    assert_eq!(lead_fvs.len(), 1);
    assert_eq!(lead_fvs[0].fvs, None);
    assert_eq!(lead_fvs[0].written, vec![A, A]);

    // Stacked FVS: only the first FVS is recorded and selects.
    let (stacked, _) = assert_aligned(&shaper, "\u{1820}\u{180B}\u{180C}");
    assert_eq!(stacked.len(), 1);
    assert_eq!(stacked[0].fvs, Some(Fvs::Fvs1));
    assert_eq!(stacked[0].written, vec![A, Aa]);

    // Empty string.
    let (empty, empty_raw) = assert_aligned(&shaper, "");
    assert!(empty.is_empty());
    assert!(empty_raw.is_empty());

    // Error parity with shape() and shape_raw().
    for invalid in ["Hello", "\u{1820} ", "123", "\u{1820}x\u{1821}"] {
        let expected_err = shaper.shape(invalid).unwrap_err();
        assert_eq!(shaper.shape_raw(invalid), Err(expected_err.clone()));
        assert_eq!(shaper.shape_detailed(invalid), Err(expected_err.clone()));
        assert_eq!(
            shaper.shape_detailed_raw(invalid),
            Err(expected_err.clone())
        );
        assert!(matches!(expected_err, Error::NonMongolianChar { .. }));
    }
}

#[test]
fn control_heavy_random_sequences_have_zero_drift() {
    let shaper = Shaper::new(Locale::Mng);
    // Weighted toward duplicate-producing letters, bowed consonants, multi-unit letters, FVS, and
    // all five structural/control inputs (MVS, NNBSP, Nirugu, ZWJ, ZWNJ) to stress interactions.
    const ALPHABET: &[u32] = &[
        0x1820, 0x1821, 0x1822, 0x1823, 0x1824, 0x1825, 0x1826, 0x1828, 0x1829, 0x182A, 0x182B,
        0x182C, 0x182D, 0x182F, 0x1830, 0x1832, 0x1833, 0x1837, 0x1839, 0x183A, 0x183B, 0x1842,
        0x181A, 0x1843, 0x180B, 0x180C, 0x180D, 0x180F, 0x180E, 0x180E, 0x202F, 0x180A, 0x180A,
        0x200D, 0x200D, 0x200C, 0x200C,
    ];
    let mut state: u64 = 0xD1B5_4A32_D192_ED03;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..10_000 {
        let len = (next() % 14) as usize;
        let text: String = (0..len)
            .map(|_| {
                let cp = ALPHABET[(next() as usize) % ALPHABET.len()];
                char::from_u32(cp).unwrap()
            })
            .collect();
        assert_aligned(&shaper, &text);
    }
}
