# mongol-norm

[![crates.io](https://img.shields.io/crates/v/mongol-norm.svg)](https://crates.io/crates/mongol-norm)
[![docs.rs](https://img.shields.io/docsrs/mongol-norm)](https://docs.rs/mongol-norm)
[![PyPI](https://img.shields.io/pypi/v/mongol-norm.svg)](https://pypi.org/project/mongol-norm/)
[![Test](https://github.com/Satsrag/mongol-norm/actions/workflows/test.yml/badge.svg)](https://github.com/Satsrag/mongol-norm/actions/workflows/test.yml)

[English](#english) | [中文](#中文)

---

<a id="english"></a>
## English

**mongol-norm** is a Traditional Mongolian (Hudum) same-shape comparison and normalization tool.
It is implemented according to the Mongolian shaping rules of UTN #57 (GB/T 25914—2023). It
converts Mongolian text that has the same written form but different Unicode encodings into a
unified encoding, making search, deduplication, and corpus processing easier. Rust crate with
zero dependencies, plus a Python package and a CLI.

### Input requirements

This library is intended for Mongolian text under the UTN #57 (GB/T 25914—2023) rules. Text that
uses other standards or encodings — for example Delehi, Oyun, and Menk related to
GB/T 25914—2010, as well as Menk old shape codes, ZCode, Zvvnmod, and the like — must first be
converted to UTN #57 (GB/T 25914—2023) before this library can be used. For encoding conversion,
you may consider [`mongol-convert`](https://github.com/Satsrag/mongol-convert); that library is
also currently in Beta, so use it with care and verify the conversion results.

### An example

The following spellings look the same, but their Unicode encodings differ, so a direct string
comparison treats them as different text. mongol-norm can tell that they have the same shape
and produce the same normalized result.

![Five encodings of sain all normalizing to the same canonical form](assets/sain-variants.png)

### Web playground

**[Try it online →](https://www.satsrag.dev/norm/)** — enter Mongolian text to see `shape`,
`norm`, Unicode code points, and vertical previews. Everything runs in your browser.

The [web playground](https://github.com/Satsrag/mongol-norm/blob/main/web/README.md) runs the Rust engine and renders input and
normalized text with the bundled `hudum.otf`. From this repository, run
`npm --prefix web run dev`, then open <http://127.0.0.1:4173> (see the web README for build prerequisites).

### Install

**Rust** (MSRV 1.82, zero dependencies, also builds for `wasm32-unknown-unknown`):

```bash
cargo add mongol-norm
```

or in `Cargo.toml`:

```toml
[dependencies]
mongol-norm = "0.5.2"
```

**Python** (CPython ≥ 3.9, no runtime dependencies, no Rust toolchain needed):

```bash
pip install mongol-norm
```

Prebuilt wheels cover Linux x86_64 / aarch64 (glibc and musl), macOS x86_64 / Apple silicon and
Windows x64. On other platforms pip builds from the source distribution, which needs Rust ≥ 1.83.

**Command line** — either of these puts `mongol-norm` on `PATH`:

```bash
cargo install mongol-norm
pip install mongol-norm
```

### Usage

`shape` returns the [written-unit sequence](https://github.com/Satsrag/mongol-norm/blob/main/docs/written-units.md),
a fingerprint of the visible word (all nine visual duplicates unified by single-pass 1→2 expansion,
never merging, followed by control canonicalization). `same_shape` reports whether two encodings
render identically. `normalize` maps a single word to one canonical Unicode string per shape
(`mng-canonical/7`); `normalize_text` does the same for free-form text, normalizing Mongolian words
and leaving everything else unchanged. `shape_detailed` returns a per-token breakdown whose
`written` units align exactly with `shape`. `diagnose` reports UTN #57 input issues (invalid or
duplicate FVS, unconsumed MVS/NNBSP, and unsupported non-Hudum/unassigned Mongolian-block
characters) matching the visible error boxes of `hudum.otf`.

> [!WARNING]
> **Beta.** `normalize` output is a unified encoding by **glyph shape**, **not standard spelling**,
> and may change in a later release. Keep the original text; when storing normalized keys, also
> record `canonical_version()` and rebuild after a version change.

### Rust

```rust
use mongol_norm::{Error, Locale, Shaper};

fn main() -> Result<(), Error> {
    let shaper = Shaper::new(Locale::Mng);

    shaper.shape_str("ᠰᠠᠢᠨ")?;     // U+1830 (SA) U+1820 (A) U+1822 (I) U+1828 (NA) → "S+A+I+I+A"
    shaper.shape_str("ᠰᠡᠢᠨ")?;     // U+1830 (SA) U+1821 (E) U+1822 (I) U+1828 (NA) → "S+A+I+I+A"
    shaper.shape_str("ᠰᠨ᠌ᠢᠢᠨ")?;   // U+1830 (SA) U+1828 (NA) U+180C (FVS2) U+1822 (I) U+1822 (I) U+1828 (NA) → "S+A+I+I+A"
    shaper.shape_str("ᠰᠠᠶ᠋ᠢᠨ")?;   // U+1830 (SA) U+1820 (A) U+1836 (YA) U+180B (FVS1) U+1822 (I) U+1828 (NA) → "S+A+I+I+A"
    shaper.shape_str("ᠰᠠᠶ᠋ᠶ᠋ᠨ")?; // U+1830 (SA) U+1820 (A) U+1836 (YA) U+180B (FVS1) U+1836 (YA) U+180B (FVS1) U+1828 (NA) → "S+A+I+I+A"
    shaper.same_shape("ᠰᠠᠢᠨ", "ᠰᠡᠢᠨ")?;            // → true
    shaper.normalize("ᠰᠡᠢᠨ")?;                     // → "ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌"
    shaper.normalize_text("Hello ᠰᠡᠢᠨ world")?;     // → "Hello ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌ world"
    shaper.diagnose("ᠰᠠᠢᠨ")?;                      // → [] (clean UTN #57 word)
    Ok(())
}
```

Full API on [docs.rs](https://docs.rs/mongol-norm).

**Font backend** (`features = ["font"]`, Rust 1.85): the same `shape`, but computed by
[harfrust](https://github.com/harfbuzz/harfrust) (the Rust port of HarfBuzz) running the
Hudum font mongfontbuilder composes, bundled without its outlines (30 KB), instead of the
ported rules — what the reference font draws:

```rust
# #[cfg(feature = "font")] {
use mongol_norm::FontShaper;

let font = FontShaper::new();
assert_eq!(font.shape_str("ᠰᠠᠢᠨ")?, "S+A+I+I+A");
# }
# Ok::<(), mongol_norm::Error>(())
```

The default build stays dependency-free; `normalize` always uses the rule engine.

### Python

```python
from mongol_norm import MongolianShaper

shaper = MongolianShaper(locale="MNG")

shaper.shape("ᠰᠠᠢᠨ")          # U+1830 (SA) U+1820 (A) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.shape("ᠰᠡᠢᠨ")          # U+1830 (SA) U+1821 (E) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.shape("ᠰᠨ᠌ᠢᠢᠨ")        # U+1830 (SA) U+1828 (NA) U+180C (FVS2) U+1822 (I) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.shape("ᠰᠠᠶ᠋ᠢᠨ")        # U+1830 (SA) U+1820 (A) U+1836 (YA) U+180B (FVS1) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.shape("ᠰᠠᠶ᠋ᠶ᠋ᠨ")      # U+1830 (SA) U+1820 (A) U+1836 (YA) U+180B (FVS1) U+1836 (YA) U+180B (FVS1) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.same_shape("ᠰᠠᠢᠨ", "ᠰᠡᠢᠨ")           # → True
shaper.normalize("ᠰᠡᠢᠨ")                    # → 'ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌'
shaper.normalize_text("Hello ᠰᠡᠢᠨ world")   # → 'Hello ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌ world'

# Deduplicate
{shaper.normalize(w) for w in ["ᠰᠠᠢᠨ", "ᠰᠡᠢᠨ", "ᠰᠨ᠌ᠢᠢᠨ", "ᠰᠠᠶ᠋ᠢᠨ", "ᠰᠠᠶ᠋ᠶ᠋ᠨ"]}   # → {'ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌'}
```

More in the [Python README](https://github.com/Satsrag/mongol-norm/blob/main/python/README.pypi.md).

### Command line

```bash
mongol-norm shape 'ᠰᠠᠢᠨ'                  # → S+A+I+I+A
mongol-norm same 'ᠰᠠᠢᠨ' 'ᠰᠡᠢᠨ'            # exit 0 if identical, 1 if not
mongol-norm normalize 'ᠰᠡᠢᠨ'              # one word
mongol-norm normalize-text -i in.txt -o out.txt
mongol-norm normalize --batch -i words.txt -o keys.txt   # one word per line
```

`mongol-norm --help` lists every option.

### Written units (`shape()` output)

`WrittenUnit` defines **42** variants in total, of which **38** can appear in `Shaper::shape()`
output and **4** are always rewritten away:

- **34 reachable letter units:** `A`, `Aa`, `B`, `C`, `Ch`, `D`, `F`, `G`, `Gx`, `H`, `Hr`, `Hx`,
  `I`, `Ix`, `J`, `K`, `K2`, `L`, `M`, `N`, `O`, `P`, `R`, `Rh`, `S`, `Sh`, `Sz`, `T`, `U`, `Ue`,
  `Ux`, `W`, `Y`, `Z` (the 7 bowed units are `B`, `P`, `F`, `G`, `Gx`, `K`, `K2`).
- **4 reachable structural control units:** `Mvs` (`U+180E`, with `NNBSP` `U+202F` folded in),
  `Nirugu` (`U+180A`, count and order preserved), `Zwj` (`U+200D`, kept only where it changes ink
  or stands alone), `Zwnj` (`U+200C`, kept where a break changes ink — including the Z-Keep guard
  between a bowed unit and chain-final `Aa` — or stands alone).
- **4 never emitted by `shape()`** (unconditionally expanded/replaced by `E1–E9` / `R1–R4`, still
  available in `shape_raw()` / `shape_detailed_raw()`): `B2` (`→ O+Aa`), `Cr` (`→ O+O`),
  `Dd` (`→ O+A`), `Zr` (`→ Hr` / `Hr+Zwj`).
- **Key position exclusions in `shape()`:** no `A:isol` (`→ A+Aa`), no `B:isol` (`→ U`), no
  `G:isol` (`→ I`), no `G:fina` (`→ I+Aa`), no `H:medi` (`→ A+A`), no `Hx:medi` (`→ N+N`), and no
  `<bowed> [Zwj*] Aa:fina` (`→ <bowed> A+Aa`).

See the full per-unit table, positions, control rules, and verified examples in
[**`docs/written-units.md`**](https://github.com/Satsrag/mongol-norm/blob/main/docs/written-units.md).

### Notes

- **Hudum** (`MNG`) only. Todo, Sibe and Manchu are not supported.
- A word whose shape the built-in table cannot encode fails with an error rather than being
  guessed; `normalize_allow_fallback` (Python: `strict=False`) returns it unchanged instead.
- Shaping passes 100% of mongfontbuilder's `core-hud` and GB/T 25914-2023 `eac-hud` suites (with
  the 6 upstream UTN-xfail rows); normalization round-trips every corpus word
  (`shape(normalize(x)) == shape(x)`). The font backend (`hudum.otf`, mongfontbuilder `v0.15.4`)
  passes the pinned Hudum suites (with the 4 EAC rows mongfontbuilder marks as expected failures)
  and matches the rule engine on every corpus, golden, boundary, and CI-gated random test word.
- This project was written with [Claude Code](https://claude.ai/code); tests and core code were
  reviewed by hand. Please report problems as [issues](https://github.com/Satsrag/mongol-norm/issues).

### More

- [`docs/written-units.md`](https://github.com/Satsrag/mongol-norm/blob/main/docs/written-units.md) — complete `WrittenUnit` reference (`shape()` reachable / expanded-away units, positions, controls, examples)
- [`docs/internals.md`](https://github.com/Satsrag/mongol-norm/blob/main/docs/internals.md) — shaping pipeline, duplicate encodings, normalization algorithm
- [`docs/data-format.md`](https://github.com/Satsrag/mongol-norm/blob/main/docs/data-format.md) — JSON rule tables, for ports to other languages
- [`docs/development.md`](https://github.com/Satsrag/mongol-norm/blob/main/docs/development.md) — repository layout, running the tests
- [`docs/releasing.md`](https://github.com/Satsrag/mongol-norm/blob/main/docs/releasing.md) — cutting a release

### License

MIT — see [LICENSE](https://github.com/Satsrag/mongol-norm/blob/main/LICENSE). Shaping rules and
data are derived from [UTN #57](https://www.unicode.org/notes/tn57/tn57-4.html) and
[mongfontbuilder](https://github.com/Kushim-Jiang/mongfontbuilder) (MIT) by Kushim Jiang; test
suites from mongfontbuilder and GB/T 25914-2023. The bundled shaping font is composed by
mongfontbuilder from a source derived from Noto Sans Mongolian (OFL 1.1, outlines not included).
Notices in [NOTICE](https://github.com/Satsrag/mongol-norm/blob/main/NOTICE).

---

<a id="中文"></a>
## 中文

**mongol-norm** 是一个传统蒙古文（回鹘式）的同形比较与规范化工具，依据 UTN #57（GB/T 25914—2023）的蒙古文整形规则实现。它将书写形态相同、Unicode 编码不同的蒙古文转换为统一编码，方便搜索、去重和语料处理。零依赖
Rust crate，另有 Python 包和命令行工具。

### 输入要求

本库面向 UTN #57（GB/T 25914—2023）规则下的蒙古文文本。采用其他标准或编码的文本，例如 GB/T 25914—2010 相关的 Delehi、Oyun、Menk，以及 Menk 旧形码、ZCode、Zvvnmod 等，需要先转换为 UTN #57（GB/T 25914—2023），才能使用本库。编码转换可考虑使用 [`mongol-convert`](https://github.com/Satsrag/mongol-convert)，该库目前也处于 Beta 阶段，请谨慎使用，并核对转换结果。

### 一个例子

下面几种写法看起来相同，但 Unicode 编码不同，直接比较字符串会被当作不同文本。mongol-norm 可以判断它们同形，并生成相同的规范化结果。

![五种 sain 编码全部规范化为同一个形式](assets/sain-variants.png)

### 在线体验

**[打开网页 →](https://www.satsrag.dev/norm/)** —— 输入蒙古文，实时查看 `shape`、`norm`、
Unicode 码点和规范化前后的竖排字形对照。使用 `hudum.otf` 显示，全部计算都在浏览器本地完成。

本地运行与构建说明见 [web/README.md](https://github.com/Satsrag/mongol-norm/blob/main/web/README.md)。

### 安装

**Rust**（MSRV 1.82，零依赖，可编译到 `wasm32-unknown-unknown`）：

```bash
cargo add mongol-norm
```

或写进 `Cargo.toml`：

```toml
[dependencies]
mongol-norm = "0.5.2"
```

**Python**（CPython ≥ 3.9，无运行时依赖，不需要 Rust 工具链）：

```bash
pip install mongol-norm
```

预编译 wheel 覆盖 Linux x86_64 / aarch64（glibc 与 musl）、macOS x86_64 / Apple silicon、Windows x64。
其他平台 pip 会从源码包构建，需要 Rust ≥ 1.83。

**命令行**——下面任意一种都会装上 `mongol-norm` 命令：

```bash
cargo install mongol-norm
pip install mongol-norm
```

### 用法

`shape` 返回[书写单元序列](https://github.com/Satsrag/mongol-norm/blob/main/docs/written-units.md)，
即可见词形的指纹（先一次性按单向 1→2 展开统一全部 9 条同形规则、零合并，再做控制符规范化）。`same_shape`
判断两种编码渲染结果是否相同。`normalize` 把单个词映射成同一 shape 对应的一个规范 Unicode 字符串（`mng-canonical/7`）；`normalize_text`
用于自由文本，只规范化其中的蒙古文词，其余原样保留。`shape_detailed` 返回逐 token 整形明细，其 `written`
字段与 `shape` 严格对齐。`diagnose` 诊断单词中的 UTN #57 输入问题（无效/重复/错位 FVS、未消费的
MVS/NNBSP，以及非回鹘式或未分配的蒙古文区块字符），结果与 `hudum.otf` 渲染的可见错误框严格一致。

> [!WARNING]
> **Beta 提醒：** `normalize` 输出的是**按字形统一的编码**，**不是标准拼写**，后续版本可能变化。建议保留原文；保存规范化键时，同时记录 `canonical_version()`，版本变化后重建。

Rust：

```rust
use mongol_norm::{Error, Locale, Shaper};

fn main() -> Result<(), Error> {
    let shaper = Shaper::new(Locale::Mng);

    shaper.shape_str("ᠰᠠᠢᠨ")?;     // U+1830 (SA) U+1820 (A) U+1822 (I) U+1828 (NA) → "S+A+I+I+A"
    shaper.shape_str("ᠰᠡᠢᠨ")?;     // U+1830 (SA) U+1821 (E) U+1822 (I) U+1828 (NA) → "S+A+I+I+A"
    shaper.shape_str("ᠰᠨ᠌ᠢᠢᠨ")?;   // U+1830 (SA) U+1828 (NA) U+180C (FVS2) U+1822 (I) U+1822 (I) U+1828 (NA) → "S+A+I+I+A"
    shaper.shape_str("ᠰᠠᠶ᠋ᠢᠨ")?;   // U+1830 (SA) U+1820 (A) U+1836 (YA) U+180B (FVS1) U+1822 (I) U+1828 (NA) → "S+A+I+I+A"
    shaper.shape_str("ᠰᠠᠶ᠋ᠶ᠋ᠨ")?; // U+1830 (SA) U+1820 (A) U+1836 (YA) U+180B (FVS1) U+1836 (YA) U+180B (FVS1) U+1828 (NA) → "S+A+I+I+A"
    shaper.same_shape("ᠰᠠᠢᠨ", "ᠰᠡᠢᠨ")?;            // → true
    shaper.normalize("ᠰᠡᠢᠨ")?;                     // → "ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌"
    shaper.normalize_text("Hello ᠰᠡᠢᠨ world")?;     // → "Hello ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌ world"
    shaper.diagnose("ᠰᠠᠢᠨ")?;                      // → []（合规 UTN #57 词）
    Ok(())
}
```

Python：

```python
from mongol_norm import MongolianShaper

shaper = MongolianShaper(locale="MNG")

shaper.shape("ᠰᠠᠢᠨ")          # U+1830 (SA) U+1820 (A) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.shape("ᠰᠡᠢᠨ")          # U+1830 (SA) U+1821 (E) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.shape("ᠰᠨ᠌ᠢᠢᠨ")        # U+1830 (SA) U+1828 (NA) U+180C (FVS2) U+1822 (I) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.shape("ᠰᠠᠶ᠋ᠢᠨ")        # U+1830 (SA) U+1820 (A) U+1836 (YA) U+180B (FVS1) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.shape("ᠰᠠᠶ᠋ᠶ᠋ᠨ")      # U+1830 (SA) U+1820 (A) U+1836 (YA) U+180B (FVS1) U+1836 (YA) U+180B (FVS1) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
shaper.same_shape("ᠰᠠᠢᠨ", "ᠰᠡᠢᠨ")           # → True
shaper.normalize("ᠰᠡᠢᠨ")                    # → 'ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌'
shaper.normalize_text("Hello ᠰᠡᠢᠨ world")   # → 'Hello ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌ world'

# 去重
{shaper.normalize(w) for w in ["ᠰᠠᠢᠨ", "ᠰᠡᠢᠨ", "ᠰᠨ᠌ᠢᠢᠨ", "ᠰᠠᠶ᠋ᠢᠨ", "ᠰᠠᠶ᠋ᠶ᠋ᠨ"]}   # → {'ᠰᠠᠢ᠍ᠢ᠍ᠠ᠌'}
```

命令行：

```bash
mongol-norm shape 'ᠰᠠᠢᠨ'                  # → S+A+I+I+A
mongol-norm same 'ᠰᠠᠢᠨ' 'ᠰᠡᠢᠨ'            # 同形退出码 0，否则 1
mongol-norm normalize 'ᠰᠡᠢᠨ'              # 单个词
mongol-norm normalize-text -i in.txt -o out.txt
mongol-norm normalize --batch -i words.txt -o keys.txt   # 一行一个词
```

完整 API 见 [docs.rs](https://docs.rs/mongol-norm) 和
[Python 文档](https://github.com/Satsrag/mongol-norm/blob/main/python/README.pypi.md)；`mongol-norm --help`
列出全部参数。

### 书写单元速查（`shape()` 输出）

`WrittenUnit` 枚举共 **42** 个变体，其中 **38** 个可出现在 `Shaper::shape()` 输出中，**4** 个会被无条件改写：

- **34 个可达字母单元：** `A`、`Aa`、`B`、`C`、`Ch`、`D`、`F`、`G`、`Gx`、`H`、`Hr`、`Hx`、`I`、`Ix`、`J`、`K`、`K2`、`L`、`M`、`N`、`O`、`P`、`R`、`Rh`、`S`、`Sh`、`Sz`、`T`、`U`、`Ue`、`Ux`、`W`、`Y`、`Z`（7 个弓形辅音单元为 `B`、`P`、`F`、`G`、`Gx`、`K`、`K2`）。
- **4 个可达结构控制符单元：** `Mvs`（`U+180E`，含 `NNBSP` `U+202F` 折叠）、`Nirugu`（`U+180A`，数量与顺序原样保留）、`Zwj`（`U+200D`，仅在改变字形或单独出现时保留）、`Zwnj`（`U+200C`，仅在断点影响字形——含弓形与词尾 `Aa` 之间的 Z-Keep 守卫——或单独出现时保留）。
- **4 个永不出现在 `shape()` 中**（经 `E1–E9` / `R1–R4` 全位置改写，仍可见于 `shape_raw()` / `shape_detailed_raw()`）：`B2`（`→ O+Aa`）、`Cr`（`→ O+O`）、`Dd`（`→ O+A`）、`Zr`（`→ Hr` / `Hr+Zwj`）。
- **`shape()` 中的典型位置禁区：** 无独立 `A:isol`（`→ A+Aa`）、无独立 `B:isol`（`→ U`）、无独立 `G:isol`（`→ I`）、无词尾 `G:fina`（`→ I+Aa`）、无词中 `H:medi`（`→ A+A`）与 `Hx:medi`（`→ N+N`）、弓形单元后不直接（或仅隔 `Zwj+`）紧跟链尾 `Aa:fina`（`→ <bowed>+A+Aa`）。

完整 42 单元对照表、可用位置、控制符条件与实测词例见 [**`docs/written-units.md`**](https://github.com/Satsrag/mongol-norm/blob/main/docs/written-units.md)。

### 说明

- 只支持 **回鹘式**（`MNG`），不支持托忒文、锡伯文、满文。
- 内置表无法编码的 shape 会报错而不是乱猜；`normalize_allow_fallback`（Python：`strict=False`）则原样返回。
- 整形 100% 通过 mongfontbuilder 的 `core-hud` 与 GB/T 25914-2023 `eac-hud` 测试集（含上游 6 条 UTN-xfail）；规范化对全部语料词
  满足 `shape(normalize(x)) == shape(x)`。字体后端（Rust feature `font`，需要 Rust 1.85）用
  [harfrust](https://github.com/harfbuzz/harfrust)（HarfBuzz 的 Rust 移植）跑 mongfontbuilder `v0.15.4` 生成的
  回鹘式字体（`hudum.otf`，去掉轮廓，30 KB），结果就是参照字体画出来的写法；通过所钉住提交的回鹘式
  测试集（含上游标为预期失败的 4 条 EAC 用例），在全部语料、golden、边界用例及 CI 门禁随机样本上均与规则引擎完全一致。`normalize` 始终用规则引擎。
- 本项目用 [Claude Code](https://claude.ai/code) 编写，测试与核心代码经人工审核。遇到问题请提
  [issue](https://github.com/Satsrag/mongol-norm/issues)。

更多：[书写单元参考](https://github.com/Satsrag/mongol-norm/blob/main/docs/written-units.md) ·
[实现原理](https://github.com/Satsrag/mongol-norm/blob/main/docs/internals.md) ·
[数据格式](https://github.com/Satsrag/mongol-norm/blob/main/docs/data-format.md) ·
[开发与测试](https://github.com/Satsrag/mongol-norm/blob/main/docs/development.md) ·
[发布流程](https://github.com/Satsrag/mongol-norm/blob/main/docs/releasing.md)

### 许可

MIT，见 [LICENSE](https://github.com/Satsrag/mongol-norm/blob/main/LICENSE)。整形规则与数据源自
[UTN #57](https://www.unicode.org/notes/tn57/tn57-4.html) 和 Kushim Jiang 的
[mongfontbuilder](https://github.com/Kushim-Jiang/mongfontbuilder)（MIT）；测试集来自 mongfontbuilder 与
GB/T 25914-2023。内置整形字体由 mongfontbuilder 从 Noto Sans Mongolian 派生的源文件生成（OFL 1.1，不含轮廓）。
声明见 [NOTICE](https://github.com/Satsrag/mongol-norm/blob/main/NOTICE)。
