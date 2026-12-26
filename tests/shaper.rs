//! Hand-written shaping tests — a 1:1 port of `python/tests/test_shaper.py` (`TestShape`,
//! `TestSameShape`, and the tokenization/shape half of `TestNNBSP`). Test names and order follow
//! the Python module so the two files can be read side by side.

mod common;

use common::{mgl, unit_names};
use mongol_norm::{Alias, Condition, Locale, Position, Shaper, TokenDetail};

fn shaper() -> Shaper {
    Shaper::new(Locale::Mng)
}

/// `shape()` as contract names, so expectations can be written as `&["S", "A", "I", "I", "A"]`.
#[track_caller]
fn shape(text: &str) -> Vec<String> {
    unit_names(
        &shaper()
            .shape(text)
            .unwrap_or_else(|e| panic!("shape({text:?}) failed: {e}")),
    )
}

#[track_caller]
fn assert_shape(text: &str, expected: &[&str]) {
    assert_eq!(
        shape(text),
        expected,
        "shape of {text:?} ({})",
        common::hex(text)
    );
}

/// `shape_raw()` as contract names.
///
/// The rule tests below pin *which UTN #57 rule fired*, and the only evidence for that is the
/// written unit the engine assigned. For `Dd` and medial `H` / `Hx` that evidence survives only
/// in the raw sequence — the public `shape` folds all three into `O A` / `A A` / `N N`, exactly
/// as `tests/eac_hud.rs` and `tests/core_hud.rs` do for the standard's own vectors. The public
/// shape of the same words is pinned in `duplicates_are_folded_out_of_the_public_shape`.
#[track_caller]
fn shape_raw(text: &str) -> Vec<String> {
    unit_names(
        &shaper()
            .shape_raw(text)
            .unwrap_or_else(|e| panic!("shape_raw({text:?}) failed: {e}")),
    )
}

#[track_caller]
fn assert_shape_raw(text: &str, expected: &[&str]) {
    assert_eq!(
        shape_raw(text),
        expected,
        "shape_raw of {text:?} ({})",
        common::hex(text)
    );
}

#[track_caller]
fn details(text: &str) -> Vec<TokenDetail> {
    shaper()
        .shape_detailed(text)
        .unwrap_or_else(|e| panic!("shape_detailed({text:?}) failed: {e}"))
}

/// The first token whose alias is `alias` (Python: `[d for d in details if d["alias"] == alias][0]`).
#[track_caller]
fn token_with_alias(text: &str, alias: Alias) -> TokenDetail {
    details(text)
        .into_iter()
        .find(|d| d.alias == Some(alias))
        .unwrap_or_else(|| panic!("no token with alias {alias} in {text:?}"))
}

/// Letter positions in order (Python: `[t.position for t in tokens if t.is_letter]`).
#[track_caller]
fn letter_positions(text: &str) -> Vec<Position> {
    details(text)
        .into_iter()
        .filter(|d| mongol_norm::is_mongolian_letter(d.cp))
        .map(|d| d.position)
        .collect()
}

// ════════════════════════════════════════════════════════════════════════════════════════════
// TestShape — shape() returns the correct written-unit sequence.
// ════════════════════════════════════════════════════════════════════════════════════════════

// ── sain (good) — 5 encodings of the same word ──

#[test]
fn test_sain_base() {
    // Encoding 1: S + A + I + I + A (base form, simplest encoding).
    assert_shape(&mgl("s a i n"), &["S", "A", "I", "I", "A"]);
}

#[test]
fn test_sain_e_variant() {
    // Encoding 2: S + E + I + I + A (E instead of A — same glyph in medial position).
    assert_shape(&mgl("s e i n"), &["S", "A", "I", "I", "A"]);
}

#[test]
fn test_sain_na_fvs2() {
    // Encoding 3: S + N+FVS2 + I + I + N (N+FVS2 produces the 'A' glyph).
    assert_shape(&mgl("s n fvs2 i i n"), &["S", "A", "I", "I", "A"]);
}

#[test]
fn test_sain_ya_fvs1_i() {
    // Encoding 4: S + A + Y+FVS1 + I + N (Y+FVS1 produces a single 'I' tooth).
    assert_shape(&mgl("s a y fvs1 i n"), &["S", "A", "I", "I", "A"]);
}

#[test]
fn test_sain_ya_fvs1_ya_fvs1() {
    // Encoding 5: S + A + Y+FVS1 + Y+FVS1 + N (two Y+FVS1 = two teeth).
    assert_shape(&mgl("s a y fvs1 y fvs1 n"), &["S", "A", "I", "I", "A"]);
}

// ── Step 1 · Chachlag — MVS-triggered suffix forms ──

#[test]
fn test_step1_chachlag_tala() {
    // tal (t a l) + MVS + a -> chachlag "Aa"
    assert_shape(&mgl("t a l mvs a"), &["T", "A", "L", "Mvs", "Aa"]);
}

#[test]
fn test_step1_chachlag_talayin() {
    // Two MVS: chachlag on a, particle on y.
    assert_shape(
        &mgl("t a l mvs a mvs y i n"),
        &["T", "A", "L", "Mvs", "Aa", "Mvs", "I", "I", "A"],
    );
}

#[test]
fn test_step1_chachlag_mvs_a_fvs_default() {
    // a/e after MVS + FVS -> default (no chachlag): tal + MVS + a+FVS1 (raw A:isol -> E9 A+Aa).
    assert_shape(&mgl("t a l mvs a fvs1"), &["T", "A", "L", "Mvs", "A", "Aa"]);
}

#[test]
fn test_step1_chachlag_fvs_after_mvs() {
    // a/e after an MVS (or NNBSP) take chachlag; an FVS right after the MVS does not stop it
    // (the font's lookup ignores it), and a valid one on the vowel picks its own variant.
    assert_shape(&mgl("ch mvs a"), &["Ch", "Mvs", "Aa"]);
    assert_shape(&mgl("ch nnbsp a"), &["Ch", "Mvs", "Aa"]);
    assert_shape(&mgl("ch mvs e"), &["Ch", "Mvs", "Aa"]);
    assert_shape(&mgl("ch mvs fvs1 a"), &["Ch", "Mvs", "Aa"]);
    assert_shape(&mgl("ch mvs fvs2 a"), &["Ch", "Mvs", "Aa"]);
    assert_shape(&mgl("ch mvs a fvs1"), &["Ch", "Mvs", "A", "Aa"]);
}

#[test]
fn test_step1_chachlag_ignores_invalid_fvs() {
    // The vowel takes chachlag whatever FVS follows it, as in the font. A valid FVS still picks
    // its own variant (GB/T 25914-2023 B.8 gives the isolated a FVS1–3, B.9 the isolated e
    // FVS1–2); any other FVS is transparent, so the chachlag form shows.
    // The invalid-FVS cases follow the font's code, which disagrees with its own docstring and
    // UTN #57: `iii1_chachlag_at` in src/rules.rs says what flips if upstream fixes that.
    assert_shape(&mgl("ch mvs a fvs4"), &["Ch", "Mvs", "Aa"]);
    assert_shape(&mgl("sh y nnbsp a fvs4"), &["Sh", "I", "Mvs", "Aa"]);
    assert_shape(&mgl("t mvs e fvs3"), &["T", "Mvs", "Aa"]);
    assert_shape(&mgl("ch mvs e fvs4"), &["Ch", "Mvs", "Aa"]);
    // A valid FVS still selects its own variant.
    assert_shape(&mgl("ch mvs a fvs3"), &["Ch", "Mvs", "A", "A"]);
    assert_shape(&mgl("ch mvs e fvs2"), &["Ch", "Mvs", "A", "Aa"]);
    assert_shape(&mgl("t a l mvs a fvs1"), &["T", "A", "L", "Mvs", "A", "Aa"]);
}

// ── Step 2 · Syllabic — consonant/vowel context rules ──

#[test]
fn test_step2_vowel_marked() {
    // o/u/oe/ue after initial consonant -> marked
    assert_shape(&mgl("ch u"), &["Ch", "O"]);
    assert_shape(&mgl("s ue"), &["S", "Ue"]);
    assert_shape(&mgl("d u"), &["D", "O"]);
    assert_shape(&mgl("d ue"), &["D", "Ue"]);
    assert_shape(&mgl("t ue l"), &["T", "O", "I", "L"]);
}

#[test]
fn test_step2_vowel_fvs_default() {
    // FVS on the vowel itself -> default.
    assert_shape(&mgl("h u fvs2"), &["H", "U"]);
    assert_shape(&mgl("r ue fvs3"), &["R", "U"]);
    // FVS on the preceding letter -> vowel also default.
    assert_shape(&mgl("d fvs1 ue"), &["D", "U"]);
    assert_shape(&mgl("d fvs1 u"), &["D", "U"]);
}

#[test]
fn test_step2_gb_a_sees_fvs_after_joiner() {
    // An FVS after a ZWJ or nirugu stays on the joiner. It selects nothing, but GB.A sees it next
    // to the vowel, as the font's lookup does (it skips the joiners), and resets `marked`.
    assert_shape(&mgl("t ue zwj fvs4 l"), &["T", "O", "L"]);
    assert_shape(&mgl("g oe nirugu fvs3"), &["G", "O", "Nirugu"]);
    assert_shape(&mgl("ch nirugu fvs4 ue"), &["Ch", "Nirugu", "U"]);
    // Without the FVS the vowel stays marked.
    assert_shape(&mgl("g oe nirugu"), &["G", "O", "I", "Nirugu"]);
    assert_shape(&mgl("ch nirugu ue"), &["Ch", "Nirugu", "Ue"]);
}

