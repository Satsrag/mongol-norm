"""
Public API of ``mongol_norm``.

A thin wrapper over the Rust extension module :mod:`mongol_norm._native`
(the ``mongol-norm`` crate at the repository root) that preserves the pre-0.1
pure-Python API:
the same signatures, return shapes, exception types and messages. Argument
validation that produces Python-specific errors (``TypeError``, ``repr()``
formatting) happens here; shaping and encoding happen in Rust.
"""
import sys
from collections.abc import Sequence

from . import _native

__all__ = ["MongolianShaper", "NormalizationFallbackError", "main"]

MVS_CP = 0x180E
NIRUGU_CP = 0x180A
ZWJ_CP = 0x200D
ZWNJ_CP = 0x200C
# shape_detailed() reports structural tokens with these aliases (letters use
# their locale alias, or "" when the letter has none).
_STRUCTURAL_ALIASES = {
    MVS_CP: "mvs", NIRUGU_CP: "nirugu", ZWJ_CP: "zwj", ZWNJ_CP: "zwnj",
}
_WRITTEN_UNITS = frozenset(_native.written_units())
_POSITIONED_UNIT_POSITIONS = frozenset({
    "isol", "init", "medi", "fina", "control",
})


class NormalizationFallbackError(ValueError):
    """Raised when strict normalization cannot encode a written-unit shape."""

    def __init__(self, text, written_units):
        self.text = text
        self.written_units = tuple(written_units)
        super().__init__(
            "normalization fallback: no canonical encoding for written units "
            + "+".join(self.written_units)
        )


def _format_details(raw_details):
    """Format native detail tuples into the public per-token dicts."""
    details = []
    for cp, alias, position, fvs, condition, written in raw_details:
        if alias is None:
            alias = _STRUCTURAL_ALIASES.get(cp, "")
        details.append({
            "cp": f"U+{cp:04X}",
            "alias": alias,
            "position": position,
            "fvs": f"+FVS{fvs}" if fvs else "",
            "condition": condition or "",
            "written": written,
        })
    return details


def _call(fn, *args):
    """Call into the native module, translating its fallback signal."""
    try:
        return fn(*args)
    except _native.FallbackError as exc:
        text, written_units = exc.args
        raise NormalizationFallbackError(text, written_units) from None


