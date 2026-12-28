#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Public written-unit normalization API tests / 公开书写单元规范化 API 测试。"""

import tempfile
import unittest
from pathlib import Path

from mongol_norm import MongolianShaper
from tests._support import empty_table_shaper, needs_testing_hook, run_cli


class TestNormalizeWrittenUnitsCli(unittest.TestCase):
    def test_missing_subcommand_fails_cleanly(self):
        result = run_cli()

        self.assertEqual(result.returncode, 2)
        self.assertIn("CMD", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_shape_cli_pascal_case_output_pipes_back(self):
        # `a` + ZWJ keeps its joiner (`A:init` is not the isolated `A A`); `b` + ZWJ would not.
        shaped = run_cli("shape", "\u1820\u200D")

        self.assertEqual(shaped.returncode, 0, shaped.stderr)
        self.assertEqual(shaped.stdout, "A+A+Zwj\n")
        normalized = run_cli(
            "normalize-written-units",
            shaped.stdout.rstrip("\n"),
        )
        self.assertEqual(normalized.returncode, 0, normalized.stderr)
        self.assertEqual(
            MongolianShaper(locale="MNG").shape(normalized.stdout.rstrip("\n")),
            ["A", "A", "Zwj"],
        )

    def test_compact_pascal_case_units(self):
        result = run_cli("normalize-written-units", "AAZwj")

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(
            MongolianShaper(locale="MNG").shape(result.stdout.rstrip("\n")),
            ["A", "A", "Zwj"],
        )
        # A redundant joiner in the request is folded away: lone `BZwj` unifies to `U`
        # (`u+FVS1`), while lone `PZwj` encodes as bare `p`.
        result = run_cli("normalize-written-units", "BZwj")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "\u1824\u180B\n")
        result = run_cli("normalize-written-units", "PZwj")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "\u182B\n")

    def test_compact_units_are_segmented_before_shape_validation(self):
        result = run_cli("normalize-written-units", "AAaBZwj")

        self.assertEqual(result.returncode, 2)
        self.assertIn("no canonical MNG encoding", result.stderr)
        self.assertNotIn("is unknown: 'AAaBZwj'", result.stderr)

    def test_all_pascal_case_control_spellings(self):
        shaper = MongolianShaper(locale="MNG")
        cases = [["Mvs", "Aa"], ["Nirugu", "U"], ["Zwj", "Dd"]]
        for units in cases:
            with self.subTest(units=units):
                expected = shaper.normalize_written_units(units)
                result = run_cli("normalize-written-units", "+".join(units))
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stdout, expected + "\n")

    def test_lowercase_control_spellings_are_rejected(self):
        for control in ("mvs", "nirugu", "zwj"):
            with self.subTest(control=control):
                result = run_cli("normalize-written-units", control)
                self.assertEqual(result.returncode, 2)
                self.assertIn("is unknown", result.stderr)

    def test_canonical_control_capitalization(self):
        units = ["T", "A", "L", "Mvs", "Aa"]
        expected = MongolianShaper(locale="MNG").normalize_written_units(units)

        result = run_cli("normalize-written-units", "+".join(units))

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, expected + "\n")

    def test_inline_plus_delimited_units(self):
        result = run_cli("normalize-written-units", "B+Aa")

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "\u182A\u1820\u180B\n")

    def test_non_batch_stdin_accepts_one_transport_newline(self):
        result = run_cli(
            "normalize-written-units",
            "-",
            stdin="B+Aa\n",
        )

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "\u182A\u1820\u180B\n")

    def test_file_input_and_output(self):
        with tempfile.TemporaryDirectory() as directory:
            input_path = Path(directory) / "units.txt"
            output_path = Path(directory) / "canonical.txt"
            input_path.write_text("B+Aa\n", encoding="utf-8")

            result = run_cli(
                "normalize-written-units",
                "-i",
                str(input_path),
                "-o",
                str(output_path),
            )

            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout, "")
            self.assertEqual(
                output_path.read_text(encoding="utf-8"),
                "\u182A\u1820\u180B",
            )

    def test_unknown_and_unencodable_sequences_fail_cleanly(self):
        cases = [("Unknown", "is unknown"), ("O", "no canonical MNG encoding")]
        for text, message in cases:
            with self.subTest(text=text):
                result = run_cli("normalize-written-units", text)
                self.assertEqual(result.returncode, 2)
                self.assertIn(message, result.stderr)
                self.assertNotIn("Traceback", result.stderr)

    def test_stdin_batch_processes_one_sequence_per_line(self):
        result = run_cli(
            "normalize-written-units",
            "--batch",
            "-",
            stdin="B+Aa\nB+Aa\n",
        )

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "\u182A\u1820\u180B\n" * 2)

    def test_surrounding_whitespace_is_rejected(self):
        for text in (" B+Aa", "B+Aa ", "\tB+Aa", "B+Aa\t"):
            with self.subTest(text=text):
                result = run_cli("normalize-written-units", text)
                self.assertEqual(result.returncode, 2)
                self.assertIn("cannot be empty or contain whitespace", result.stderr)

    def test_internal_whitespace_is_rejected(self):
        for text in ("A A", "A A+B"):
            with self.subTest(text=text):
                result = run_cli("normalize-written-units", text)
                self.assertEqual(result.returncode, 2)
                self.assertIn("whitespace", result.stderr)
                self.assertNotIn("Traceback", result.stderr)

    def test_empty_unit_name_fails_without_a_traceback(self):
        result = run_cli("normalize-written-units", "B++Aa")

        self.assertEqual(result.returncode, 2)
        self.assertIn("cannot be empty or contain whitespace", result.stderr)
        self.assertNotIn("Traceback", result.stderr)