#[test]
fn test_step2_d_marked_sees_fvs_on_joiner() {
    // An FVS carried by a joiner between an initial d and its final vowel cancels `marked` too:
    // the font's reset (`III.d.marked.GB`) skips the joiners.
    assert_shape(&mgl("d nirugu fvs4 ue"), &["T", "Nirugu", "U"]);
    assert_shape(&mgl("d zwj fvs2 a"), &["T", "A"]);
    assert_shape(
        &mgl("a mvs d nirugu fvs1 i"),
        &["A", "A", "Mvs", "T", "Nirugu", "I"],
    );
    assert_shape(&mgl("d nirugu ue"), &["D", "Nirugu", "Ue"]);
    // Two FVS there: neither context of the font's reset matches and `D` stays. The engine
    // follows the font, against GB, which cancels for any FVS (`iii2a_d_marked_at`).
    assert_shape(&mgl("d fvs3 fvs2 oe"), &["D", "U"]);
    assert_shape(&mgl("d nirugu fvs1 zwj fvs2 a"), &["D", "Nirugu", "A"]);
}

#[test]
fn test_step2_gb_b_sees_fvs_on_joiner() {
    // An initial h/g with FVS2/FVS4 keeps a final oe/ue marked. GB.B reads the one FVS between
    // them, on a joiner too; III.5's rule G reads the first FVS right after the h/g.
    assert_shape(&mgl("g zwj fvs4 ue"), &["G", "Ue"]);
    assert_shape(&mgl("h nirugu fvs2 oe"), &["G", "Nirugu", "Ue"]);
    assert_shape(&mgl("g fvs2 fvs4 ue"), &["G", "Ue"]);
    assert_shape(&mgl("g fvs1 fvs2 ue"), &["H", "U"]);
    assert_shape(&mgl("g zwj ue"), &["G", "Ue"]);
}

#[test]
fn test_step2_medial_vowel_fvs_default() {
    // An FVS after a MEDIAL vowel resets marked too, even one that selects nothing there
    // (FVS4), so the vowel keeps its default `O` — as mongfontbuilder's font draws it and its
    // `iii2a` documents as a GB requirement ("the `marked` will be skipped if the vowel precedes
    // or follows an FVS").
    assert_shape(&mgl("h ue fvs4 p"), &["G", "O", "P"]);
    assert_shape(&mgl("t oe fvs4 l"), &["T", "O", "L"]);
    assert_shape(&mgl("t oe l"), &["T", "O", "I", "L"]);
    // An FVS BEFORE a medial vowel (on the consonant) does not: that resets final vowels only.
    assert_shape(&mgl("h fvs3 ue p"), &["H", "O", "I", "P"]);
}

#[test]
fn test_step2_oe_ue_fina_hg_init_fvs_marked() {
    // Per GB/T 25914-2023 table E.3 (U+182C) / E.4 (U+182D): oe/ue.fina preceded by h/g AT
    // INIT POSITION with FVS2/FVS4 -> marked (exception). UTN #57 and the mongfontbuilder
    // docs (web/docs/hudum.mdx) describe this rule without the init constraint and with
    // reversed "precedes" wording — both are inaccurate.
    // See https://github.com/Kushim-Jiang/mongfontbuilder/issues/47
    assert_shape(&mgl("h fvs2 ue"), &["G", "Ue"]);
    assert_shape(&mgl("g fvs4 ue"), &["Gx", "Ue"]);
}

#[test]
fn test_step2_oe_ue_fina_hg_medi_fvs_default() {
    // Regression guard: h/g at MEDI position + FVS2/FVS4 does NOT trigger marked — must
    // render the default O form (matches real font output, e.g. enehue "this").
    assert_shape(&mgl("e n e h fvs2 ue"), &["A", "N", "A", "G", "O"]);
    assert_shape(&mgl("e n e g fvs4 ue"), &["A", "N", "A", "Gx", "O"]);
}

#[test]
fn test_step2_oe_marked_after_cc() {
    // mnoege (m n oe g e): oe after init m + medi n -> marked
    let oe = token_with_alias(&mgl("m n oe g e"), Alias::Oe);
    assert_eq!(oe.condition, Some(Condition::Marked));
    assert_shape(&mgl("m n oe g e"), &["M", "N", "O", "I", "G", "A", "Aa"]);
}

#[test]
fn test_step2_d_marked() {
    // d.init + a.fina (no FVS) -> marked "D" (Twelve Syllabaries). Without the marked rule,
    // d.init default would be "T" (onset).
    assert_shape(&mgl("d a"), &["D", "A"]);
    // d.init + u.fina -> marked "D"; u.fina renders as "O" (post-bowed/marked context).
    assert_shape(&mgl("d u"), &["D", "O"]);
}

#[test]
fn test_step2_d_marked_gb_fvs_cancels() {
    // GB exception: an FVS adjacent to d or to the following vowel cancels d.marked
    // (mongolian/.fea III.eac.d.marked `ignore sub @d-hud.init @hud.vowel @fvs`).
    // FVS on the vowel -> marked bails -> d.init falls to default "T".
    assert_shape(&mgl("d a fvs1"), &["T", "Aa"]);
}

#[test]
fn test_step2_d_medi_intervocalic_onset() {
    // d.medi between vowels is NOT covered by d.marked (init-only); iii2e takes it instead
    // and assigns `onset` -> "D" (tooth form).
    assert_shape(&mgl("o d u"), &["A", "O", "D", "U"]);
    // d.fina (no following vowel) keeps its devsger default "Dd" (public shape: `A O O A`).
    assert_shape_raw(&mgl("o d"), &["A", "O", "Dd"]);
}

#[test]
fn test_step2_chachlag_onset_n() {
    // n before MVS + isolated a -> chachlag_onset "N"
    assert_shape(
        &mgl("s a i n mvs a"),
        &["S", "A", "I", "I", "N", "Mvs", "Aa"],
    );
    // w before MVS + isolated a -> chachlag_onset "U"
    assert_shape(&mgl("h o r w mvs a"), &["H", "O", "R", "U", "Mvs", "Aa"]);
    // j before MVS + isolated a -> chachlag_onset "I"
    assert_shape(&mgl("j mvs a"), &["I", "Mvs", "Aa"]);
    // j.fina before MVS + isolated e -> chachlag_onset "I"
    assert_shape(&mgl("e j mvs e"), &["A", "I", "Mvs", "Aa"]);
}

#[test]
fn test_step2_chachlag_onset_g_a() {
    // g before MVS + isolated a -> chachlag_onset
    assert_shape(
        &mgl("y a b u g mvs a"),
        &["Y", "A", "B", "O", "Hx", "Mvs", "Aa"],
    );
    // h before MVS + isolated a -> chachlag_onset
    assert_shape(&mgl("h a b h mvs a"), &["H", "A", "B", "H", "Mvs", "Aa"]);
}

#[test]
fn test_step2_chachlag_onset_g_e() {
    // g before MVS + isolated e -> chachlag_onset
    assert_shape(&mgl("e g mvs e"), &["A", "H", "Mvs", "Aa"]);
}

#[test]
fn test_step2_chachlag_onset_postponed_by_fvs_on_vowel() {
    // No chachlag_onset when the vowel after the MVS carries an FVS, valid or not: GB postpones
    // the MVS shaping then, and the font resets the MVS (`III.a_e.chachlag.GB`). The vowel keeps
    // chachlag unless a valid FVS picks its own variant.
    assert_shape(&mgl("a n mvs a"), &["A", "A", "N", "Mvs", "Aa"]);
    assert_shape(&mgl("a n mvs a fvs1"), &["A", "A", "A", "Mvs", "A", "Aa"]);
    // The `Aa` here and the dotless g at the end follow the font's code (see iii1_chachlag_at).
    assert_shape(&mgl("a n mvs a fvs4"), &["A", "A", "A", "Mvs", "Aa"]);
    assert_shape(&mgl("a j mvs e"), &["A", "A", "I", "Mvs", "Aa"]);
    assert_shape(&mgl("a j mvs e fvs2"), &["A", "A", "J", "Mvs", "A", "Aa"]);
    assert_shape(&mgl("a w mvs a fvs3"), &["A", "A", "W", "Mvs", "A", "A"]);
    // An FVS right after the MVS is not on the vowel: the onset stays.
    assert_shape(&mgl("a n mvs fvs2 a"), &["A", "A", "N", "Mvs", "Aa"]);
    // III.2g still sees a chachlag a: g after s stays dotless.
    assert_shape(&mgl("s g mvs a fvs1"), &["S", "H", "Mvs", "A", "Aa"]);
    // An FVS on the MVS itself keeps the onset, even with one on the vowel: the font's reset
    // wants the vowel right after the MVS.
    assert_shape(
        &mgl("a g mvs fvs3 a fvs1"),
        &["A", "A", "Hx", "Mvs", "A", "Aa"],
    );
    assert_shape(
        &mgl("a n mvs fvs1 a fvs1"),
        &["A", "A", "N", "Mvs", "A", "Aa"],
    );
    assert_shape(
        &mgl("a j nnbsp fvs1 e fvs2"),
        &["A", "A", "I", "Mvs", "A", "Aa"],
    );
}

