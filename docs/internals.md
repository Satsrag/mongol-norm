# How mongol-norm works

Background for contributors and porters. Users only need the [README](../README.md) and the
[written-unit reference](written-units.md).

> **Beta.** `shape` is considered stable. The `normalize` output (the `mng-canonical/7` policy
> described below) encodes by glyph shape, not the standard phonetic (nominal-character) spelling —
> e.g. ᠮᠣᠩᠭᠣᠯ (`MA+O+ANG+GA+O+LA`) → ᠮᠣᠠᠭ᠌ᠨ᠋ᠨ᠋ᠣᠯ (`MA+O+A+GA+FVS2+NA+FVS1+NA+FVS1+O+LA`) — and may change in a later release.

The normalizer implements a **lightweight Mongolian shaping engine** — equivalent to what HarfBuzz
does with a font file, but using only the rule data from
[UTN #57 v4](https://www.unicode.org/notes/tn57/tn57-4.html) and the
[mongfontbuilder](https://github.com/Kushim-Jiang/mongfontbuilder) project. No font files needed.

## Why encodings differ

The same visible Traditional Mongolian (Hudum) word can be typed as many Unicode sequences.
A and E look alike in medial and final position; O/U and OE/UE share written forms; Free
Variation Selectors (FVS) and joining controls (nirugu, ZWJ, ZWNJ) can produce the same
glyph in several ways. Public `shape` fingerprints that visible word; `normalize` maps each
shape to one Unicode string. Control-character filtering and the stored-key policy are in
the sections below.

## Shaping pipeline (UTN #57 v4 Mongolian-specific phase)

1. **Chachlag** — Chachlag forms for A/E after MVS (Mongolian Vowel Separator)
2. **Syllabic** — Consonant/vowel context: onset, devsger, marked, masculine/feminine harmony, dotless
3. **Particle** — MVS particle dictionary lookup for specific suffix words
4. **Devsger** — I after a vowel (vowel_devsger) gets double-tooth form: `I → I+I`
5. **Post-bowed** — Vowel forms change after bowed consonants (G, B, K, P, F)

## Control-character post-processing

After raw shaping, public shape (`Shaper::shape`, `Shaper::shape_detailed`, `FontShaper::shape`,
`canonical_units`, `canonical_positioned_units`, `trace.shape`) runs a clean three-step,
**single-pass** pipeline:

```text
Shaping:       raw ─► 1. expand (E1–E9) ─► 2. replace (R1–R4) ─► 3. canonical_controls
Normalization: shape ─► contract (C1–C5) ─► encode & verify (unchanged MNG.normalize.json)
```

First, `expand` (`src/duplicates.rs`) runs once over the raw written-unit sequence and applies all
nine pure 1→2 compound-unit expansion rules (`E1–E9`: `Dd`, `Cr`, medial `H`, medial `Hx`, final
`G`, all-position `B2`, `<bowed> [Zwj*] Aa:fina`, and standalone `A:isol`). Second, `replace`
(`src/replace.rs`) runs a 100% pure single-position `(unit, position)` match (`R1–R4`:
`B:isol → U`, `G:isol → I`, `Zr:isol/init/medi → Hr`, and `Zr:fina → Hr Zwj`) with zero `Zwj`
deletion logic. Third, `canonical_controls` (`src/controls.rs`) runs complete rounds: merge
consecutive identical `Zwj`, `Zwnj`, and `Mvs`; run the complete ZWJ filter
(`src/redundant_zwj.rs`); scan ZWNJs once from left to right (`src/redundant_zwnj.rs`); and
promote every surviving interior `Zwnj` immediately before a chain-final `Aa` (followed by
end-of-sequence, `Mvs`, or `Zwnj`) to `Mvs` (issue #79). Both joiner filters consult the single
shared positional + cross-unit visual equivalence lookup
`equivalent_unit(unit, from, to)` in `src/equivalence.rs` (the four symmetric same-unit tables
`INIT_MEDI`, `FINA_MEDI`, `ISOL_FINA`, `ISOL_INIT`, plus the two cross-unit classes
`CROSS_UNIT_CLASSES` for closed round bowl `(U:isol | U:fina | B:init | B:medi)` and right-open
bow `(I:isol | I:fina | G:init | G:medi)`). When dropping a ZWJ or ZWNJ preserves identical ink via
a cross-unit class, the adjacent unit is rewritten in place before removing the control. Repeat
until a complete round makes no change.
Each changing round either strictly reduces sequence length (deletions) or preserves length while
strictly reducing the count of `Zwnj` units (promotion to `Mvs`), so `(len, zwnj_count)` decreases
lexicographically and finite inputs terminate, with no post-control expansion or outer fixpoint loop
needed. Nirugu count and order are preserved.

Normalization alone calls `contract` (defined alongside `expand` in `src/duplicates.rs`, invoked
only from `src/normalize.rs`): right before table lookup, it applies the four chain-tail
contractions (`C1–C4`) and maps `Hr:isol`/`Hr:init` → `Zr` (`C5`) so `MNG.normalize.json` stays
compact and unchanged.

For each ZWNJ, first apply the **Z-Keep tooth-forming ligature guard**: skipping any adjacent
`Zwj*` on either side, if the right non-ZWJ unit is a chain-final `Aa` (followed by end-of-sequence,
`Mvs`, or `Zwnj`) and the effective left non-ZWJ unit — either already a bowed written unit
(`B P F G Gx K K2`) or rewriting into one via `CROSS_UNIT_CLASSES` (`U → B`, `I → G`) — is bowed,
keep the `Zwnj`. Removing that break would join `<bowed>` and `Aa:fina` into the font's forced
tooth-bearing ligature (growing a tooth from 0 teeth to 1). Otherwise, simulate removing only that
ZWNJ using the current sequence. MVS and ZWNJ break joining chains; ZWJ and Nirugu provide joining
context. Remove the break only when all affected letters retain their positions or pass
`equivalent_unit(unit, from, to)` (rewriting any cross-unit neighbor `U→B` or `I→G` before removing
the ZWNJ). An adjacent MVS supplies the same break, so that ZWNJ can be removed. Missing evidence
keeps the ZWNJ. A sequence consisting only of `[Zwj]` or `[Zwnj]` keeps that representative.

Earlier kept breaks are retried in the next round. For example,
`N+Zwnj+P+Zwnj+I` becomes `N+Zwnj+P+I` in the first ZWNJ scan, then `N+P+I` in the next.
Likewise `Mvs+Zwnj+Mvs` becomes `Mvs+Mvs`, and only the next round merges the MVS run.
The positioned-unit API validates the original records before inserting implicit ZWJs
and applying the shared policy. Raw shaping (`shape_raw`, `shape_detailed_raw`) and
`trace.written_by_token` retain their pre-canonicalization semantics, while `shape_detailed`
runs the same single-pass pipeline with source token indices so its `written` units align exactly
with `shape` (keeping `position` / `fvs` / `condition` from the UTN #57 rule input state).

## Redundant ZWJ

UTN #57 v4 treats ZWJ (U+200D) purely as a cursive joining control: it forces its neighbours into
their joined (`init` / `medi` / `fina`) forms. (v1/v2 also used a mid-word ZWJ as a *word root
delimiter* that changed the following vowel; v3 withdrew that, and so did the reference font.)
Where the neighbours already join, or where the joined form is the same ink as the unjoined one,
the ZWJ is invisible — yet kept as a `Zwj` token it broke "same shape ⟹ same `normalize`" (`ᠯᠢᠡ᠋`
`[l, i, e, fvs1]` is `L I Aa`, `ᠯᠢ‍ᠡ᠋` `[l, i, zwj, e, fvs1]` was `L I Zwj Aa`, and `ᠪ‍ᠠ᠋`
`[b, zwj, a, fvs1]` was `B Zwj Aa` instead of `B A Aa`). Issue #33 has the full study.

`shape` therefore drops every ZWJ that changes no glyph. The filter (`src/redundant_zwj.rs`) runs
inside Step 3 (`canonical_controls`) after `expand` (E1–E9) and `replace` (R1–R4), consulting
`equivalent_unit` in `src/equivalence.rs` —
for example, E8 expands `ᠪ‍ᠠ᠋` `[b, zwj, a, fvs1]` (`B Zwj Aa`) to `B Zwj A Aa` and the filter then
drops the interior `Zwj` to give `B A Aa`, while `‍ᠭ` `[zwj, g]` (`Zwj G`) expands to `Zwj I Aa`
and drops its now-redundant leading `Zwj` to give `I Aa`, and `ᠠᠪ‍` (`A A B Zwj`) / `ᠠᠭ᠌‍`
(`A A G Zwj`) drop their trailing `Zwj` while rewriting `B:medi → U:fina` / `G:medi → I:fina` — and it is
the same function for `shape`, `shape_detailed`, `trace.shape`, `canonical_units`,
`FontShaper::shape`, and `normalize_written_units`, so `[L, I, Zwj, Aa]` and the
text `ᠯᠢ‍ᠡ᠋` `[l, i, zwj, e, fvs1]` are one contract. `shape_raw`, `shape_detailed_raw` and the trace tokens keep every
ZWJ of the input; `shape_detailed` keeps every token record (with its UTN #57 `position` / `fvs` /
`condition`) and sets `written` to `["Zwj"]` for surviving joiners and `[]` for dropped or
merged ones. Everything below is about written units: a *letter unit* is any written unit
other than the structural `Mvs`, `Nirugu`, `Zwj` and `Zwnj` (`WrittenUnit::is_structural`), and `U` names
one such unit.

| ZWJ context | public shape |
|---|---|
| `Zwj Zwj` | one copy (then judged like a single one) |
| next to a `Nirugu`, either side | dropped — the nirugu already joins |
| between two letter units (segment interior) | dropped |
| segment-initial (word start or directly after an `Mvs` or `Zwnj`) before `U` + more letters (`U:medi` → `U:init`) | dropped for `B C Ch D F G Gx Hr I K K2 O P R Rh S Sh T W Y Z` |
| segment-initial before a lone `U` (`U:fina` → `U:isol`) | dropped for `Aa I U` |
| segment-final (word end or directly before an `Mvs` or `Zwnj`) after letters + `U` (`U:medi` → `U:fina`) | dropped for `O` (plus cross-unit `B:medi → U:fina`, `G:medi → I:fina`) |
| segment-final after a lone `U` (`U:init` → `U:isol`) | dropped for `C Ch D F Gx H Hr Hx K K2 L M N P R Rh S Sh T W Y Z` (plus cross-unit `B:init → U:isol`, `G:init → I:isol`) |
| no letter unit on either side (`Zwj Mvs…`, `…Mvs Zwj`, `Mvs Zwj Mvs`, and the `Zwnj` equivalents) | dropped — it has nothing to join |
| a lone `Zwj` | kept (it is the whole shape) |

The four edge lists are the maintainer's reviewed equivalence classes for Hudum, selected on #33
from an ink comparison of every unit on the reference font (mongfontbuilder `hudum.otf`): each
candidate pair was encoded with `normalize_written_units`, rendered with HarfBuzz and compared
outline against outline. Most listed pairs are identical ink (`B:init`/`B:medi`, `F`, `G`, `K`,
`P`, …, or differ by a hairline stub: `D`, `R`, `W`, `Y`); a few are explicitly accepted
near-equivalents (`S`, `Sh`, `C`, `Ch`, `Z` word-initially; the whole word-final-alone list, where
a consonant's isolated form *is* its initial unit). `A`, `N`, `L`, `M`, `H` and `Hx` differ
visibly between `init` and `medi` (crown, tooth count) and keep their word-initial ZWJ; every
ordinary unit grows a tail at the end of a word and keeps its word-final ZWJ after another
letter. "Lone" means the unit is the only letter of its segment — nothing, an `Mvs`, or a `Zwnj`
on the far side; segments are split at MVS and ZWNJ exactly as the position assignment splits them.

An MVS is a segment edge on both sides, and both sides behave like the word edge. The font gives
the letter before an MVS its `fina` (or `isol`) form, so `ᠠᠣ‍᠎ᠠ` `[a, o, zwj, mvs, a]` vs
`ᠠᠣ᠋᠎ᠠ` `[a, o, fvs1, mvs, a]` is the very `O:medi`/`O:fina` pair of the word-final row and the
same lists decide it (`ᠪ‍᠎ᠠ` `[b, zwj, mvs, a]` = `ᠪ᠎ᠠ` `[b, mvs, a]`, `ᠠᠯ‍᠎ᠠ`
`[a, l, zwj, mvs, a]` keeps its `Zwj`). The letter after an MVS takes its `init` (or `isol`) form,
and on the reference font every after-MVS pair has exactly the letter glyphs of its word-initial
twin. The only extra difference is the MVS itself: followed by a joiner it is drawn as the font's
dashed "MVS" placeholder box (an MVS no rule handles), otherwise as a plain gap. The box is not text
ink, so the word-initial lists decide: `ᠠ᠎‍ᠶᠢᠨ` `[a, mvs, zwj, y, i, n]` = `ᠠ᠎ᠶ᠌ᠢᠨ`
`[a, mvs, y, fvs2, i, n]` (`Y:medi` ≡ `Y:init`), while `ᠲᠠᠯ᠎‍ᠠ` `[t, a, l, mvs, zwj, a]` keeps its
`Zwj` (`A:fina` is not the suffix `a`). A ZWJ whose only neighbours are MVS, ZWNJ,
or the word boundary joins nothing at all: on the reference font every such pair renders the
same glyphs at the same positions, MVS included, so it is dropped like the other structural
cases.

The pass is a fixed point of left-to-right single removals: `Zwj B Zwj` first loses the leading
joiner (`B:medi` ≡ `B:init`), then — now a lone `B:init` — the trailing one with cross-unit rewrite
(`B:init` ≡ `U:isol`), yielding `U`.
Applying it to its own output changes nothing, which is what `normalize`'s verification
(`shape(candidate) == target`) relies on. The positioned written-unit API inserts its implicit
ZWJs by position and then folds them the same way, so `[B:medi]` encodes as `U` (`ᠤ᠋`), while
`[N:medi]` keeps both joiners. A `Zwnj` (below) is a segment edge for every rule in the table,
exactly like an `Mvs`.

## ZWNJ: an in-word joining break

A ZWNJ (U+200C) is a word character (issue #34). It breaks the cursive chain — the position
assignment splits segments at it as it does at an MVS, so the letter before it is written `fina`
(or `isol`) and the letter after it `init` (or `isol`) — and that is *all* it does to the
rendering: following the reference font (mongfontbuilder `hudum.otf`,
[Kushim-Jiang/mongolian#58](https://github.com/Kushim-Jiang/mongolian/issues/58)), phase III
substitutes the ZWNJ to an ignored glyph before any rule runs, and every rule lookup skips
ignored glyphs. The engine mirrors that: the context walks of vowel harmony, the gender markers,
chachlag, dotless g and the particle lookup look through a ZWNJ the way they look through a
nirugu (`Token::is_transparent`), while an MVS keeps blocking them. `ᠨᠦ‌ᠬ᠊` `[n, ue, zwnj, h, nirugu]`
is `N Ue Zwnj G Nirugu`: the `ue` is final and the `h` initial, yet the `h` is the
feminine `G` the vowel across the break asks for — the font's `u182C.G.init`.

Where the font keys a lookup on joining positions, the ZWNJ changes the answer through the
positions it changed, not through the glyph:

- the forward gender markers (`iii.py` preprocessing A/B, D/E) move only onto `medi`/`fina`
  glyphs, so they cross a break only when a joiner follows it; the backward chain (G–K) runs
  through letters of every position and skips the break, but needs the marker G hands only to
  `init`/`medi`/`fina` glyphs;
- an `init`/`isol` g/h after a vowel (possible only through a break) has no `masculine_devsger`
  variant and falls through to the "initial g/h before a consonant → feminine" rule;
- a particle pattern names every letter's position, so a particle follows the joining chain: it
  ends where a break ends the chain (`MVS i` + ZWNJ + `n` is the particle `I`), starts where one
  starts it (`a r nirugu` + ZWNJ + `ue ue`), and runs on where two ZWJs join across the break
  (`u` + ZWJ ZWNJ ZWJ + `u` is the particle `u u`);
- the vowel-devsger and `sh` dotless classes are `init`/`medi` vowels and `medi`/`fina` `i`,
  which a letter across a break is not;
- post_bowed reads a final or isolated consonant (one before a break) in the form it has before
  its FVS applies, since the font applies an FVS last: `a b` FVS1 + ZWNJ ZWJ + `e` takes
  post_bowed after the `B` that becomes `B2`, while an isolated g/h, which takes no gender, is the
  unbowed `Hx`/`H` whatever its FVS selects. GB's resets follow the font too: FVS1/FVS3 on a g/h
  at any position, FVS2/FVS4 before o/u only on a joined one;
- the lookups that need an MVS right beside a letter (chachlag, the chachlag onset, the dotless
  g, the MASC marker's `fina + MVS + a`) look through a run of ZWJ, nirugu and ZWNJ that holds a
  ZWNJ, and leave the rest to the letter's position: `a n` MVS ZWJ ZWNJ `a` has the chachlag
  onset, `a n` MVS ZWNJ ZWJ `a` does not (its `a` is final).

Each of these is written so that a word without a ZWNJ takes exactly the path it took before.

An FVS after a ZWNJ stays with the ZWNJ, as one after a joiner stays with the joiner: it selects
no variant, but the font's FVS-reading lookups skip the ZWNJ and read it as an FVS after the
letter before the break. So GB.A resets a `marked` o/u/ö/ü there (`t o` + ZWNJ + FVS3 is
`T U Zwnj`, like `t o` + FVS3), the initial d before that vowel loses its `marked` form (`d e` +
ZWNJ + FVS3 is `T A Zwnj`), after the isolated a/e that follows an MVS it postpones the chachlag
onset of the consonant before the MVS (`a j` NNBSP `a` + ZWNJ + FVS4 keeps `J`), and a particle
ends unmatched (`MVS ue` + ZWNJ + FVS3 is `Mvs A Ue Zwnj`). The `Zwnj` is a segment edge for the
ZWJ rules. The shared control pass removes a ZWNJ under the reviewed positional and cross-unit
equivalences (`src/equivalence.rs`, rewriting `U→B` and `I→G` when dropping ZWNJ), protects any
break between `<bowed>` (or `U`/`I` rewriting to `B`/`G`) and a chain-final `[Zwj*] Aa` under the
Z-Keep ligature guard so removing it never triggers the forced tooth-bearing bowed ligature, and
then promotes every surviving interior `Zwnj` immediately before a chain-final `Aa` (whether kept
by Z-Keep or by positional non-equivalence) to `Mvs` (issue #79): `ᠫ‌ᠠ᠌` (`P Zwnj Aa`) → `P Mvs Aa`,
`ᠪ‌ᠠ᠌` / `ᠤ᠋‌ᠠ᠌` (`U Zwnj Aa`) → `U Mvs Aa`, `A B Zwj Zwnj Aa` → `A U Mvs Aa`, `ᠲᠠᠯ‌ᠠ᠌` →
`T A L Mvs Aa`, and `ᠯᠢ‌ᠡ᠋` (`L I Zwnj Aa`) → `L I Mvs Aa` (while `ᠯᠢᠡ᠋` `[l, i, e, fvs1]` is
`L I Aa` and encodes to `ᠯᠭ᠌` `[l, g, fvs2]`). Standalone `[Zwnj, Aa]` still drops the leading
`Zwnj` → `[Aa]` (distinct from `[Mvs, Aa]`), and non-chain-final `Aa` stays untouched.
`shape_raw`, `shape_detailed_raw` and the trace tokens keep every ZWNJ; `shape_detailed` keeps
every token record and sets `written` to `["Zwnj"]` for surviving breaks, `["Mvs"]` for ZWNJs
promoted before chain-final `Aa`, and `[]` for dropped or merged ones.

## Duplicate encodings

`shape` promises to be a fingerprint of the *visible* word — "same shape ⟹ same `normalize`" is
this crate's whole reason to exist. Nine written units break that promise: they render as exactly
the same ink as a sequence of other units, so two spellings of one word shaped differently.

Shaping runs pure 1→2 compound-unit expansion `expand` (E1–E9, `src/duplicates.rs`) and pure
single-position cross-unit replacement `replace` (R1–R4, `src/replace.rs`), followed by control
canonicalization `canonical_controls` (`src/controls.rs`, consulting `src/equivalence.rs`).
See [`written-units.md`](written-units.md) for the complete catalog of which `WrittenUnit` variants
can and cannot appear in `shape()`.

### Step 1: `expand` (E1–E9, `src/duplicates.rs`)

| Rule | Source | Rewrites to | Condition | Witness pair |
|---|---|---|---|---|
| E1 | `Dd:medi` | `O:medi A:medi` | Always (`Dd` only occurs at `medi` / `fina`) | `ᠣᠳᠪᠣ` / `ᠠ᠋ᠣᠣᠠᠪᠣ᠋` `[a, fvs1, o, o, a, b, o, fvs1]` |
| E2 | `Dd:fina` | `O:medi A:fina` | Always | `ᠠᠷᠠᠳ` / `ᠠᠷᠠᠤᠠ` |
| E3 | `H:medi`  | `A:medi A:medi` | `medi` only; keep `H:init` and `H:fina` | `ᠪᠠᠭᠰᠢ` / `ᠪᠠᠠᠠᠰᠢ` |
| E4 | `Hx:medi` | `N:medi N:medi` | `medi` only; keep `Hx:init` and `Hx:fina` | `ᠠᠷᠭᠠᠯ` / `ᠠ᠋ᠠᠷᠨ᠋ᠨ᠋ᠠᠯ` `[a, fvs1, a, r, n, fvs1, n, fvs1, a, l]` |
| E5 | `Cr`      | `O O`           | All positions (`isol` / `init` / `medi` / `fina`) | `ᡂ᠊` `[cr, nirugu]` / `ᠤ᠋ᠤ᠊` `[u, fvs1, u, nirugu]` |
| E6 | `G:fina`  | `I Aa`          | Unconditional for all `fina` (including lone `Zwj+G` → `I Aa`) | `ᠯᠭ᠌` `[l, g, fvs2]` / `ᠯᠢᠡ᠋` `[l, i, e, fvs1]`, `‍ᠭ` `[zwj, g]` / `ᠢ᠋ᠠ᠋` `[i, fvs1, a, fvs1]` |
| E7 | `B2`      | `O Aa`          | All positions (including lone `Zwj+B2` → `O Aa`) | `᠊ᠪ᠋` `[nirugu, b, fvs1]` / `᠊ᠤᠠ᠋` `[nirugu, u, a, fvs1]`, `‍ᠪ᠋` `[zwj, b, fvs1]` / `ᠤ᠋ᠠ᠋` `[u, fvs1, a, fvs1]` |
| E8 | `<bowed> [Zwj*] Aa:fina` | `<bowed> [Zwj*] A Aa` | Chain-final `Aa` (`pad_right == 0`), preceded by `<bowed>` directly in the same chain or across `Zwj+` only (never crossing `Nirugu`/`Mvs`/`Zwnj`) | `ᠪᠠ` / `ᠪᠠᠠ᠋` `[b, a, a, fvs1]` / `ᠪ‍ᠠ᠋` `[b, zwj, a, fvs1]` |
| E9 | `A:isol`  | `A Aa`          | Standalone `A` with no adjacent joiner (`pad_left == 0 && pad_right == 0`) | `ᠡ` / `ᠡᠠ᠋` `[e, a, fvs1]` |

### Step 2: pure single-position `replace` (R1–R4, `src/replace.rs`)

Because Step 3 (`canonical_controls`) handles cross-unit ZWJ/ZWNJ drops directly via
`equivalent_unit` (`B:init → U:isol`, `B:medi → U:fina`, `G:init → I:isol`, `G:medi → I:fina`),
`replace` is a pure single-position `(unit, position)` rewrite with zero `Zwj` deletion:

| Rule | Source | Rewrites to | Condition | Witness pair |
|---|---|---|---|---|
| R1 | `B:isol` | `U` | Isolated `B` (Step 3 also folds `B+Zwj` / `Zwj+B+Zwj` → `U` and `A+B+Zwj` → `A+U`; keeps tailed `[Zwj+ B]` and joined `B:init`/`B:medi`) | `ᠪ` / `ᠪ‍` / `‍ᠪ‍` / `ᠤ᠋` `[u, fvs1]` |
| R2 | `G:isol` | `I` | Isolated `G` (Step 3 also folds `G+Zwj` / `Zwj+G+Zwj` → `I` and `A+G+Zwj` → `A+I`; `[Zwj+ G]` already expanded via E6; keeps joined `G:init`/`G:medi`) | `ᠭ᠌` `[g, fvs2]` / `ᠬ᠌` `[h, fvs2]` / `ᠢ᠋` `[i, fvs1]` |
| R3 | `Zr` at `isol` / `init` / `medi` | `Hr` | All non-final positions; `Hr` is a full 4-position canonical unit (`isol`/`init`/`medi` = short hook, `fina` = long curved tail) | `ᡁ` / `‍ᠾ‍`, `ᡁᠠ` / `‍ᠾᠠ`, `ᠠᡁᠠ` / `ᠠᠾᠠ` |
| R4 | `Zr` at `fina` | `Hr Zwj` | Final position (after a letter, `Nirugu`, or leading `Zwj`); keeps medial short hook distinct from long-tailed `Hr:fina`, and Step 3 folds lone `Zwj Hr Zwj` → `Hr` | `ᠠᡁ` / `ᠠᠾ‍`, `᠊ᡁ` / `᠊ᠾ‍`, `‍ᡁ` / `ᡁ` |

### `contract` (C1–C5, called only by normalization)

Before table lookup in `normalize`, the four chain-final expansions are contracted back to their
short canonical table forms (`pad_right == 0` only) and `Hr:isol`/`Hr:init` maps to `Zr`:

| Rule | Source | Contracts to | Condition |
|---|---|---|---|
| C1 | `A + Aa` | `A:isol` | Entire chain is `A+Aa`, no adjacent joiner (`pad_left == 0 && pad_right == 0`) |
| C2 | `<bowed> + A + Aa` | `<bowed> + Aa:fina` | Preceded immediately in the same chain by `<bowed>`, `pad_right == 0` |
| C3 | `O + Aa` | `B2:fina` (or `Zwj + B2` if standalone) | Chain tail (`pad_right == 0`) |
| C4 | `I + Aa` | `G:fina` (or `Zwj + G` if standalone) | Chain tail (`pad_right == 0`) |
| C5 | `Hr:isol` / `Hr:init` | `Zr` | Chain-initial `Hr` (`pad_left == 0`) encodes via `MNG.normalize.json`'s `Zr` (`ᡁ`) entry |

Position is part of every rule, and it is the *chain* position `normalize` already uses — slots
between structural units, with a nirugu or ZWJ neighbour padding the chain the way it pads the
rendering. Because `expand` runs *before* `canonical_controls`, `G:fina` and `B2` need no special
exemption for lone `Zwj+G` or `Zwj+B2`: `Zwj+G` expands to `Zwj+I+Aa`, and the subsequent ZWJ pass
drops the now-redundant leading `Zwj` (`I` is in `INIT_MEDI`) to yield `I Aa` — matching
`hudum.otf`'s ink for `‍ᠭ` `[zwj, g]`, `‍ᠢᠠ᠋` `[zwj, i, a, fvs1]`, and `ᠢ᠋ᠠ᠋` `[i, fvs1, a, fvs1]`.
Likewise `Zwj+B2` expands to `Zwj+O+Aa` and drops `Zwj` (`O` is in `INIT_MEDI`) to yield
`O Aa` — matching `‍ᠪ᠋` `[zwj, b, fvs1]`, `‍ᠤᠠ᠋` `[zwj, u, a, fvs1]`, and `ᠤ᠋ᠠ᠋` `[u, fvs1, a, fvs1]`. In
normalization, C3 and C4 contract every chain-final `O Aa` / `I Aa` (`pad_right == 0`) to `B2:fina`
/ `G:fina` — prepending `Zwj` (`[Zwj, B2]` / `[Zwj, G]`) when the 2-unit chain has no left joiner
(`chain.len() == 2 && pad_left == 0`) — so standalone and joined tails alike normalize uniformly to
the standard `‍ᠪ᠋` `[zwj, b, fvs1]` / `‍ᠭ᠌` `[zwj, g, fvs2]` suffix spellings instead
of switching to the uncommon `ᠤ᠋ᠠ᠋` `[u, fvs1, a, fvs1]` / `ᠢ᠋ᠠ᠋` `[i, fvs1, a, fvs1]` forms. Forms outside a verified rule are left alone —
initial and final `H`/`Hx`, joined `G:init`/`G:medi`, joined `B:init`/`B:medi`/`B:fina`, lone `Zwj+Hr` (`Hr:fina`), and `A` with an adjacent joiner stay
unchanged.

**Terminology.** UTN #57 uses **bowed written units** (圆头书写单位) and names the corresponding lookup **Post-bowed**; see [UTN #57 revision 4](https://www.unicode.org/notes/tn57/utn57-mong-4.pdf).

**Context.** The complete Hudum bowed written unit set is **B, P, F, G, Gx, K, K2**, not every consonant.
Sources: the [Hudum written-unit ligated variants](https://mongfontbuilder.pages.dev/hudum/),
[required ligatures](https://github.com/Kushim-Jiang/mongfontbuilder/blob/7d5fc1cdaf8210f675c16699a8eaeb71aa1e80ca/data/ligatures.ts)
(`BAa`, `PAa`, `FAa`, `GAa`, `GxAa`, `KAa`, `K2Aa`), and `src/rules.rs`'s post-bowed classes.
`Aa:fina` carries a tooth immediately after a bowed written unit (including across an invisible
intervening `Zwj+`, which the ZWJ pass removes) and no tooth elsewhere. Thus `B Aa → B A Aa` and
`B Zwj Aa → B A Aa` (E8), and `B A Aa → B Aa` (C2), while `N A Aa`, `A A Aa`, and `B A A Aa` stay
unchanged in both directions. `Nirugu`, `Mvs`, and `Zwnj` never let E8 cross them (and the Z-Keep
guard keeps `Zwnj` in `<bowed> [Zwj*] Zwnj [Zwj*] Aa:fina` so unligated 0-tooth `P Zwnj Aa` never
collapses into 1-tooth `P A Aa`, while lone `B Zwnj Aa` unifies to `U Zwnj Aa` via R1).

**Single-pass invariants (no outer loop needed).**
For every written-unit sequence `u`, let `s = canonical_units(u) = canonical_controls(replace(expand(u)))`:
1. **Strict idempotence:** `canonical_units(s) == s`.
2. **Control completeness:** `canonical_controls(s) == s`.
3. **Expansion & replacement completeness:** `expand(s) == s`, `replace(s) == s`, and `s` never
   retains any expandable/replaceable unit (`Dd`, `Cr`, `B2`, `Zr`, `H:medi`, `Hx:medi`, `G:fina`,
   `A:isol`, `<bowed> [Zwj*] Aa:fina`, or lone `B`/`G`).
4. **Contraction round-trip:** `canonical_units(contract(s)) == s` (so `contract` in
   `normalize.rs` is an exact left-inverse of `canonical_units` on canonical shapes).

All four invariants are verified exhaustively in `src/duplicates.rs` over the
24-unit alphabet (all bowed units, expansion targets, `Hr`/`Zr`, and structural controls including
`Zwnj`) through length four (**346,201 inputs**), plus length five over the 11-unit tail-interaction
alphabet (**161,051 inputs**). Corpus written-unit re-encoding also reshapes to itself.

Expansion never manufactures a bowed context: `ᠲᠡᠳ᠌ᠡ᠋` `[t, e, d, fvs2, e, fvs1]` (`T A Dd Aa`) expands to `T A O A Aa`
(since `O` is not bowed, neither E8 nor C2 fires), and `B H Aa` expands to `B A A Aa`. Both
interactions are regression-tested.

Everything user-facing in shaping (`shape`, `shape_str`, `same_shape`, `shape_detailed`,
`canonical_units`, `canonical_positioned_units`, `trace.shape`, `FontShaper::shape`) sees the
expanded sequence; the shaping call sites (`shaper.rs`, `controls.rs`, `font.rs`) never invoke
`contract`, which is called exclusively by `normalize.rs`. `normalize_written_units` still accepts
both expanded and raw/pre-v0.5.0 contracted sequences as input, applies `canonical_units` then
`contract`, and produces the exact same canonical Unicode text. `ᠠᠷᠠᠳ` and `ᠠᠷᠠᠤᠠ` are one visible
word, and now one shape and one canonical text; `ᠪᠠ`, `ᠪᠠᠠ᠋` `[b, a, a, fvs1]`, and `ᠪ‍ᠠ᠋`
`[b, zwj, a, fvs1]` all shape to `B A Aa` and normalize to `ᠪᠠ᠋` `[b, a, fvs1]`, while `ᠫ‌ᠠ᠌`
`[p, zwnj, a, fvs2]` keeps its tooth-preventing break as `P Zwnj Aa` (and lone `ᠪ‌ᠠ᠌`
`[b, zwnj, a, fvs2]` unifies to `U Zwnj Aa` via R1).

UTN #57 and GB/T 25914-2023 keep all nine as distinct written units — their EAC vectors spell
ᠠᠷᠭᠠᠯ as `A A R Hx A L` — and the engine still produces them. The standard's own sequence stays
reachable through `Shaper::shape_raw` (Python: `MongolianShaper._shape_raw`), which is what the
conformance suites compare against, and per token through `Shaper::shape_detailed_raw` (Python:
`MongolianShaper._shape_detailed_raw`), which `python/scripts/gen_normalize_table.py` uses to probe
raw per-letter UTN #57 resolution. Both are **not part of the public contract**: they are
`#[doc(hidden)]` and may change without a major bump.

Because `shape` unifies duplicates and cross-unit visual equivalences via `expand` (E1–E9) and
`replace` (R1–R4) without merging two letters, `shape_detailed` runs the exact same
`expand → replace → canonical_controls` pipeline
while tagging each unit with its originating token index: expanded units stay on their originating
token, kept structural controls emit single-element `[Mvs]` / `[Nirugu]` / `[Zwj]` / `[Zwnj]`
(merging `Mvs+` / `Zwj+` / `Zwnj+` retains the first token and sets subsequent duplicates to `[]`;
`Nirugu` never merges), and dropped controls get `[]`. Concatenating `written` across
`shape_detailed` therefore equals `shape` on every valid input (and symmetrically, concatenating
`written` across `shape_detailed_raw` equals `shape_raw`), while `position` / `fvs` / `condition`
continue to record the UTN #57 rule-pipeline input/variant state. `trace`'s `written_by_token`
keeps its original raw UTN #57 debugging semantics (empty `[]` for structural tokens) for
`mng-phase-trace-v1.json`, while `trace`'s `shape` field is the public, unified sequence.

## Normalization strategy

Within the normalization table's supported written-unit domain, `normalize` is a **pure function of
shape**: any two encodings that shape identically produce the same Unicode output, and the output
round-trips — `shape(normalize(x)) == shape(x)`. It is also **prefix-stable**. When these goals
conflict the priority is **round-trip > prefix-stable > shortest**.

Per word:

1. **Read the target shape from the whole input and contract for encoding.** Resolve raw written units, apply the two-stage single-pass shaping pipeline (`expand` → `canonical_controls`), then contract the four chain-tail pairs (`contract`, C1–C4) at the normalization entry so table lookup sees the compact form (`norm_shape`). Surviving controls appear as `Mvs` / `Nirugu` / `Zwnj` / `Zwj`. Context rules may look through ZWNJ while reading the raw target.
2. **Split the contracted target at the remaining `Zwnj` units.** Encode each segment independently: encoding receives no context from across ZWNJ. This splits already-resolved canonical units, not the original Unicode text. A single `[Zwnj]` retains its empty segments and encodes as U+200C.
3. **Encode each segment's chains.** Split at its remaining structural tokens (`Mvs`, `Nirugu`, `Zwj`), which are copied through unchanged. Encode chains right-to-left, checking them against the context within this segment:
   1. **partition + table lookup** — the primary path. At each position take the single unit if the table has it (preferred — clean output), else the longest available multi-unit entry, and look up `(position, written-unit) → (letter, FVS)` in an FVS-pinned table. Each value renders its unit **regardless of neighbours**, so the result is a deterministic, O(N), prefix-stable function of the shape.
   2. **velar-feminine refinement** — a `G`/`Gx` velar's forward-coupled vowel (`a`/`o`/`u`) is swapped to its feminine partner (`e`/`oe`/`ue`) for clean output.
   3. **verify** — reshape the candidate via `norm_shape` in its segment context; accept only if it equals the contracted target chain shape.
   4. **no search fallback** — the table is total over the corpus (with FVS-first selection there are no gap chains left). If an out-of-corpus shape ever misses the table, normalization fails closed with the input and the uncovered public `shape` written-unit sequence. Callers may explicitly ask for the lenient variant to return the input unchanged (round-trip preserved, never a mis-encoding). A letter next to a joiner simply looks its unit up at the shifted (joined) position.
4. **Verify and rejoin the ZWNJ segments.** Each encoded segment must independently reshape (`norm_shape`) to exactly its contracted target segment. Reinsert one U+200C per `Zwnj`, then verify the complete result against the whole contracted target (which, by the contraction round-trip invariant `canonical_units(contract(s)) == s`, is equivalent to `shape(canonical) == shape(input)`). If either check fails, strict normalization reports a fallback, lenient normalization returns the complete original word, and the unit API reports no canonical encoding.

**MVS suffix encoding** works from the suffix's already-parsed written units: encode them
standalone, reattach MVS, and verify in context. For example, `mvs y i n` shapes to
`Mvs I I A`; the suffix is encoded from `I I A` and still displays as `I I A` without MVS.
The isolate-`I` → `i+FVS1` spelling is pinned in the table itself. ZWNJ segmentation uses the
same principle of independently encoding the resolved shape.

**MVS chachlag encoding** is a separate rule: `Aa` directly after MVS is encoded as bare `a`
when that preserves the complete target, and as the table's isol-`Aa` spelling `a+FVS2`
when bare `a` would rewrite a J/W (including one across ZWNJ) into I/U. Ordinary chachlag
keeps the narrow MVS gap; J/W keeps the explicit FVS2 spelling. The existing MVS suffix and
chachlag rules remain inside each ZWNJ segment.

**Prefix-stability** means: if word *A* = word *B* + a suffix and their shapes share a prefix, the
shared region encodes identically except the single boundary unit whose position changes (final in
*B* → medial in *A*). The per-unit table delivers this for free — each unit's encoding depends only
on its own position, never on its neighbours.

**How the table is built** (the *selection method*): offline, a **context-independence battery**
fills each `(position, written-unit)` slot with the `(letter, FVS)` that renders *exactly* that unit
in *every* probed neighbour context (the probes include a bowed consonant, so post-bowed effects
can't hide). Candidate order is **letter-major, FVS-first within the letter** — an FVS exists
precisely to pin a form against context, so the pinned variant of the right letter always beats its
context-sensitive bare form. The result is exported as JSON; the battery lives in
`python/scripts/gen_normalize_table.py`.

> Note: supported output is **FVS-pinned**, not bare — each unit carries the selector that fixes its
> form independent of context. This is what makes "same shape ⟹ same Unicode" and prefix-stability
> hold inside the table's domain.

The exact canonical selection policy is frozen as **`mng-canonical/7`**. It is available as
`Shaper::canonical_version` (Python: `shaper.canonical_version`) and embedded in
`MNG.normalize.json`. Applications that persist normalized search/index keys should store this
version alongside them and rebuild those keys if a future release changes it.

**`mng-canonical/7` preserves borrowed positional glyph outlines (emitting virtual edge `Zwj`
padding before `expand(E1–E9) → replace(R1–R4) → canonical_controls` whenever a glyph's visual
`form` joins on a side where its `joining` slot does not) and adds cross-unit visual equivalence
unifications (`B:isol/init/medi ↔ U:isol/fina`, `G:isol/init/medi ↔ I:isol/fina`, and all `Zr → Hr` / `Hr Zwj`):**
- Isolated `ᠨ᠋` (`[n, fvs1]`, `u1828.A.init._isol`) preserves `A:init` as `A Zwj` (`"ᠠ᠋‍"`
  `[a, fvs1, zwj]`) instead of expanding through `A:isol` to tailed `A Aa`.
- Isolated `ᠵ` (`[j]`, `u1835.I.init._isol`) and `ᠶ᠋` (`[y, fvs1]`, `u1836.I.init._isol`)
  preserve `I:init` as `I Zwj` (`"ᠢ᠋‍"` `[i, fvs1, zwj]`) instead of collapsing to `I:isol`
  (`"ᠢ᠋"` `[i, fvs1]`, which remains the form of `ᠵ᠋` `[j, fvs1]` / `u1835.I.isol` and `ᠢ᠋`).
- Word-initial `ᠩ` (`u1829.AG.medi._init`) preserves medial `A:medi G:medi` as leading `Zwj`
  (`"ᠩᠠ"` → `Zwj A G A` → `"‍ᠠᠭ᠌ᠡ᠌"`), while isolated `ᠩ` (`u1829.AG.medi._isol`) starts as
  `[Zwj, A, G, Zwj]` and drops its trailing `Zwj` cross-unit (`G:medi → I:fina`) to `Zwj A I`
  (`"‍ᠠᠢ"`), matching its exact right-open bow ink without growing a final tail.
- Isolated `ᠾ` (`u183E.AHr.init._isol`), isolated `ᡀ` (`u1840.LHr.init._isol`), and word-final
  `ᡀ` (`u1840.LHr.medi._fina`) preserve medial `Hr:medi` with trailing `Zwj` (`A Hr Zwj`,
  `L Hr Zwj`, `… L Hr Zwj`) instead of normalizing into long-tailed `Hr:fina`.
- Lone `B` (`"ᠪ"`, `"ᠪ‍"`, `"‍ᠪ‍"`, and ZWNJ/NNBSP-isolated `"ᠪ"`) unifies into `U` (`"ᠤ᠋"`
  `[u, fvs1]`), matching `U:isol | B:init | B:medi | U:fina` while leaving joined `B:init`/`B:medi`
  and tailed `B:fina` (`"ᠠᠪ"`, `"‍ᠪ"`) untouched.
- Lone `G` (`"ᠬ᠌"`, `"ᠭ᠌"`, `"ᠭ᠌‍"`, `"‍ᠭ᠌‍"`, and ZWNJ/NNBSP-isolated `"ᠬ᠌"`/`"ᠭ᠌"`) unifies into `I`
  (`"ᠢ᠋"` `[i, fvs1]`), matching `I:isol | G:init | G:medi | I:fina` with zero collision against
  `[I, Zwj]` (`"ᠵ"`/`"ᠶ᠋"`), while joined `G:init`/`G:medi` stay `G` and `G:fina` expands to `I Aa`.
- All `Zr` forms unify into `Hr` (`Hr` is now a full 4-position canonical unit where
  `isol`/`init`/`medi` are the short hook and `fina` is the long curved tail): isolated/initial
  short hooks (`"ᡁ"`, `"ᡁ‍"`, `"‍ᡁ"`, `"‍ᡁ‍"`, `"‍ᠾ‍"`, positioned `[Hr:init]`/`[Hr:medi]`/`[Zr:init]`)
  all unify to `[Hr]` (`"ᡁ"`), word-initial short hook + letter (`"ᡁᠠ"`, `"‍ᡁᠠ"`, `"‍ᠾᠠ"`) unifies
  to `[Hr, A]` (`"ᡁᠠ᠌"`), medial `Zr` (`"ᠠᡁᠠ"`, `"᠊ᡁ᠊"`, `"᠊ᡁᠠ"`) merges into `Hr` (`[A, A, Hr, A]`),
  and final `Zr` (`"ᠠᡁ"`, `"᠊ᡁ"`) merges into medial-hook `Hr Zwj` (`[A, A, Hr, Zwj]`, identical
  to `"ᠠᠾ‍"` and distinct from long-tailed `"ᠠᠾ"` `[A, A, Hr]` and lone `"‍ᠾ"` `[Zwj, Hr]`).
- Surviving interior `Zwnj` immediately before a chain-final `Aa` (followed by end-of-sequence,
  `Mvs`, or `Zwnj`) is promoted to `Mvs` (issue #79), unifying `…+Zwnj+Aa` with `…+Mvs+Aa` across
  every left unit (`ᠪ‌ᠠ᠌` = `ᠪ᠎ᠠ` → `U+Mvs+Aa`, `ᠲᠠᠯ‌ᠠ᠌` = `ᠲᠠᠯ᠎ᠠ` → `T+A+L+Mvs+Aa`,
  `ᠯᠢ‌ᠡ᠋` = `ᠯᠢ᠎ᠠ` → `L+I+Mvs+Aa`, `ᠫ‌ᠠ᠌` = `ᠫ᠎ᠠ` → `P+Mvs+Aa`, `ᠠᠨ᠋‌ᠠ᠌` = `ᠠᠨ᠎ᠠ` → `A+A+N+Mvs+Aa`,
  `ᠠᠭ᠍‌ᠠ᠌` = `ᠠᠭ᠎ᠠ` → `A+A+Hx+Mvs+Aa`, `ᠠᠵ‌ᠠ᠌` = `ᠠᠵ᠎ᠠ᠌` → `A+A+J+Mvs+Aa`,
  `ᠠᠸ‌ᠠ᠌` = `ᠠᠸ᠎ᠠ᠌` → `A+A+W+Mvs+Aa`). Standalone `[Zwnj, Aa]` still drops `Zwnj` → `[Aa]` and
  non-chain-final `Aa` is untouched.
- Remaining single-unit consonant `init._isol` glyphs (`N`, `P`, …) and `Cr` (expanded to `O O`
  by E5) drop any equivalent virtual `Zwj` in `canonical_controls` without stray `Zwj`.
- In `tests/golden/mng-canonical-v1.jsonl`, the 1,986 `/6` groups become 1,985 groups under `/7`
  (+2 separated borrowed-form groups `A Zwj` and `I Zwj`, −3 merged groups from `B:isol → U`,
  `G:isol → I`, and `Nirugu Zr → Nirugu Hr Zwj`). `shape_raw`, `shape_detailed_raw`, and
  `trace().written_by_token` remain pure UTN #57 / GB/T 25914-2023 raw written units.

**Migration:** rebuild persisted keys for texts containing isolated `ᠨ᠋` `[n, fvs1]`, isolated
`ᠵ` `[j]` / `ᠶ᠋` `[y, fvs1]`, word-initial or isolated `ᠩ` `[ng]`, isolated `ᠾ` `[hh]`, or
isolated/word-final `ᡀ` `[lh]`. Retain the original source text for regeneration, record
`canonical_version()` with the new keys, and do not compare keys from different policy versions as
if they were interchangeable. This change does not itself increment the package version or publish
a release.

中文概括：`mng-canonical/7` 在 `expand(E1–E9) → canonical_controls` 前保留借形字形（`form != joining`）的实际视觉位置并补齐所需 `Zwj`（涵盖独立 `ᠨ᠋`、独立 `ᠵ`/`ᠶ᠋`、词首/独立 `ᠩ`、独立 `ᠾ`/`ᡀ` 与词尾 `ᡀ`），使 `Shaper`、`FontShaper`、规范化输出与定位书写单元 API 对齐并在 `hudum.otf` 上视觉无损往返；其余单单元辅音 `init._isol`、`Zr` 与 `Cr` 经冗余 `Zwj` 规则消去后不产生多余 `Zwj`。

**`mng-canonical/6` (historical) simplified shaping to pure single-pass expansion (`expand(E1–E9) → canonical_controls`)
and fixed edge-case shape/ink mismatches and suffix stability:**
- Lone `Zwj+G` (`‍ᠭ` `[zwj, g]`) now expands unconditionally via E6 and drops its redundant `Zwj` to `I Aa`,
  and lone `Zwj+B2` (`‍ᠪ᠋` `[zwj, b, fvs1]`) expands unconditionally via E7 to `O Aa`, matching their identical ink
  in `hudum.otf` (`‍ᠭ` `[zwj, g]` ≡ `‍ᠢᠠ᠋` `[zwj, i, a, fvs1]` ≡ `ᠢ᠋ᠠ᠋` `[i, fvs1, a, fvs1]`,
  `‍ᠪ᠋` `[zwj, b, fvs1]` ≡ `‍ᠤᠠ᠋` `[zwj, u, a, fvs1]` ≡ `ᠤ᠋ᠠ᠋` `[u, fvs1, a, fvs1]`).
- In normalization, C3 (`O Aa → B2:fina`) and C4 (`I Aa → G:fina`) now contract *every* chain-final
  pair (`pad_right == 0`), prepending `Zwj` when the 2-unit chain is standalone (`chain.len() == 2
  && pad_left == 0`). Thus standalone `[I, Aa]` (`‍ᠭ` `[zwj, g]` / `‍ᠭ᠌` `[zwj, g, fvs2]` /
  `‍ᠢᠠ᠋` `[zwj, i, a, fvs1]` / `ᠢ᠋ᠠ᠋` `[i, fvs1, a, fvs1]`) normalizes uniformly
  to `‍ᠭ᠌` `[zwj, g, fvs2]` and standalone `[O, Aa]` (`‍ᠪ᠋` `[zwj, b, fvs1]` /
  `‍ᠤᠠ᠋` `[zwj, u, a, fvs1]` / `ᠤ᠋ᠠ᠋` `[u, fvs1, a, fvs1]`) normalizes
  uniformly to `‍ᠪ᠋` `[zwj, b, fvs1]`, matching the `...ᠭ᠌` `[..., g, fvs2]` / `...ᠪ᠋` `[..., b, fvs1]`
  suffixes of longer chains.
- The **Z-Keep tooth-forming ligature guard** in `src/redundant_zwnj.rs` retains `Zwnj` whenever it
  separates `<bowed> [Zwj*]` from a chain-final `[Zwj*] Aa` (e.g. `ᠪ‌ᠠ᠌` `[b, zwnj, a, fvs2]` and
  `ᠪ‌‍ᠠ` `[b, zwnj, zwj, a]` both keep `Zwnj` as `B Zwnj Aa` instead of collapsing into tooth-bearing
  `B A Aa`).
- All 1,986 corpus golden vectors (`shape` and `normalized_cps`) remain 100% byte-identical to `/5`;
  only the version header advances to `mng-canonical/6`.

**Migration:** rebuild persisted keys for texts that contain standalone `‍ᠭ` `[zwj, g]` /
`ᠢ᠋ᠠ᠋` `[i, fvs1, a, fvs1]` / `‍ᠪ᠋` `[zwj, b, fvs1]` / `ᠤ᠋ᠠ᠋` `[u, fvs1, a, fvs1]`
or `<bowed> + ZWNJ + Aa`.
Retain the original source text for regeneration, record `canonical_version()` with the new keys,
and do not compare keys from different policy versions as if they were interchangeable.
This change does not itself increment the package version or publish a release.

中文概括：塑造阶段采用纯单趟前置展开（先一次性展开全部 9 条同形规则 `E1–E9`，再按完整轮次归并和删除冗余控制符，并在 ZWNJ 判定中加入弓形造齿连字守卫 Z-Keep）；规范化阶段仅在查表编码前做 4 条链尾收缩（`C1–C4`），再按剩余 `Zwnj` 分段独立编码，1,986 条语料 golden 向量保持 100% 字节不变。
MVS suffix 与 chachlag 仍分别编码；chachlag 在保形时用裸 `a`，必要时使用已有的 `a+FVS2`。

**`mng-canonical/5` (historical) canonicalized control units.** The complete-round policy above removed
redundant ZWNJs and merged identical ZWNJ/MVS runs in addition to the existing ZWJ rules.
A joining break is retained only when required by the reviewed unit-position rules, or
when `[Zwnj]` is the entire shape. For example, `[Zwnj,B,Zwnj,Zwnj]` folds to `[B]`, while
`[A,N,Zwnj,A,A]` retains its break. MVS-run merging follows the accepted N-dot equivalence;
Nirugu count and order never change. Of the 1988 `/4` golden representatives, three changed by merging consecutive MVS units (merging `S A R Mvs Mvs Mvs Aa` into `S A R Mvs Aa`) and five `Cr` representatives expanded to `O O` (merging `[Cr]` into `[O, O]`), leaving 1986 groups.
All other representative outputs and all unchanged-shape encodings remained byte-identical;
raw phase-trace fixtures were unchanged.

`mng-canonical/4` introduced whole-word target parsing followed by independent ZWNJ-segment
encoding. `/5` and `/6` keep that encoding and read-back contract, applying it to the remaining
breaks after control canonicalization. Each surviving `Zwnj` encodes as U+200C. Every
segment must independently reshape to its target and the rejoined word must match the
complete canonical shape. The original nominal letters and FVS spelling need not survive.
The plain written-unit APIs accept `Zwnj`; the positioned API rejects explicit `Zwnj` (like
`Zwj`) and synthesizes breaks across non-joining sub-chain and `Nirugu` boundaries instead.

A representable `J`/`W` + MVS + `Aa` target no longer needs a second MVS or a retained ZWNJ
to encode. Isol `O` remains a genuine table gap: strict normalization reports a fallback,
lenient normalization preserves the complete original word, and unit input reports no
canonical encoding. There is no search fallback or partial result.

**`mng-canonical/3` (0.3.0 on crates.io, 0.3.1 on PyPI) invalidates keys stored under `mng-canonical/2` (0.2.x) for some
texts.** Two kinds of change reach `normalize`:

- **Dropping redundant ZWJs** (above). Of the 1990 `mng-canonical/2` golden representatives, two
  merge into groups that already existed (`A A R A Zwj O A` into `A A R A O A`, `Zwj O A` into
  `O A`). Every other vector is unchanged, which leaves **1988** groups.
- **The shaping fixes made while aligning the engine with the reference font** (#40–#52, #55). They
  change the shape, and so the key, only of rare input:
  - an FVS on a medial o, u, ö or ü (it now resets `marked`, as it does at the word end);
  - an FVS in an unusual place: an invalid one, a second one, one after an MVS, a ZWJ or a
    nirugu, or one on a vowel after an MVS;
  - a ZWJ or nirugu at a word or MVS edge, and two MVS in a row;
  - a particle followed by a joiner;
  - two spots in plain text: g after a word-initial s or d before a masculine vowel (`s g u s`),
    and a final vowel after ŋ.

  None of the 1988 golden vectors changes.

Rebuild keys stored for texts that contain a ZWJ, a nirugu, an FVS or two MVS in a row, a
word-initial s or d before g, or ŋ before a final vowel. All other keys are stable.

**`mng-canonical/2` (0.2.0) invalidates keys stored under `mng-canonical/1`.** Unifying the nine
duplicate encodings changes canonical text: comparing current output against the base branch's
1993 `mng-canonical/1` golden representatives finds **287** changed texts; three verified pairs
merge into **1990** groups. Rebuild any stored normalized key. The context correction also
invalidates pre-fix PR #26 output; this is not a new release or a claim that old test suites were rerun.

## The font backend (feature `font`)

`FontShaper` is a second implementation of `shape`, with the rules taken from the reference font
instead of ported by hand. [harfrust](https://github.com/harfbuzz/harfrust) (the Rust port of
HarfBuzz) runs the Hudum font that mongfontbuilder composes for its own tests, with the OpenType
rules the composer generates, and the crate reads the written units off the glyphs the font chose:
mongfontbuilder names every glyph after what it draws (`u182A_u1823.BO.init` = the ligature of b
and o, written units `B O`, initial form), so the glyph order *is* the glyph → unit mapping. The
font shows exactly the written units of the rule data — the generator refuses a font that brings
another — so `WrittenUnit` needs nothing of its own for it.

What ships: `fonts/hudum.otf`, the font built from `mongfontbuilder v0.15.4` stripped of its outlines,
metrics, names and GPOS (GSUB, GDEF, cmap and the sfnt skeleton remain: 30 KB, 976 glyphs);
`fonts/hudum.glyphs.txt`, its glyph order; and `src/generated/font_hudum.rs`, the mapping as a static
table. Nothing of mongfontbuilder itself. `fonts/mongfontbuilder.json` pins the upstream commit the
font was built at and the checksums; `python/scripts/gen_font_shaper.py` rebuilds all of it from a
clone of that commit (see [`development.md`](development.md#updating-the-bundled-shaping-font)).

Shaping a word: validate the characters as the rule engine does, push them into a HarfBuzz buffer
one cluster per character, shape under the font's `MNG` language system, map each glyph through the
table, then run the same post-passes as the rule engine — single-pass duplicate expansion
(`expand`, E1–E9) followed by control canonicalization (`canonical_controls`) — so
`FontShaper::shape` and `Shaper::shape` are comparable unit for unit. A
character of the block the font has no glyph for (a letter of another writing system, an Ali Gali
sign, an unassigned code point) is `Error::UnsupportedChar`, where the rule engine shapes it to
nothing. The reading of the controls follows the rule engine: an FVS is never a
unit (the font draws an invalid one as a visible placeholder; the standard's unit streams do not
list it), an idle MVS (drawn as a space plus a silent glyph) is one `Mvs`, NNBSP is an `Mvs`, a
nirugu is verbatim, and so is a ZWNJ (`zwnj`, or `zwnj.ignored` once phase III has made it a mark
the lookups skip). The one HarfBuzz artefact to undo: a ZWJ between two letters the font ligates
comes out after the ligature; it is recognised by its character index against the ligature's
letters and dropped from the public shape, as the redundant-ZWJ pass drops any joiner between two
joined letter units.

On `hudum.otf` (`mongfontbuilder v0.15.4`), `FontShaper` and `Shaper` agree with zero
disagreements across every fixture word (all Hudum corpora and goldens — `tests/font_vs_engine.rs`
pins `KNOWN = &[]`), every boundary template word (~18k words in `boundary_words_shape_alike`),
and the 100k fixed-seed random strings gated in CI (`--fail-on-diff`). `examples/compare.rs` can
still compare the two backends on fresh random seeds or custom corpora (see
[`development.md`](development.md#comparing-the-two-shapers)).

Cost: harfrust and its crates (18), Rust 1.85, ~4.4 µs per word against ~0.8 µs for the rule
engine (release, Apple silicon), and several hundred KB more wasm. The default build has none of
it.

## Data and fixtures

The shaping and normalize rules are flat, language-agnostic JSON in `python/mongol_norm/data/`
(`MNG.json` and `MNG.normalize.json` — Hudum is the only locale). Nothing reads it at
runtime: `python/scripts/gen_rust_tables.py` compiles it into the static Rust tables in
`src/generated/`, which is what both the crate and the wheel carry. The wheel still ships the JSON
for tooling. The schema and the consuming algorithm are documented in
[`docs/data-format.md`](https://github.com/Satsrag/mongol-norm/blob/main/docs/data-format.md), so a
port in another language needs only a JSON parser.

Both test suites read the same fixtures, which live once under the crate's `tests/`:

| Fixture | Contents |
|---|---|
| `tests/data/core-hud.tsv` | 177 rows — mongfontbuilder's curated regression set (225 cases) |
| `tests/data/eac-hud.tsv` | 3512 rows — GB/T 25914-2023 (3513 cases, 6 UTN-xfail) |
| `tests/golden/mng-canonical-v1.jsonl` | 1986 canonical vectors |
| `tests/golden/mng-phase-trace-v1.json` | 15 phase-trace vectors |
| `tests/data/mongfontbuilder/*.tsv` | the font backend's suites: mongfontbuilder's `core-hudum` and `eac-hudum` at the pinned commit |

Because the corpus and golden tests read that directory, `cargo test` needs a repository checkout —
the published crate does not include the fixtures.