class MongolianShaper:
    """
    Traditional Mongolian (Hudum) same-shape comparison and normalization
    under UTN #57 (GB/T 25914—2023).
    传统蒙古文（回鹘式）同形比较与规范化，依据 UTN #57（GB/T 25914—2023）。

    The engine (the Rust crate ``mongol-norm``) carries the glyph variant data
    derived from the mongfontbuilder package, and provides three core operations:
    引擎（Rust crate ``mongol-norm``）内置源自 mongfontbuilder 的字形变体数据，
    提供三个核心操作：

      shape(text)      — Forward shaping: text → visual glyph sequence
                         正向字形处理：文本 → 视觉字形序列
      same_shape(a, b) — Visual identity comparison (do a and b look the same?)
                         视觉一致性比较（a 和 b 看起来一样吗？）
      normalize(text)  — Canonical encoding: many-to-one mapping via shape
                         规范化编码：按字形做多对一映射

    Usage / 用法:
        shaper = MongolianShaper(locale="MNG")
        shaper.shape("ᠰᠠᠢᠨ")  # U+1830 (SA) U+1820 (A) U+1822 (I) U+1828 (NA) → ['S', 'A', 'I', 'I', 'A']
    """

    def __init__(self, locale="MNG"):
        self._native = _native.Shaper(locale)
        self.locale = locale

    @classmethod
    def _wrap(cls, native):
        """Wrap a ready ``_native.Shaper`` (test hooks)."""
        self = cls.__new__(cls)
        self._native = native
        self.locale = native.locale
        return self

    # ── Shaping ─────────────────────────────────────────────────

    def shape(self, text):
        """
        Shape *text* into its written-unit sequence.
        将 *text* 处理为书写单元序列。

        Nine written units render as exactly the same ink as a sequence of other
        units, and all nine are unified here by **single-pass expansion** (1 → 2,
        never merging) before control canonicalization: ``Dd`` (both positions) →
        ``O A``, medial ``H`` → ``A A``, medial ``Hx`` → ``N N``, ``Cr`` (all
        positions) → ``O O``, final ``G`` → ``I Aa`` (unconditionally, including
        lone ``Zwj+G``), ``B2`` (all positions) → ``O Aa``,
        ``<bowed> [Zwj*] Aa:fina`` → ``<bowed> [Zwj*] A Aa``, and standalone
        ``A:isol`` → ``A Aa``. That makes ``shape`` a pure-expansion fingerprint
        of the visible word — ᠠᠷᠠᠳ and ᠠᠷᠠᠤᠠ are one word and shape identically,
        as do ᠪᠠ, ᠪᠠᠠ᠋ (``[b, a, a, fvs1]``) and ᠪ‍ᠠ᠋ (``[b, zwj, a, fvs1]``).
        Of the 42 ``WrittenUnit`` names, 39 can appear in ``shape()`` (35 letter
        units plus ``Mvs``, ``Nirugu``, ``Zwj``, ``Zwnj``), while ``B2``, ``Cr``,
        and ``Dd`` are expanded away; see ``docs/written-units.md`` for the full
        catalog. The standard's own unit sequence, which keeps all
        nine apart, is the non-public :meth:`_shape_raw`.
        九个书写单元与另一串单元的墨迹完全相同，此处在控制符清理前一次性按**纯展开**
        （1→2，零合并）全部统一：``Dd`` → ``O A``、词中 ``H`` → ``A A``、
        词中 ``Hx`` → ``N N``、全位置 ``Cr`` → ``O O``、全词尾 ``G`` → ``I Aa``、
        全位置 ``B2`` → ``O Aa``、``<bowed> [Zwj*] Aa:fina`` →
        ``<bowed> [Zwj*] A Aa``、独立 ``A:isol`` → ``A Aa``。
        全部 42 个书写单元中，``shape()`` 实际可能输出 39 个（35 个字母单元 + 4 个结构控制符），
        ``B2`` / ``Cr`` / ``Dd`` 已被彻底展开；完整参考见 ``docs/written-units.md``。

        For the same reason a ZWJ appears as ``Zwj`` only where it changes the ink.
        One between two letters that already join, next to a nirugu, doubled, or at a
        word edge whose joined and unjoined forms are the same shape (a reviewed Hudum
        table, see ``docs/internals.md``) is dropped after expansion, so ᠯᠢᠡ᠋
        (``[l, i, e, fvs1]``) and ᠯᠢ‍ᠡ᠋ (``[l, i, zwj, e, fvs1]``) are both
        ``L I Aa``, ᠪᠠ / ᠪᠠᠠ᠋ (``[b, a, a, fvs1]``) / ᠪ‍ᠠ᠋ (``[b, zwj, a, fvs1]``)
        are all ``B A Aa``, and lone ‍ᠭ (``[zwj, g]``) / ‍ᠪ᠋ (``[zwj, b, fvs1]``)
        expand and drop their redundant ``Zwj`` to ``I Aa`` / ``O Aa``. An MVS is a
        segment edge, so a ZWJ next to it is judged like one at the word edge.
        Consecutive identical ZWJ, ZWNJ and MVS units merge; ``Nirugu`` keeps its
        count and order.
        同理，ZWJ 只在改变字形时作为 ``Zwj`` 出现：两侧已连写、挨着 nirugu、重复、或词首尾
        连写形与非连写形同形（见 ``docs/internals.md`` 的表）的 ZWJ 在展开后去掉；
        MVS 是段边缘，紧挨 MVS 的 ZWJ 按词首/词尾规则处理。连续同类 ZWJ、ZWNJ、MVS 归并，Nirugu 保留数量与顺序。

        A ZWNJ (U+200C) breaks the cursive chain — the letter before it is written
        ``fina``/``isol``, the letter after it ``init``/``isol`` — while the context
        rules (vowel harmony, gender markers, chachlag, particles) look through it,
        as the reference font does. After single-pass duplicate expansion, redundant
        breaks are removed using reviewed per-letter positional equivalences, with
        a Z-Keep ligature guard that retains ``Zwnj`` whenever removing it would
        join a bowed unit directly to a chain-final ``Aa`` and grow an extra tooth
        (so ᠪ‌ᠠ᠌ ``[b, zwnj, a, fvs2]`` stays ``B Zwnj Aa``). Identical control runs
        merge, ZWJ drops, and ZWNJ scans repeatedly until stable. A lone ``Zwj`` or
        ``Zwnj`` is kept.
        ZWNJ（U+200C）打断连写：其前字母取 ``fina``/``isol``、其后字母取 ``init``/``isol``，
        而上下文规则（元音和谐、阴阳标记、chachlag、虚词）像参考字体一样穿过它。先一次性展开全部
        9 条同形规则，再归并连续同类控制符并循环执行 ZWJ、ZWNJ 删除至稳定（含弓形造齿连字守卫
        Z-Keep，保留 ``<bowed>+Zwnj+Aa`` 的必要断点）。整个序列仅有一个 ``Zwj`` 或 ``Zwnj`` 时保留。

        Raises ValueError on characters outside the Mongolian word alphabet
        (letters, FVS, MVS, NNBSP, Nirugu, ZWJ, ZWNJ); use :meth:`normalize_text`
        for mixed-script input.
        """
        return self._native.shape(text)

    def _shape_raw(self, text):
        """
        The engine's own written-unit sequence, before control normalization
        and the nine duplicate encodings are unified — the sequence UTN #57 / GB/T
        25914-2023 describe, in which all nine and every ZWJ and ZWNJ of the input
        still appear.
        引擎自身的书写单元序列(未规范化控制符、未统一重复编码),
        即 UTN #57 / GB/T 25914-2023 所描述的序列。

        NOT part of the public contract (hence the leading underscore, mirroring the Rust
        crate's ``#[doc(hidden)] Shaper::shape_raw``): it exists so the conformance suites
        can compare against the standard verbatim. Everything user-facing — :meth:`shape`,
        :meth:`same_shape`, :meth:`normalize`, the written-unit encoders — sees the
        unified sequence, and may change to unify further duplicates without notice.
        """
        return self._native.shape_raw(text)

    def canonical_units(self, written_units):
        """
        Fold an ordered written-unit sequence into its canonical shape.
        将有序书写单元序列规整为规范 shape。

        Applies the exact post-processing shared by :meth:`shape`, :meth:`trace`
        and :meth:`canonical_positioned_units`: compound-unit expansion
        (``E1–E9``: ``Dd``, ``Cr``, medial ``H``, medial ``Hx``, final ``G``,
        all-position ``B2``, ``<bowed> [Zwj*] Aa:fina`` and standalone ``A:isol``),
        cross-unit visual equivalence replacement (``R1–R4``: lone ``B → U``,
        lone ``G → I``, ``Zr:isol/init/medi → Hr``, ``Zr:fina → Hr+Zwj``), and
        pure control canonicalization (merging consecutive identical ``Zwj`` /
        ``Zwnj`` / ``Mvs`` runs and dropping redundant ``Zwj`` and ``Zwnj``
        controls until stable, with the Z-Keep guard for ``<bowed>+Zwnj+Aa``).
        Idempotent; ``[]`` returns ``[]``.
        执行与 :meth:`shape`、:meth:`trace` 及 :meth:`canonical_positioned_units`
        完全一致的三阶段后处理：先执行同形展开（``E1–E9``），再执行跨单元视觉等价替换
        （``R1–R4``：孤立 ``B → U``、孤立 ``G → I``、全位置 ``Zr → Hr`` / ``Hr+Zwj``），
        最后归并连续同类控制符并循环剔除冗余 ``Zwj`` / ``Zwnj`` 直至稳定（含弓形造齿连字
        Z-Keep 守卫）。幂等；空序列返回 ``[]``。

        Raises:
            TypeError: ``written_units`` is not an ordered string sequence.
            ValueError: an item is not a known ``WrittenUnit`` name.
        """
        if (isinstance(written_units, (str, bytes))
                or not isinstance(written_units, Sequence)):
            raise TypeError("written_units must be an ordered sequence of strings")
        target = []
        for index, unit in enumerate(written_units):
            if not isinstance(unit, str):
                raise TypeError(f"written_units[{index}] must be a string")
            target.append(unit)
        if not target:
            return []
        for index, unit in enumerate(target):
            if unit not in _WRITTEN_UNITS:
                raise ValueError(f"written_units[{index}] is unknown: {unit!r}")
        return self._native.canonical_units(target)

    def shape_str(self, text):
        """``"+".join(shape(text))``."""
        return self._native.shape_str(text)

    def same_shape(self, text1, text2):
        """Do *text1* and *text2* render identically?"""
        return self._native.same_shape(text1, text2)

    def shape_detailed(self, text):
        """
        Return per-token shaping breakdown aligned with :meth:`shape`.
        返回与 :meth:`shape` 严格对齐的逐 token 整形明细。

        Each dict records ``cp``, ``alias``, ``position``, ``fvs``, ``condition``,
        and ``written``:

        - ``position``, ``fvs``, and ``condition`` record the UTN #57 rule-pipeline
          input/variant-selection state before duplicate expansion and control
          canonicalization.
        - ``written`` holds the final canonical written units attributed to that
          token after ``expand`` (E1–E9), ``replace`` (R1–R4), and
          ``canonical_controls``:
          kept structural controls carry ``["Mvs"]`` / ``["Nirugu"]`` /
          ``["Zwj"]`` / ``["Zwnj"]``, merged duplicates (after the first) and
          dropped redundant controls carry ``[]`` (``Nirugu`` never merges), and
          expanded/replaced units stay on their originating token. Concatenating
          ``written`` across all returned tokens always equals :meth:`shape`.

        ``position``、``fvs`` 与 ``condition`` 记录 UTN #57 规则管线的输入与变体命中状态；
        ``written`` 为经过 ``expand``（E1–E9）、``replace``（R1–R4）与 ``canonical_controls``
        后的最终书写单元，拼接所有 token 的 ``written`` 与 :meth:`shape` 100% 一致。

        Raises ValueError on non-Mongolian input. For pre-expansion,
        pre-control-canonicalization per-token units matching :meth:`_shape_raw`,
        see :meth:`_shape_detailed_raw`.
        """
        return _format_details(self._native.shape_detailed(text))

    def _shape_detailed_raw(self, text):
        """
        Pre-expansion, pre-control-canonicalization per-token breakdown matching
        :meth:`_shape_raw`.
        未展开、未做控制符规范化的逐 token 整形明细，与 :meth:`_shape_raw` 严格对齐。

        Structural controls carry their single-element unit (``["Mvs"]`` /
        ``["Nirugu"]`` / ``["Zwj"]`` / ``["Zwnj"]``) and letters carry their raw
        UTN #57 resolved units, so concatenating ``written`` across all tokens
        equals :meth:`_shape_raw`.

        NOT part of the public contract (mirrors the Rust crate's
        ``#[doc(hidden)] Shaper::shape_detailed_raw``): it exists for offline
        tooling (such as ``python/scripts/gen_normalize_table.py``) and
        conformance checks.
        """
        return _format_details(self._native.shape_detailed_raw(text))

    def diagnose(self, text):
        """
        Diagnose UTN #57 (GB/T 25914—2023) input issues in a single Mongolian word.
        诊断单个蒙古文词中的 UTN #57（GB/T 25914—2023）输入问题。

        Returns a list of dicts in ascending ``index`` order, empty for ``""`` or
        clean UTN #57 words. Each dict has:
        按 ``index`` 升序返回诊断字典列表，空串或合规词返回空列表。每条记录包含：

        - ``index``: 0-based character index in *text*（字符索引，从 0 起）
        - ``ch``: the offending single-character string, preserving raw U+180E
          vs U+202F（出错字符，保留原始 U+180E / U+202F）
        - ``cp``: Unicode code-point string such as ``"U+180F"``（Unicode 码点字符串）
        - ``kind``: one of ``"invalid_fvs"``, ``"invalid_mvs"``, or
          ``"unsupported_char"``（错误类型：无效/重复/错位 FVS、无效/错位
          MVS/NNBSP、非回鹘式或未分配字符）

        Raises ValueError on characters outside the Mongolian word alphabet
        (same strict word contract as :meth:`shape`).
        遇到蒙古文词字符集之外的字符时抛出 ``ValueError``（与 :meth:`shape` 相同）。
        """
        return [
            {
                "index": index,
                "ch": chr(cp),
                "cp": f"U+{cp:04X}",
                "kind": kind,
            }
            for index, cp, kind in self._native.diagnose(text)
        ]

    def trace(self, text):
        """
        Trace the rule pipeline over *text* (the phase-trace golden format).

        Returns ``{"positions", "transitions", "final_conditions",
        "written_by_token", "shape"}``; each transition is
        ``{"rule": name, "changes": [{"token", "before", "after"}, ...]}`` and
        lists only rules that changed at least one condition.
        """
        positions, transitions, final_conditions, written_by_token, shape = (
            self._native.trace(text))
        return {
            "positions": positions,
            "transitions": [
                {
                    "rule": rule,
                    "changes": [
                        {"token": token, "before": before, "after": after}
                        for token, before, after in changes
                    ],
                }
                for rule, changes in transitions
            ],
            "final_conditions": final_conditions,
            "written_by_token": written_by_token,
            "shape": shape,
        }

    def rule_names(self):
        """Names of the shaping rules for this locale, in pipeline order."""
        return self._native.rule_names()

    # ── Normalization ───────────────────────────────────────────

    @property
    def canonical_version(self):
        """Version of the canonical Unicode selection policy for this locale."""
        return self._native.canonical_version()

    def normalize(self, text, strict=True):
        """
        Canonical encoding of a single Mongolian word.
        单个蒙古文词的规范化编码。

        Redundant ZWJ and ZWNJ units are removed, and consecutive identical ZWJ,
        ZWNJ and MVS units are merged. Needed breaks and Nirugu strokes remain.
        The whole word supplies the canonical target shape, which is split at
        the remaining ``Zwnj`` units and encoded independently per segment. Each segment
        must preserve its target shape when displayed alone; the rejoined word
        must preserve the complete shape. Letters and FVS may be rewritten.
        删除冗余 ZWJ、ZWNJ，归并连续同类 ZWJ、ZWNJ、MVS；保留必要断点与 Nirugu 笔画。
        先读取整词规范 shape，再按剩余 ``Zwnj`` 分段独立编码。
        每段单独显示及拼接后的整词都保形；字母和 FVS 可改为规范编码。

        With ``strict=True`` (default) a shape the normalize table cannot
        encode raises :class:`NormalizationFallbackError`; with
        ``strict=False`` the input is returned unchanged instead. Raises
        ValueError on non-Mongolian characters (see :meth:`normalize_text`).
        """
        return _call(self._native.normalize, text, strict)

    def normalize_text(self, text, strict=True):
        """
        Normalize every Mongolian word run inside free-form *text*, leaving
        other characters untouched. ZWNJ belongs to the word run while its
        target shape is read. Encoding then splits the canonical shape at remaining ``Zwnj`` units into
        independent segments, as in :meth:`normalize`.
        对自由文本中的每个蒙古文词段做规范化，其余字符原样保留。
        先读取整词规范 shape，再按剩余 ``Zwnj`` 分段独立编码并拼回断点。
        """
        return _call(self._native.normalize_text, text, strict)

    def normalize_written_units(self, written_units):
        """
        Encode an ordered written-unit sequence as canonical MNG Unicode.
        将有序书写单元序列编码为 canonical MNG Unicode。

        ``written_units`` may be the direct output of :meth:`shape`. Structural
        written-unit names are PascalCase: ``Mvs``, ``Nirugu``, ``Zwj``, and ``Zwnj``.
        After single-pass duplicate expansion and control canonicalization as described
        below, the encoder splits at the remaining ``Zwnj`` units and encodes each segment
        independently. Both the standalone segments and the rejoined output
        must reshape to their exact targets. Letter positions are inferred
        from sequence order and structural controls; this API does not accept
        explicit position records or infer/insert controls, except that C3/C4
        contracts a standalone ``O+Aa`` / ``I+Aa`` chain to ``Zwj+B2`` /
        ``Zwj+G`` (``\u200dᠪ᠋`` ``[zwj, b, fvs1]`` / ``\u200dᠭ᠌`` ``[zwj, g, fvs2]``)
        for suffix stability. Aside from
        that C3/C4 contraction, ZWJ is emitted only when ``Zwj`` is present in
        the request. An empty sequence returns an empty string.
        ``written_units`` 可直接使用 :meth:`shape` 的输出。外部调用方也可将结构
        token 写作 PascalCase：``Mvs``、``Nirugu``、``Zwj``、``Zwnj``。
        请求经单趟同形展开与控制符规范化后，按剩余 ``Zwnj`` 分段独立编码，每段及拼回后的整体均须精确保形。
        字母位置由序列顺序与结构 control 推导；本 API 不接受显式位置 record，
        也不推断或插入 control（仅 C3/C4 收缩独立 ``O+Aa`` / ``I+Aa`` 链时补前导
        ``Zwj`` 编码为 ``\u200dᠪ᠋`` ``[zwj, b, fvs1]`` / ``\u200dᠭ᠌`` ``[zwj, g, fvs2]``
        以保持后缀稳定）。除此以外，
        只有请求含 ``Zwj`` 时才输出 ZWJ；空序列返回空字符串。

        The request goes through the same three-stage canonicalization pipeline
        (``expand`` ``E1–E9`` → ``replace`` ``R1–R4`` → ``canonical_controls``) as
        :meth:`shape`, then contracts before table lookup (``C1–C5``), so
        ``["L", "I", "Zwj", "Aa"]`` is encoded as ``ᠯᠭ᠌`` (``[l, g, fvs2]``) —
        exactly like the text ᠯᠢ‍ᠡ᠋ (``[l, i, zwj, e, fvs1]``) — and a ``Zwj`` that
        changes no glyph is not emitted. The result is accepted only when it reshapes to
        that folded sequence. An unknown/malformed unit or an unencodable sequence
        raises instead of guessing or returning a partial result.
        请求先经过与 :meth:`shape` 相同的三阶段规整（``expand`` ``E1–E9`` → ``replace``
        ``R1–R4`` → ``canonical_controls``），再在查表前收缩（``C1–C5``，如 ``L I Zwj Aa``
        编码为 ``ᠯᠭ᠌`` ``[l, g, fvs2]``），不改变字形的 ``Zwj`` 不会输出。仅当
        输出重新 shape 后与规整后的序列完全一致时才接受。未知/非法 unit 或无法编码的序列
        会抛出异常，不猜测，也不返回部分结果。

        Raises:
            TypeError: ``written_units`` is not an ordered string sequence.
            ValueError: a unit is unknown or the sequence cannot be encoded
                with an exact shape round trip.
        """
        if (isinstance(written_units, (str, bytes))
                or not isinstance(written_units, Sequence)):
            raise TypeError("written_units must be an ordered sequence of strings")
        target = []
        for index, unit in enumerate(written_units):
            if not isinstance(unit, str):
                raise TypeError(f"written_units[{index}] must be a string")
            target.append(unit)
        if not target:
            return ""
        known_units = self._known_units()
        for index, unit in enumerate(target):
            if unit not in known_units:
                raise ValueError(f"written_units[{index}] is unknown: {unit!r}")
        return self._native.normalize_written_units(target)

    def normalize_positioned_written_units(self, positioned_units):
        """
        Encode explicit-position records as canonical MNG Unicode.
        将显式位置 record 编码为 canonical MNG Unicode。

        Each item must be exactly a built-in
        ``{"unit": str, "position": str}`` dict. Letter positions are the
        authoritative HUD written-unit positions ``isol``/``init``/``medi``/
        ``fina``. Encoding delegates to :meth:`normalize_written_units`: a
        complete multi-record chain runs from ``init`` to ``fina``; an incomplete
        edge gets an implicit ZWJ; adjacent letter records whose positions mark a
        sub-chain boundary (after ``fina``/``isol`` or a lone ``init``, or before
        a new ``init``/``isol``), as well as ``Nirugu`` beside a non-joining letter
        edge (after ``fina``/``isol``, or before ``init``/``isol``), are separated
        with an implicit ZWNJ, which is kept only where needed. Every ``Aa:isol``
        record (chachlag) receives an
        implicit leading ``Mvs``; an explicit ``Mvs:control`` directly before
        ``Aa:isol``, at the end of the sequence, or directly followed by another
        ``Mvs:control`` is rejected. A single ``init`` record is encoded without ZWJ
        when its bare letter reads back as that record (every consonant); ``A:init``,
        ``I:init`` and ``O:init``, whose bare letter would read back as another
        record, receive a trailing ZWJ. Single
        ``medi`` and ``fina`` records receive the joining context their positions
        need. ``Mvs`` and ``Nirugu`` require ``control``; explicit ``Zwj`` and
        ``Zwnj`` input is rejected.

        每项必须严格为内建 ``{"unit": str, "position": str}`` dict。字母position
        是权威HUD written-unit position：``isol``/``init``/``medi``/``fina``。
        编码直接交给 :meth:`normalize_written_units`：完整复合链从``init``开始、
        到``fina``结束；边界不完整时自动补ZWJ；相邻字母记录在子链断开处以及
        ``Nirugu``与相邻非连写字母边界（``fina``/``isol``后接``Nirugu``，或
        ``Nirugu``后接``init``/``isol``）自动补ZWNJ（并由规范化规则省去冗余ZWNJ）；
        ``Aa:isol``（chachlag）前自动补隐式
        ``Mvs``，显式``Mvs:control``若后接``Aa:isol``、连续后接另一个``Mvs:control``
        或位于序列末尾则被拒绝。单个``init``在裸字母能读回
        同一record时不补ZWJ（所有辅音）；``A:init``、``I:init``、``O:init``裸写会读回
        成别的record，在末尾补ZWJ。单个``medi``和``fina``补足其位置所需的连接
        上下文。``Mvs``与``Nirugu``使用``control``；显式``Zwj``与``Zwnj``输入被拒绝。

        This word-level API accepts at most 1024 records.

        Raises:
            TypeError: the outer value, a record, or a field has the wrong type.
            ValueError: record keys, unit, position, contextual position, or exact
                canonical encoding is invalid.
        """
        records = self._validate_positioned_records(positioned_units)
        if not records:
            return ""
        return self._native.normalize_positioned_written_units(records)

    def canonical_positioned_units(self, positioned_units):
        """
        Fold explicit-position records into their canonical written-unit shape.
        将显式位置 record 规整为规范书写单元序列（不经过 Unicode 字符串编码与重新 shape）。

        Validates *positioned_units* and synthesizes implicit ``Mvs`` (before
        ``Aa:isol``), ``Zwnj`` (across sub-chain and non-joining ``Nirugu``
        boundaries), and ``Zwj`` (open ``medi``/``fina`` edges and lone
        ``A:init``/``I:init``/``O:init``) identically to
        :meth:`normalize_positioned_written_units`, then folds the expanded
        sequence with :meth:`canonical_units` without encoding to Unicode or
        requiring a :meth:`shape` round trip. ``[]`` returns ``[]``.
        按与 :meth:`normalize_positioned_written_units` 完全一致的规则校验
        *positioned_units* 并补全隐式 ``Mvs``（``Aa:isol`` 前）、``Zwnj``
        （子链及非连写 ``Nirugu`` 边界）与 ``Zwj``（不完整 ``medi``/``fina``
        边界及独立 ``A:init``/``I:init``/``O:init``），再经 :meth:`canonical_units`
        执行同形展开（E1–E9）、跨单元视觉等价替换（R1–R4）与控制符规整；不查表编码为 Unicode 字符串，也不做重新
        :meth:`shape` 往返。空序列返回 ``[]``。

        This word-level API accepts at most 1024 records.

        Raises:
            TypeError: the outer value, a record, or a field has the wrong type.
            ValueError: record keys, unit, position, or explicit ``Mvs``
                context is invalid.
        """
        records = self._validate_positioned_records(positioned_units)
        if not records:
            return []
        return self._native.canonical_positioned_units(records)

    def _validate_positioned_records(self, positioned_units):
        if (isinstance(positioned_units, (str, bytes))
                or not isinstance(positioned_units, Sequence)):
            raise TypeError(
                "positioned_units must be an ordered sequence of records"
            )
        if len(positioned_units) > 1024:
            raise ValueError("positioned_units accepts at most 1024 records")
        records = []
        for index, record in enumerate(positioned_units):
            if type(record) is not dict:
                raise TypeError(f"positioned_units[{index}] must be a record")
            if set(record) != {"unit", "position"}:
                raise ValueError(
                    f"positioned_units[{index}] must contain exactly "
                    "'unit' and 'position'"
                )
            unit = record["unit"]
            position = record["position"]
            if not isinstance(unit, str):
                raise TypeError(
                    f"positioned_units[{index}].unit must be a string"
                )
            if not isinstance(position, str):
                raise TypeError(
                    f"positioned_units[{index}].position must be a string"
                )
            if position not in _POSITIONED_UNIT_POSITIONS:
                raise ValueError(
                    f"positioned_units[{index}] has unknown position "
                    f"{position!r}"
                )
            records.append((unit, position))
        for unit, _position in records:
            if unit == "Zwj":
                raise ValueError("unsupported positioned control 'Zwj'")
            if unit == "Zwnj":
                raise ValueError("unsupported positioned control 'Zwnj'")
        if not records:
            return []
        positioned_units_inventory = self._positioned_units()
        for index, (unit, position) in enumerate(records):
            if unit in ("Mvs", "Nirugu"):
                if position != "control":
                    raise ValueError(
                        f"positioned_units[{index}] control {unit!r} "
                        "requires position 'control'"
                    )
                continue
            if (unit, position) not in positioned_units_inventory:
                raise ValueError(
                    "unsupported positioned written unit "
                    f"{unit + ':' + position!r}"
                )
        return records

    def parse_written_units(self, text):
        """
        Parse the CLI spelling of a written-unit sequence (``A+B`` or the
        compact ``AB`` form) into unit names; raises ValueError when it is
        malformed or names a unit the normalize table does not know.
        """
        return self._native.parse_written_units(text)

    # ── Inventories (cached) ──

    def _known_units(self):
        try:
            return self._known_units_cache
        except AttributeError:
            self._known_units_cache = frozenset(self._native.known_written_units())
            return self._known_units_cache

    def _positioned_units(self):
        try:
            return self._positioned_units_cache
        except AttributeError:
            self._positioned_units_cache = frozenset(
                self._native.positioned_written_units())
            return self._positioned_units_cache


def main():
    """Console-script entry point: the ``mongol-norm`` CLI (see ``--help``)."""
    sys.stdout.flush()
    sys.stderr.flush()
    sys.exit(_native.cli_main(sys.argv[1:]))