#[test]
fn test_step2_chachlag_onset_fvs_on_consonant() {
    // An FVS on the consonant before the MVS counts only when it selects a variant there, for
    // every letter, as in the font: an undefined one is transparent, and the onset stays.
    assert_shape(&mgl("a j fvs3 mvs a"), &["A", "A", "I", "Mvs", "Aa"]);
    assert_shape(&mgl("a w fvs4 mvs e"), &["A", "A", "U", "Mvs", "Aa"]);
    assert_shape(
        &mgl("ue t j fvs4 nnbsp a"),
        &["A", "O", "I", "T", "I", "Mvs", "Aa"],
    );
    // n and g too, although GB writes their FVS out before an MVS and EAC XIM11-46 gives them
    // the first form here (`iii2c_chachlag_onset_at`).
    assert_shape(&mgl("e n fvs3 mvs e"), &["A", "N", "Mvs", "Aa"]);
    assert_shape(&mgl("a g fvs4 mvs a"), &["A", "A", "Hx", "Mvs", "Aa"]);
    // A valid FVS picks its own form.
    assert_shape(&mgl("a j fvs1 mvs a"), &["A", "A", "I", "Mvs", "Aa"]);
    assert_shape(&mgl("a n fvs1 mvs a"), &["A", "A", "N", "Mvs", "Aa"]);
    assert_shape(&mgl("a n fvs2 mvs a"), &["A", "A", "A", "Mvs", "Aa"]);
}

#[test]
fn test_step2_g_h_before_mvs_and_isolated_a_e_take_no_gender() {
    // g/h before an MVS and an isolated a/e is III.2c's context, so III.2f gives no gender
    // there, as in the font. When III.2c does not fire either, g/h keeps its default form. This
    // follows the font against GB's masculine final g (see `precedes_mvs_and_isolated_a_e`).
    // An FVS on the vowel:
    assert_shape(
        &mgl("a g mvs a fvs1"),
        &["A", "A", "I", "Aa", "Mvs", "A", "Aa"],
    );
    assert_shape(
        &mgl("a g nnbsp e fvs2"),
        &["A", "A", "I", "Aa", "Mvs", "A", "Aa"],
    );
    assert_shape(&mgl("o g mvs a fvs4"), &["A", "O", "I", "Aa", "Mvs", "Aa"]);
    // A joiner before the MVS (III.2c needs the MVS right after g/h):
    assert_shape(
        &mgl("a g nirugu mvs a"),
        &["A", "A", "G", "Nirugu", "Mvs", "Aa"],
    );
    assert_shape(&mgl("a h zwj mvs a"), &["A", "A", "G", "Zwj", "Mvs", "Aa"]);
    // Controls: III.2c's onset, and the gender before an MVS and a consonant or at the word end.
    assert_shape(&mgl("a g mvs a"), &["A", "A", "Hx", "Mvs", "Aa"]);
    assert_shape(&mgl("a g mvs n"), &["A", "A", "H", "Mvs", "N"]);
    assert_shape(&mgl("a g"), &["A", "A", "H"]);
}

#[test]
fn test_context_stays_in_the_mvs_segment() {
    // The context rules look for neighbours within the MVS segment, as the font does: an MVS is
    // a base glyph that no lookup sees past, while nirugu and ZWJ are marks it steps over.
    // III.2e: the vowel after n/d is across the MVS, so no onset.
    assert_shape(
        &mgl("a n nirugu mvs a"),
        &["A", "A", "A", "Nirugu", "Mvs", "Aa"],
    );
    assert_shape_raw(
        &mgl("a d nirugu mvs a"),
        &["A", "A", "Dd", "Nirugu", "Mvs", "Aa"],
    );
    // III.2g g.dotless: the masculine vowel, or the s before g, is across the MVS.
    assert_shape(
        &mgl("a s g nirugu mvs a"),
        &["A", "A", "S", "G", "Nirugu", "Mvs", "Aa"],
    );
    assert_shape(
        &mgl("a s mvs nirugu g mvs a"),
        &["A", "A", "S", "Mvs", "Nirugu", "Hx", "Mvs", "Aa"],
    );
    // III.2g sh.dotless: the i is across the MVS.
    assert_shape(
        &mgl("a sh nirugu mvs i"),
        &["A", "A", "Sh", "Nirugu", "Mvs", "I"],
    );
    // III.2a: the initial consonant is across the MVS, so neither marked nor d.marked.
    assert_shape(
        &mgl("n nirugu mvs nirugu oe"),
        &["N", "Nirugu", "Mvs", "Nirugu", "U"],
    );
    assert_shape(
        &mgl("d nirugu mvs nirugu a"),
        &["T", "Nirugu", "Mvs", "Nirugu", "A"],
    );
    // III.4: the vowel before i is across the MVS.
    assert_shape(
        &mgl("a mvs nirugu i a"),
        &["A", "A", "Mvs", "Nirugu", "I", "A"],
    );
    // III.5: the bowed consonant is across the MVS (and isolated B unifies into U).
    assert_shape(&mgl("b mvs nirugu o"), &["U", "Mvs", "Nirugu", "U"]);
    assert_shape(&mgl("b mvs zwj a"), &["U", "Mvs", "Zwj", "A"]);
    // A second MVS: the a does not follow the consonant's MVS directly (III.2c, III.2f).
    assert_shape_raw(&mgl("a j mvs mvs a"), &["A", "A", "J", "Mvs", "Mvs", "Aa"]);
    assert_shape(&mgl("a j mvs mvs a"), &["A", "A", "J", "Mvs", "Aa"]);
    assert_shape_raw(&mgl("a g mvs mvs a"), &["A", "A", "H", "Mvs", "Mvs", "Aa"]);
    assert_shape(&mgl("a g mvs mvs a"), &["A", "A", "H", "Mvs", "Aa"]);
    // Within one segment nothing changes.
    assert_shape(&mgl("a n mvs a"), &["A", "A", "N", "Mvs", "Aa"]);
    assert_shape(&mgl("b o"), &["B", "O"]);
    assert_shape(&mgl("n oe"), &["N", "Ue"]);
    assert_shape(&mgl("d a"), &["D", "A"]);
    assert_shape_raw(&mgl("a s g u"), &["A", "A", "S", "H", "U"]);
}

#[test]
fn test_step2_n_onset() {
    // n/d before vowel -> onset; n/t/d after vowel or before consonant -> devsger. (t has no
    // observable onset variant in MNG.json — iii2e still tags it but the resolver falls back
    // to default, so onset is a visual no-op for t.)
    assert_eq!(shape(&mgl("a n a r"))[2], "N"); // n before vowel -> onset
    assert_eq!(shape(&mgl("d a l a"))[0], "T"); // d.init before vowel -> onset
    let out = shape(&mgl("a n d a"));
    assert_eq!(out[3], "D"); // d.medi onset (before vowel)
    assert_eq!(out[2], "A"); // n.medi devsger (next is consonant d)
    assert_eq!(shape(&mgl("b a n"))[2], "A"); // n.fina after vowel -> devsger
    let out = shape_raw(&mgl("d a d g mvs a"));
    assert_eq!(out[2], "Dd"); // d.medi after vowel, before consonant g -> devsger
    let out = shape_raw(&mgl("a t d"));
    assert_eq!(out[2], "T"); // t.medi after vowel a, before consonant d -> devsger
    assert_eq!(out[3], "Dd"); // d.fina devsger (default)
}

#[test]
fn test_step2_h_masculine_onset() {
    // h(QA) before masculine vowel a -> masculine_onset "H"
    assert_shape(&mgl("h a s"), &["H", "A", "S"]);
}

#[test]
fn test_step2_g_masculine_onset() {
    // g(GA) before masculine vowel a -> masculine_onset "Hx"
    assert_shape(&mgl("g a r"), &["Hx", "A", "R"]);
}

#[test]
fn test_step2_g_feminine() {
    // g(GA) before feminine vowel e -> feminine "G"
    assert_shape(&mgl("g e r"), &["G", "A", "R"]);
}

#[test]
fn test_step2_g_masculine_devsger() {
    // g(GA) after masculine vowel a -> masculine_devsger "H"
    assert_shape(&mgl("a g"), &["A", "A", "H"]);
}

#[test]
fn test_step2_g_feminine_after_fem() {
    // g(GA) after feminine vowel oe -> feminine "G" (E6 expands G:fina -> I+Aa)
    assert_shape_raw(&mgl("oe g"), &["A", "O", "I", "G"]);
    assert_shape(&mgl("oe g"), &["A", "O", "I", "I", "Aa"]);
}

#[test]
fn test_step2_oegn_adjacent_feminine() {
    // oe (fem) IMMEDIATELY before g -> check 4 fires -> feminine "G" (iii2f main rule, NOT
    // remote harmony).
    assert_shape(&mgl("oe g n"), &["A", "O", "I", "G", "A"]);
}

#[test]
fn test_step2_g_i_with_marker_masc() {
    // i + g/h with a reachable MASC marker -> masculine_devsger "H" (mirrors iii.py's
    // `III.g_h.onset_and_devsger_and_gender.A.MNG` pattern 5, `i + g/h + MASC`). Per
    // preprocessing.A/B/C, MASC ends up immediately after every h/g preceded by a masc vowel
    // (init/medi) with no fem vowel in between. What follows g/h does NOT matter — any
    // letters after g/h have their MASC stripped by preprocessing.C, but g/h's own trailing
    // MASC is preserved. All values verified against DraftNew-Regular.otf via hb-shape.
    assert_shape(&mgl("a i g"), &["A", "A", "I", "I", "H"]); // g.fina, prev=i, masc a reaches g
    assert_shape(&mgl("o l i g"), &["A", "O", "L", "I", "H"]); // marker threads through l + i

    // The medial cases below are raw: `H:medi` is `A A` in the public shape.
    assert_shape_raw(&mgl("a i g r"), &["A", "A", "I", "I", "H", "R"]); // g.medi; last position not required
    assert_shape_raw(&mgl("a l i g r"), &["A", "A", "L", "I", "H", "R"]); // marker through l+i, then g.medi
    assert_shape_raw(&mgl("a i g r e"), &["A", "A", "I", "I", "H", "R", "A"]); // fem e *after* g doesn't block
}

