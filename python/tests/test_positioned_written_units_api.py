#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Public positioned written-unit normalization API tests."""

import unittest

from mongol_norm import MongolianShaper
from mongol_norm._data import load_normalize_table
from tests._support import run_cli


class TestNormalizePositionedWrittenUnits(unittest.TestCase):
    def setUp(self):
        self.shaper = MongolianShaper(locale="MNG")

    def test_rejects_explicit_zwj_input(self):
        for position in ("control", "isol", "init", "medi", "fina"):
            with self.subTest(position=position):
                with self.assertRaises(ValueError) as raised:
                    self.shaper.normalize_positioned_written_units([
                        {"unit": "Zwj", "position": position},
                    ])
                self.assertEqual(
                    str(raised.exception),
                    "unsupported positioned control 'Zwj'",
                )

    def test_rejects_explicit_zwnj_input(self):
        for position in ("control", "isol", "init", "medi", "fina"):
            with self.subTest(position=position):
                with self.assertRaises(ValueError) as raised:
                    self.shaper.normalize_positioned_written_units([
                        {"unit": "Zwnj", "position": position},
                    ])
                self.assertEqual(
                    str(raised.exception),
                    "unsupported positioned control 'Zwnj'",
                )

    def test_validation_order_precedence(self):
        # 1. Record limit beats ExplicitZwj / ExplicitZwnj and per-record checks.
        too_many = [{"unit": "Mvs", "position": "isol"}] * 1023 + [
            {"unit": "Zwnj", "position": "isol"},
            {"unit": "Zwj", "position": "control"},
        ]
        with self.assertRaisesRegex(ValueError, "at most 1024 records"):
            self.shaper.normalize_positioned_written_units(too_many)

        # 2. First explicit zero-width control wins (regardless of its valid position),
        #    ahead of earlier per-record control/inventory checks.
        for records, expected in (
            (
                [
                    {"unit": "Mvs", "position": "isol"},
                    {"unit": "Zwj", "position": "isol"},
                    {"unit": "Zwnj", "position": "control"},
                ],
                "unsupported positioned control 'Zwj'",
            ),
            (
                [
                    {"unit": "Mvs", "position": "isol"},
                    {"unit": "Zwnj", "position": "isol"},
                    {"unit": "Zwj", "position": "control"},
                ],
                "unsupported positioned control 'Zwnj'",
            ),
            (
                [
                    {"unit": "F", "position": "isol"},
                    {"unit": "Zwnj", "position": "control"},
                ],
                "unsupported positioned control 'Zwnj'",
            ),
            (
                [
                    {"unit": "Mvs", "position": "isol"},
                    {"unit": "F", "position": "isol"},
                ],
                "positioned_units[0] control 'Mvs' requires position 'control'",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                    {"unit": "F", "position": "isol"},
                ],
                "unsupported positioned written unit 'F:isol'",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                    {"unit": "Mvs", "position": "control"},
                ],
                "positioned_units[0] has redundant 'Mvs' before 'Aa:isol'",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                "positioned written-unit sequence has no canonical MNG encoding in the supplied context",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "I", "position": "isol"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                "positioned_units[2] has redundant 'Mvs' before 'Aa:isol'",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "N", "position": "medi"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                "positioned_units[2] has redundant 'Mvs' before 'Aa:isol'",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Mvs", "position": "control"},
                ],
                "positioned written-unit sequence has no canonical MNG encoding in the supplied context",
            ),
        ):
            with self.subTest(records=records):
                with self.assertRaises(ValueError) as raised:
                    self.shaper.normalize_positioned_written_units(records)
                self.assertEqual(str(raised.exception), expected)

    def test_rejects_unsupported_f_isol_pair(self):
        with self.assertRaisesRegex(
            ValueError,
            "unsupported positioned written unit 'F:isol'",
        ):
            self.shaper.normalize_positioned_written_units([
                {"unit": "F", "position": "isol"},
            ])


    def test_i_isol_uses_the_plain_i_canonical(self):
        result = self.shaper.normalize_positioned_written_units([
            {"unit": "I", "position": "isol"},
        ])

        self.assertEqual(result, self.shaper.normalize_written_units(["I"]))
        self.assertNotIn("\u200d", result)

    def test_a_and_i_init_take_a_trailing_zwj(self):
        # A and I are the letters the HUD inventory also carries at isol, under the
        # same bare spelling: written bare, a lone A:init / I:init would read back as
        # A:isol / I:isol, so it takes the ZWJ that keeps it initial.
        for unit, expected in (
            ("A", (0x1820, 0x180B, 0x200D)),
            ("I", (0x1822, 0x180B, 0x200D)),
        ):
            with self.subTest(unit=unit):
                result = self.shaper.normalize_positioned_written_units([
                    {"unit": unit, "position": "init"},
                ])
                self.assertEqual(tuple(map(ord, result)), expected)
                self.assertEqual(
                    result, self.shaper.normalize_written_units([unit, "Zwj"])
                )
                self.assertEqual(self.shaper.shape(result), [unit, "Zwj"])

    def test_isolated_consonants_stay_bare_at_init(self):
        # The isolated form of a consonant is its initial written unit, so the bare
        # letter already reads back as init: Ch, and D too, although its isolated
        # glyph differs in ink from its joined initial one.
        for unit, letter in (("Ch", "\u1834"), ("D", "\u1833")):
            with self.subTest(unit=unit):
                self.assertEqual(
                    self.shaper.normalize_positioned_written_units([
                        {"unit": unit, "position": "init"},
                    ]),
                    letter,
                )

    def test_isolated_consonant_borrows_its_initial_written_unit(self):
        # Lone B unifies to U (u+FVS1); P stays bare p.
        b_result = self.shaper.normalize_positioned_written_units([
            {"unit": "B", "position": "init"},
        ])
        self.assertEqual(b_result, "\u1824\u180b")
        self.assertNotIn("\u200d", b_result)

        p_result = self.shaper.normalize_positioned_written_units([
            {"unit": "P", "position": "init"},
        ])
        self.assertEqual(p_result, "\u182b")
        self.assertNotIn("\u200d", p_result)

    def test_isolated_fa_borrows_the_initial_f_written_unit(self):
        self.assertEqual(self.shaper.shape("\u1839"), ["F"])
        result = self.shaper.normalize_positioned_written_units([
            {"unit": "F", "position": "init"},
        ])

        self.assertEqual(result, "\u1839")
        self.assertNotIn("\u200d", result)

    def test_o_init_gets_its_required_trailing_zwj(self):
        result = self.shaper.normalize_positioned_written_units([
            {"unit": "O", "position": "init"},
        ])
        oa = self.shaper.normalize_positioned_written_units([
            {"unit": "O", "position": "init"},
            {"unit": "A", "position": "fina"},
        ])

        self.assertEqual(result[:-1], oa[:2])
        self.assertEqual(
            tuple(map(ord, result)),
            (0x1824, 0x180B, 0x200D),
        )

    def test_every_singleton_init_reads_back_as_init(self):
        # The positioned inventory is the bundled normalize table's `positioned_units`
        # plus `(Hr, init)` (making `Hr` have `init, medi, fina` like every other consonant).
        # Joined on the right a one-unit chain is init; bare it is isol, which is still the
        # init record only where the inventory has no separate isol for the letter.
        inventory = self.shaper._positioned_units()
        isolated = {u for u, pos in inventory if pos == "isol"}
        init_units = sorted({u for u, pos in inventory if pos == "init"})
        self.assertEqual(len(init_units), 29)
        self.assertIn("Hr", init_units)
        self.assertNotIn("Hr", isolated)

        joined = []
        for unit in init_units:
            with self.subTest(unit=unit):
                result = self.shaper.normalize_positioned_written_units([
                    {"unit": unit, "position": "init"},
                ])
                shape = self.shaper.shape(result)
                if shape == [unit, "Zwj"]:
                    joined.append(unit)
                else:
                    expected = {
                        "Cr": ["O", "O"],
                        "B": ["U"],
                        "G": ["I"],
                        "Zr": ["Hr"],
                    }.get(unit, [unit])
                    self.assertEqual(shape, expected)
                    self.assertNotIn(unit, isolated)
        self.assertEqual(joined, ["A", "I", "O"])

    def test_snapshots_an_accepted_sequence_once(self):
        class ChangingList(list):
            def __init__(self, values):
                super().__init__(values)
                self.iterations = 0

            def __iter__(self):
                self.iterations += 1
                if self.iterations == 1:
                    return super().__iter__()
                return iter(())

        positioned = ChangingList([
            {"unit": "B", "position": "init"},
        ])

        self.assertEqual(
            self.shaper.normalize_positioned_written_units(positioned),
            self.shaper.normalize_written_units(["B"]),
        )
        self.assertEqual(positioned.iterations, 1)

    def test_empty_sequence_returns_empty_string(self):
        self.assertEqual(
            self.shaper.normalize_positioned_written_units([]),
            "",
        )

    def test_complete_compound_needs_no_implicit_zwj(self):
        positioned = [
            {"unit": "B", "position": "init"},
            {"unit": "O", "position": "medi"},
            {"unit": "G", "position": "fina"},
        ]
        self.assertEqual(
            self.shaper.normalize_positioned_written_units(positioned),
            self.shaper.normalize_written_units(["B", "O", "G"]),
        )

    def test_medi_started_compound_gets_a_leading_zwj(self):
        positioned = [
            {"unit": "B", "position": "medi"},
            {"unit": "O", "position": "medi"},
            {"unit": "G", "position": "fina"},
        ]
        self.assertEqual(
            self.shaper.normalize_positioned_written_units(positioned),
            self.shaper.normalize_written_units(["Zwj", "B", "O", "G"]),
        )

    def test_mvs_splits_letter_position_chains_without_joining(self):
        for positioned in (
            [
                {"unit": "T", "position": "init"},
                {"unit": "A", "position": "medi"},
                {"unit": "L", "position": "fina"},
                {"unit": "Mvs", "position": "control"},
                {"unit": "I", "position": "isol"},
            ],
            [
                {"unit": "T", "position": "init"},
                {"unit": "A", "position": "medi"},
                {"unit": "L", "position": "fina"},
                {"unit": "Mvs", "position": "control"},
                {"unit": "D", "position": "init"},
                {"unit": "U", "position": "fina"},
            ],
        ):
            plain = [record["unit"] for record in positioned]
            with self.subTest(plain=plain):
                self.assertEqual(
                    self.shaper.normalize_positioned_written_units(positioned),
                    self.shaper.normalize_written_units(plain),
                )


    def test_controls_require_control_position_and_letters_reject_it(self):
        malformed = [
            {"unit": "Mvs", "position": "isol"},
            {"unit": "B", "position": "control"},
        ]
        expected = ["requires position 'control'", "unsupported positioned"]
        for record, message in zip(malformed, expected):
            with self.subTest(record=record):
                with self.assertRaisesRegex(ValueError, message):
                    self.shaper.normalize_positioned_written_units([record])

    def test_rejects_unknown_unit_position_pair(self):
        with self.assertRaisesRegex(
            ValueError,
            r"unsupported positioned written unit 'Unknown:isol'",
        ):
            self.shaper.normalize_positioned_written_units([
                {"unit": "Unknown", "position": "isol"},
            ])

    def test_rejects_unknown_position_name(self):
        with self.assertRaisesRegex(
            ValueError,
            r"positioned_units\[0\] has unknown position 'middle'",
        ):
            self.shaper.normalize_positioned_written_units([
                {"unit": "B", "position": "middle"},
            ])

    def test_rejects_non_string_record_values(self):
        malformed = [
            {"unit": 1, "position": "isol"},
            {"unit": "B", "position": None},
        ]
        for record in malformed:
            with self.subTest(record=record):
                with self.assertRaisesRegex(
                    TypeError,
                    r"positioned_units\[0\].*must be a string",
                ):
                    self.shaper.normalize_positioned_written_units([record])

    def test_rejects_missing_or_extra_record_fields(self):
        malformed = [
            {"unit": "B"},
            {"position": "isol"},
            {"unit": "B", "position": "isol", "extra": "value"},
        ]
        for record in malformed:
            with self.subTest(record=record):
                with self.assertRaisesRegex(
                    ValueError,
                    r"positioned_units\[0\] must contain exactly 'unit' and 'position'",
                ):
                    self.shaper.normalize_positioned_written_units([record])

    def test_rejects_non_record_items(self):
        class DictSubclass(dict):
            pass

        malformed = [
            "B",
            ("B", "init"),
            ["B", "init"],
            object(),
            DictSubclass(unit="B", position="isol"),
        ]
        for record in malformed:
            with self.subTest(record=type(record).__name__):
                with self.assertRaisesRegex(
                    TypeError,
                    r"positioned_units\[0\] must be a record",
                ):
                    self.shaper.normalize_positioned_written_units([record])

    def test_rejects_non_sequence_outer_inputs(self):
        malformed = [
            "records",
            b"records",
            {"unit": "B", "position": "isol"},
            {"record"},
            (record for record in []),
            iter([]),
        ]
        for positioned in malformed:
            with self.subTest(positioned=type(positioned).__name__):
                with self.assertRaisesRegex(
                    TypeError,
                    "positioned_units must be an ordered sequence of records",
                ):
                    self.shaper.normalize_positioned_written_units(positioned)

    def test_explicit_nirugu_controls_make_a_medi_position_valid(self):
        positioned = [
            {"unit": "Nirugu", "position": "control"},
            {"unit": "O", "position": "medi"},
            {"unit": "Nirugu", "position": "control"},
        ]

        self.assertEqual(
            self.shaper.normalize_positioned_written_units(positioned),
            self.shaper.normalize_written_units(["Nirugu", "O", "Nirugu"]),
        )

    def test_one_sided_joiners_and_repeated_controls(self):
        cases = [
            ([
                {"unit": "Nirugu", "position": "control"},
                {"unit": "U", "position": "fina"},
            ], ["Nirugu", "U"]),
            ([
                {"unit": "A", "position": "init"},
                {"unit": "Nirugu", "position": "control"},
            ], ["A", "Nirugu"]),
            ([
                {"unit": "Nirugu", "position": "control"},
                {"unit": "Nirugu", "position": "control"},
                {"unit": "U", "position": "fina"},
            ], ["Nirugu", "Nirugu", "U"]),
        ]
        for positioned, plain in cases:
            with self.subTest(plain=plain):
                self.assertEqual(
                    self.shaper.normalize_positioned_written_units(positioned),
                    self.shaper.normalize_written_units(plain),
                )

    def test_long_chains_stay_iterative_and_invalid_ones_fail_closed(self):
        mvs_medi_chain = [
            {"unit": "Mvs", "position": "control"},
            *(
                {"unit": "A", "position": "medi"}
                for _index in range(998)
            ),
            {"unit": "A", "position": "fina"},
        ]
        self.assertEqual(
            self.shaper.normalize_positioned_written_units(mvs_medi_chain),
            self.shaper.normalize_written_units(["Mvs", "Zwj"] + ["A"] * 999),
        )

        invalid = [
            {"unit": "A", "position": "init"},
            *(
                {"unit": "A", "position": "medi"}
                for _index in range(998)
            ),
            {"unit": "A", "position": "fina"},
            {"unit": "Mvs", "position": "control"},
        ]
        with self.assertRaisesRegex(
            ValueError,
            "no canonical MNG encoding in the supplied context",
        ):
            self.shaper.normalize_positioned_written_units(invalid)

        nirugu_chain = [
            {"unit": "Nirugu", "position": "control"},
            {"unit": "A", "position": "init"},
            *(
                {"unit": "A", "position": "medi"}
                for _index in range(997)
            ),
            {"unit": "A", "position": "fina"},
        ]
        self.assertEqual(
            self.shaper.normalize_positioned_written_units(nirugu_chain),
            self.shaper.normalize_written_units(["Nirugu", "Zwnj"] + ["A"] * 999),
        )

    def test_long_control_sequence_stays_iterative(self):
        nirugus = [
            {"unit": "Nirugu", "position": "control"}
            for _index in range(1000)
        ]
        nirugus.append({"unit": "U", "position": "fina"})
        self.assertEqual(
            self.shaper.normalize_positioned_written_units(nirugus),
            self.shaper.normalize_written_units(["Nirugu"] * 1000 + ["U"]),
        )

        repeated_mvs = [
            {"unit": "Mvs", "position": "control"}
            for _index in range(1000)
        ]
        repeated_mvs.append({"unit": "F", "position": "init"})
        with self.assertRaisesRegex(
            ValueError,
            "no canonical MNG encoding in the supplied context",
        ):
            self.shaper.normalize_positioned_written_units(repeated_mvs)

    def test_record_limit_fails_closed(self):
        positioned = [
            {"unit": "Mvs", "position": "control"}
            for _index in range(1025)
        ]
        with self.assertRaisesRegex(ValueError, "at most 1024 records"):
            self.shaper.normalize_positioned_written_units(positioned)

    def test_positioned_records_have_no_cli_subcommand(self):
        result = run_cli("normalize-positioned-written-units")

        self.assertEqual(result.returncode, 2)
        self.assertIn("invalid choice", result.stderr)
        self.assertNotIn("Traceback", result.stderr)

    def test_singleton_medi_and_fina_insert_zwj_by_position(self):
        # The implicit joiners are inserted by position, then folded exactly as
        # normalize_written_units folds an explicit Zwj: N:medi keeps both (N:init and
        # N:fina are different shapes), O:medi keeps only the trailing one (O:init is the
        # medial form), and a lone U:fina is the isolated U.
        cases = [
            ("N", "medi", ["Zwj", "N", "Zwj"], 2),
            ("O", "medi", ["Zwj", "O", "Zwj"], 1),
            ("U", "fina", ["Zwj", "U"], 0),
        ]
        for unit, position, plain, zwj_count in cases:
            with self.subTest(unit=unit, position=position):
                result = self.shaper.normalize_positioned_written_units([
                    {"unit": unit, "position": position},
                ])
                self.assertEqual(
                    result,
                    self.shaper.normalize_written_units(plain),
                )
                self.assertEqual(result.count("\u200d"), zwj_count)

    def test_encodes_a_valid_positioned_sequence(self):
        positioned = (
            {"unit": "B", "position": "init"},
            {"unit": "Aa", "position": "fina"},
        )

        self.assertEqual(
            self.shaper.normalize_positioned_written_units(positioned),
            self.shaper.normalize_written_units(["B", "Aa"]),
        )

    def test_synthesizes_zwnj_across_sub_chain_boundaries(self):
        cases = [
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "L", "position": "fina"},
                    {"unit": "M", "position": "init"},
                    {"unit": "A", "position": "fina"},
                ],
                "\u1820\u180b\u1820\u182f\u200c\u182e\u1820\u180c",
            ),
            (
                [
                    {"unit": "B", "position": "init"},
                    {"unit": "A", "position": "init"},
                    {"unit": "A", "position": "fina"},
                ],
                "\u1824\u180b\u200c\u1820\u180b\u1820\u180c",
            ),
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "O", "position": "fina"},
                    {"unit": "O", "position": "init"},
                    {"unit": "A", "position": "fina"},
                ],
                "\u1820\u180b\u1823\u1823\u1820\u180c",
            ),
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "M", "position": "init"},
                    {"unit": "A", "position": "fina"},
                ],
                "\u1820\u180b\u200d\u200c\u182e\u1820\u180c",
            ),
            (
                [
                    {"unit": "A", "position": "isol"},
                    {"unit": "A", "position": "isol"},
                ],
                "\u1820\u180b\u200c\u1820\u180b",
            ),
        ]
        for positioned, expected in cases:
            with self.subTest(positioned=positioned):
                self.assertEqual(
                    self.shaper.normalize_positioned_written_units(positioned),
                    expected,
                )

    def test_aa_isol_synthesizes_leading_mvs(self):
        cases = [
            (
                [{"unit": "Aa", "position": "isol"}],
                ["Mvs", "Aa"],
                "\u180e\u1820",
            ),
            (
                [
                    {"unit": "S", "position": "init"},
                    {"unit": "I", "position": "medi"},
                    {"unit": "N", "position": "fina"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["S", "I", "N", "Mvs", "Aa"],
                "\u1830\u1822\u180d\u1828\u180b\u180e\u1820",
            ),
            (
                [
                    {"unit": "Ch", "position": "init"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["Ch", "Mvs", "Aa"],
                "\u1834\u180e\u1820",
            ),
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "J", "position": "fina"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["A", "A", "J", "Mvs", "Aa"],
                "\u1820\u180b\u1820\u1835\u180e\u1820\u180c",
            ),
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "W", "position": "fina"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["A", "A", "W", "Mvs", "Aa"],
                "\u1820\u180b\u1820\u1838\u180e\u1820\u180c",
            ),
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "L", "position": "medi"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["A", "L", "Zwj", "Mvs", "Aa"],
                "\u1820\u180b\u182f\u200d\u180e\u1820",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["Nirugu", "Mvs", "Aa"],
                "\u180a\u180e\u1820",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["Nirugu", "Aa"],
                "\u180a\u1820\u180b",
            ),
            (
                [
                    {"unit": "Aa", "position": "isol"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["Mvs", "Aa", "Mvs", "Aa"],
                "\u180e\u1820\u180e\u1820",
            ),
            (
                [
                    {"unit": "Aa", "position": "isol"},
                    {"unit": "B", "position": "init"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["Mvs", "Aa", "Zwnj", "B", "Aa"],
                "\u180e\u1820\u200c\u182a\u1820\u180b",
            ),
            (
                [
                    {"unit": "S", "position": "init"},
                    {"unit": "I", "position": "medi"},
                    {"unit": "N", "position": "fina"},
                    {"unit": "Aa", "position": "isol"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "I", "position": "init"},
                    {"unit": "I", "position": "medi"},
                    {"unit": "A", "position": "fina"},
                ],
                ["S", "I", "N", "Mvs", "Aa", "Mvs", "I", "I", "A"],
                "\u1830\u1822\u180d\u1828\u180b\u180e\u1820\u180e\u1822\u180b\u1822\u180d\u1820\u180c",
            ),
        ]
        for positioned, plain, expected in cases:
            with self.subTest(positioned=positioned):
                actual = self.shaper.normalize_positioned_written_units(positioned)
                self.assertEqual(actual, self.shaper.normalize_written_units(plain))
                self.assertEqual(actual, expected)

        for unit in ("A", "I", "Ix", "U", "Ux"):
            with self.subTest(unit=unit):
                actual = self.shaper.normalize_positioned_written_units([
                    {"unit": unit, "position": "isol"},
                ])
                self.assertNotIn("\u180e", actual)

    def test_rejects_invalid_and_redundant_explicit_mvs(self):
        for positioned, index in (
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                0,
            ),
            (
                [
                    {"unit": "T", "position": "init"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "L", "position": "fina"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                3,
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                1,
            ),
        ):
            with self.subTest(positioned=positioned):
                with self.assertRaises(ValueError) as raised:
                    self.shaper.normalize_positioned_written_units(positioned)
                self.assertEqual(
                    str(raised.exception),
                    f"positioned_units[{index}] has redundant 'Mvs' before 'Aa:isol'",
                )

        for positioned in (
            [{"unit": "Mvs", "position": "control"}],
            [
                {"unit": "B", "position": "init"},
                {"unit": "Aa", "position": "fina"},
                {"unit": "Mvs", "position": "control"},
            ],
            [
                {"unit": "Mvs", "position": "control"},
                {"unit": "Nirugu", "position": "control"},
                {"unit": "Mvs", "position": "control"},
            ],
            [
                {"unit": "Mvs", "position": "control"},
                {"unit": "Mvs", "position": "control"},
            ],
            [
                {"unit": "Mvs", "position": "control"},
                {"unit": "Mvs", "position": "control"},
                {"unit": "I", "position": "isol"},
            ],
        ):
            with self.subTest(positioned=positioned):
                with self.assertRaisesRegex(
                    ValueError,
                    "no canonical MNG encoding in the supplied context",
                ):
                    self.shaper.normalize_positioned_written_units(positioned)

    def test_explicit_mvs_before_medi_fina_and_nirugu(self):
        cases = [
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["Mvs", "Zwj", "Aa"],
                ["Mvs", "Aa"],
                "\u180e\u1820",
            ),
            (
                [
                    {"unit": "T", "position": "init"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "L", "position": "fina"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["T", "A", "L", "Mvs", "Zwj", "Aa"],
                ["T", "A", "L", "Mvs", "Aa"],
                "\u1832\u1820\u182f\u180e\u1820",
            ),
            (
                [
                    {"unit": "T", "position": "init"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "L", "position": "fina"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "A", "position": "fina"},
                ],
                ["T", "A", "L", "Mvs", "Zwj", "A"],
                ["T", "A", "L", "Mvs", "Zwj", "A"],
                "\u1832\u1820\u182f\u180e\u200d\u1820\u180c",
            ),
            (
                [
                    {"unit": "A", "position": "isol"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "N", "position": "fina"},
                ],
                ["A", "Mvs", "Zwj", "N"],
                ["A", "Aa", "Mvs", "Zwj", "N"],
                "\u1820\u180b\u180e\u200d\u1828\u180b",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "N", "position": "medi"},
                ],
                ["Mvs", "Zwj", "N", "Zwj"],
                ["Mvs", "Zwj", "N", "Zwj"],
                "\u180e\u200d\u1828\u180b\u200d",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "B", "position": "medi"},
                    {"unit": "O", "position": "medi"},
                    {"unit": "G", "position": "fina"},
                ],
                ["Mvs", "Zwj", "B", "O", "G"],
                ["Mvs", "B", "O", "I", "Aa"],
                "\u180e\u182a\u1823\u182d\u180c",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "U", "position": "fina"},
                ],
                ["Mvs", "Nirugu", "U"],
                ["Mvs", "Nirugu", "U"],
                "\u180e\u180a\u1823\u180c",
            ),
            (
                [
                    {"unit": "A", "position": "isol"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["A", "Mvs", "Nirugu", "Aa"],
                ["A", "Aa", "Mvs", "Nirugu", "Aa"],
                "\u1820\u180b\u180e\u180a\u1820\u180b",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Mvs", "Nirugu"],
                ["Mvs", "Nirugu"],
                "\u180e\u180a",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "init"},
                ],
                ["Mvs", "Nirugu", "Zwnj", "A", "Zwj"],
                ["Mvs", "Nirugu", "Zwnj", "A", "Zwj"],
                "\u180e\u180a\u200c\u1820\u180b\u200d",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["Mvs", "Nirugu", "Mvs", "Aa"],
                ["Mvs", "Nirugu", "Mvs", "Aa"],
                "\u180e\u180a\u180e\u1820",
            ),
        ]
        for positioned, plain, expected_canonical, expected_text in cases:
            with self.subTest(positioned=positioned):
                canonical = self.shaper.canonical_positioned_units(positioned)
                self.assertEqual(canonical, expected_canonical)
                self.assertEqual(canonical, self.shaper.canonical_units(plain))
                actual = self.shaper.normalize_positioned_written_units(positioned)
                self.assertEqual(actual, self.shaper.normalize_written_units(plain))
                self.assertEqual(actual, expected_text)
                self.assertEqual(self.shaper.shape(actual), canonical)
                self.assertEqual(self.shaper.normalize(actual), actual)

    def test_synthesizes_zwnj_across_nirugu_boundaries(self):
        cases = [
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "isol"},
                ],
                ["Nirugu", "Zwnj", "A"],
                "\u180a\u200c\u1820\u180b",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Ix", "position": "isol"},
                ],
                ["Nirugu", "Zwnj", "Ix"],
                "\u180a\u200c\u1822\u180c",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Ux", "position": "isol"},
                ],
                ["Nirugu", "Zwnj", "Ux"],
                "\u180a\u200c\u1824\u180c",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "I", "position": "isol"},
                ],
                ["Nirugu", "Zwnj", "I"],
                "\u180a\u1822",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "U", "position": "isol"},
                ],
                ["Nirugu", "Zwnj", "U"],
                "\u180a\u1823\u180c",
            ),
            (
                [
                    {"unit": "A", "position": "isol"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["A", "Zwnj", "Nirugu"],
                "\u1820\u180b\u200c\u180a",
            ),
            (
                [
                    {"unit": "Aa", "position": "isol"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Mvs", "Aa", "Zwnj", "Nirugu"],
                "\u180e\u1820\u200c\u180a",
            ),
            (
                [
                    {"unit": "A", "position": "fina"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Zwj", "A", "Zwnj", "Nirugu"],
                "\u200d\u1820\u180c\u200c\u180a",
            ),
            (
                [
                    {"unit": "B2", "position": "fina"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Zwj", "B2", "Zwnj", "Nirugu"],
                "\u200d\u182a\u180b\u200c\u180a",
            ),
            (
                [
                    {"unit": "T", "position": "init"},
                    {"unit": "G", "position": "fina"},
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "O", "position": "fina"},
                ],
                ["T", "G", "Zwnj", "Nirugu", "O"],
                "\u1832\u182d\u180c\u200c\u180a\u1823\u180b",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "init"},
                ],
                ["Nirugu", "Zwnj", "A", "Zwj"],
                "\u180a\u200c\u1820\u180b\u200d",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "I", "position": "init"},
                ],
                ["Nirugu", "Zwnj", "I", "Zwj"],
                "\u180a\u1822\u180d\u200d",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "O", "position": "init"},
                ],
                ["Nirugu", "Zwnj", "O", "Zwj"],
                "\u180a\u1823\u180b",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "B", "position": "init"},
                ],
                ["Nirugu", "Zwnj", "B"],
                "\u180a\u1823\u180c",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "init"},
                    {"unit": "A", "position": "fina"},
                ],
                ["Nirugu", "Zwnj", "A", "A"],
                "\u180a\u200c\u1820\u180b\u1820\u180c",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Zr", "position": "init"},
                ],
                ["Nirugu", "Zwnj", "Zr"],
                "\u180a\u200c\u1841",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Zr", "position": "init"},
                    {"unit": "I", "position": "fina"},
                ],
                ["Nirugu", "Zwnj", "Zr", "I"],
                "\u180a\u183e\u1822",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Cr", "position": "init"},
                ],
                ["Nirugu", "Zwnj", "Cr"],
                "\u180a\u1823\u1823\u180b",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Cr", "position": "init"},
                    {"unit": "I", "position": "fina"},
                ],
                ["Nirugu", "Zwnj", "Cr", "I"],
                "\u180a\u1823\u1823\u1822",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "isol"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Nirugu", "Zwnj", "A", "Zwnj", "Nirugu"],
                "\u180a\u200c\u1820\u180b\u200c\u180a",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "init"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Nirugu", "Zwnj", "A", "Nirugu"],
                "\u180a\u200c\u1820\u180b\u180a",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Nirugu", "A", "Nirugu"],
                "\u180a\u1820\u180a",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "fina"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Nirugu", "A", "Zwnj", "Nirugu"],
                "\u180a\u1820\u180c\u200c\u180a",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Zr", "position": "init"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Nirugu", "Zwnj", "Zr", "Nirugu"],
                "\u180a\u183e\u180a",
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "Cr", "position": "init"},
                    {"unit": "Nirugu", "position": "control"},
                ],
                ["Nirugu", "Zwnj", "Cr", "Nirugu"],
                "\u180a\u1823\u1823\u180a",
            ),
        ]
        for positioned, plain, expected in cases:
            with self.subTest(positioned=positioned):
                actual = self.shaper.normalize_positioned_written_units(positioned)
                self.assertEqual(
                    actual,
                    self.shaper.normalize_written_units(plain),
                )
                self.assertEqual(actual, expected)


