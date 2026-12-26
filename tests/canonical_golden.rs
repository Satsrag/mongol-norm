//! Byte-for-byte canonical Unicode golden vectors for MNG corpus shapes — port of
//! `python/tests/test_canonical_golden.py`.

mod common;

use std::collections::HashSet;

use common::json::Json;
use common::{all_corpus_words, unit_names};
use mongol_norm::{Locale, Shaper};

fn load() -> (Json, Vec<Json>) {
    let text = common::read_fixture("golden/mng-canonical-v1.jsonl");
    let mut records: Vec<Json> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(Json::parse)
        .collect();
    assert!(!records.is_empty());
    let manifest = records.remove(0);
    assert_eq!(
        manifest.index("type").as_str(),
        "manifest",
        "first canonical golden record must be a manifest"
    );
    for record in &records {
        assert_eq!(
            record.index("type").as_str(),
            "vector",
            "canonical golden contains a non-vector record"
        );
    }
    (manifest, records)
}

fn text_of(cps: &Json) -> String {
    cps.as_array()
        .iter()
        .map(|cp| char::from_u32(cp.as_u64() as u32).unwrap())
        .collect()
}

/// Python `_shape_groups`: the smallest (code-point order) corpus word per shape.
fn corpus_shapes(shaper: &Shaper) -> HashSet<Vec<String>> {
    all_corpus_words()
        .iter()
        .map(|word| unit_names(&shaper.shape(word).unwrap()))
        .collect()
}

#[test]
fn fixture_metadata() {
    let (manifest, _) = load();
    assert_eq!(
        manifest.index("schema").as_str(),
        "mongol-norm-canonical-golden/1"
    );
    assert_eq!(manifest.index("locale").as_str(), "MNG");
    assert_eq!(
        manifest.index("canonical_version").as_str(),
        "mng-canonical/7"
    );
    assert_eq!(
        Shaper::new(Locale::Mng).canonical_version(),
        Some(manifest.index("canonical_version").as_str())
    );
}

#[test]
fn fixture_covers_every_current_corpus_shape_group() {
    let (_, vectors) = load();
    let golden: HashSet<Vec<String>> = vectors.iter().map(|v| v.index("shape").strings()).collect();
    assert_eq!(golden, corpus_shapes(&Shaper::new(Locale::Mng)));
}

#[test]
fn fixture_has_frozen_unique_cardinality() {
    let (_, vectors) = load();
    // 1993 raw groups: four duplicate pairs merge (including `Cr` -> `O O`), two redundant-ZWJ
    // pairs (`A A R A Zwj O A` / `A A R A O A`, `Zwj O A` / `O A`), /5 merges the repeated-MVS
    // `S A R Mvs Mvs Mvs Aa` group with `S A R Mvs Aa` (1986), and /7 separates borrowed-form
    // isolated `ᠨ\u{180B}` (`[A, Zwj]`) and `ᠵ`/`ᠶ\u{180B}` (`[I, Zwj]`) (+2) while merging
    // `B:isol -> U`, `G:isol -> I`, and `Nirugu Zr -> Nirugu Hr Zwj` (-3), yielding 1985 groups.
    // `H A D A Aa` and `H A D Aa` remain distinct: `D` is not a bowed written unit, so deleting
    // that `A` would lose a tooth.
    assert_eq!(vectors.len(), 1985);
    let ids: Vec<String> = vectors
        .iter()
        .map(|v| v.index("id").as_str().to_owned())
        .collect();
    let expected: Vec<String> = (1..=1985).map(|i| format!("shape-{i:04}")).collect();
    assert_eq!(ids, expected);
    let shapes: HashSet<Vec<String>> = vectors.iter().map(|v| v.index("shape").strings()).collect();
    assert_eq!(shapes.len(), 1985);
}

#[test]
fn canonical_codepoints_are_frozen() {
    let (_, vectors) = load();
    let shaper = Shaper::new(Locale::Mng);
    for vector in &vectors {
        let id = vector.index("id").as_str();
        let text = text_of(vector.index("input_cps"));
        assert_eq!(
            unit_names(&shaper.shape(&text).unwrap()),
            vector.index("shape").strings(),
            "{id}: shape"
        );
        let normalized: Vec<u64> = shaper
            .normalize(&text)
            .unwrap()
            .chars()
            .map(|c| c as u64)
            .collect();
        let expected: Vec<u64> = vector
            .index("normalized_cps")
            .as_array()
            .iter()
            .map(Json::as_u64)
            .collect();
        assert_eq!(normalized, expected, "{id}: normalized code points");
    }
}

/// `Dd` and `Cr` are duplicate encodings in every position they have, so neither can ever reach a
/// public shape. The other seven are duplicates only at particular positions and legitimately
/// appear elsewhere — those are checked case by case in `tests/shaper.rs::every_duplicate_pair_unifies`.
#[test]
fn no_public_shape_contains_a_duplicate_encoding() {
    let (_, vectors) = load();
    for vector in &vectors {
        let shape = vector.index("shape").strings();
        assert!(
            !shape
                .iter()
                .any(|unit| unit == "Dd" || unit == "Cr" || unit == "B2" || unit == "Zr"),
            "{}: Dd, Cr, B2, or Zr in the public shape {shape:?}",
            vector.index("id").as_str()
        );
    }
}

#[test]
#[should_panic(expected = "unknown aliases")]
fn unknown_alias_fails_instead_of_shrinking_coverage() {
    common::corpus_words_from_rows(
        "core-hud.tsv",
        &[("1".into(), "a typo_alias".into(), String::new())],
    );
}