#[test]
fn test_step2_g_i_marker_blocked() {
    // i + g/h with the marker BLOCKED or NOT REACHING -> pattern 6 -> feminine (E6: G:fina -> I+Aa).
    assert_shape(&mgl("a e i g"), &["A", "A", "A", "I", "I", "I", "Aa"]); // fem e blocks masc a from reaching g
    assert_shape(&mgl("i g"), &["A", "I", "I", "Aa"]); // prev=i but no masc vowel anywhere
}

#[test]
fn test_step2_h_i_with_marker_masc() {
    // Same scenario as g, but with h: h.fina default already equals masc_devsger "H", so
    // h.fina alone can't distinguish "rule fired" from "fell to default" — h.medi is the
    // only observable position (default "G" vs masc_devsger "H").
    // Raw: `H:medi` is `A A` in the public shape, which cannot tell H from a plain vowel pair.
    assert_shape_raw(&mgl("a i h r"), &["A", "A", "I", "I", "H", "R"]); // h.medi, marker reaches -> H
    assert_shape(&mgl("a i h"), &["A", "A", "I", "I", "H"]); // h.fina, marker reaches (same as default)
}

#[test]
fn test_step2_h_i_marker_blocked() {
    // KEY DIFFERENCE from g: iii2f.A pattern 6 (i+g -> feminine) covers ONLY g, not h. When
    // the marker doesn't reach h, h falls through to its DEFAULT, not to feminine.
    assert_shape(&mgl("a e i h r"), &["A", "A", "A", "I", "I", "G", "R"]); // fem e blocks; h.medi default "G"
    assert_shape(&mgl("a e i h"), &["A", "A", "A", "I", "I", "H"]); // h.fina default "H" (no pattern 6 for h)
    assert_shape(&mgl("i h"), &["A", "I", "H"]); // no masc anywhere; h.fina default "H" (not G like `i g`)
}

#[test]
fn test_step2_h_non_i_prev_no_remote() {
    // h with prev != i — same logic as g but observable on h.medi.
    assert_shape(&mgl("o l h"), &["A", "O", "L", "H"]); // h.fina default "H" (looks like masc, no rule fired)
    assert_shape(&mgl("o l h r"), &["A", "O", "L", "G", "R"]); // h.medi default "G" (genuinely no rule fired)
}

#[test]
fn test_step2_g_non_i_prev_no_remote() {
    // prev letter is NOT i (e.g. consonant) — iii2f.A doesn't fire even if a masc vowel is
    // reachable. This is the strict prev=i gate, narrower than the web docs' broader "remote
    // harmony" prose (mongfontbuilder/web/docs/hudum.mdx:189-220).
    assert_shape(&mgl("o l g"), &["A", "O", "L", "I", "Aa"]); // prev=l -> default "G" (E6 -> I+Aa), not H
    assert_shape(&mgl("a l g r"), &["A", "A", "L", "G", "R"]); // prev=l, g.medi with r after -> default "G"
}

#[allow(non_snake_case)] // keep the Python test name verbatim for side-by-side reading
#[test]
fn test_step2_gh_remote_doc_rules_NOT_implemented() {
    // The web docs describe two additional remote-harmony rules NOT implemented in iii.py and
    // NOT exhibited by DraftNew-Regular.otf; documenting the divergence here.
    //
    // Doc rule (5): "g/h remotely follows fem vowel without blocking masc -> feminine". Not
    // observably implementable: g.fina/g.medi/h.medi default is already G (the feminine
    // glyph), and h.fina has no feminine variant (falls back to default H). Our default
    // fallthrough yields the same glyph as the doc-prescribed feminine, so this divergence is
    // invisible in output — recorded here for future reference.
    assert_shape(&mgl("e l g"), &["A", "L", "I", "Aa"]);
    assert_shape(&mgl("e l g r"), &["A", "L", "G", "R"]);
    //
    // Doc rule (7): "g/h remotely precedes masc vowel without blocking fem ->
    // masculine_devsger". OBSERVABLY divergent from the font: `g r a` should be `Hx` per docs
    // (g.init.masculine_onset/devsger), but DraftNew renders G, because iii2f.B fires first
    // (g.init + consonant -> feminine) and nothing looks ahead remotely for a masc vowel past
    // the consonant. We mirror the implementation, not the docs. Verified against
    // DraftNew-Regular.otf via hb-shape: `g r a` -> u182D.G.init (NOT u182D.Hx.init); `h r a`
    // -> u182C.G.init (NOT u182C.H.init).
    assert_shape(&mgl("g r a"), &["G", "R", "A"]);
    assert_shape(&mgl("h r a"), &["G", "R", "A"]);
    // Adjacency control: g + masc a (no consonant between) -> "Hx".
    assert_shape(&mgl("g a"), &["Hx", "A"]);
}

#[test]
fn test_step2_gh_init_before_consonant_feminine() {
    // g.init / h.init + consonant -> feminine (iii2f.B): the simplest "no adjacent vowel,
    // init position" fallback rule.
    assert_shape(&mgl("g r"), &["G", "R"]);
    assert_shape(&mgl("h r"), &["G", "R"]);
}

#[test]
fn test_step2_t_devsger_before_ee() {
    // ateen (a t ee n): t.medi before ee -> iii2g.t.devsger fires -> "T" (NOT iii2e onset —
    // see iii2e block comment for the carve-out). Verified against DraftNew-Regular.otf:
    // u1832.T.medi (devsger T).
    let t = token_with_alias(&mgl("a t ee n"), Alias::T);
    assert_eq!(t.condition, Some(Condition::Devsger));
    assert_eq!(unit_names(&t.written), ["T"]);
    // Full shape regression: D form would be the buggy output.
    assert_shape(&mgl("a t ee n"), &["A", "A", "T", "W", "A"]);
    // Control: t + non-ee vowel still goes onset -> falls to default "D" (iii2e fires; iii2g
    // doesn't).
    assert_shape(&mgl("a t i n"), &["A", "A", "D", "I", "A"]);
    // Control: t + consonant -> iii2g.t.devsger fires (consonant branch) -> "T".
    assert_shape(&mgl("a t r"), &["A", "A", "T", "R"]);
    // Control: d + ee still goes iii2e onset (carve-out is t-only); d.medi.onset = D (same as
    // default — visually identical).
    assert_shape(&mgl("a d ee n"), &["A", "A", "D", "W", "A"]);
}

#[test]
fn test_step2_t_before_final_joiner_keeps_default() {
    // A medial t joined to nothing but a ZWJ or a nirugu closes no syllable, so it takes no
    // devsger and keeps its default `D`, as the font draws it (its devsger needs a following
    // consonant; GB/T 25914-2023 B.26 gives `t + NIRUGU` the first form).
    assert_shape("\u{1820}\u{1832}\u{200D}", &["A", "A", "D", "Zwj"]);
    assert_shape("\u{1820}\u{1832}\u{180A}", &["A", "A", "D", "Nirugu"]);
    // A letter after the joiner still decides: a consonant gives devsger, a vowel onset.
    assert_shape(
        "\u{1820}\u{1832}\u{180A}\u{182F}\u{1820}",
        &["A", "A", "T", "Nirugu", "L", "A"],
    );
    assert_shape(
        "\u{1820}\u{1832}\u{180A}\u{1820}",
        &["A", "A", "D", "Nirugu", "A"],
    );
    // An MVS ends the segment: a consonant after it does not count.
    assert_shape(
        "\u{1820}\u{1832}\u{180A}\u{180E}\u{182F}\u{1820}",
        &["A", "A", "D", "Nirugu", "Mvs", "L", "A"],
    );
}

#[test]
fn test_step2_sh_dotless() {
    // iii2g.sh.dotless: (1) sh.init + i.medi -> dotless; (2) sh.medi + i.{medi,fina} ->
    // dotless. Verified against DraftNew-Regular.otf (u1831.S.init is the dotless variant of
    // the dotted default u1831.Sh.init).
    assert_shape(&mgl("sh i m"), &["S", "I", "M"]); // clause 1: sh.init + i.medi

    // One input exercises both clauses: 1st sh.init+i.medi (clause 1), 2nd sh.medi+i.fina
    // (clause 2).
    assert_shape(&mgl("sh i sh i"), &["S", "I", "S", "I"]);
    assert_shape(&mgl("a sh i"), &["A", "A", "S", "I"]); // clause 2: sh.medi + i.fina

    // Negative controls — neither clause fires, sh stays default "Sh".
    assert_shape(&mgl("sh i"), &["Sh", "I"]); // sh.init + i.FINA (only 2 letters)
    assert_shape(&mgl("sh a"), &["Sh", "A"]); // sh.init + non-i vowel
    assert_shape(&mgl("sh ee"), &["Sh", "W"]); // ee not in the rule's input set
}