class TestParseWrittenUnits(unittest.TestCase):
    """``parse_written_units`` — the CLI spelling of a unit sequence, as an API."""

    @classmethod
    def setUpClass(cls):
        cls.shaper = MongolianShaper(locale="MNG")

    def test_plus_and_compact_spellings_parse_identically(self):
        cases = [
            ("B+Aa", "BAa", ["B", "Aa"]),
            ("T+A+L+Mvs+Aa", "TALMvsAa", ["T", "A", "L", "Mvs", "Aa"]),
            ("Nirugu+O+Nirugu", "NiruguONirugu", ["Nirugu", "O", "Nirugu"]),
            ("Zwj+Dd", "ZwjDd", ["Zwj", "Dd"]),
        ]
        for explicit, compact, units in cases:
            with self.subTest(units=units):
                self.assertEqual(self.shaper.parse_written_units(explicit), units)
                self.assertEqual(self.shaper.parse_written_units(compact), units)

    def test_compact_parse_is_unambiguous_for_the_real_vocabulary(self):
        # No MNG written-unit name is a concatenation of others, so compact
        # sequences of the real vocabulary always have exactly one parse — the
        # "ambiguous; separate units with '+'" error can only be reached with
        # a synthetic vocabulary (covered by the crate's `written_units` tests).
        # MNG 书写单元名互不拼接,真实词汇表的紧凑形只有一种切分。
        self.assertEqual(self.shaper.parse_written_units("AAA"), ["A", "A", "A"])
        self.assertEqual(self.shaper.parse_written_units("AAaA"), ["A", "Aa", "A"])
        self.assertEqual(self.shaper.parse_written_units("K2K"), ["K2", "K"])

    def test_empty_text_and_one_transport_newline(self):
        self.assertEqual(self.shaper.parse_written_units(""), [])
        self.assertEqual(self.shaper.parse_written_units("\n"), [])
        self.assertEqual(self.shaper.parse_written_units("B+Aa\n"), ["B", "Aa"])
        self.assertEqual(self.shaper.parse_written_units("B+Aa\r\n"), ["B", "Aa"])

    def test_whitespace_and_empty_units_are_rejected(self):
        for text in (" B+Aa", "B+Aa ", "A A", "\tB", "B+Aa\n\n"):
            with self.subTest(text=text):
                with self.assertRaisesRegex(
                        ValueError, "cannot be empty or contain whitespace"):
                    self.shaper.parse_written_units(text)
        with self.assertRaisesRegex(ValueError, r"separate explicit units with '\+'"):
            self.shaper.parse_written_units("B++Aa")

    def test_unknown_units_are_reported_with_their_index(self):
        with self.assertRaisesRegex(
                ValueError, r"written_units\[0\] is unknown: 'Unknown'"):
            self.shaper.parse_written_units("Unknown")
        with self.assertRaisesRegex(
                ValueError, r"written_units\[1\] is unknown: 'mvs'"):
            self.shaper.parse_written_units("B+mvs")


