# mongol-norm data format

Flat, language-agnostic data for Traditional Mongolian shaping + normalization.

mongol-norm bundles pre-processed JSON in [`python/mongol_norm/data/`](../python/mongol_norm/data/) that encodes the **letter × position × FVS → written-unit** mapping plus vowel-harmony categories, shaping conditions, the MVS particle dictionary, and the normalize table — everything a UTN #57 shaper/normalizer needs, minus the algorithm itself.

**Audience:** anyone implementing a Mongolian shaper or normalizer in any language (JS, Dart, Java, C, PHP, …; Rust and Python are covered by the crate and its bindings). The JSON has no language-specific structure — it is generated once (see [Regenerating](#regenerating)) and committed; there is no separate data package to install.

**How mongol-norm itself uses it:** the runtime — the Rust crate at the repository root ([`src/`](../src/)), which the Python package wraps — does not read this JSON. `python/scripts/gen_rust_tables.py` compiles it into static Rust tables (`src/generated/`); the JSON is the input of that generator and of the other tooling (`python/scripts/gen_normalize_table.py` writes `MNG.normalize.json`, the tests read the files through `mongol_norm._data`). The wheel still ships the files for that tooling.

The rules are derived from:
- [UTN #57 v4](https://www.unicode.org/notes/tn57/tn57-4.html) — Unicode technical note defining the shaping algorithm.
- [mongfontbuilder](https://github.com/Kushim-Jiang/mongfontbuilder) — the machine-readable variant data authored alongside UTN #57.

---

## What's in `python/mongol_norm/data/`

```
python/mongol_norm/data/
├── MNG.json            — Hudum (Traditional Mongolian) shape rules
└── MNG.normalize.json  — Hudum normalize table (see below)
```

Hudum (`MNG`) is the only locale. `MNG.json` is self-contained: one JSON document with every piece of data needed to shape it. `MNG.normalize.json` additionally supports *normalization* — see [Normalize table](#normalize-table-mngnormalizejson).

Size: shape rules ~94 KB; the normalize table ~21 KB.

## Getting the JSON

### Python

The files ship inside the `mongol-norm` wheel for tooling — the shaper itself does not
read them (its tables are compiled in). To read them directly, the internal loaders the
scripts and tests use are available:

```python
from mongol_norm._data import load_rules, load_normalize_table
rules = load_rules("MNG")             # -> dict
table = load_normalize_table("MNG")   # -> dict
```

To canonicalize a written-unit sequence without first supplying nominal Unicode,
use the public API instead of the internal data loaders:

```python
from mongol_norm import MongolianShaper

shaper = MongolianShaper(locale="MNG")
shaper.normalize_written_units(["B", "A", "Aa"])
# -> "ᠪᠠ᠋"  [b, a, fvs1]  (legacy ["B", "Aa"] folds to the same output)

shaper.normalize_written_units(["S", "A", "I", "I", "N", "Mvs", "Aa"])
```

The input must be an ordered `Sequence[str]` using the same unit vocabulary
returned by `shape()` — see [`written-units.md`](written-units.md) for the complete catalog of all
42 `WrittenUnit` variants (38 reachable in `shape()` and 4 rewritten away). Every written-unit name is PascalCase; structural controls
are `Mvs`, `Nirugu`, `Zwj`, and `Zwnj`. Canonicalization runs compound-unit expansion (`E1–E9`),
cross-unit visual equivalence replacement (`R1–R4`), then merges consecutive identical ZWJ/ZWNJ/MVS runs and removes redundant ZWJ/ZWNJ
controls (preserving tooth-preventing `Zwnj` before `<bowed>+Aa:fina`).
Every surviving `Zwnj` is encoded as U+200C. Split the canonical request at its remaining
`Zwnj` units and encode each segment independently. Each
segment must reshape to its exact target on its own, and the rejoined output must
reshape to the complete target.
The nine duplicate encodings (see the normalize algorithm below) are still *accepted* here and unified before encoding, so data
captured from an older `shape()` keeps working; they simply never come back out of
`shape()`. Old lowercase and all-uppercase control aliases
are rejected. Positions are inferred from order
and structural context—the API does not accept explicit position records and
never infers or inserts a structural control except for C3/C4 standalone tail
contraction (contracting a standalone `O+Aa` / `I+Aa` chain to `Zwj+B2` /
`Zwj+G`, encoding as `‍ᠪ᠋` `[zwj, b, fvs1]` / `‍ᠭ᠌` `[zwj, g, fvs2]`, for suffix stability). Otherwise, output
contains ZWJ only when the request contains `Zwj`. An empty sequence returns an empty string.
Malformed outer input or a non-string item raises `TypeError`; unknown units and
sequences that cannot reshape to the exact requested units raise `ValueError`.
There is no partial-output or first-candidate fallback.

For callers that carry authoritative HUD written-unit positions, use the record
API:

```python
shaper.normalize_positioned_written_units([
    {"unit": "B", "position": "init"},
    {"unit": "Aa", "position": "fina"},
])
```

Every item must be a built-in dict containing exactly the string fields `unit`
and `position`. `position` is the written unit's position in the authoritative HUD
inventory, not the emitted Unicode letter's joining topology. Resolved variant
references preserve that distinction: isolated Unicode FA borrows `F:init`, so a
lone `F:init` record encodes as bare `U+1839`; `F:isol` is not a valid pair and is
rejected. Letter positions are `isol`, `init`, `medi`, or `fina`; structural units
`Mvs` and `Nirugu` require `control`. Explicit `Zwj` and `Zwnj` input is rejected, but the
encoder may insert ZWJ in its Unicode output when a valid HUD position needs
joining context, inserts ZWNJ across sub-chain boundaries between adjacent letter
records and between `Nirugu` and a non-joining letter edge (`fina`/`isol` before
`Nirugu`, or `init`/`isol` after `Nirugu`, emitting U+200C where needed after
canonical control reduction), and inserts an implicit leading `Mvs` before every
`Aa:isol` (chachlag) record. An explicit `Mvs:control` directly before `Aa:isol`, at the
end of the sequence, or directly followed by another `Mvs:control` is rejected.
Borrowed forms with a bare candidate remain bare: a lone `init`
record whose bare letter reads back as that record — every consonant, whose isolated
form borrows the initial unit — encodes without ZWJ. A lone `init` record whose bare
letter would read back as another record takes a trailing U+200D: `A:init` and
`I:init`, whose bare spelling is also that of `A:isol` / `I:isol` (which stay bare),
and `O:init`, which has no bare spelling. The
generator combines unchanged plain shaping
traces with source `positioned_written` metadata to verify exact positions and
MVS-boundary alternatives. The normalizer consults that inventory (compiled into the
Rust tables); public `shape()` remains plain and contains no position records.
A wrong outer/record/field type raises `TypeError`; wrong keys, unit, position,
structural context, exact encoding, or more than 1024 records raises `ValueError`.
This word-level API currently has no CLI subcommand.

The CLI equivalent of the plain `normalize_written_units()` API accepts either
uniquely segmented compact
PascalCase units or explicit `+` separators:

```sh
mongol-norm normalize-written-units 'B+A+Aa'
mongol-norm normalize-written-units 'BZwj'
echo 'B+A+Aa' | mongol-norm normalize-written-units -
mongol-norm normalize-written-units --batch -i units.txt -o canonical.txt
```

(Legacy pre-expansion input such as `B+Aa` is also accepted and folds to the same canonical output `ᠪᠠ᠋` `[b, a, fvs1]`.)

Batch input contains one compact or `+`-joined sequence per line. Compact input
fails closed if it has more than one valid segmentation; use `+` to resolve the
boundary. For example, `AAaBZwj` segments as `A+Aa+B+Zwj`, then undergoes the
same exact-shape encodability validation as sequence input. Unit names cannot be
empty or contain surrounding whitespace.

### Rust (the engine)

The Rust crate at the repository root ([`src/`](../src/)) — the engine the Python
package runs — does not read the JSON at runtime. `python/scripts/gen_rust_tables.py` turns these
files into static Rust tables (`src/generated/*.rs`: the `WrittenUnit` /
`Condition` / `Alias` enums, the Hudum shaping tables and the MNG normalize table), and
`python/tests/test_rust_twin.py` fails the Python suite whenever the committed tables are stale:

```sh
python python/scripts/gen_rust_tables.py          # regenerate after changing the JSON
python python/scripts/gen_rust_tables.py --check  # what CI runs
```

### Any other language

Grab the raw files directly:

- From the wheel/sdist on PyPI (`mongol_norm/data/`), or
- From the repo: [`python/mongol_norm/data/*.json`](../python/mongol_norm/data/)

Bundle the file with your package. Parse with any JSON library.

---

## JSON schema

### Top level

```json
{
  "schema_version": 1,
  "locale": "MNG",
  "generated_from": { "package": "mongfontbuilder", "version": "0.10.6" },
  "letters": [ ... ],
  "categories": { ... },
  "particles": { ... }
}
```

| field | type | meaning |
|---|---|---|
| `schema_version` | int | Increments on incompatible schema changes. Current: `1`. |
| `locale` | string | `MNG`. |
| `generated_from` | object | Provenance — which mongfontbuilder version produced this file. |
| `letters` | array | Per-letter data (see below). |
| `categories` | object | Phonological categories for vowel-harmony and consonant logic. |
| `particles` | object | MVS-headed particles used by step 3 of the pipeline. |

### `letters[]`

```json
{
  "cp": 6176,
  "name": "MONGOLIAN LETTER A",
  "alias": "a",
  "variants": [
    {
      "position": "isol",
      "fvs": 3,
      "written": ["A", "A"],
      "positioned_written": [
        {"unit": "A", "position": "init"},
        {"unit": "A", "position": "fina"}
      ],
      "default": true,
      "conditions": [],
      "archaic": false,
      "unrecommended": false
    }
  ]
}
```

| field | type | meaning |
|---|---|---|
| `cp` | int | Unicode codepoint (decimal). E.g. `6176` = U+1820. |
| `name` | string | Unicode character name. |
| `alias` | string\|missing | Short phonemic name for this codepoint in the current locale (`"a"`, `"e"`, `"h"`, …). May be missing when no alias is defined. |
| `variants[]` | array | All shaping variants that apply to this letter in this locale. |

### `letters[].variants[]`

| field | type | meaning |
|---|---|---|
| `position` | string | One of `isol`, `init`, `medi`, `fina`. |
| `fvs` | int | `0` = no FVS; `1..4` = FVS1..FVS4 (Unicode U+180B, U+180C, U+180D, U+180F). |
| `written` | array of string | The sequence of **written units** this variant renders to. Written units are opaque identifiers for glyph atoms (e.g. `"A"`, `"Aa"`, `"G"`, `"Ix"`; full inventory in [`written-units.md`](written-units.md)). Your shaper does not need to interpret them — they're compared/concatenated as strings. |
| `positioned_written` | array of record\|missing | For MNG normalization, the same resolved units with their authoritative HUD positions preserved. References retain the referenced position, so FA `isol` has `[{"unit":"F","position":"init"}]`, not a fabricated `F:isol`. |
| `default` | bool | `true` if this is the variant used when no FVS/condition applies. Exactly one default per `(cp, position)`. |
| `conditions` | array of string | Named shaping conditions that select this variant. See [Conditions](#conditions) below. |
| `archaic` | bool | Variant is archaic per UTN #57. Skip when computing the reverse map (normalizer). |
| `unrecommended` | bool | Variant is discouraged. Skip when computing the reverse map. |

### `categories`

```json
{
  "vowel":          ["a", "e", "i", "o", "u", "oe", "ue"],
  "consonant":      ["n", "ng", "b", ...],
  "vowelMasculine": ["a", "o", "u"],
  "vowelFeminine":  ["e", "oe", "ue"],
  "vowelNeuter":    ["i"]
}
```

Aliases (as in `letters[].alias`) classified into phonological groups. Used by:

- Step 2 (Syllabic) to assign conditions based on neighboring vowel class.
- Normalizer vowel-harmony detection (masculine vs. feminine words).

### `particles`

```json
{
  "u u":      [0],
  "ue ue":    [0],
  "mvs a ch a": [1]
}
```

- **Key** — space-separated alias sequence starting with `mvs` (or a vowel alias).
- **Value** — list of token indices (0-based) within the segment that should receive `"particle"` condition.

Used by step 3 of the shaping pipeline. Match each MVS-headed segment against the keys; on match, apply `"particle"` condition to the listed indices.

### Conditions

The shape algorithm assigns a `condition` to each token, then looks up which FVS variant for that `(cp, position)` has the condition in its `conditions` list. The condition vocabulary for MNG is:

```
chachlag              — chachlag A/E form after MVS
chachlag_onset        — start of a chachlag
chachlag_onset_gb     — GB-specific chachlag onset
onset                 — word-initial consonant
masculine_onset       — onset in masculine-harmony word
devsger               — "connecting tooth" form
masculine_devsger     — devsger in masculine context
vowel_devsger         — i after a vowel (double tooth)
feminine              — feminine-harmony context
marked                — explicitly marked variant
dotless               — unpointed form
particle              — set by step 3 from particle dictionary
post_bowed            — vowel after a bowed consonant (G, B, K, P, F)
```

---

## Algorithm

This document is **data only**. For the algorithm, see:

- **Spec:** [UTN #57 v4, section 3 ("Shaping")](https://www.unicode.org/notes/tn57/tn57-4.html) — the 5-step Mongolian-specific shaping phase.
- **Reference implementation:** [`src/`](../src/) — dependency-free Rust: `token.rs` (tokenization, structural positions), `rules.rs` (the five phases, one function per rule), `duplicates.rs` (compound-unit expansion `E1–E9` and normalization contraction `C1–C5`), `replace.rs` (cross-unit visual equivalence replacement `R1–R4`), `equivalence.rs` (unified same-unit and cross-unit positional equivalence lookup), `controls.rs` / `redundant_zwj.rs` / `redundant_zwnj.rs` (control canonicalization), `shaper.rs` (variant resolution; `shape` / `same_shape` / `shape_detailed` / `canonical_units` / `trace`), `normalize.rs` (the normalize algorithm), `written_units.rs` (the written-unit and positioned-written-unit APIs). The Python package calls exactly this code through the binding crate in `python/`.

The 5 steps summarized:

1. **Chachlag** — tag A/E after MVS with chachlag conditions.
2. **Syllabic** — assign per-letter conditions from phonological context (vowel class, neighboring consonants, word position).
3. **Particle** — match MVS-headed segments against the `particles` dictionary; tag hit indices with `"particle"`.
4. **Devsger** — `i` in medial position after a vowel gets `"vowel_devsger"` (renders as double tooth).
5. **Post-bowed** — vowels after bowed consonants (G, B, K, P, F) get `"post_bowed"`.

Each tagged token then resolves to a concrete FVS variant by scanning `conditions` lists.

---

## Recommended runtime indexes

The shipped JSON is the source of truth; each port should build its own in-memory indexes. Typical ones:

```
cp_to_alias           cp  -> alias
alias_to_cp           alias -> cp
variant_by_key        (cp, position, fvs) -> variant
default_by_pos        (cp, position) -> variant (default one)
condition_to_fvs      (cp, position, condition) -> fvs
reverse_map           (position, tuple(written)) -> (cp, fvs)
```

The reference implementation builds them in two steps: `python/scripts/gen_rust_tables.py` derives the flat tables from the JSON at generation time, and `src/shaper.rs` indexes them when a `Shaper` is created — read both to see exactly how.

---

## Normalize table (`MNG.normalize.json`)

Alongside the shape rules, `python/mongol_norm/data/` ships a **normalize table**. Where the shape rules drive *letter → glyph*, this table drives the reverse used by canonicalization: *written-unit → the one `(letter, FVS)` that renders it independent of context*.

It exists so other languages can implement mongol-norm's `normalize` for covered written-unit chains (same supported shape → same Unicode) with **only a JSON parser** — no shaping engine, no search. mongol-norm's own engine consumes this exact file too, compiled into `src/generated/mng_normalize.rs` by `python/scripts/gen_rust_tables.py`. An uncovered chain is outside this table contract; the Python API raises `NormalizationFallbackError` by default and preserves the input only when called explicitly with `strict=False` (the Rust API: `Error::NormalizationFallback`, or `normalize_allow_fallback`).

```python
from mongol_norm._data import load_normalize_table
tbl = load_normalize_table("MNG")   # -> dict
```

### Schema

```json
{
  "schema": "mongol-normalize-table/1",
  "canonical_version": "mng-canonical/7",
  "locale": "MNG",
  "unit_enc_max_len": 3,
  "positioned_units": [
    {"unit": "F", "position": "init"},
    {"unit": "I", "position": "isol"}
  ],
  "constants": { "MVS": "180E", "NIRUGU": "180A", "FVS1": "180B", "...": "..." },
  "velar_fem_units": ["G", "Gx"],
  "masc_to_fem": { "a": "e", "o": "oe", "u": "ue" },
  "unit_table": {
    "isol": { "A": { "letter": "a", "cp": "1820", "fvs": "180B" } },
    "init": { "...": {} }, "medi": { "...": {} }, "fina": { "...": {} }
  },
  "velar_fem": { "fina": { "O": { "letter": "oe", "cp": "1825", "fvs": "180C" } } }
}
```

| field | meaning |
|---|---|
| `canonical_version` | Version of the exact shape → canonical Unicode selection policy. Persist this alongside normalized index keys; a changed value means stored keys may need rebuilding. |
| `unit_table[pos][unit]` | The pinned encoding for a written `unit` at `pos` (`isol`/`init`/`medi`/`fina`). `unit` is a `+`-joined written-unit tuple — single (`"A"`) or multi (`"A+O+I"`). Value: `letter` (alias), `cp` (hex codepoint), `fvs` (hex codepoint or `null`). |
| `unit_enc_max_len` | Longest written-unit tuple in `unit_table`; bounds the multi-unit lookahead during partition. |
| `positioned_units` | Complete valid HUD `(unit, position)` inventory used to validate positioned requests. Encoding reuses `unit_table` through `normalize_written_units()`; incomplete chain edges are represented by implicit ZWJ. |
| `velar_fem[pos][unit]` | The feminine encoding of a single vowel unit, used by the velar-feminine refinement. |
| `velar_fem_units` | Units that trigger that refinement (`G`, `Gx`). |
| `masc_to_fem` | Masculine→feminine vowel alias map the refinement applies. |
| `constants` | Hex codepoints for MVS / Nirugu / ZWJ / ZWNJ / FVS1–4. |
| `ci_probe_letters` | The neighbour letters the selection battery probed (provenance; not needed at runtime). |

`cp`/`fvs` are **hex strings** (`"1820"`, or `null` for no FVS) — parse with base 16.

### Consuming it (the normalize algorithm)

Build a `(pos, tuple(unit.split("+"))) → (cp, fvs)` index, then per word:

1. `shape()` the whole word to obtain its target written units (needs the shape rules; see [`written-units.md`](written-units.md) for the exact reachable output vocabulary). Structural characters — MVS, nirugu, ZWJ, ZWNJ — appear in the shape as PascalCase `Mvs`/`Nirugu`/`Zwj`/`Zwnj` tokens. Context rules may look through ZWNJ while resolving this target. The shape-to-Unicode encoder works from these resolved units, not from independently reshaped pieces of the original text. Structural tokens divide letter chains; a letter directly next to a joiner (`Nirugu`/`Zwj`) looks its unit up at the shifted position (e.g. a lone unit between two nirugus is `medi`, not `isol`). `Zwnj` never pads joining positions.
1a. **Three-step canonicalization (`expand` E1–E9 → `replace` R1–R4 → `canonical_controls`).** For a port starting from raw resolved written units:
   1. Apply the nine pure 1→2 compound-unit expansion rules (`E1–E9`) in one left-to-right pass over each chain (chain positions padded by adjacent `Nirugu`/`Zwj`).
   2. Apply the four pure single-position cross-unit replacement rules (`R1–R4`) by matching `(unit, chain_position)` directly with zero `Zwj` deletion:

   | Rule | unit / pattern | position | replace with |
   |---|---|---|---|
   | E1–E2 | `Dd` | `medi`, `fina` (its only positions) | `O A` |
   | E3 | `H`  | `medi` | `A A` |
   | E4 | `Hx` | `medi` | `N N` |
   | E5 | `Cr` | `isol`, `init`, `medi`, `fina` (all positions) | `O O` |
   | E6 | `G` | `fina` (unconditional, including lone `Zwj+G`) | `I Aa` |
   | E7 | `B2` | all positions (including lone `Zwj+B2`) | `O Aa` |
   | E8 | `<bowed> [Zwj*] Aa` | chain-final `Aa` (`pad_right == 0`), preceded by `<bowed> ∈ {B, P, F, G, Gx, K, K2}` in the same chain or across `Zwj+` only (never across `Nirugu`/`Mvs`/`Zwnj`) | `A Aa` |
   | E9 | `A` | standalone `isol` (`pad_left == 0 && pad_right == 0`) | `A Aa` |
   | R1 | `B` | `isol` (Step 3 also folds `B+Zwj`/`Zwj+B+Zwj` → `U` and `A+B+Zwj` → `A+U`; keeps `[Zwj+ B]`) | `U` |
   | R2 | `G` | `isol` (Step 3 also folds `G+Zwj`/`Zwj+G+Zwj` → `I` and `A+G+Zwj` → `A+I`; `[Zwj+ G]` handled by E6) | `I` |
   | R3 | `Zr` | `isol`, `init`, `medi` | `Hr` |
   | R4 | `Zr` | `fina` | `Hr Zwj` |

   3. Run `canonical_controls`: repeatedly merge consecutive identical `Zwj`/`Zwnj`/`Mvs` units, run the complete ZWJ filter, scan ZWNJs once from left to right, and promote every surviving interior `Zwnj` immediately before a chain-final `Aa` (followed by end-of-sequence, `Mvs`, or `Zwnj`) to `Mvs`. Both joiner filters consult the unified `equivalent_unit(unit, from, to)` lookup in `src/equivalence.rs` (four symmetric same-unit tables `INIT_MEDI`, `FINA_MEDI`, `ISOL_FINA`, `ISOL_INIT`, plus `CROSS_UNIT_CLASSES` for `(U:isol | U:fina | B:init | B:medi)` and `(I:isol | I:fina | G:init | G:medi)`), rewriting adjacent units when dropping a control crosses a class boundary. Before dropping a ZWNJ, apply the **Z-Keep tooth-forming ligature guard**: keep a `Zwnj` whenever skipping `Zwj*` right finds a chain-final `Aa` (followed by end-of-sequence, `Mvs`, or `Zwnj`) and the effective left non-ZWJ unit (already `<bowed>` or rewriting into `B`/`G` via `CROSS_UNIT_CLASSES`) is bowed; the subsequent promotion step then turns that preserved interior `Zwnj` (along with any positionally kept interior `Zwnj` before chain-final `Aa`) into `Mvs`. Stop after an unchanged complete round. Preserve a whole-sequence `[Zwj]` or `[Zwnj]`, keep standalone `[Zwnj, Aa] → [Aa]`, leave non-chain-final `Aa` untouched, and preserve Nirugu count and order. See [control post-processing](internals.md#control-character-post-processing).

1b. **Contract before table lookup (`contract`, C1–C5).** Normalization contracts the four chain-final expansions back to the compact unit keys in `MNG.normalize.json` (inspecting the final adjacent pair of each chain **once**, with `pad_right == 0`; here *merged position* is the position the merged unit takes in the shortened chain) and maps `Hr:isol`/`Hr:init` → `Zr`:

   | Rule | source | position | replace with |
   |---|---|---|---|
   | C1 | `A Aa` | `isol` | `A` |
   | C2 | `A Aa`, immediately preceded by a bowed written unit in the same chain | `fina` | `Aa` |
   | C3 | `O Aa` (any chain tail, `pad_right == 0`) | `fina` | `B2` (or `Zwj B2` when standalone: `chain.len() == 2 && pad_left == 0`) |
   | C4 | `I Aa` (any chain tail, `pad_right == 0`) | `fina` | `G` (or `Zwj G` when standalone: `chain.len() == 2 && pad_left == 0`) |
   | C5 | `Hr` | `isol`, `init` (`pad_left == 0`) | `Zr` |

   The complete Hudum bowed written unit set is `B P F G Gx K K2`, from the [Hudum ligated variants](https://mongfontbuilder.pages.dev/hudum/) and [upstream required ligatures](https://github.com/Kushim-Jiang/mongfontbuilder/blob/7d5fc1cdaf8210f675c16699a8eaeb71aa1e80ca/data/ligatures.ts), also reflected in `src/rules.rs`'s post-bowed classes. `Aa:fina` has a tooth immediately after a bowed written unit (or across `Zwj+`), and no tooth otherwise. Thus `B Aa ↔ B A Aa` and `B Zwj Aa → B A Aa`, while `N A Aa`, `A A Aa`, and `B A A Aa` remain intact; `P Zwnj Aa` preserves its break via Z-Keep and promotes to `P Mvs Aa` (and lone `B Zwnj Aa` unifies to `U Mvs Aa` via R1 + Z-Keep + `Zwnj→Mvs`). Joiner padding supplies position, not a bowed written unit; never let E8 cross `Nirugu`, `Mvs`, or `Zwnj`, and never let C2 cross structural tokens.

   Initial/final `H`/`Hx`, non-final `G`, and `A` with an adjacent joiner are unchanged; lone `Zwj+G` expands to `Zwj+I+Aa` and drops `Zwj` to `I Aa`, and lone `Zwj+B2` expands to `Zwj+O+Aa` and drops `Zwj` to `O Aa`. The single-pass three-step pipeline `canonical_units(u) = canonical_controls(replace(expand(u)))` satisfies strict idempotence, control completeness, expansion+replacement completeness, and contraction round-trip (`canonical_units(contract(s)) == s`) with no outer loop. In particular `Dd Aa → O A Aa` cannot trigger E8 or C2 because `O` is not a bowed written unit. See the exhaustive regressions in [`src/duplicates.rs`](../src/duplicates.rs).

   UTN #57 and GB/T 25914-2023 keep all nine as distinct units — their EAC vectors spell ᠠᠷᠭᠠᠯ `A A R Hx A L` — so a *shaping* conformance test must compare against the pre-unification sequence (mongol-norm exposes it as the non-public `Shaper::shape_raw`). Reference: [`src/duplicates.rs`](../src/duplicates.rs) (shaping calls `expand`; normalization calls `contract`).
2. Split the canonical target at the remaining `Zwnj` units, retaining empty segments for a singleton `[Zwnj]`. Encode each segment independently, without passing context across ZWNJ. Within a segment, retain the existing MVS suffix and chachlag rules and split at the remaining structural tokens. For each letter chain, left-to-right, pick at each position the single unit if the table has it, else the longest multi-unit entry present; emit `cp` (+ `fvs` when non-null).
3. Velar-feminine refinement: for an `init`/`medi` `G`/`Gx`, if the following vowel is a masculine `a`/`o`/`u`, replace it with the `velar_fem` encoding of that unit.
4. Verify each encoded segment independently against its exact target shape, reinsert one U+200C per `Zwnj`, then verify the complete output against the whole target. No segment may depend on a neighbour across ZWNJ to display correctly. If a segment or the complete result cannot preserve its target, strict normalization raises a fallback; lenient normalization (`strict=False` / `--allow-fallback`) returns the complete original word, and unit input reports no canonical encoding. No partial output is returned.

MVS suffix encoding uses the already-resolved suffix shape independently, then reattaches MVS
and verifies in context. For example, `mvs y i n` gives `Mvs I I A`, and the canonical suffix
still displays as `I I A` without MVS. MVS chachlag has a separate rule: `Aa` directly after
MVS is encoded as bare `a` when that preserves the complete target, and as `a+FVS2` when
bare `a` would rewrite a J/W. Both rules remain within each ZWNJ segment.

Full reference: [`src/normalize.rs`](../src/normalize.rs) — `canonical_for_shape`, `canonical_for_segment`, `unit_encode_chain`, `unit_partition`, `apply_velar_fem`.

---

## Regenerating

The JSON in `python/mongol_norm/data/` is generated and committed. The scripts live in
`python/scripts/` but locate the repository from their own path, so run them **from the
repository root**, in a virtualenv where the extension is built (`cd python && pip install
'maturin>=1.15,<2' && maturin develop --locked --features testing`, see `docs/development.md`), after
the relevant upstream/code change.

Shape rules (when bumping `mongfontbuilder`):

```sh
pip install 'mongfontbuilder>=0.10.6'          # the [preprocess] extra
python python/scripts/preprocess.py
```

The script reads `mongfontbuilder/lib/mongfontbuilder/data/*.json` directly (bypassing cattrs, which would strip the `unrecommended` field from `VariantLocaleData`). Output goes to `python/mongol_norm/data/`.

Normalize table (after a change to shaping or the selection battery — no extra
dependency, it drives the package's own shaper, i.e. the compiled engine, so rebuild the
extension first when the shaping rules changed):

```sh
python python/scripts/gen_normalize_table.py
```

Rust tables (after any JSON change — regenerate them, rebuild the extension with
`maturin develop --locked --features testing` from `python/`, then run `cargo test
--workspace` from the root). Mind the loop: the engine's tables come from the JSON and the
normalize table comes from the engine, so a shape-rule change is `gen_rust_tables.py` →
`maturin develop` → `gen_normalize_table.py` → `gen_rust_tables.py` again (the normalize
table is compiled in too) → `maturin develop`:

```sh
python python/scripts/gen_rust_tables.py            # regenerate src/generated/
python python/scripts/gen_rust_tables.py --check    # CI freshness check
```

Compatibility fixtures (`tests/golden/`, after an intentional shaping or canonical change):

```sh
python python/scripts/gen_compat_goldens.py          # regenerate both fixtures
python python/scripts/gen_compat_goldens.py --check  # CI freshness check
```

Commit the regenerated JSONs along with a changelog note referencing the source version.

## Schema versioning

`schema_version: 1` is the initial schema. Incompatible changes (field removal, type changes, semantic shifts) increment this. Additive changes (new optional fields) do not.

Consumers should check `schema_version` on load and fail loudly on unknown values.

## License

The shaping data is derived from UTN #57 and the mongfontbuilder project. Use under the SIL Open Font License 1.1 — consistent with the upstream sources.