#[test]
fn test_step2_invalid_fvs_keeps_context() {
    // An FVS that selects no variant at the letter's position is transparent to the context
    // rules (GB/T 25914-2023: the FVS passes grammatical context both ways; the font carries it
    // as `fvsN.ignored`). t.medi and sh have FVS1/FVS2 only, g.fina FVS1-3.
    // t devsger (after a consonant: after a vowel III.2e already looked through the FVS)
    assert_shape(&mgl("a s t fvs3 r a"), &["A", "A", "S", "T", "R", "A"]);
    assert_shape(&mgl("sh fvs4 i l"), &["S", "I", "L"]); // sh dotless
    assert_shape(&mgl("a g fvs4"), &["A", "A", "H"]); // h/g harmony
    assert_shape(&mgl("s u i fvs4 l"), &["S", "O", "I", "I", "L"]); // vowel devsger
                                                                    // A valid FVS still picks its own variant.
    assert_shape(&mgl("a s t fvs2 l a"), &["A", "A", "S", "D", "L", "A"]);
    assert_shape(&mgl("s u i fvs3 l"), &["S", "O", "I", "L"]);
    // Before an MVS too, as in the font: n takes the onset. GB writes `n + FVS1/FVS2 + MVS`
    // out and EAC XIM11-46 keeps n at its first form there; the engine follows the font
    // (`iii2c_chachlag_onset_at`).
    assert_shape(&mgl("a n fvs3 mvs e"), &["A", "A", "N", "Mvs", "Aa"]);
}

#[test]
fn test_stacked_fvs_only_the_first_selects() {
    // Only the FVS right after a letter can select; a further one is a repeat, invalid in
    // GB/T 25914-2023 and shown as an error glyph (EAC XIM11-661..672, XIM11-992..1007).
    // First one invalid: the letter takes its context form, as without FVSes.
    assert_shape(&mgl("i fvs4 fvs1 ch ng"), &["A", "I", "Ch", "A", "I", "Aa"]);
    assert_shape(&mgl("a t fvs3 fvs1 a"), &["A", "A", "D", "A"]);
    // First one valid: it wins, and the repeat changes nothing.
    assert_shape(&mgl("sh fvs2 fvs1 i l"), &["Sh", "I", "L"]);
    assert_shape(&mgl("h fvs4 fvs1 ue"), &["Gx", "Ue"]);
}

#[test]
fn test_step2_g_dotless() {
    // iii2g.g.dotless has two precise sub-rules — both require s/d before g — and OVERRIDE
    // whatever condition iii2f.h_g.harmony or iii2c.chachlag_onset set earlier (the OpenType
    // class-membership trick).
    // Rule 1: medial s/d + g.medi + masc vowel -> dotless "H" (overrides masculine_onset "Hx").
    // Raw: the dotless "H" is medial here, and the public shape folds `H:medi` to `A A`.
    assert_shape_raw(&mgl("a s g a"), &["A", "A", "S", "H", "A"]);
    assert_shape_raw(&mgl("a d g a"), &["A", "A", "Dd", "H", "A"]);
    assert_shape_raw(&mgl("d a s g a"), &["T", "A", "S", "H", "A"]);
    // A word-initial s/d keeps the dotted "Hx": GB/T 25914-2023 B.21 puts [ExtMCS] before it.
    assert_shape_raw(&mgl("s g a"), &["S", "Hx", "A"]);
    assert_shape_raw(&mgl("d g a"), &["T", "Hx", "A"]);
    assert_shape_raw(&mgl("s g u s"), &["S", "Hx", "O", "S"]);
    // Rule 2: s/d + g.fina + MVS + chachlag a.isol -> dotless "H" (overrides chachlag_onset
    // "Hx"). A word-initial s/d counts here: B.21 puts [ExtMCS | WB] before it.
    assert_shape(&mgl("s g mvs a"), &["S", "H", "Mvs", "Aa"]);
    assert_shape(&mgl("d g mvs a"), &["T", "H", "Mvs", "Aa"]);
    // Negative: rule 1 needs a masc vowel — fem/neut/consonant don't fire.
    assert_shape(&mgl("a s g i"), &["A", "A", "S", "G", "I"]); // neut i
    assert_shape(&mgl("a s g e"), &["A", "A", "S", "G", "A", "Aa"]); // fem e (iii2f -> feminine = G, E8 -> G+A+Aa)
    assert_shape(&mgl("a s g n"), &["A", "A", "S", "G", "A"]); // consonant n

    // Negative: rule 2 needs MVS + chachlag a — bare g.fina doesn't fire (raw S+G -> E6 S+I+Aa).
    assert_shape(&mgl("s g"), &["S", "I", "Aa"]);
    // Negative: prev letter must be s or d.
    assert_shape_raw(&mgl("a g a"), &["A", "A", "Hx", "A"]); // iii2f masc_onset (`Hx:medi`)
    assert_shape(&mgl("n g mvs a"), &["N", "Hx", "Mvs", "Aa"]); // iii2c chachlag_onset
}

// ── Step 3 · Particle — MVS particle dictionary lookup ──
//
// Per `_PARTICLE_TARGET_ALIASES` in rules.py, only 7 letters can receive the `particle`
// condition (in this order): a, e, i, u, ue, d, y. Tests are organized by which TARGET letter
// they exercise; a test that triggers particle on multiple targets (e.g. d+u or i+y) is listed
// under the target that comes first in that order. (e has no dict entry where it sits at a
// particle index, so it has no dedicated test — the iyen/iyer/degen tests double as negative
// coverage for e.)

#[test]
fn test_step3_particle_acha() {
    // tal + MVS + acha -- a.init at idx 1 -> particle (e, d, y not targeted here)
    assert_shape(
        &mgl("t a l mvs a ch a"),
        &["T", "A", "L", "Mvs", "A", "Ch", "A"],
    );
}

#[test]
fn test_step3_particle_i() {
    // tal + MVS + i -- i.isol at idx 1 -> particle
    assert_shape(&mgl("t a l mvs i"), &["T", "A", "L", "Mvs", "I"]);
}

#[test]
fn test_step3_particle_needs_its_whole_segment() {
    // A particle's letters fill their segment: the font keys on position-specific classes and
    // GB/T 25914-2023 ends the multi-letter particles with [WB]. A nirugu or ZWJ after the last
    // letter moves it off its position, and the particle no longer fires.
    assert_shape(
        &mgl("t a l mvs i nirugu"),
        &["T", "A", "L", "Mvs", "A", "I", "Nirugu"],
    );
    assert_shape(
        &mgl("t a l mvs i zwj"),
        &["T", "A", "L", "Mvs", "A", "I", "Zwj"],
    );
    assert_shape(
        &mgl("ch mvs ue nirugu"),
        &["Ch", "Mvs", "A", "O", "I", "Nirugu"],
    );
    assert_shape(
        &mgl("t a l mvs i y a r nirugu"),
        &["T", "A", "L", "Mvs", "A", "I", "Y", "A", "R", "Nirugu"],
    );
    assert_shape(&mgl("u u nirugu"), &["A", "O", "O", "Nirugu"]);
    // Without the joiner they are particles.
    assert_shape(&mgl("ch mvs ue"), &["Ch", "Mvs", "U"]);
    assert_shape(
        &mgl("t a l mvs i y a r"),
        &["T", "A", "L", "Mvs", "I", "I", "A", "R"],
    );
    assert_shape(&mgl("u u"), &["O", "U"]);
}

#[test]
fn test_step3_particle_blocked_by_fvs_after_mvs() {
    // An FVS right after the MVS breaks the particle: GB/T 25914-2023 B.6 gives `MVS + CTL` a
    // case of its own, and the font's particle lookup filters FVS. The vowel stays a plain
    // isolated letter.
    assert_shape(&mgl("mvs i"), &["Mvs", "I"]);
    assert_shape(&mgl("mvs fvs2 i"), &["Mvs", "A", "I"]);
    assert_shape(&mgl("ch mvs fvs2 ue"), &["Ch", "Mvs", "A", "Ue"]);
    assert_shape(
        &mgl("t a l nnbsp fvs1 i"),
        &["T", "A", "L", "Mvs", "A", "I"],
    );
}

#[test]
fn test_step3_particle_blocked_by_fvs_on_joiner() {
    // An FVS carried by a joiner between the particle's letters breaks it: the lookup reads FVS
    // and skips the joiners.
    assert_shape(&mgl("u zwj fvs4 u"), &["A", "O", "U"]);
    assert_shape(&mgl("ue nirugu fvs2 ue"), &["A", "O", "I", "Nirugu", "U"]);
    assert_shape(&mgl("u zwj u"), &["O", "U"]);
    assert_shape(&mgl("u u"), &["O", "U"]);
}

#[test]
fn test_step3_particle_iyar() {
    // tal + MVS + iyar -- i + y at idx 1,2 -> both particle (masc vowel)
    assert_shape(
        &mgl("t a l mvs i y a r"),
        &["T", "A", "L", "Mvs", "I", "I", "A", "R"],
    );
}

#[test]
fn test_step3_particle_iyer() {
    // fem-vowel pair of iyar; identical shape because e.medi default == a.medi default == "A"
    assert_shape(
        &mgl("t a l mvs i y e r"),
        &["T", "A", "L", "Mvs", "I", "I", "A", "R"],
    );
}

#[test]
fn test_step3_particle_iyen() {
    // i,y particles; e at idx 3 stays default (not in [1,2])
    assert_shape(
        &mgl("t a l mvs i y e n"),
        &["T", "A", "L", "Mvs", "I", "I", "A", "A"],
    );
}