class TestNormalizeWrittenUnits(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.shaper = MongolianShaper(locale="MNG")

    def test_shape_outputs_pascal_case_controls(self):
        self.assertEqual(self.shaper.shape("\u180E"), ["Mvs"])
        self.assertEqual(self.shaper.shape("\u180A\u1823"), ["Nirugu", "U"])
        # A ZWJ that changes the ink is a control too: `N:medi` is not `N:init`.
        self.assertEqual(self.shaper.shape("\u200D\u1828\u1820"), ["Zwj", "N", "A"])
        # `Dd` is folded out of the public shape, and so is a redundant ZWJ: ZWJ + `d` is `O A`.
        self.assertEqual(self.shaper.shape("\u200D\u1833"), ["O", "A"])

    def test_duplicate_encodings_are_accepted_as_input_and_unified(self):
        # Duplicate encodings are still accepted as input and unified by expansion
        # before encoding, so written-unit data captured from raw engine output or
        # an older shape() keeps working across all nine rules (E1–E9).
        # 重复编码仍可作为输入并在编码前按展开统一，旧 shape() 采集的数据继续可用。
        cases = [
            (["Zwj", "Dd"], ["O", "A"]),
            (["L", "I", "Zwj", "Aa"], ["L", "I", "Aa"]),
            (["L", "G"], ["L", "I", "Aa"]),
            (["Cr", "Nirugu"], ["O", "O", "Nirugu"]),
            (["A"], ["A", "Aa"]),
            (["B", "Aa"], ["B", "A", "Aa"]),
            (["Nirugu", "B2"], ["Nirugu", "O", "Aa"]),
            (["Nirugu", "G"], ["Nirugu", "I", "Aa"]),
            (["Zwj", "B2"], ["O", "Aa"]),
            (["Zwj", "G"], ["I", "Aa"]),
        ]
        for spelled, unified in cases:
            with self.subTest(spelled=spelled):
                text = self.shaper.normalize_written_units(spelled)
                self.assertEqual(self.shaper.normalize_written_units(unified), text)
                self.assertEqual(self.shaper.shape(text), unified)

    def test_does_not_insert_unrequested_zwj(self):
        # O has connected-position encodings but no isolated encoding. The API
        # must not invent a surrounding ZWJ to make this singleton encodable.
        with self.assertRaisesRegex(ValueError, "no canonical MNG encoding"):
            self.shaper.normalize_written_units(["O"])

    def test_empty_sequence_encodes_as_empty_text(self):
        self.assertEqual(self.shaper.normalize_written_units([]), "")

    def test_shape_output_is_accepted_directly(self):
        nominal = "\u1832\u1820\u182F\u180E\u1820"
        units = self.shaper.shape(nominal)

        self.assertEqual(
            self.shaper.normalize_written_units(units),
            self.shaper.normalize(nominal),
        )

    def test_existing_velar_feminine_refinement_is_reused(self):
        nominal = "\u182C\u180C\u1826"  # h+FVS2 + ue -> G Ue
        units = self.shaper.shape(nominal)

        result = self.shaper.normalize_written_units(units)

        self.assertEqual(result, self.shaper.normalize(nominal))
        self.assertEqual(self.shaper.shape(result), units)

    def test_pascal_case_controls_reuse_structural_chain_encoding(self):
        cases = [
            "\u1832\u1820\u182F\u180E\u1820",  # tal + MVS + a
            "\u180A\u1823",                    # nirugu + o
            "\u200D\u1823",                    # ZWJ + o
        ]
        for nominal in cases:
            units = self.shaper.shape(nominal)
            result = self.shaper.normalize_written_units(units)

            self.assertEqual(result, self.shaper.normalize(nominal))
            self.assertEqual(self.shaper.shape(result), units)

    def test_rejects_iterables_that_are_not_ordered_sequences(self):
        invalid_inputs = [
            {"B": None, "Aa": None},
            {"B", "Aa"},
            (unit for unit in ["B", "Aa"]),
            iter(["B", "Aa"]),
        ]

        for invalid in invalid_inputs:
            with self.subTest(input_type=type(invalid).__name__):
                with self.assertRaisesRegex(TypeError, "ordered sequence"):
                    self.shaper.normalize_written_units(invalid)

    def test_rejects_unknown_unit_with_its_index(self):
        with self.assertRaisesRegex(ValueError, r"written_units\[1\].*Unknown"):
            self.shaper.normalize_written_units(["B", "Unknown"])

    def test_rejects_old_control_spellings(self):
        for control in ("MVS", "mvs", "NIRUGU", "nirugu", "ZWJ", "zwj"):
            with self.subTest(control=control):
                with self.assertRaisesRegex(ValueError, "is unknown"):
                    self.shaper.normalize_written_units([control])

    def test_rejects_non_string_unit_with_its_index(self):
        with self.assertRaisesRegex(TypeError, r"written_units\[1\].*string"):
            self.shaper.normalize_written_units(["B", None])

    def test_rejects_string_instead_of_a_unit_sequence(self):
        with self.assertRaisesRegex(TypeError, "ordered sequence"):
            self.shaper.normalize_written_units("B")

    def test_plain_units_encode_to_canonical_unicode(self):
        result = self.shaper.normalize_written_units(["B", "Aa"])

        self.assertEqual(result, "\u182A\u1820\u180B")
        self.assertEqual(self.shaper.shape(result), ["B", "A", "Aa"])


class TestCanonicalUnitsApi(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.shaper = MongolianShaper(locale="MNG")

    def test_empty_sequence_returns_empty_list(self):
        self.assertEqual(self.shaper.canonical_units([]), [])
        self.assertEqual(self.shaper.canonical_units(()), [])

    def test_unifies_duplicates_and_controls_idempotently(self):
        cases = [
            (["A", "A", "R", "A", "Dd"], ["A", "A", "R", "A", "O", "A"]),
            (["B", "A", "H", "S", "A"], ["B", "A", "A", "A", "S", "A"]),
            (["A", "A", "R", "Hx", "A", "L"], ["A", "A", "R", "N", "N", "A", "L"]),
            (["Cr", "Nirugu"], ["O", "O", "Nirugu"]),
            (["T", "A", "H", "Mvs", "Aa"], ["T", "A", "H", "Mvs", "Aa"]),
            (["A"], ["A", "Aa"]),
            (["A", "Aa"], ["A", "Aa"]),
            (["B", "Aa"], ["B", "A", "Aa"]),
            (["B", "A", "Aa"], ["B", "A", "Aa"]),
            (["N", "A", "Aa"], ["N", "A", "Aa"]),
            (["A", "B2"], ["A", "O", "Aa"]),
            (["Nirugu", "B2"], ["Nirugu", "O", "Aa"]),
            (["B", "G"], ["B", "I", "Aa"]),
            (["Nirugu", "G"], ["Nirugu", "I", "Aa"]),
            (["Zwj", "G"], ["I", "Aa"]),
            (["Zwj", "B2"], ["O", "Aa"]),
            (["L", "I", "Zwj", "Aa"], ["L", "I", "Aa"]),
            (["B", "Zwj", "Aa"], ["B", "A", "Aa"]),
            (["B", "Zwnj", "Aa"], ["U", "Mvs", "Aa"]),
            (["G", "Zwnj", "Aa"], ["I", "Mvs", "Aa"]),
            (["A", "B", "Zwj", "Zwnj", "Aa"], ["A", "U", "Mvs", "Aa"]),
            (["B", "Zwnj", "Zwj", "Aa"], ["U", "Mvs", "Aa"]),
            (["N", "Zwnj", "B", "Zwnj", "I"], ["N", "B", "I"]),
            (["A", "B", "Zwj"], ["A", "U"]),
            (["A", "G", "Zwj"], ["A", "I"]),
            (["U", "Zwnj", "Nirugu"], ["B", "Nirugu"]),
            (["I", "Zwnj", "Nirugu"], ["G", "Nirugu"]),
            (["A", "U", "Zwnj", "Nirugu"], ["A", "B", "Nirugu"]),
            (["A", "I", "Zwnj", "Nirugu"], ["A", "G", "Nirugu"]),
            (["U", "Zwnj", "Aa"], ["U", "Mvs", "Aa"]),
            (["A", "U", "Zwnj", "Aa"], ["A", "U", "Mvs", "Aa"]),
            (["I", "Zwnj", "Aa"], ["I", "Mvs", "Aa"]),
            (["A", "I", "Zwnj", "Aa"], ["A", "I", "Mvs", "Aa"]),
            (["A", "L", "Zwnj", "Aa"], ["A", "L", "Mvs", "Aa"]),
            (["A", "L", "Zwnj", "Aa", "Zwnj", "Aa"], ["A", "L", "Mvs", "Aa", "Mvs", "Aa"]),
            (["Zwnj", "Aa"], ["Aa"]),
            (["A", "L", "Zwnj", "Aa", "A"], ["A", "L", "Zwnj", "Aa", "A"]),
            (["A", "L", "Zwnj", "Aa", "Nirugu"], ["A", "L", "Zwnj", "Aa", "Nirugu"]),
            (["A", "L", "Zwnj", "Aa", "Zwj"], ["A", "L", "Zwnj", "Aa", "Zwj"]),
            (["N", "Zwnj", "P", "Zwnj", "I"], ["N", "P", "I"]),
            (["B"], ["U"]),
            (["B", "Zwj"], ["U"]),
            (["Zwj", "B", "Zwj"], ["U"]),
            (["Zwj", "B"], ["Zwj", "B"]),
            (["G"], ["I"]),
            (["G", "Zwj"], ["I"]),
            (["Zwj", "G", "Zwj"], ["I"]),
            (["Zr"], ["Hr"]),
            (["Zr", "Zwj"], ["Hr"]),
            (["A", "Zr", "A"], ["A", "Hr", "A"]),
            (["A", "Zr"], ["A", "Hr", "Zwj"]),
            (["Zwj", "Zr"], ["Hr"]),
            (["Zwj", "Zr", "Zwj"], ["Hr"]),
            (["Zwj", "Hr", "Zwj"], ["Hr"]),
            (["Zwj", "Hr", "A"], ["Hr", "A"]),
            (["Zwj", "Zr", "A"], ["Hr", "A"]),
            (["Zwj", "Hr"], ["Zwj", "Hr"]),
            (["Mvs", "Zwnj", "Mvs"], ["Mvs"]),
        ]
        for raw, expected in cases:
            with self.subTest(raw=raw):
                canonical = self.shaper.canonical_units(tuple(raw))
                self.assertEqual(canonical, expected)
                self.assertEqual(self.shaper.canonical_units(canonical), canonical)

    def test_matches_shape_over_shape_raw(self):
        for word in ("ᠰᠠᠢᠨ", "ᠠᠷᠠᠳ", "ᠪᠠᠭᠰᠢ", "ᠠᠷᠭᠠᠯ", "ᠤᠠ\u180B", "ᠯᠢ\u200Dᠡ\u180B"):
            with self.subTest(word=word):
                self.assertEqual(
                    self.shaper.canonical_units(self.shaper._shape_raw(word)),
                    self.shaper.shape(word),
                )

    @needs_testing_hook
    def test_does_not_depend_on_normalize_table(self):
        shaper = empty_table_shaper()
        self.assertEqual(shaper.canonical_units(["A", "B2"]), ["A", "O", "Aa"])

    def test_rejects_invalid_sequences_and_unknown_units(self):
        for invalid in ("B", b"B", {"B", "Aa"}, iter(["B", "Aa"])):
            with self.subTest(invalid=type(invalid).__name__):
                with self.assertRaisesRegex(TypeError, "ordered sequence"):
                    self.shaper.canonical_units(invalid)

        with self.assertRaisesRegex(TypeError, r"written_units\[1\].*string"):
            self.shaper.canonical_units(["B", None])

        for bad in ("Unknown", "E", "mvs", "MVS"):
            with self.subTest(bad=bad):
                with self.assertRaisesRegex(
                    ValueError, rf"written_units\[1\] is unknown: {bad!r}"
                ):
                    self.shaper.canonical_units(["B", bad])


if __name__ == "__main__":
    unittest.main()
