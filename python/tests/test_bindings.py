#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Tests for the binding layer: ``mongol_norm/_api.py`` over the native extension.

The engine's behaviour is covered by the shaping / normalization suites; these
tests pin what the wrapper adds — the dict formats ``shape_detailed`` and
``trace`` build from the native tuples, the exception mapping and messages,
version lockstep with the installed distribution, the ``mongol_norm.shaper``
compatibility shim and the console-script entry point.
绑定层测试:字典格式、异常映射与文案、版本一致、兼容 shim 与命令行入口。
"""
import importlib.metadata
import json
import random
import re
import subprocess
import sys
import unittest
from pathlib import Path

import mongol_norm
from mongol_norm import MongolianShaper, NormalizationFallbackError
from tests._support import empty_table_shaper, fixture_path, needs_testing_hook, run_cli
from tests.test_canonical_golden import _all_corpus_words

SAIN = "ᠰᠠᠢᠨ"
MONGGOL = "ᠮᠣᠩᠭᠣᠯ"


class TestShapeDetailed(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.shaper = MongolianShaper(locale="MNG")

    def test_exact_records_for_fvs_mvs_and_nnbsp(self):
        # b a g+FVS2 MVS a NNBSP y i n: an FVS'd letter (whose final G expands
        # via E6 to ['I', 'Aa'] in public shape_detailed), a chachlag vowel after
        # MVS, and a particle after NNBSP (which shaping treats as MVS).
        # (Escapes: the format controls are invisible and editors mangle them.)
        text = "ᠪᠠᠭ\u180C\u180Eᠠ\u202Fᠶᠢᠨ"
        self.assertEqual(self.shaper.shape_detailed(text), [
            {"cp": "U+182A", "alias": "b", "position": "init",
             "fvs": "", "condition": "", "written": ["B"]},
            {"cp": "U+1820", "alias": "a", "position": "medi",
             "fvs": "", "condition": "", "written": ["A"]},
            {"cp": "U+182D", "alias": "g", "position": "fina",
             "fvs": "+FVS2", "condition": "", "written": ["I", "Aa"]},
            {"cp": "U+180E", "alias": "mvs", "position": "isol",
             "fvs": "", "condition": "", "written": ["Mvs"]},
            {"cp": "U+1820", "alias": "a", "position": "isol",
             "fvs": "", "condition": "chachlag", "written": ["Aa"]},
            {"cp": "U+180E", "alias": "mvs", "position": "isol",
             "fvs": "", "condition": "", "written": ["Mvs"]},
            {"cp": "U+1836", "alias": "y", "position": "init",
             "fvs": "", "condition": "particle", "written": ["I"]},
            {"cp": "U+1822", "alias": "i", "position": "medi",
             "fvs": "", "condition": "", "written": ["I"]},
            {"cp": "U+1828", "alias": "n", "position": "fina",
             "fvs": "", "condition": "devsger", "written": ["A"]},
        ])
        raw_details = self.shaper._shape_detailed_raw(text)
        self.assertEqual(raw_details[2]["written"], ["G"])
        self.assertEqual(raw_details[3]["written"], ["Mvs"])
        self.assertEqual(raw_details[5]["written"], ["Mvs"])
        self.assertEqual(
            [unit for detail in raw_details for unit in detail["written"]],
            self.shaper._shape_raw(text),
        )

    def test_fvs_labels(self):
        cases = [
            ("ᠠ\u180B", "+FVS1"),
            ("ᠠ\u180C", "+FVS2"),
            ("ᠠ\u180D", "+FVS3"),
            ("ᠭ\u180F", "+FVS4"),
            ("ᠠ", ""),
        ]
        for text, label in cases:
            with self.subTest(text=text):
                details = self.shaper.shape_detailed(text)
                self.assertEqual(len(details), 1)
                self.assertEqual(details[0]["fvs"], label)

    def test_structural_tokens_use_their_control_aliases_and_units(self):
        for text, cp, alias, expected_written, expected_raw in [
            ("\u180Aᠣ", "U+180A", "nirugu", ["Nirugu"], ["Nirugu"]),     # nirugu o
            ("\u200Dᠳ", "U+200D", "zwj", [], ["Zwj"]),                   # dropped ZWJ + d
            ("\u200Dᠨᠠ", "U+200D", "zwj", ["Zwj"], ["Zwj"]),             # kept ZWJ + n a
            ("\u200Cᠳ", "U+200C", "zwnj", [], ["Zwnj"]),                 # dropped ZWNJ + d
            ("\u200C", "U+200C", "zwnj", ["Zwnj"], ["Zwnj"]),            # lone ZWNJ kept
            ("\u180E", "U+180E", "mvs", ["Mvs"], ["Mvs"]),               # MVS
            ("\u202F", "U+180E", "mvs", ["Mvs"], ["Mvs"]),               # NNBSP reads as MVS
        ]:
            with self.subTest(text=text):
                first = self.shaper.shape_detailed(text)[0]
                first_raw = self.shaper._shape_detailed_raw(text)[0]
                self.assertEqual((first["cp"], first["alias"]), (cp, alias))
                self.assertEqual(first["written"], expected_written)
                self.assertEqual(first_raw["written"], expected_raw)
                self.assertEqual(first["fvs"], "")
                self.assertEqual(first["condition"], "")

    def test_record_keys_and_written_units_concatenate_to_shape(self):
        words = [
            SAIN, MONGGOL,
            "\u180Aᠣ\u180A",                    # nirugu o nirugu
            "\u180A\u180A",                     # nirugu nirugu (never merges)
            "\u200Dᠳ",                          # ZWJ d (dropped ZWJ + Dd -> O A)
            "ᠲᠠᠯ\u180Eᠠ",                       # t a l MVS a
            "ᠲᠠᠯ\u202Fᠠ",                       # t a l NNBSP a
            "ᠪᠠ",                               # E8: B + Aa -> B + A Aa
            "ᠪ\u200Dᠠ\u180B",                   # E8 across ZWJ
            "ᠪ\u200Cᠠ\u180C",                   # Z-Keep ZWNJ
            "ᠠ\u1829",                          # E6 multi-unit ng: [A, G] -> [A, I, Aa]
            "ᠡ",                                # E9: A:isol -> A Aa
            "\u200D\u200Dᠨᠠ",                   # merged ZWJ+ZWJ
            "ᠠ\u180E\u180Eᠠ",                   # merged MVS+MVS
            "ᠪ\u200C\u200Cᠠ\u180C",             # merged ZWNJ+ZWNJ
            "\u200C\u200D\u200C",               # ZWNJ + ZWJ + ZWNJ -> first ZWNJ kept
            "ᠠᠯ\u200D\u200C\u200Dᠨᠠ",           # dropped ZWNJ + merged/dropped ZWJs
            "\u181A",                           # unmapped Mongolian letter
            "\u180B",                           # orphan leading FVS
            "ᠠ\u180B\u180C",                    # stacked FVS
        ]
        for text in words:
            with self.subTest(text=text):
                details = self.shaper.shape_detailed(text)
                raw_details = self.shaper._shape_detailed_raw(text)
                self.assertEqual(len(details), len(raw_details))
                for detail in details:
                    self.assertEqual(
                        set(detail),
                        {"cp", "alias", "position", "fvs", "condition", "written"},
                    )
                self.assertEqual(
                    [unit for detail in details for unit in detail["written"]],
                    self.shaper.shape(text),
                )
                self.assertEqual(
                    [unit for detail in raw_details for unit in detail["written"]],
                    self.shaper._shape_raw(text),
                )

    def test_expand_and_control_merge_attribution(self):
        # Consecutive control merges keep the first control token and clear later ones.
        mvs2 = self.shaper.shape_detailed("ᠠ\u180E\u180Eᠠ")
        self.assertEqual([d["written"] for d in mvs2], [["A", "A"], ["Mvs"], [], ["Aa"]])
        zwj2 = self.shaper.shape_detailed("\u200D\u200Dᠨᠠ")
        self.assertEqual([d["written"] for d in zwj2], [["Zwj"], [], ["N"], ["A"]])
        zwnj2 = self.shaper.shape_detailed("ᠪ\u200C\u200Cᠠ\u180C")
        self.assertEqual([d["written"] for d in zwnj2], [["B"], ["Zwnj"], [], ["Aa"]])
        zwnj_zwj_zwnj = self.shaper.shape_detailed("\u200C\u200D\u200C")
        self.assertEqual([d["written"] for d in zwnj_zwj_zwnj], [["Zwnj"], [], []])
        # Multi-unit ng expansion ([A, G] -> [A, I, Aa]) stays on the ng token.
        ng = self.shaper.shape_detailed("ᠠᠩ")
        self.assertEqual([d["written"] for d in ng], [["A", "A"], ["A", "I", "Aa"]])
        ng_raw = self.shaper._shape_detailed_raw("ᠠᠩ")
        self.assertEqual([d["written"] for d in ng_raw], [["A", "A"], ["A", "G"]])
        # E8 across ZWJ attributes [A, Aa] to the final vowel and [] to the dropped ZWJ.
        bowed_zwj = self.shaper.shape_detailed("ᠪ\u200Dᠠ\u180B")
        self.assertEqual([d["written"] for d in bowed_zwj], [["B"], [], ["A", "Aa"]])

    def test_corpora_golden_and_random_sequences_align(self):
        # All core-hud.tsv, eac-hud.tsv, and inline corpus words.
        for word in set(_all_corpus_words()):
            details = self.shaper.shape_detailed(word)
            raw_details = self.shaper._shape_detailed_raw(word)
            self.assertEqual(
                [u for d in details for u in d["written"]],
                self.shaper.shape(word),
            )
            self.assertEqual(
                [u for d in raw_details for u in d["written"]],
                self.shaper._shape_raw(word),
            )

        with fixture_path("golden", "mng-canonical-v1.jsonl").open(encoding="utf-8") as f:
            for line in f:
                if not line.strip():
                    continue
                record = json.loads(line)
                if record.get("type") != "vector":
                    continue
                word = "".join(chr(cp) for cp in record["input_cps"])
                details = self.shaper.shape_detailed(word)
                raw_details = self.shaper._shape_detailed_raw(word)
                self.assertEqual(
                    [u for d in details for u in d["written"]],
                    self.shaper.shape(word),
                )
                self.assertEqual(
                    [u for d in raw_details for u in d["written"]],
                    self.shaper._shape_raw(word),
                )

        alphabet = [
            0x1820, 0x1821, 0x1822, 0x1823, 0x1824, 0x1828, 0x1829, 0x182A,
            0x182B, 0x182C, 0x182D, 0x182F, 0x1833, 0x1839, 0x183A, 0x183B,
            0x1842, 0x181A, 0x180B, 0x180C, 0x180D, 0x180F, 0x180E, 0x202F,
            0x180A, 0x200D, 0x200C,
        ]
        rng = random.Random(20261129)
        for _ in range(2000):
            text = "".join(chr(rng.choice(alphabet)) for _ in range(rng.randrange(12)))
            details = self.shaper.shape_detailed(text)
            raw_details = self.shaper._shape_detailed_raw(text)
            self.assertEqual(
                [u for d in details for u in d["written"]],
                self.shaper.shape(text),
            )
            self.assertEqual(
                [u for d in raw_details for u in d["written"]],
                self.shaper._shape_raw(text),
            )

    def test_rejects_non_mongolian_input_like_shape(self):
        with self.assertRaisesRegex(
                ValueError, r"non-Mongolian character 'H' \(U\+0048\) at index 0"):
            self.shaper.shape_detailed("Hello")
        with self.assertRaisesRegex(
                ValueError, r"non-Mongolian character 'H' \(U\+0048\) at index 0"):
            self.shaper._shape_detailed_raw("Hello")
        self.assertEqual(self.shaper.shape_detailed(""), [])
        self.assertEqual(self.shaper._shape_detailed_raw(""), [])


class TestTrace(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.shaper = MongolianShaper(locale="MNG")

    def test_dict_format(self):
        trace = self.shaper.trace("ᠲᠠᠯ\u180Eᠠ")  # t a l MVS a
        self.assertEqual(trace, {
            "positions": ["init", "medi", "fina", "isol", "isol"],
            "transitions": [
                {"rule": "III.1.chachlag",
                 "changes": [{"token": 4, "before": None, "after": "chachlag"}]},
                {"rule": "III.2e.n_t_d.onset_devsger",
                 "changes": [{"token": 0, "before": None, "after": "onset"}]},
            ],
            "final_conditions": ["onset", None, None, None, "chachlag"],
            "written_by_token": [["T"], ["A"], ["L"], [], ["Aa"]],
            "shape": ["T", "A", "L", "Mvs", "Aa"],
        })

    def test_empty_text(self):
        self.assertEqual(self.shaper.trace(""), {
            "positions": [], "transitions": [], "final_conditions": [],
            "written_by_token": [], "shape": [],
        })

    def test_transitions_follow_the_pipeline_and_only_record_changes(self):
        rules = self.shaper.rule_names()
        for text in (SAIN, MONGGOL, "ᠪᠠ", "ᠭᠡᠷ"):
            with self.subTest(text=text):
                trace = self.shaper.trace(text)
                order = [rules.index(transition["rule"])
                         for transition in trace["transitions"]]
                self.assertEqual(order, sorted(order))
                self.assertEqual(len(order), len(set(order)))
                for transition in trace["transitions"]:
                    self.assertTrue(transition["changes"])
                    for change in transition["changes"]:
                        self.assertNotEqual(change["before"], change["after"])
                        self.assertLess(change["token"], len(trace["positions"]))

    def test_rule_names_are_the_ordered_pipeline(self):
        rules = self.shaper.rule_names()
        self.assertEqual(rules[0], "III.1.chachlag")
        self.assertEqual(rules[-1], "III.5.post_bowed")
        self.assertEqual(len(rules), len(set(rules)))
        self.assertIsInstance(rules, list)


class TestDiagnose(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.shaper = MongolianShaper(locale="MNG")

    def test_clean_words_and_empty_return_empty(self):
        for text in (
            "",
            SAIN,
            MONGGOL,
            "ᠲᠠᠯ\u180Eᠠ",
            "ᠲᠠᠯ\u202Fᠠ",
            "ᠠ\u180Eᠪ",
            "ᠠ\u202Fᠶᠢᠨ",
            "ᠠ\u180B",
            "ᠠ\u180E\u200Cᠢ",
            "ᠠ\u180E\u180A",
        ):
            with self.subTest(text=text):
                self.assertEqual(self.shaper.diagnose(text), [])

    def test_invalid_fvs_mvs_and_unsupported_char_dict_format(self):
        # Leading FVS, duplicate FVS, unsupported-at-position FVS
        self.assertEqual(self.shaper.diagnose("\u180Bᠠ"), [
            {"index": 0, "ch": "\u180B", "cp": "U+180B", "kind": "invalid_fvs"},
        ])
        self.assertEqual(self.shaper.diagnose("ᠠ\u180B\u180C"), [
            {"index": 2, "ch": "\u180C", "cp": "U+180C", "kind": "invalid_fvs"},
        ])
        self.assertEqual(self.shaper.diagnose("ᠠ\u180F"), [
            {"index": 1, "ch": "\u180F", "cp": "U+180F", "kind": "invalid_fvs"},
        ])
        # Trailing MVS / NNBSP preserve raw ch & cp
        self.assertEqual(self.shaper.diagnose("ᠲᠠᠨ\u180E"), [
            {"index": 3, "ch": "\u180E", "cp": "U+180E", "kind": "invalid_mvs"},
        ])
        self.assertEqual(self.shaper.diagnose("ᠲᠠᠨ\u202F"), [
            {"index": 3, "ch": "\u202F", "cp": "U+202F", "kind": "invalid_mvs"},
        ])
        # Doubled MVS flags only the unconsumed earlier ones
        self.assertEqual(self.shaper.diagnose("ᠰᠠᠷ\u180E\u180E\u180Eᠠ"), [
            {"index": 3, "ch": "\u180E", "cp": "U+180E", "kind": "invalid_mvs"},
            {"index": 4, "ch": "\u180E", "cp": "U+180E", "kind": "invalid_mvs"},
        ])
        # Unsupported non-Hudum & unassigned chars
        self.assertEqual(self.shaper.diagnose("ᠰ\u1843\u181Aᠠ"), [
            {"index": 1, "ch": "\u1843", "cp": "U+1843", "kind": "unsupported_char"},
            {"index": 2, "ch": "\u181A", "cp": "U+181A", "kind": "unsupported_char"},
        ])
        # Mixed diagnostics come back in ascending index order
        self.assertEqual(self.shaper.diagnose("\u180B\u1843\u180E\u202F"), [
            {"index": 0, "ch": "\u180B", "cp": "U+180B", "kind": "invalid_fvs"},
            {"index": 1, "ch": "\u1843", "cp": "U+1843", "kind": "unsupported_char"},
            {"index": 2, "ch": "\u180E", "cp": "U+180E", "kind": "invalid_mvs"},
            {"index": 3, "ch": "\u202F", "cp": "U+202F", "kind": "invalid_mvs"},
        ])

    def test_normalized_corpus_words_are_clean(self):
        for word in set(_all_corpus_words()):
            normalized = self.shaper.normalize(word)
            diags = self.shaper.diagnose(normalized)
            if normalized.endswith("\u180E"):
                self.assertEqual(diags, [{
                    "index": len(normalized) - 1,
                    "ch": "\u180E",
                    "cp": "U+180E",
                    "kind": "invalid_mvs",
                }], f"normalized {word!r} -> {normalized!r} produced {diags!r}")
            else:
                self.assertEqual(
                    diags, [],
                    f"normalized {word!r} -> {normalized!r} produced {diags!r}",
                )


class TestErrorMapping(unittest.TestCase):
    @needs_testing_hook
    def test_fallback_error_carries_text_and_written_units(self):
        shaper = empty_table_shaper()
        self.assertIsInstance(shaper, MongolianShaper)
        self.assertEqual(shaper.locale, "MNG")
        self.assertEqual(shaper.shape(SAIN), ["S", "A", "I", "I", "A"])

        with self.assertRaises(NormalizationFallbackError) as raised:
            shaper.normalize(SAIN)
        error = raised.exception
        self.assertIsInstance(error, ValueError)
        self.assertEqual(error.text, SAIN)
        self.assertEqual(error.written_units, ("S", "A", "I", "I", "A"))
        self.assertIsInstance(error.written_units, tuple)
        self.assertEqual(
            str(error),
            "normalization fallback: no canonical encoding for written units S+A+I+I+A",
        )
        # The native signal is translated, not chained.
        self.assertIsNone(error.__cause__)
        self.assertTrue(error.__suppress_context__)

    @needs_testing_hook
    def test_fallback_error_inside_mixed_text_names_the_word(self):
        shaper = empty_table_shaper()
        with self.assertRaises(NormalizationFallbackError) as raised:
            shaper.normalize_text("Hello " + SAIN + " world")
        self.assertEqual(raised.exception.text, SAIN)
        self.assertEqual(raised.exception.written_units, ("S", "A", "I", "I", "A"))

    def test_unknown_locale_is_a_value_error(self):
        with self.assertRaises(ValueError) as raised:
            MongolianShaper("XX")
        self.assertEqual(str(raised.exception), "unknown locale 'XX'")
        # Hudum is the only locale: Todo, Sibe and Manchu are unknown names.
        for gone in ("TOD", "SIB", "MCH"):
            with self.assertRaises(ValueError) as raised:
                MongolianShaper(gone)
            self.assertEqual(str(raised.exception), "unknown locale '{}'".format(gone))

    def test_default_locale_is_mng(self):
        self.assertEqual(MongolianShaper().locale, "MNG")

    def test_non_mongolian_input_is_a_value_error_everywhere(self):
        shaper = MongolianShaper()
        message = r"non-Mongolian character 'H' \(U\+0048\) at index 0"
        for call in (
            lambda: shaper.shape("Hello"),
            lambda: shaper.shape_str("Hello"),
            lambda: shaper.shape_detailed("Hello"),
            lambda: shaper._shape_detailed_raw("Hello"),
            lambda: shaper.diagnose("Hello"),
            lambda: shaper.trace("Hello"),
            lambda: shaper.normalize("Hello"),
            lambda: shaper.normalize("Hello", strict=False),
            lambda: shaper.same_shape(SAIN, "Hello"),
        ):
            with self.assertRaisesRegex(ValueError, message):
                call()
        self.assertEqual(shaper.normalize_text("Hello"), "Hello")


class TestPackageSurface(unittest.TestCase):
    def test_version_matches_the_installed_distribution(self):
        # Independent anchor: the version maturin recorded in the installed
        # distribution's metadata (every installed copy of mongol-norm is
        # considered, so leftover metadata elsewhere on sys.path cannot mask
        # the one the extension was built for).
        installed = {}
        for dist in importlib.metadata.distributions():
            name = re.sub(r"[-_.]+", "-", dist.metadata["Name"] or "").lower()
            if name == "mongol-norm":
                installed[str(getattr(dist, "_path", dist))] = dist.version
        if not installed:
            self.skipTest("mongol-norm is not installed as a distribution")
        self.assertIn(
            mongol_norm.__version__, set(installed.values()),
            "mongol_norm.__version__ matches no installed mongol-norm "
            "distribution: {}".format(installed),
        )
        self.assertRegex(mongol_norm.__version__, r"^\d+\.\d+\.\d+")

    def test_shaper_module_re_exports_the_api(self):
        from mongol_norm import shaper as shim
        self.assertIs(shim.MongolianShaper, mongol_norm.MongolianShaper)
        self.assertIs(shim.NormalizationFallbackError,
                      mongol_norm.NormalizationFallbackError)
        self.assertTrue(callable(shim.main))
        self.assertEqual(
            shim.__all__, ["MongolianShaper", "NormalizationFallbackError", "main"]
        )


class TestConsoleScript(unittest.TestCase):
    def test_version_flags(self):
        for flag in ("--version", "-V"):
            with self.subTest(flag=flag):
                result = run_cli(flag)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(
                    result.stdout, "mongol-norm {}\n".format(mongol_norm.__version__)
                )
                self.assertEqual(result.stderr, "")

    def test_help_flag(self):
        for flag in ("--help", "-h"):
            with self.subTest(flag=flag):
                result = run_cli(flag)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertTrue(result.stdout.startswith("usage: mongol-norm"))
                for command in ("shape", "normalize", "normalize-written-units",
                                "normalize-text", "same"):
                    self.assertIn(command, result.stdout)
                self.assertEqual(result.stderr, "")

    def test_main_exits_with_the_cli_status(self):
        shaped = run_cli("shape", SAIN)
        self.assertEqual((shaped.returncode, shaped.stdout), (0, "S+A+I+I+A\n"))

        unknown = run_cli("bogus")
        self.assertEqual(unknown.returncode, 2)
        self.assertIn("bogus", unknown.stderr)
        self.assertNotIn("Traceback", unknown.stderr)

    def test_installed_console_script(self):
        name = "mongol-norm.exe" if sys.platform == "win32" else "mongol-norm"
        script = Path(sys.executable).parent / name
        if not script.exists():
            self.skipTest("console script not installed next to {}".format(sys.executable))
        result = subprocess.run(
            [str(script), "shape", SAIN],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            encoding="utf-8",
            timeout=60,
        )
        self.assertEqual((result.returncode, result.stdout), (0, "S+A+I+I+A\n"),
                         result.stderr)


if __name__ == "__main__":
    unittest.main()