#[test]
fn test_step3_particle_u() {
    // tal + MVS + u -- u.isol at idx 1 -> particle
    assert_shape(&mgl("t a l mvs u"), &["T", "A", "L", "Mvs", "U"]);
}

#[test]
fn test_step3_particle_du() {
    // tal + MVS + du -- d at idx 1 AND u at idx 2 both particles
    assert_shape(&mgl("t a l mvs d u"), &["T", "A", "L", "Mvs", "D", "U"]);
}

#[test]
fn test_step3_particle_ue() {
    // tal + MVS + ue -- ue.isol at idx 1 -> particle "U"
    assert_shape(&mgl("t a l mvs ue"), &["T", "A", "L", "Mvs", "U"]);
}

#[test]
fn test_step3_particle_uen() {
    // tal + MVS + ue+n -- ue.init particle "O", n.fina devsger "A"
    assert_shape(&mgl("t a l mvs ue n"), &["T", "A", "L", "Mvs", "O", "A"]);
}

#[test]
fn test_step3_particle_ued() {
    // tal + MVS + ue+d -- ue.init particle "O", d.fina devsger "Dd" (public shape: `... O O A`)
    assert_shape_raw(&mgl("t a l mvs ue d"), &["T", "A", "L", "Mvs", "O", "Dd"]);
}

#[test]
fn test_step3_particle_duer() {
    // tal + MVS + duer -- d at idx 1 AND ue at idx 2 both particles
    assert_shape(
        &mgl("t a l mvs d ue r"),
        &["T", "A", "L", "Mvs", "D", "O", "R"],
    );
}

#[test]
fn test_step3_particle_dagan() {
    // tal + MVS + dagan -- d at idx 1 -> particle (masc vowel harmony). Raw: `Hx:medi` is
    // `N N` in the public shape.
    assert_shape_raw(
        &mgl("t a l mvs d a g a n"),
        &["T", "A", "L", "Mvs", "D", "A", "Hx", "A", "A"],
    );
}

#[test]
fn test_step3_particle_degen() {
    // fem-vowel pair of dagan. g.medi here gets "G" (iii2f feminine) instead of "Hx"
    // (masc_onset in dagan) because of the surrounding fem vowel e.
    assert_shape(
        &mgl("t a l mvs d e g e n"),
        &["T", "A", "L", "Mvs", "D", "A", "G", "A", "A"],
    );
}

#[test]
fn test_step3_particle_yi() {
    // tal + MVS + yi -- y.init at idx 1 -> particle "I"
    assert_shape(&mgl("t a l mvs y i"), &["T", "A", "L", "Mvs", "I", "I"]);
}

#[test]
fn test_step3_particle_yin() {
    // tal + MVS + yin -- y.init at idx 1 -> particle "I"
    assert_shape(
        &mgl("t a l mvs y i n"),
        &["T", "A", "L", "Mvs", "I", "I", "A"],
    );
}

#[test]
fn test_step3_particle_uu() {
    // "u u" in dict -- u.init at idx 0 -> particle "O" (word-internal, no MVS)
    assert_shape(&mgl("u u"), &["O", "U"]);
}

#[test]
fn test_step3_particle_ueue() {
    // "ue ue" in dict -- ue.init at idx 0 -> particle "O" (word-internal, no MVS)
    assert_shape(&mgl("ue ue"), &["O", "U"]);
}

#[test]
fn test_step3_no_particle_match() {
    // "mvs l e" -- not a dict entry -> l and e stay default
    assert_shape(&mgl("t a l mvs l e"), &["T", "A", "L", "Mvs", "L", "A"]);
    // "mvs r" -- not a dict entry -> r stays default
    assert_shape(&mgl("t a l mvs r"), &["T", "A", "L", "Mvs", "R"]);
}

// ── Step 4 · Devsger — i.medi after vowel -> vowel_devsger (double tooth) ──
//
// Rule (iii.py iii4): i.medi gets `vowel_devsger` IF the immediately preceding vowel's WRITTEN
// form (post-FVS substitution) does NOT end with the unit "I". Verified against
// DraftNew-Regular.otf via hb-shape.

#[test]
fn test_step4_devsger_ail() {
    // a.init = "AA" (ends with A, not I) -> fires -> i.medi.vowel_devsger = "II"
    assert_shape(&mgl("a i l"), &["A", "A", "I", "I", "L"]);
}

#[test]
fn test_step4_no_devsger_tueil() {
    // ue.medi default = "OI" (ends with I) -> no devsger -> i.medi default "I"
    assert_shape(&mgl("t ue i l"), &["T", "O", "I", "I", "L"]);
}

#[test]
fn test_step4_no_devsger_aueil_fvs1() {
    // FVS-resolved form still ends with I: ue.medi.fvs1 = "OI" -> no devsger (same outcome as
    // the plain-default case, arrived at via the FVS path).
    assert_shape(&mgl("a ue fvs1 i l"), &["A", "A", "O", "I", "I", "L"]);
}

#[test]
fn test_step4_no_devsger_naima_fvs3() {
    // i has explicit FVS3 -> devsger rule skipped -> i.medi.fvs3 = "I" (default). Without the
    // FVS3 this would be naima (n a i m a) -> i.medi devsger = "II".
    assert_shape(&mgl("n a i fvs3 m a"), &["N", "A", "I", "M", "A"]);
}

#[test]
fn test_step4_vowel_devsger_sees_fvs_after_joiner() {
    // After oe/ue the font decides the i by GB's table (`III.i.devsger.MNG.GB`) and, as for GB.A,
    // reads an FVS carried by a joiner after the vowel as the vowel's own.
    assert_shape(
        &mgl("ue nirugu fvs1 i e ue"),
        &["A", "O", "I", "Nirugu", "I", "I", "A", "U"],
    );
    assert_shape(
        &mgl("b oe nirugu fvs1 i l"),
        &["B", "O", "Nirugu", "I", "L"],
    );
    assert_shape_raw(&mgl("t ue zwj fvs2 i n"), &["T", "O", "Zwj", "I", "A"]);
    assert_shape_raw(&mgl("t oe zwj fvs3 i n"), &["T", "O", "Zwj", "I", "I", "A"]);
    // Without the FVS the vowel's own form decides.
    assert_shape(
        &mgl("ue nirugu i e ue"),
        &["A", "O", "I", "Nirugu", "I", "A", "U"],
    );
    assert_shape_raw(&mgl("t ue zwj i n"), &["T", "O", "I", "Zwj", "I", "A"]);
}

#[test]
fn test_step4_vowel_devsger_with_stacked_fvs() {
    // With two FVS after oe/ue GB's table matches nothing. The vowel's form decides as the font
    // sees it, before any FVS applies.
    assert_shape(
        &mgl("t oe fvs2 fvs1 i n"),
        &["T", "A", "O", "I", "I", "I", "A"],
    );
    assert_shape(&mgl("t ue fvs1 fvs3 i n"), &["T", "O", "I", "I", "I", "A"]);
    assert_shape(&mgl("ue fvs1 fvs2 i n"), &["O", "I", "A"]);
    // One FVS: GB's table.
    assert_shape(&mgl("t ue fvs2 i n"), &["T", "A", "O", "I", "I", "A"]);
    assert_shape(&mgl("t oe i n"), &["T", "O", "I", "I", "A"]);
}

// ── Step 5 · Post-bowed — vowels after bowed consonants ──
//
// Rule (iii.py iii5): vowel.FINA gets `post_bowed` if the preceding consonant renders as a
// "bowed" written unit: bowedB = B, P, F; bowedK = K, K2; bowedG = G, Gx (g/h after feminine
// harmony only — their default Hx/H are NOT bowed). bowedB/bowedK accept all fina vowels (a, e,
// o, u, oe, ue); bowedG accepts only e. Verified against DraftNew-Regular.otf via hb-shape.

#[test]
fn test_step5_post_bowed_after_b() {
    // bowedB (b/p/f) + vowel.fina -> post_bowed (E8 expands <bowed>+Aa:fina -> <bowed>+A+Aa)
    assert_shape(&mgl("b a"), &["B", "A", "Aa"]);
    assert_shape(&mgl("b e"), &["B", "A", "Aa"]);
    assert_shape(&mgl("b o"), &["B", "O"]); // also iii2a.marked applies; same glyph
    assert_shape(&mgl("p a"), &["P", "A", "Aa"]);
    // i.fina after F: i is NOT in the post_bowed input set -> "I"
    assert_shape(&mgl("f i"), &["F", "I"]);
}

#[test]
fn test_step5_post_bowed_after_k() {
    // bowedK (k/k2) + vowel.fina -> post_bowed
    assert_shape(&mgl("k a"), &["K", "A", "Aa"]);
    assert_shape(&mgl("k2 e"), &["K2", "A", "Aa"]);
}

#[test]
fn test_step5_post_bowed_after_g() {
    // bowedG (g/h with feminine form G/Gx) + e.fina -> post_bowed. G/Gx only appears when g/h
    // gets `feminine` from iii2f — with masc vowel context g becomes Hx instead, which is not
    // bowed.
    assert_shape(&mgl("g e"), &["G", "A", "Aa"]);
    assert_shape(&mgl("oe g e"), &["A", "O", "I", "G", "A", "Aa"]);
    assert_shape(&mgl("b o g e"), &["B", "O", "G", "A", "Aa"]);
}

#[test]
fn test_step5_no_post_bowed_g_init_plus_a() {
    // g.init + masc a: g becomes Hx (masc_onset), NOT G -- so a does NOT get post_bowed.
    assert_shape(&mgl("g a"), &["Hx", "A"]);
}

