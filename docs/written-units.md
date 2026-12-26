# Written units (`WrittenUnit`) reference

Authoritative reference for every variant of the [`WrittenUnit`](../src/generated/enums.rs) enum in **mongol-norm** (Hudum / Traditional Mongolian, `Locale::Mng`, canonical policy `mng-canonical/7`).

A **written unit** is an opaque Hudum glyph-form identifier (serialized as a PascalCase contract string via `WrittenUnit::as_str()` in Rust, `str` in Python, and `+`-joined strings in the CLI). `Shaper::shape()` maps a Mongolian word to its **canonical written-unit sequence**: a single-pass visual-equivalence fingerprint of the visible word (`expand(E1–E13) → canonical_controls`).

> **Annotation convention:** Wherever a Mongolian example below contains invisible control characters (`MVS`, `NNBSP`, `ZWJ`, `ZWNJ`) or Free Variation Selectors (`FVS1–4`), its nominal character sequence is given in lowercase `[alias, ...]` notation — for example `‍ᠭ᠌` `[zwj, g, fvs2]`.

## Contents

- [Summary and counts](#summary-and-counts)
- [Unit flow across APIs](#unit-flow-across-apis)
- [Reachable letter units in `Shaper::shape()` (35)](#reachable-letter-units-in-shapershape-35)
- [Reachable structural control units in `Shaper::shape()` (4)](#reachable-structural-control-units-in-shapershape-4)
- [Units that never appear in `Shaper::shape()` (3)](#units-that-never-appear-in-shapershape-3)
- [Duplicate expansion and cross-unit visual equivalences (`E1–E13`) and normalization contraction (`C1–C4`)](#duplicate-expansion-and-cross-unit-visual-equivalences-e1e13-and-normalization-contraction-c1c4)
- [See also](#see-also)

---

## Summary and counts

`WrittenUnit::ALL` contains **42** variants in sorted contract-name order:

| Group | Count | Variants |
|---|---|---|
| Reachable in `Shaper::shape()` — **letter units** | **35** | `A`, `Aa`, `B`, `C`, `Ch`, `D`, `F`, `G`, `Gx`, `H`, `Hr`, `Hx`, `I`, `Ix`, `J`, `K`, `K2`, `L`, `M`, `N`, `O`, `P`, `R`, `Rh`, `S`, `Sh`, `Sz`, `T`, `U`, `Ue`, `Ux`, `W`, `Y`, `Z`, `Zr` |
| Reachable in `Shaper::shape()` — **structural control units** | **4** | `Mvs`, `Nirugu`, `Zwj`, `Zwnj` |
| **Total reachable in `Shaper::shape()`** | **39** | 35 letter units + 4 structural controls |
| **Never appearing in `Shaper::shape()`** (unconditionally expanded away) | **3** | `B2` (E7), `Cr` (E5), `Dd` (E1–E2) |
| **Total `WrittenUnit` enum variants** | **42** | 39 reachable + 3 expanded-away |

These exact sets and every witness word in the tables below are verified automatically against the engine by [`tests/written_units_doc.rs`](../tests/written_units_doc.rs).

---

## Unit flow across APIs

Shaping and normalization share the same rule definitions (`src/duplicates.rs`, `src/controls.rs`), while keeping expansion and contraction strictly separated:

```text
Nominal Unicode text
  │
  ▼ tokenize + assign_positions + UTN #57 rules (src/rules.rs)
Raw written units ──────────────────────► shape_raw() / shape_detailed_raw() / trace().written_by_token
  │                                       (all 42 WrittenUnit variants possible; all raw controls kept)
  ▼ expand (E1–E13, single pass)
  ▼ canonical_controls (dedup + ZWJ drop + ZWNJ drop w/ Z-Keep, until stable)
Canonical shape ────────────────────────► shape() / shape_str() / shape_detailed() / trace().shape
  │                                       FontShaper::shape() / canonical_units() / canonical_positioned_units()
  │                                       (39 reachable variants only; never B2, Cr, Dd)
  ▼ contract (C1–C4, chain-tail only, private to normalization)
  ▼ split at surviving Zwnj → encode each segment via MNG.normalize.json → verify round-trip
Canonical Unicode text ─────────────────► normalize() / normalize_text()
                                          normalize_written_units() / normalize_positioned_written_units()
```

### API comparison

| Rust API | Python API | Input | Output | `expand` (E1–E13) | `canonical_controls` | `contract` (C1–C4) | `B2`/`Cr`/`Dd` in output? |
|---|---|---|---|---|---|---|---|
| `Shaper::shape` | `shape` | Word `&str` | `Vec<WrittenUnit>` / `list[str]` | Yes | Yes | No | Never |
| `Shaper::shape_str` | `shape_str` | Word `&str` | `+`-joined `String` | Yes | Yes | No | Never |
| `Shaper::shape_detailed` | `shape_detailed` | Word `&str` | Per-token details (`written` aligned with `shape`) | Yes | Yes | No | Never |
| `Shaper::canonical_units` | `canonical_units` | `&[WrittenUnit]` | `Vec<WrittenUnit>` / `list[str]` | Yes | Yes | No | Never |
| `Shaper::canonical_positioned_units` | `canonical_positioned_units` | `&[PositionedWrittenUnit]` | `Vec<WrittenUnit>` / `list[str]` | Yes | Yes | No | Never |
| `FontShaper::shape` (feature `font`) | — | Word `&str` | `Vec<WrittenUnit>` | Yes | Yes | No | Never |
| `Shaper::trace` | `trace` | Word `&str` | `ShapeTrace` (`written_by_token` raw; `shape` canonical) | `shape` only | `shape` only | No | `written_by_token` only |
| `Shaper::shape_raw` *(hidden)* | `_shape_raw` | Word `&str` | `Vec<WrittenUnit>` / `list[str]` | No | No | No | Yes |
| `Shaper::shape_detailed_raw` *(hidden)* | `_shape_detailed_raw` | Word `&str` | Per-token raw details (`written` aligned with `shape_raw`) | No | No | No | Yes |
| `Shaper::normalize` / `normalize_text` | `normalize` / `normalize_text` | Word / free-form `&str` | Canonical Unicode `String` | Yes | Yes | Yes (internal) | N/A (Unicode output) |
| `Shaper::normalize_written_units` | `normalize_written_units` | `&[WrittenUnit]` (accepts all 42) | Canonical Unicode `String` | Yes | Yes | Yes (internal) | N/A (Unicode output) |
| `Shaper::normalize_positioned_written_units` | `normalize_positioned_written_units` | `&[PositionedWrittenUnit]` | Canonical Unicode `String` | Yes | Yes | Yes (internal) | N/A (Unicode output) |

---

## Reachable letter units in `Shaper::shape()` (35)

### Position definitions and key exclusions

The table below distinguishes two position concepts:

1. **`shape()` chain positions (`isol`, `init`, `medi`, `fina`)**: The slot position of each letter unit inside a contiguous letter chain delimited by structural controls (`Mvs`, `Nirugu`, `Zwj`, `Zwnj`), where an adjacent joiner (`Nirugu` or `Zwj`) pads that side of the chain (the same `slot_position` convention used by `expand`, `canonical_controls`, `contract`, and `normalize`). Positions are listed for standard Hudum input (the 35 `MNG` letters plus controls).
2. **HUD positioned inventory (`positioned_written_units()`)**: The authoritative `(unit, position)` pairs accepted by `canonical_positioned_units()` and `normalize_positioned_written_units()`. Isolated consonants borrow their `init` form in the font inventory — for example, bare `ᠹ` shapes to `[F]` (chain position `isol`), while the HUD inventory carries `F` at `init, medi, fina` only.

**Positional and contextual exclusions introduced by `expand` (E1–E13) in `Shaper::shape()`:**

- **`A`** never appears at `isol` (**E9** expands standalone `A:isol` → `A+Aa`; `shape_raw()` still emits `A:isol`).
- **`B`** never appears at `isol` or as lone `[Zwj*] B [Zwj+]` (**E10** unifies lone `B` → `U`; `shape_raw()` still emits `B:isol`, while joined `B:init`/`B:medi` and tailed `B:fina` stay `B`).
- **`G`** never appears at `isol`, lone `[Zwj*] G [Zwj+]`, or `fina` (**E11** unifies lone `G` → `I`, and **E6** expands every `G:fina`, including lone `Zwj+G` and word-final `ng`, to `I+Aa`; `shape_raw()` still emits `G:isol` and `G:fina`).
- **`H`** never appears at `medi` (**E3** expands `H:medi` → `A+A`; `shape_raw()` still emits `H:medi`).
- **`Hx`** never appears at `medi` (**E4** expands `Hx:medi` → `N+N`; `shape_raw()` still emits `Hx:medi`).
- **`Zr`** never appears at `medi` or `fina` (**E12** merges `Zr:medi` → `Hr`, and **E13** merges `Zr:fina` → `Hr+Zwj`; `shape_raw()` still emits `Zr` in all four positions, while `Zr:isol` and `Zr:init` stay `Zr`).
- **`Aa`** appears only at `isol` and `fina`, and at chain-final `fina` (no right joiner) can **never** immediately follow one of the 7 bowed written units (`B`, `P`, `F`, `G`, `Gx`, `K`, `K2`) in the same chain or across `Zwj+` (**E8** expands `<bowed> [Zwj*] Aa:fina` → `<bowed> [Zwj*] A+Aa`). A non-ZWJ boundary (`Mvs`, `Nirugu`, or Z-Keep `Zwnj`) still separates `<bowed>` from `Aa`, as in `ᠫ‌ᠠ᠌` `[p, zwnj, a, fvs2]` → `P+Zwnj+Aa` (and `ᠪ‌ᠠ᠌` `[b, zwnj, a, fvs2]` → `U+Zwnj+Aa`).
- **The 7 Hudum bowed written units (圆头书写单位)** are **`B`, `P`, `F`, `G`, `Gx`, `K`, `K2`** (marked `[bowed]` below).

### Complete table of reachable letter units (35)

| Enum / `as_str()` | `shape()` chain positions (Hudum) | `shape_raw()` & HUD inventory notes | Glyph form & source nominal letters | Verified `Shaper::shape()` example |
|---|---|---|---|---|
| `WrittenUnit::A` / `A` | `init`, `medi`, `fina` | **No `isol` in `shape()`** (E9 expands `A:isol → A+Aa`); `shape_raw()` and HUD inventory have `isol, init, medi, fina`. | Tooth / crown / final tail. From `a` (`U+1820`), `e` (`U+1821`), `n` (`U+1828`), initial crowns of `i`/`o`/`u`/`oe`/`ue`/`ee`/`ng`/`hh`, and expansions E1–E3, E8. | `ᠰᠠᠢᠨ` → `S+A+I+I+A`; `ᠡ` → `A+Aa` |
| `WrittenUnit::Aa` / `Aa` | `isol`, `fina` | Same as `shape_raw()` and HUD inventory; **E8 forbids `<bowed> [Zwj*] Aa:fina`** (must follow non-bowed unit, `Mvs`, `Nirugu`, or `Zwnj`). | Chachlag (`isol`) or swung final tail (`fina`). From `a` (`U+1820`), `e` (`U+1821`), and expansions E6–E9. | `ᠲᠠᠯ᠎ᠠ` `[t, a, l, mvs, a]` → `T+A+L+Mvs+Aa`; `ᠨᠠ᠋` `[n, a, fvs1]` → `N+Aa` |
| `WrittenUnit::B` / `B` | `init`, `medi`, `fina` | `[bowed]` **No `isol` in `shape()`** (E10 unifies lone `B` → `U`); `shape_raw()` has `isol, init, medi, fina`; HUD inventory: `init, medi, fina`. | Closed bow consonant `ba`. From `b` (`U+182A`). | `ᠪᠢᠴᠢᠭ` → `B+I+Ch+I+I+Aa`; `ᠠᠪ` → `A+A+B` |
| `WrittenUnit::C` / `C` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Galik `tsa` consonant. From `c` (`U+183C`). | `ᠼᠠᠭ` → `C+A+H` |
| `WrittenUnit::Ch` / `Ch` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Forked consonant `cha`. From `ch` (`U+1834`). | `ᠴᠢ` → `Ch+I` |
| `WrittenUnit::D` / `D` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Belly-loop dental `da`/`ta` (non-`T` form). From `d` (`U+1833`), medial `t+fvs2` (`U+1832`). | `ᠠᠯᠳᠠ` → `A+A+L+D+A`; `ᠳ` → `D` |
| `WrittenUnit::F` / `F` | `isol`, `init`, `medi`, `fina` | `[bowed]` HUD inventory: `init, medi, fina`. | Hooked closed bow `fa`. From `f` (`U+1839`). | `ᠹᠠ` → `F+A+Aa`; `ᠹ` → `F` |
| `WrittenUnit::G` / `G` | `init`, `medi` | `[bowed]` **No `isol` or `fina` in `shape()`** (E11 unifies lone `G` → `I`; E6 expands `G:fina → I+Aa`); `shape_raw()` has `isol, init, medi, fina`; HUD inventory: `init, medi, fina`. | Feminine/velar bow `ga`/`qa` (and second unit of `ng` in non-final positions). From `g` (`U+182D`), `h` (`U+182C`), `ng` (`U+1829`). | `ᠭᠡᠷ` → `G+A+R`; `ᠮᠣᠩᠭᠣᠯ` → `M+O+A+G+N+N+O+L` |
| `WrittenUnit::Gx` / `Gx` | `isol`, `init`, `medi` | `[bowed]` Same as `shape_raw()`; HUD inventory: `init, medi`. | Double-dotted feminine velar bow. From `g+fvs4` (`U+182D`), `h+fvs4` (`U+182C`). | `ᠭ᠏ᠡᠷ` `[g, fvs4, e, r]` → `Gx+A+R` |
| `WrittenUnit::H` / `H` | `isol`, `init`, `fina` | **No `medi` in `shape()`** (E3 expands `H:medi → A+A`); `shape_raw()` has `isol, init, medi, fina`; HUD inventory: `init, medi, fina`. | Undotted masculine velar `qa`/`ga` (initial crown-double-tooth or final tail). From `h` (`U+182C`), `g` (`U+182D`). | `ᠬᠣᠳᠠ` → `H+O+D+A`; `ᠲᠠᠬ` → `T+A+H` |
| `WrittenUnit::Hr` / `Hr` | `medi`, `fina` | Same as `shape_raw()` and HUD inventory (`hh`/`lh` prepend `A`/`L` at `isol`/`init`; isolated `ᠾ`/`ᡀ`, final `ᡀ`, and post-letter/Nirugu final `ᡁ` emit `Hr+Zwj`; medial `ᡁ` merges to `Hr`; segment-initial short hook `‍ᠾ‍`/`‍ᠾᠠ` unifies to `Zr` via E14, while lone `‍ᠾ` stays `Zwj+Hr`). | Galik `haa`/`lha` lower hook. From `hh` (`U+183E`), `lh` (`U+1840`), and E12–E13 (`Zr:medi` / `Zr:fina`). | `ᠾᠠ` → `A+Hr+A`; `ᠾ` → `A+Hr+Zwj`; `ᠠᠾ` → `A+A+Hr`; `ᠠᡁ` → `A+A+Hr+Zwj` |
| `WrittenUnit::Hx` / `Hx` | `isol`, `init`, `fina` | **No `medi` in `shape()`** (E4 expands `Hx:medi → N+N`); `shape_raw()` has `isol, init, medi, fina`; HUD inventory: `init, medi, fina`. | Double-dotted masculine velar `ga`/`qa`. From `g` (`U+182D`), `h` (`U+182C`). | `ᠭᠠ` → `Hx+A`; `ᠡᠨᠡᠭ᠍` `[e, n, e, g, fvs3]` → `A+N+A+Hx` |
| `WrittenUnit::I` / `I` | `isol`, `init`, `medi`, `fina` | Same as `shape_raw()` and HUD inventory. | Shin / vertical hook (right-open bow at `isol`/`fina`). From `i` (`U+1822`), `j` (`U+1835`), `y` (`U+1836`), `oe`/`ue` (`U+1825`/`U+1826`), E6 (`G:fina → I+Aa`), and E11 (lone `G → I`). | `ᠢᠷᠡ` → `A+I+R+A`; `ᠢ᠋` `[i, fvs1]` → `I`; `ᠭ᠌` `[g, fvs2]` → `I` |
| `WrittenUnit::Ix` / `Ix` | `isol` | Same as `shape_raw()` and HUD inventory (`isol` only). | Special isolated `i` variant (`i+fvs2`). From `i` (`U+1822`). | `ᠢ᠌` `[i, fvs2]` → `Ix` |
| `WrittenUnit::J` / `J` | `medi`, `fina` | Same as `shape_raw()` and HUD inventory (`j` at `isol`/`init` emits `I`). | Medial/final cross-stroke `ja`. From `j` (`U+1835`). | `ᠠᠵᠢᠯ` → `A+A+J+I+L`; `ᠠᠵ` → `A+A+J` |
| `WrittenUnit::K` / `K` | `isol`, `init`, `medi`, `fina` | `[bowed]` HUD inventory: `init, medi, fina`. | Galik `kha` open-stem bow. From `k` (`U+183B`). | `ᠻᠢᠨᠣ` → `K+I+N+U` |
| `WrittenUnit::K2` / `K2` | `isol`, `init`, `medi`, `fina` | `[bowed]` HUD inventory: `init, medi, fina`. | Galik `ka` notched bow. From `k2` (`U+183A`). | `ᠺᠢ` → `K2+I` |
| `WrittenUnit::L` / `L` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Horned consonant `la` (and first unit of `lh`). From `l` (`U+182F`), `lh` (`U+1840`). | `ᠯᠠᠯᠠ` → `L+A+L+A` |
| `WrittenUnit::M` / `M` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Left-pointing horn `ma`. From `m` (`U+182E`). | `ᠮᠣᠷᠢᠨ` → `M+O+R+I+A` |
| `WrittenUnit::N` / `N` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Dotted tooth `na`. From `n` (`U+1828`), and E4 (`Hx:medi → N+N`). | `ᠨᠣᠮ` → `N+O+M`; `ᠠᠷᠭᠠᠯ` → `A+A+R+N+N+A+L` |
| `WrittenUnit::O` / `O` | `init`, `medi`, `fina` | Same as `shape_raw()` and HUD inventory (**no `isol` in Hudum**; bare `o`/`u` emit `A+O` or `U`, and `O:isol` has no canonical table encoding). | Rounded vowel belly. From `o` (`U+1823`), `u` (`U+1824`), `oe` (`U+1825`), `ue` (`U+1826`), `w` (`U+1838`), and expansions E1–E2, E5, E7. | `ᠮᠣᠷᠢᠨ` → `M+O+R+I+A`; `ᠤ᠋ᠷ` `[u, fvs1, r]` → `O+R`; `ᠣ` → `A+O` |
| `WrittenUnit::P` / `P` | `isol`, `init`, `medi`, `fina` | `[bowed]` HUD inventory: `init, medi, fina`. | Ear-hooked closed bow `pa`. From `p` (`U+182B`). | `ᠫᠠ` → `P+A+Aa` |
| `WrittenUnit::R` / `R` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Crossed-tooth consonant `ra`. From `r` (`U+1837`). | `ᠠᠷᠠᠳ` → `A+A+R+A+O+A` |
| `WrittenUnit::Rh` / `Rh` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Galik `zra` consonant. From `rh` (`U+183F`). | `ᠿᠠ` → `Rh+A` |
| `WrittenUnit::S` / `S` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Undotted sibilant `sa` (and `sh` before `i`). From `s` (`U+1830`), `sh` (`U+1831`). | `ᠰᠠᠢᠨ` → `S+A+I+I+A` |
| `WrittenUnit::Sh` / `Sh` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Double-dotted sibilant `sha`. From `sh` (`U+1831`). | `ᠱᠠᠷᠠ` → `Sh+A+R+A` |
| `WrittenUnit::Sz` / `Sz` | `fina` | Same as `shape_raw()` and HUD inventory (`fina` only). | Special final `sa` tail (`s+fvs1`). From `s` (`U+1830`). | `ᠤᠯᠤᠰ᠋` `[u, l, u, s, fvs1]` → `A+O+L+O+Sz` |
| `WrittenUnit::T` / `T` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Flagged dental `ta`/`da`. From `t` (`U+1832`), initial/isolated `d` (`U+1833`). | `ᠲᠠᠯ᠎ᠠ` `[t, a, l, mvs, a]` → `T+A+L+Mvs+Aa` |
| `WrittenUnit::U` / `U` | `isol`, `fina` | Same as `shape_raw()` and HUD inventory. | Closed round bowl (`isol`/`fina`). From `o` (`U+1823`), `u` (`U+1824`), `oe` (`U+1825`), `ue` (`U+1826`), `w` (`U+1838`), and E10 (lone `B → U`). | `ᠤᠰᠤ` → `A+O+S+U`; `ᠤ᠋` `[u, fvs1]` → `U`; `ᠪ` → `U` |
| `WrittenUnit::Ue` / `Ue` | `fina` | Same as `shape_raw()` and HUD inventory (`fina` only; isolated `oe`/`ue` emit `A+Ue`). | Final feminine rounded vowel with shin-tail. From `oe` (`U+1825`), `ue` (`U+1826`). | `ᠨᠦ` → `N+Ue`; `ᠥ` → `A+Ue` |
| `WrittenUnit::Ux` / `Ux` | `isol` | Same as `shape_raw()` and HUD inventory (`isol` only). | Special isolated `u`/`ue` variant (`u+fvs2` / `ue+fvs3`). From `u` (`U+1824`), `ue` (`U+1826`). | `ᠤ᠌` `[u, fvs2]` → `Ux` |
| `WrittenUnit::W` / `W` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Looped hook `wa` / `ee`. From `w` (`U+1838`), `ee` (`U+1827`). | `ᠸᠠ` → `W+A`; `ᠧᠷᠡ` → `A+W+R+A` |
| `WrittenUnit::Y` / `Y` | `isol`, `init`, `medi` | Same as `shape_raw()`; HUD inventory: `init, medi` (final `y` always emits `I`). | Hooked consonant `ya`. From `y` (`U+1836`). | `ᠶᠠᠪᠤ` → `Y+A+B+O`; `ᠪᠠᠶᠠᠨ` → `B+A+Y+A+A` |
| `WrittenUnit::Z` / `Z` | `isol`, `init`, `medi`, `fina` | HUD inventory: `init, medi, fina`. | Galik `za` consonant. From `z` (`U+183D`). | `ᠽᠠ` → `Z+A` |
| `WrittenUnit::Zr` / `Zr` | `isol`, `init` | **No `medi` or `fina` in `shape()`** (E12 merges `Zr:medi → Hr`; E13 merges post-letter/Nirugu `Zr:fina → Hr+Zwj`; E14 unifies segment-initial `Zwj+ Hr`/`Zr` short hooks into `Zr`); `shape_raw()` has `isol, init, medi, fina`; HUD inventory: `init` only. | Galik `zhi` consonant (and segment-initial short hook from E14). From `zr` (`U+1841`) and segment-initial `‍ᠾ‍`/`‍ᠾᠠ`. | `ᡁ` → `Zr`; `ᡁᠠ` → `Zr+A` |

> **Note on non-Hudum Mongolian-block characters:** `Shaper::shape()` accepts any code point in `U+1800..=U+18AF` (except punctuation `U+1800..=U+1809` and digits `U+1810..=U+1819`). Non-Hudum letters (Todo, Sibe, Manchu, Ali Gali, or unassigned `U+181A..=U+181F`) participate in joining position assignment yet resolve to zero units (`[]`), which can shift a neighbouring Hudum unit's chain position (for example exposing `O:isol`, `Hr:isol`, `J:isol`, `Sz:isol`, `Ue:isol`, `Gx:fina`, or `Y:fina`). Even on such inputs, `A:isol`, `B:isol`, `G:isol`, `G:fina`, `H:medi`, `Hx:medi`, `Zr:medi`, `Zr:fina`, `<bowed> [Zwj*] Aa:fina`, `B2`, `Cr`, and `Dd` can **never** appear in `Shaper::shape()`. `FontShaper` rejects non-Hudum block characters with `Error::UnsupportedChar`.

---

## Reachable structural control units in `Shaper::shape()` (4)

`WrittenUnit::is_structural()` returns `true` for exactly these 4 variants. In `Shaper::shape()`, they are post-processed by `canonical_controls` *after* single-pass visual equivalence expansion (`E1–E14`).

| Enum / `as_str()` | Source code point(s) | Merging / dedup | When retained in `Shaper::shape()` | Verified `Shaper::shape()` example |
|---|---|---|---|---|
| `WrittenUnit::Mvs` / `Mvs` | `U+180E` (MVS), `U+202F` (NNBSP — folded to `Mvs` at tokenization) | Consecutive `Mvs` merge to one (`Mvs+ → Mvs`, including across dropped `Zwj`/`Zwnj`). | **Always retained** (one per run, including at word edges or standalone). | `ᠲᠠᠯ᠎ᠠ` `[t, a, l, mvs, a]` → `T+A+L+Mvs+Aa`; `ᠲᠠᠯ ᠠ` `[t, a, l, nnbsp, a]` → `T+A+L+Mvs+Aa` |
| `WrittenUnit::Nirugu` / `Nirugu` | `U+180A` (Mongolian Nirugu) | **Never merged** (count and order strictly preserved). | **Always retained** (visible stem extender providing cursive connection on both sides). | `ᠬ᠊` `[h, nirugu]` → `H+Nirugu`; `ᠠ᠊᠊ᠠ` `[a, nirugu, nirugu, a]` → `A+A+Nirugu+Nirugu+A` |
| `WrittenUnit::Zwj` / `Zwj` | `U+200D` (Zero Width Joiner), plus virtual edge `Zwj` emitted for borrowed-form glyphs whose visual outline differs from their joining slot | Consecutive `Zwj` collapse to one, then filtered to fixed point. | Retained **only** when `[Zwj]` is the entire shape, or at a segment edge (`start`/`end`/`Mvs`/`Zwnj`) where the adjacent letter's joined and unjoined glyphs are not reviewed as equivalent (including borrowed-form glyphs such as isolated `ᠨ᠋`, `ᠵ`, `ᠶ᠋`, `ᠾ`, `ᡀ`, initial/isolated `ᠩ`, final `ᡀ`, and final `ᡁ` → `Hr+Zwj`). | `‍ᠨᠠ` `[zwj, n, a]` → `Zwj+N+A`; `ᠠᠯ‍` `[a, l, zwj]` → `A+A+L+Zwj`; `ᠡ‍` `[e, zwj]` → `A+Zwj` |
| `WrittenUnit::Zwnj` / `Zwnj` | `U+200C` (Zero Width Non-Joiner) | Consecutive `Zwnj` collapse to one, then scanned left-to-right across rounds until stable. | Retained **only** when `[Zwnj]` is the entire shape, when protected by the **Z-Keep ligature guard** (`<bowed> [Zwj*] Zwnj [Zwj*] Aa` at chain end), or when removing it changes an immediate letter's position outside the 4 reviewed equivalence tables. | `ᠫ‌ᠠ᠌` `[p, zwnj, a, fvs2]` → `P+Zwnj+Aa`; `ᠪ‌ᠠ᠌` `[b, zwnj, a, fvs2]` → `U+Zwnj+Aa`; `ᠨᠦ‌ᠬ᠊` `[n, ue, zwnj, h, nirugu]` → `N+Ue+Zwnj+G+Nirugu` |

### Retention and drop rules in detail

- **`Mvs`**: Acts as both a joining boundary and a context barrier for vowel harmony / gender markers (except MVS-specific chachlag and particle rules). `U+202F` (NNBSP) is folded to `Mvs` at tokenization. Consecutive `Mvs` runs collapse to a single `Mvs` (`Mvs+Zwnj+Mvs → Mvs`).
- **`Nirugu`**: Supplies cursive joining on both sides without blocking context rules. Because `Nirugu` already joins, any `Zwj` directly adjacent to `Nirugu` is dropped. `Nirugu` itself is never dropped or merged.
- **`Zwj`**: Always dropped next to `Nirugu`, between two letter units (interior of a segment), or when surrounded only by boundaries (`start`/`end`/`Mvs`/`Zwnj`, unless `[Zwj]` is the entire shape). At a segment edge next to a letter `U`, `Zwj` is dropped iff `U` belongs to the matching reviewed Hudum table in [`src/redundant_zwj.rs`](../src/redundant_zwj.rs):
  - Segment-initial before `U` + more (`medi → init`, `INITIAL_BEFORE_LETTER`, 20 units): `B C Ch D F G Gx I K K2 O P R Rh S Sh T W Y Z`.
  - Segment-initial before lone `U` (`fina → isol`, `INITIAL_ALONE`, 3 units): `Aa I U`.
  - Segment-final after more + `U` (`medi → fina`, `FINAL_AFTER_LETTER`, 1 unit): `O`.
  - Segment-final after lone `U` (`init → isol`, `FINAL_ALONE`, 22 units): `C Ch D F Gx H Hx K K2 L M N P R Rh S Sh T W Y Z Zr`.
- **`Zwnj`**: Breaks the joining chain like `Mvs` while remaining transparent to UTN #57 context rules. Dropped next to `Mvs`, at word start/end (except lone `[Zwnj]`), between joiners, or when every affected immediate letter neighbor stays equivalent under the 4 reviewed tables in [`src/redundant_zwnj.rs`](../src/redundant_zwnj.rs) (`INIT_TO_MEDI`, `FINA_TO_MEDI`, `ISOL_TO_FINA`, `ISOL_TO_INIT`). **Never dropped** when the **Z-Keep guard** matches: skipping any adjacent `Zwj*`, left is `<bowed>` (`B P F G Gx K K2`) and right is a chain-final `Aa` (followed by end-of-word, `Mvs`, or `Zwnj`), because removing it would trigger the tooth-forming `<bowed>+Aa:fina` ligature (`ᠫ‌ᠠ᠌` `[p, zwnj, a, fvs2]` stays `P+Zwnj+Aa`, and `ᠪ‌ᠠ᠌` `[b, zwnj, a, fvs2]` becomes `U+Zwnj+Aa`).

See [`docs/internals.md`](internals.md#control-character-post-processing) for the complete control-policy loop and edge-case walkthroughs.

---

## Units that never appear in `Shaper::shape()` (3)

Exactly **3** variants of `WrittenUnit` exist in the enum and in `MNG.json` / `MNG.normalize.json`, yet **never** appear in the output of `Shaper::shape()` (nor in `shape_str()`, `shape_detailed()`, `FontShaper::shape()`, `canonical_units()`, `canonical_positioned_units()`, or `trace().shape`):

| Enum / `as_str()` | Expansion rule in `expand` | Expands to | Why absent from `Shaper::shape()` | Where it appears | Verified witness (`shape_raw` → `shape` / `normalize`) |
|---|---|---|---|---|---|
| `WrittenUnit::B2` / `B2` | **E7** (all positions) | `O+Aa` | Unconditionally expanded to `O+Aa` in every position before `canonical_controls`, which only removes controls and can never recreate `B2`. | `shape_raw()`, `shape_detailed_raw()`, `trace().written_by_token`, `MNG.json`, `MNG.normalize.json`, `known_written_units()`, `positioned_written_units()` (`B2:fina`), accepted as input by `canonical_units()` / `normalize_written_units()`, and produced internally by `contract()` rule **C3** inside `normalize()` (including standalone `O+Aa → Zwj+B2` → `‍ᠪ᠋` `[zwj, b, fvs1]`). | `᠊ᠪ᠋` `[nirugu, b, fvs1]`: raw `Nirugu+B2` → shape `Nirugu+O+Aa` → norm `᠊ᠪ᠋` `[nirugu, b, fvs1]`; `‍ᠪ᠋` `[zwj, b, fvs1]`: raw `Zwj+B2` → shape `O+Aa` → norm `‍ᠪ᠋` `[zwj, b, fvs1]` |
| `WrittenUnit::Cr` / `Cr` | **E5** (all positions) | `O+O` | Unconditionally expanded to `O+O` in every position (`isol`, `init`, `medi`, `fina`) before `canonical_controls`. | `shape_raw()`, `shape_detailed_raw()`, `trace().written_by_token`, `MNG.json`, `MNG.normalize.json`, `known_written_units()`, `positioned_written_units()` (`Cr:init`), and accepted as input by `canonical_units()` / `normalize_written_units()`. Never produced by `contract()`. | `ᡂ` `[cr]`: raw `Cr` → shape `O+O` → norm `ᠤ᠋ᠣ᠋` `[u, fvs1, o, fvs1]`; `ᡂ᠊` `[cr, nirugu]`: raw `Cr+Nirugu` → shape `O+O+Nirugu` → norm `ᠤ᠋ᠣ᠊` `[u, fvs1, o, nirugu]` |
| `WrittenUnit::Dd` / `Dd` | **E1** (`medi`), **E2** (`fina`) | `O+A` | Unconditionally expanded to `O+A` in every position (`Dd` only occurs at `medi`/`fina` in `MNG.json`, and E1–E2 match all positions in `expand`). | `shape_raw()`, `shape_detailed_raw()`, `trace().written_by_token`, `MNG.json`, `MNG.normalize.json`, `known_written_units()`, `positioned_written_units()` (`Dd:medi`, `Dd:fina`), and accepted as input by `canonical_units()` / `normalize_written_units()`. Never produced by `contract()`. | `ᠠᠷᠠᠳ`: raw `A+A+R+A+Dd` → shape `A+A+R+A+O+A` → norm `ᠠ᠋ᠠᠷᠠᠣᠠ᠌` `[a, fvs1, a, r, a, o, a, fvs2]`; `ᠣᠳᠪᠣ`: raw `A+O+Dd+B+O` → shape `A+O+O+A+B+O` → norm `ᠠ᠋ᠣᠣᠠᠪᠣ᠋` `[a, fvs1, o, o, a, b, o, fvs1]` |

---

## Duplicate expansion and cross-unit visual equivalences (`E1–E14`) and normalization contraction (`C1–C4`)

All 14 visual equivalence rules live in [`src/duplicates.rs`](../src/duplicates.rs):

- **Shaping (`expand`, E1–E14)** runs once *before* `canonical_controls`:
  - **E1–E2** `Dd` → `O+A` (eliminates `Dd` completely)
  - **E3** `H:medi` → `A+A` (keeps `H:isol`, `H:init`, `H:fina`)
  - **E4** `Hx:medi` → `N+N` (keeps `Hx:isol`, `Hx:init`, `Hx:fina`)
  - **E5** `Cr` → `O+O` (eliminates `Cr` completely)
  - **E6** `G:fina` → `I+Aa` (unconditional, including lone `Zwj+G` → `Zwj+I+Aa` → `I+Aa`)
  - **E7** `B2` → `O+Aa` (unconditional, including lone `Zwj+B2` → `Zwj+O+Aa` → `O+Aa`)
  - **E8** `<bowed> [Zwj*] Aa:fina` → `<bowed> [Zwj*] A+Aa` (for `<bowed> ∈ {B, P, F, G, Gx, K, K2}`, never crossing `Nirugu`/`Mvs`/`Zwnj`)
  - **E9** `A:isol` → `A+Aa` (standalone `A` with no adjacent joiner)
  - **E10** Lone `B` (`[B]`, `[B, Zwj+]`, `[Zwj+, B, Zwj+]`) → `U` (unifies `U:isol | B:init | B:medi | U:fina`; keeps joined `B:init`/`B:medi` and tailed `B:fina` `[Zwj, B]`)
  - **E11** Lone `G` (`[G]`, `[G, Zwj+]`, `[Zwj+, G, Zwj+]`) → `I` (unifies `I:isol | G:init | G:medi | I:fina`; keeps joined `G:init`/`G:medi` as `G` and `[I, Zwj]` untouched)
  - **E12** `Zr:medi` → `Hr` (after a letter or `Nirugu`; keeps `Zr:isol` and `Zr:init`)
  - **E13** `Zr:fina` → `Hr+Zwj` (after a letter or `Nirugu`; medial-hook `Hr`, distinct from long-tailed `Hr:fina`)
  - **E14** Segment-initial `Zwj+ (Hr|Zr)` → `Zr` / `Zr <rest>` (when the outer left boundary before `Zwj+` is word start, `Mvs`, or `Zwnj`, never a letter or `Nirugu`: collapses lone `[Zwj+, Hr, Zwj+]`, `[Zwj+, Zr]`, `[Zwj+, Zr, Zwj+]` to `[Zr]` and strips leading `Zwj+` before `Hr`/`Zr` followed by letters/`Nirugu` while rewriting chain-initial `Hr`/`Zr` to `Zr`; excludes lone `[Zwj+, Hr]` which draws long-tailed `Hr:fina`)
- **Normalization (`contract`, C1–C4)** runs *only* inside `src/normalize.rs` right before `MNG.normalize.json` lookup (never in `shape()`):
  - **C1** standalone `A+Aa` → `A:isol`
  - **C2** `<bowed>+A+Aa` (chain-final, same chain) → `<bowed>+Aa:fina`
  - **C3** chain-final `O+Aa` → `B2:fina` (or `Zwj+B2` → `‍ᠪ᠋` `[zwj, b, fvs1]` when standalone `[O, Aa]`, for suffix stability)
  - **C4** chain-final `I+Aa` → `G:fina` (or `Zwj+G` → `‍ᠭ᠌` `[zwj, g, fvs2]` when standalone `[I, Aa]`, for suffix stability)

Full witness tables, termination arguments, and exhaustive single-pass invariants are documented in [`docs/internals.md`](internals.md#duplicate-encodings) and [`docs/data-format.md`](data-format.md#consuming-it-the-normalize-algorithm).

---

## See also

- [README](../README.md) — quick start and concise overview
- [`docs/internals.md`](internals.md) — UTN #57 shaping pipeline, control post-processing, duplicate encodings, normalization strategy, and font backend
- [`docs/data-format.md`](data-format.md) — JSON schemas (`MNG.json`, `MNG.normalize.json`) and portable normalization algorithm
- [`docs/development.md`](development.md) — repository layout, tests, and generator checks