class TestCanonicalPositionedUnitsApi(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.shaper = MongolianShaper(locale="MNG")

    def test_empty_sequence_returns_empty_list(self):
        self.assertEqual(self.shaper.canonical_positioned_units([]), [])
        self.assertEqual(self.shaper.canonical_positioned_units(()), [])

    def test_folds_positioned_records_and_matches_reshaped_normalize(self):
        cases = [
            (
                [
                    {"unit": "B", "position": "init"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "I", "position": "medi"},
                    {"unit": "I", "position": "medi"},
                    {"unit": "N", "position": "fina"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ["B", "A", "I", "I", "N", "Mvs", "Aa"],
            ),
            ([{"unit": "Aa", "position": "isol"}], ["Mvs", "Aa"]),
            ([{"unit": "A", "position": "isol"}], ["A", "Aa"]),
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "O", "position": "medi"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["A", "O", "Aa"],
            ),
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "B2", "position": "fina"},
                ],
                ["A", "O", "Aa"],
            ),
            (
                [
                    {"unit": "B", "position": "init"},
                    {"unit": "I", "position": "medi"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["B", "I", "Aa"],
            ),
            (
                [
                    {"unit": "B", "position": "init"},
                    {"unit": "G", "position": "fina"},
                ],
                ["B", "I", "Aa"],
            ),
            (
                [
                    {"unit": "B", "position": "init"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["B", "A", "Aa"],
            ),
            (
                [
                    {"unit": "A", "position": "init"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "R", "position": "medi"},
                    {"unit": "A", "position": "medi"},
                    {"unit": "Dd", "position": "fina"},
                ],
                ["A", "A", "R", "A", "O", "A"],
            ),
            ([{"unit": "Cr", "position": "init"}], ["O", "O"]),
            ([{"unit": "G", "position": "fina"}], ["I", "Aa"]),
            ([{"unit": "B2", "position": "fina"}], ["O", "Aa"]),
            ([{"unit": "A", "position": "init"}], ["A", "Zwj"]),
            ([{"unit": "I", "position": "init"}], ["I", "Zwj"]),
            ([{"unit": "O", "position": "init"}], ["O", "Zwj"]),
            ([{"unit": "B", "position": "init"}], ["U"]),
            ([{"unit": "B", "position": "medi"}], ["U"]),
            ([{"unit": "B", "position": "fina"}], ["Zwj", "B"]),
            ([{"unit": "G", "position": "init"}], ["I"]),
            ([{"unit": "G", "position": "medi"}], ["I"]),
            ([{"unit": "Hr", "position": "init"}], ["Hr"]),
            (
                [
                    {"unit": "Hr", "position": "init"},
                    {"unit": "A", "position": "fina"},
                ],
                ["Hr", "A"],
            ),
            ([{"unit": "Zr", "position": "init"}], ["Hr"]),
            (
                [
                    {"unit": "Zr", "position": "init"},
                    {"unit": "A", "position": "fina"},
                ],
                ["Hr", "A"],
            ),
            ([{"unit": "Hr", "position": "medi"}], ["Hr"]),
            ([{"unit": "Hr", "position": "fina"}], ["Zwj", "Hr"]),
            ([{"unit": "Hr", "position": "fina"}], ["Zwj", "Hr"]),
            ([{"unit": "N", "position": "medi"}], ["Zwj", "N", "Zwj"]),
            (
                [
                    {"unit": "A", "position": "isol"},
                    {"unit": "A", "position": "isol"},
                ],
                ["A", "Aa", "Zwnj", "A", "Aa"],
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "isol"},
                ],
                ["Nirugu", "Zwnj", "A", "Aa"],
            ),
            (
                [
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "I", "position": "isol"},
                ],
                ["Nirugu", "I"],
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "fina"},
                ],
                ["Mvs", "Aa"],
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "N", "position": "medi"},
                ],
                ["Mvs", "Zwj", "N", "Zwj"],
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Nirugu", "position": "control"},
                    {"unit": "A", "position": "init"},
                ],
                ["Mvs", "Nirugu", "Zwnj", "A", "Zwj"],
            ),
        ]
        for records, expected in cases:
            with self.subTest(records=records):
                canonical = self.shaper.canonical_positioned_units(tuple(records))
                self.assertEqual(canonical, expected)
                self.assertEqual(self.shaper.canonical_units(canonical), canonical)
                normalized = self.shaper.normalize_positioned_written_units(records)
                self.assertEqual(self.shaper.shape(normalized), canonical)

        # Standalone G:fina / B2:fina contract via C4/C3 to [Zwj, G] / [Zwj, B2]
        # (‍ᠭ᠌ / ‍ᠪ᠋) for uniform suffix encoding.
        self.assertEqual(
            self.shaper.normalize_positioned_written_units(
                [{"unit": "G", "position": "fina"}]
            ),
            "\u200d\u182d\u180c",
        )
        self.assertEqual(
            self.shaper.normalize_positioned_written_units(
                [{"unit": "B2", "position": "fina"}]
            ),
            "\u200d\u182a\u180b",
        )
        # Hr:isol is rejected like every other consonant (only Hr:init/medi/fina are valid).
        for fn in (
            self.shaper.canonical_positioned_units,
            self.shaper.normalize_positioned_written_units,
        ):
            with self.assertRaisesRegex(ValueError, "unsupported positioned written unit"):
                fn([{"unit": "Hr", "position": "isol"}])

    def test_rejects_invalid_records_with_identical_precedence(self):
        for invalid in ("B:init", b"B:init", {"B": "init"}, iter([])):
            with self.subTest(invalid=type(invalid).__name__):
                with self.assertRaisesRegex(TypeError, "ordered sequence"):
                    self.shaper.canonical_positioned_units(invalid)

        too_many = [{"unit": "Zwj", "position": "isol"}] * 1025
        with self.assertRaisesRegex(ValueError, "at most 1024 records"):
            self.shaper.canonical_positioned_units(too_many)

        error_cases = [
            ([("B", "init")], TypeError, r"positioned_units\[0\] must be a record"),
            ([{"unit": "B"}], ValueError, "must contain exactly 'unit' and 'position'"),
            ([{"unit": 1, "position": "init"}], TypeError, r"\.unit must be a string"),
            ([{"unit": "B", "position": 1}], TypeError, r"\.position must be a string"),
            ([{"unit": "B", "position": "bad"}], ValueError, "unknown position"),
            ([{"unit": "Zwj", "position": "control"}], ValueError, "unsupported positioned control 'Zwj'"),
            ([{"unit": "Zwnj", "position": "control"}], ValueError, "unsupported positioned control 'Zwnj'"),
            ([{"unit": "Mvs", "position": "isol"}], ValueError, "requires position 'control'"),
            ([{"unit": "F", "position": "isol"}], ValueError, "unsupported positioned written unit 'F:isol'"),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Aa", "position": "isol"},
                ],
                ValueError,
                "redundant 'Mvs' before 'Aa:isol'",
            ),
            (
                [{"unit": "Mvs", "position": "control"}],
                ValueError,
                "no canonical MNG encoding in the supplied context",
            ),
            (
                [
                    {"unit": "B", "position": "init"},
                    {"unit": "Mvs", "position": "control"},
                ],
                ValueError,
                "no canonical MNG encoding in the supplied context",
            ),
            (
                [
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "Mvs", "position": "control"},
                    {"unit": "I", "position": "isol"},
                ],
                ValueError,
                "no canonical MNG encoding in the supplied context",
            ),
        ]
        for records, exc_type, pattern in error_cases:
            with self.subTest(records=records):
                with self.assertRaisesRegex(exc_type, pattern):
                    self.shaper.canonical_positioned_units(records)


if __name__ == "__main__":
    unittest.main()