#[test]
fn test_step5_no_post_bowed_medi() {
    // vowel at MEDI position after bowed -> no post_bowed (the data has no post_bowed variant
    // for medi vowels, so even a rule-assigned condition falls back to the default glyph).
    assert_shape(&mgl("b a l"), &["B", "A", "L"]);
    assert_shape(&mgl("b e r"), &["B", "A", "R"]);
    assert_shape(&mgl("g e r"), &["G", "A", "R"]);
}

#[test]
fn test_step5_no_post_bowed_after_ng() {
    // ŋ is written `A G`, ending in the unit G, but it is no bowed consonant: bowedG is a letter
    // written as nothing but G/Gx (mongfontbuilder's `writtens("MNG", ["G", "Gx"])`), and
    // GB/T 25914-2023 lists ŋ as a non-combining consonant (NCC). A final vowel after it keeps
    // its first form, as the font draws it.
    assert_shape(&mgl("ch ng o"), &["Ch", "A", "G", "U"]);
    assert_shape(&mgl("sh ng e"), &["Sh", "A", "G", "A"]);
    assert_shape(&mgl("ch ng ue"), &["Ch", "A", "G", "U"]);
    // Word-initial ŋ (`u1829.AG.medi._init`) borrows medial `A:medi G:medi`, so it carries a
    // leading `Zwj` while the following final `e` stays unbowed (`A`).
    assert_shape(&mgl("ng e"), &["Zwj", "A", "G", "A"]);
    // The usual spelling ŋ + g: the vowel follows g's own G, which is bowed (E8 -> G+A+Aa).
    assert_shape(&mgl("e ng g e"), &["A", "A", "G", "G", "A", "Aa"]);
}

// ── Position assignment ──

#[test]
fn test_position_single_isol() {
    assert_eq!(letter_positions(&mgl("n")), [Position::Isol]);
}

#[test]
fn test_position_init_fina() {
    assert_eq!(
        letter_positions(&mgl("a b")),
        [Position::Init, Position::Fina]
    );
}

#[test]
fn test_position_init_medi_fina() {
    assert_eq!(
        letter_positions(&mgl("t a l")),
        [Position::Init, Position::Medi, Position::Fina]
    );
}

#[test]
fn test_position_mvs_breaks_chain() {
    // t a l MVS a -> [init, medi, fina] + [isol]
    assert_eq!(
        letter_positions(&mgl("t a l mvs a")),
        [
            Position::Init,
            Position::Medi,
            Position::Fina,
            Position::Isol
        ]
    );
}

#[test]
fn test_position_double_mvs() {
    // t a l MVS a MVS y i n -> 3 segments
    assert_eq!(
        letter_positions(&mgl("t a l mvs a mvs y i n")),
        [
            Position::Init,
            Position::Medi,
            Position::Fina,
            Position::Isol,
            Position::Init,
            Position::Medi,
            Position::Fina,
        ]
    );
}

// ── NNBSP → MVS normalization ──

#[test]
fn test_nnbsp_produces_same_shape() {
    assert_eq!(
        shape(&mgl("t a l nnbsp a nnbsp y i n")),
        shape(&mgl("t a l mvs a mvs y i n"))
    );
}

// ── UTN-vs-EAC divergences ──
//
// GB/T 25914-2023 (EAC) and the UTN57 model disagree on a small number of edge cases.
// mongfontbuilder follows UTN57 and marks the EAC counter-examples xfail
// (mongfontbuilder/tests/test_font.py:42-69); we follow UTN too and exclude the matching rows
// from `eac_hud.rs` (see `UTN_XFAIL_CASES` there). The tests below pin down the UTN-correct
// shaping that the EAC suite cannot express.

#[test]
fn test_utn_g_fvs2_blocks_chachlag_onset() {
    // A. FVS attached to the pre-MVS letter blocks chachlag_onset (iii.py iii2c,
    // mongfontbuilder): user FVS on h/g/n/j/w immediately before `MVS + a/e.isol` suppresses
    // the chachlag_onset substitution, so the letter keeps its user-chosen FVS form.
    // `b a g fvs2 mvs a` -- UTN: g.fvs2 = G (feminine, user wins; E6 expands G:fina -> I+Aa).
    // EAC counter-example (XIM11-1012) expects Hx.
    assert_shape_raw(&mgl("b a g fvs2 mvs a"), &["B", "A", "G", "Mvs", "Aa"]);
    assert_shape(
        &mgl("b a g fvs2 mvs a"),
        &["B", "A", "I", "Aa", "Mvs", "Aa"],
    );
}

#[test]
fn test_utn_n_fvs3_keeps_chachlag_onset() {
    // XIM11-46: `e n fvs3 mvs e`. FVS3 is undefined for n there. The font (the UTN model) reads
    // it as transparent and n takes the chachlag onset. EAC expects the first form `A`
    // (`A A Fvs3 _ Aa`), reading GB's `n + FVS1/FVS2 + MVS` rules as making any FVS count.
    assert_shape(&mgl("e n fvs3 mvs e"), &["A", "N", "Mvs", "Aa"]);
}

#[test]
fn test_utn_g_fvs3_picks_chachlag_onset() {
    // FVS3 IS the chachlag_onset slot for g.fina (variants: fvs3 -> Hx, conditions =
    // [chachlag_onset]). User and rule agree -> Hx fires the UTN-correct way.
    assert_shape(&mgl("b a g fvs3 mvs a"), &["B", "A", "Hx", "Mvs", "Aa"]);
}

#[test]
fn test_utn_nnbsp_alone_renders_as_mvs() {
    // B. NNBSP is equivalent to MVS (UTN: "old NNBSP function"). iii.py keeps NNBSP in the
    // `mvs` glyph class so chachlag/particle/mvs.narrow/mvs.wide all fire as if it were MVS.
    // EAC wants NNBSP to disable every shaping feature; UTN explicitly rejects that ("the old
    // functionality of NNBSP should be retained").
    // Standalone NNBSP -- UTN renders the MVS slot; EAC wants empty.
    assert_shape(&mgl("nnbsp"), &["Mvs"]);
}

#[test]
fn test_utn_nnbsp_triggers_chachlag() {
    // UTN treats NNBSP as MVS, so the trailing a.isol triggers chachlag (Aa) and g.fina takes
    // chachlag_onset (Hx). EAC XIM11-39 wants `B A H A A` (no chachlag).
    assert_shape(&mgl("b a g nnbsp a"), &["B", "A", "Hx", "Mvs", "Aa"]);
}

#[test]
fn test_utn_nnbsp_triggers_particle() {
    // UTN: particle dict matches `mvs y i n` (NNBSP ≡ MVS) -> y.init = I (particle.fvs1 form).
    // EAC XIM11-40 wants `A A B O Y I A` (no particle).
    assert_shape(
        &mgl("a b u nnbsp y i n"),
        &["A", "A", "B", "O", "Mvs", "I", "I", "A"],
    );
}

#[test]
fn test_utn_nnbsp_renders_mvs_token() {
    // UTN emits the `mvs` separator between the two words; EAC XIM11-41 wants no separator.
    assert_shape(
        &mgl("a b u nnbsp e j i"),
        &["A", "A", "B", "O", "Mvs", "A", "J", "I"],
    );
}

// ── Edge cases ──

#[test]
fn test_single_vowel() {
    assert_shape(&mgl("a"), &["A", "A"]);
}

#[test]
fn test_empty_string() {
    assert!(shaper().shape("").unwrap().is_empty());
}

#[test]
fn test_oron() {
    // oron (o r o n)
    assert_shape(&mgl("o r o n"), &["A", "O", "R", "O", "A"]);
}

#[test]
fn test_mori() {
    // mori (m o r i)
    assert_shape(&mgl("m o r i"), &["M", "O", "R", "I"]);
}

// ── Duplicate encodings unified in the public shape ──

/// Every pair `src/duplicates.rs` unifies, checked from the outside: the two spellings shape
/// alike, `same_shape` says so, and `normalize` gives them one canonical text.
const DUPLICATE_PAIRS: &[(&str, &str, &str)] = &[
    // (what the engine calls it, spelling A, spelling B)
    ("Dd:fina  = O A", "a r a d", "a r a u a"), // ᠠᠷᠠᠳ  / ᠠᠷᠠᠤᠠ
    ("Dd:medi  = O A", "o d b o", "a fvs1 o o a b o fvs1"), // ᠣᠳᠪᠣ / ᠠ᠋ᠣᠣᠠᠪᠣ᠋
    ("H:medi   = A A", "b a g sh i", "b a a a sh i"), // ᠪᠠᠭᠰᠢ / ᠪᠠᠠᠠᠰᠢ
    (
        "Hx:medi  = N N",
        "a r g a l",
        "a fvs1 a r n fvs1 n fvs1 a l",
    ), // ᠠᠷᠭᠠᠯ / ᠠ᠋ᠠᠷᠨ᠋ᠨ᠋ᠠᠯ
    ("Cr:init  = O O", "cr nirugu", "u fvs1 u nirugu"), // ᡂ᠊    / ᠤ᠋ᠤ᠊
    ("A:isol   = A Aa", "e", "e a fvs1"),       // ᠡ     / ᠡᠠ᠋
    ("Aa:fina  = A Aa", "b a", "b a a fvs1"),   // ᠪᠠ    / ᠪᠠᠠ᠋
    ("B2:fina  = O Aa", "nirugu b fvs1", "nirugu u a fvs1"), // ᠊ᠪ᠋ / ᠊ᠤᠠ᠋
    ("G:fina   = I Aa", "nirugu g", "nirugu i a fvs1"), // ᠊ᠭ    / ᠊ᠢᠠ᠋
];

#[test]
fn every_duplicate_pair_unifies() {
    let shaper = shaper();
    for (name, a, b) in DUPLICATE_PAIRS {
        let (a, b) = (mgl(a), mgl(b));
        assert_eq!(
            shape(&a),
            shape(&b),
            "{name}: shapes differ for {} / {}",
            common::hex(&a),
            common::hex(&b)
        );
        assert!(
            shaper.same_shape(&a, &b).unwrap(),
            "{name}: same_shape false"
        );
        assert_eq!(
            shaper.normalize(&a).unwrap(),
            shaper.normalize(&b).unwrap(),
            "{name}: two canonical texts"
        );
        // The engine still tells the two apart — that is what the conformance suites check.
        assert_ne!(
            shape_raw(&a),
            shape_raw(&b),
            "{name}: not a duplicate at all"
        );
    }
}

/// What the public shape actually is for each of the nine, and which forms are left alone.
#[test]
fn duplicates_are_unified_in_the_public_shape() {
    // Expanded: the single unit becomes the pair.
    assert_shape(&mgl("a r a d"), &["A", "A", "R", "A", "O", "A"]); // Dd:fina
    assert_shape(&mgl("o d b o"), &["A", "O", "O", "A", "B", "O"]); // Dd:medi
    assert_shape(&mgl("b a g sh i"), &["B", "A", "A", "A", "S", "I"]); // H:medi
    assert_shape(&mgl("a r g a l"), &["A", "A", "R", "N", "N", "A", "L"]); // Hx:medi
    assert_shape(&mgl("cr"), &["O", "O"]); // Cr:isol
    assert_shape(&mgl("cr nirugu"), &["O", "O", "Nirugu"]); // Cr:init
    assert_shape(&mgl("nirugu cr nirugu"), &["Nirugu", "O", "O", "Nirugu"]); // Cr:medi
    assert_shape(&mgl("nirugu cr"), &["Nirugu", "O", "O"]); // Cr:fina

    // Chain-tail expanded (E6–E9): all four tail duplicates also unify by expansion.
    assert_shape(&mgl("e"), &["A", "Aa"]); // E9 A:isol
    assert_shape(&mgl("e a fvs1"), &["A", "Aa"]);
    assert_shape(&mgl("b a"), &["B", "A", "Aa"]); // E8 <bowed>+Aa:fina
    assert_shape(&mgl("b a a fvs1"), &["B", "A", "Aa"]);
    assert_shape(&mgl("b zwj a fvs1"), &["B", "A", "Aa"]); // E8 through Zwj
    assert_shape(&mgl("nirugu b fvs1"), &["Nirugu", "O", "Aa"]); // E7 B2:fina
    assert_shape(&mgl("nirugu u a fvs1"), &["Nirugu", "O", "Aa"]);
    assert_shape(&mgl("nirugu g"), &["Nirugu", "I", "Aa"]); // E6 G:fina
    assert_shape(&mgl("nirugu i a fvs1"), &["Nirugu", "I", "Aa"]);
    // Lone Zwj+G / Zwj+B2 expand unconditionally; the now-redundant leading Zwj then drops.
    assert_shape(&mgl("zwj g"), &["I", "Aa"]);
    assert_shape(&mgl("zwj b fvs1"), &["O", "Aa"]);

    // Left alone: initial and final `H` / `Hx` are distinct ink, and so are the forms whose
    // position was never part of a verified pair.
    assert_shape(&mgl("h o d a"), &["H", "O", "D", "A"]); // H:init
    assert_shape(&mgl("a i g"), &["A", "A", "I", "I", "H"]); // H:fina
    assert_shape(&mgl("n g mvs a"), &["N", "Hx", "Mvs", "Aa"]); // Hx:fina, and `Aa:isol`
    assert_shape(&mgl("a"), &["A", "A"]); // a lone `A` chain is already canonical

    // `Dd` and `Cr` are duplicates in every position they have, so neither can ever reach a public
    // shape (the corpus-wide form of this is `no_public_shape_contains_a_duplicate_encoding` in
    // `tests/canonical_golden.rs`).
    for aliases in ["o d", "o d b o", "t a l mvs ue d", "a r a d", "d a d h u"] {
        let units = shape(&mgl(aliases));
        assert!(
            !units.iter().any(|unit| unit == "Dd"),
            "{aliases}: Dd leaked into the public shape {units:?}"
        );
        assert!(shape_raw(&mgl(aliases)).iter().any(|unit| unit == "Dd"));
    }
    for aliases in [
        "cr",
        "cr nirugu",
        "nirugu cr nirugu",
        "nirugu cr",
        "cr i cr",
    ] {
        let units = shape(&mgl(aliases));
        assert!(
            !units.iter().any(|unit| unit == "Cr"),
            "{aliases}: Cr leaked into the public shape {units:?}"
        );
        assert!(shape_raw(&mgl(aliases)).iter().any(|unit| unit == "Cr"));
    }
}

#[test]
fn aa_contraction_keeps_non_bowed_unit_and_repeated_teeth_distinct() {
    assert_shape(&mgl("n a a fvs1"), &["N", "A", "Aa"]);
    assert_shape(&mgl("b a a a fvs1"), &["B", "A", "A", "Aa"]);
    assert!(!shaper()
        .same_shape(&mgl("b a"), &mgl("b a a a fvs1"))
        .unwrap());
}

/// Dd expands to O A, but O is not a bowed written unit: the resulting A Aa must remain intact.
#[test]
fn expansion_does_not_license_a_non_bowed_unit_contraction() {
    assert_shape_raw(&mgl("t e d fvs2 e fvs1"), &["T", "A", "Dd", "Aa"]);
    assert_shape(&mgl("t e d fvs2 e fvs1"), &["T", "A", "O", "A", "Aa"]);
    // Nothing oscillates: re-encoding the public shape and reshaping it is a fixed point.
    let shaper = shaper();
    let units = shaper.shape(&mgl("t e d fvs2 e fvs1")).unwrap();
    let text = shaper.normalize_written_units(&units).unwrap();
    assert_eq!(shaper.shape(&text).unwrap(), units);
}

// ════════════════════════════════════════════════════════════════════════════════════════════
// TestSameShape — same_shape() correctly identifies visually identical encodings.
// ════════════════════════════════════════════════════════════════════════════════════════════

#[test]
fn test_sain_variants_equal() {
    let variants = [
        mgl("s a i n"),
        mgl("s e i n"),
        mgl("s n fvs2 i i n"),
        mgl("s a y fvs1 i n"),
        mgl("s a y fvs1 y fvs1 n"),
    ];
    for variant in &variants[1..] {
        assert!(
            shaper().same_shape(&variants[0], variant).unwrap(),
            "expected same shape: {:?} vs {variant:?}",
            variants[0]
        );
    }
}

#[test]
fn test_different_words_not_equal() {
    // sain (s a i n) vs naima (n a i fvs3 m a) — visually distinct words.
    let sain = mgl("s a i n");
    let naima = mgl("n a i fvs3 m a");
    assert!(!shaper().same_shape(&sain, &naima).unwrap());
}

#[test]
fn test_same_string_reflexive() {
    let sain = mgl("s a i n");
    assert!(shaper().same_shape(&sain, &sain).unwrap());
}

// ════════════════════════════════════════════════════════════════════════════════════════════
// TestNNBSP — tokenization/shape/chachlag subset. (The normalize-related tests, including the
// rest of TestNNBSP, are ported in tests/normalize.rs.)
// ════════════════════════════════════════════════════════════════════════════════════════════

#[test]
fn test_nnbsp_survives_tokenization() {
    // NNBSP between two Mongolian letters must not be dropped; it is normalized to MVS
    // (U+180E) during tokenization.
    let text = mgl("s a i n nnbsp a");
    let cps: Vec<u32> = details(&text).iter().map(|d| d.cp as u32).collect();
    assert!(
        cps.contains(&0x180E),
        "NNBSP must be normalized to MVS during tokenization"
    );
    assert!(
        !cps.contains(&0x202F),
        "NNBSP codepoint must not survive tokenization"
    );
}

#[test]
fn test_nnbsp_token_is_mvs_flag() {
    // NNBSP input must produce exactly one MVS token (cp == U+180E).
    let text = mgl("s nnbsp a");
    assert_eq!(
        details(&text).iter().filter(|d| d.cp == '\u{180E}').count(),
        1
    );
    // Python also asserts `is_mvs` on that token; the flag is not public here, but the behaviour
    // it drives is: the token shapes as the `Mvs` structural unit.
    assert_shape(&text, &["S", "Mvs", "Aa"]);
}

#[test]
fn test_nnbsp_same_shape_as_mvs() {
    // A word with NNBSP should shape identically to the same word with MVS.
    assert_eq!(shape(&mgl("s a i n mvs a")), shape(&mgl("s a i n nnbsp a")));
}

#[test]
fn test_nnbsp_chachlag_trigger() {
    // The suffix 'a' after NNBSP should get the chachlag condition, same as after MVS.
    let text = mgl("s a i n nnbsp a");
    let triggered = details(&text)
        .iter()
        .any(|d| d.alias == Some(Alias::A) && d.condition == Some(Condition::Chachlag));
    assert!(triggered, "NNBSP should trigger chachlag on following a/e");
}
