//! Positioned written-unit API — port of `python/tests/test_positioned_written_units_api.py`.

use mongol_norm::{
    Error, Locale, Position, PositionedWrittenUnit, Shaper, UnitPosition, WrittenUnit,
};

const ZWJ: char = '\u{200D}';

fn shaper() -> Shaper {
    Shaper::new(Locale::Mng)
}

fn rec(unit: WrittenUnit, position: UnitPosition) -> PositionedWrittenUnit {
    PositionedWrittenUnit::new(unit, position)
}

fn positioned(shaper: &Shaper, records: &[PositionedWrittenUnit]) -> Result<String, Error> {
    shaper.normalize_positioned_written_units(records)
}

/// The same units through the plain written-unit API — the reference the positioned API must
/// reproduce once its implicit ZWJs are spelled out.
fn plain(shaper: &Shaper, units: &[WrittenUnit]) -> String {
    shaper.normalize_written_units(units).unwrap()
}

#[test]
fn test_rejects_explicit_zwj_input() {
    let shaper = shaper();
    for position in UnitPosition::ALL {
        let error = positioned(&shaper, &[rec(WrittenUnit::Zwj, position)]).unwrap_err();
        assert_eq!(error, Error::ExplicitZwj);
        assert_eq!(error.to_string(), "unsupported positioned control 'Zwj'");
    }
}

#[test]
fn test_rejects_explicit_zwnj_input() {
    let shaper = shaper();
    for position in UnitPosition::ALL {
        let error = positioned(&shaper, &[rec(WrittenUnit::Zwnj, position)]).unwrap_err();
        assert_eq!(error, Error::ExplicitZwnj);
        assert_eq!(error.to_string(), "unsupported positioned control 'Zwnj'");
    }
}

#[test]
fn test_validation_order_precedence() {
    let shaper = shaper();
    // 1. TooManyRecords beats ExplicitZwj / ExplicitZwnj and per-record errors.
    let mut too_many = vec![rec(WrittenUnit::Mvs, UnitPosition::Isol); 1023];
    too_many.push(rec(WrittenUnit::Zwnj, UnitPosition::Isol));
    too_many.push(rec(WrittenUnit::Zwj, UnitPosition::Control));
    assert_eq!(
        positioned(&shaper, &too_many).unwrap_err(),
        Error::TooManyRecords { max: 1024 }
    );

    // 2. First explicit zero-width control wins (regardless of its position), ahead of
    //    earlier per-record control/inventory errors.
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Isol),
                rec(WrittenUnit::Zwj, UnitPosition::Isol),
                rec(WrittenUnit::Zwnj, UnitPosition::Control),
            ]
        )
        .unwrap_err(),
        Error::ExplicitZwj
    );
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Isol),
                rec(WrittenUnit::Zwnj, UnitPosition::Isol),
                rec(WrittenUnit::Zwj, UnitPosition::Control),
            ]
        )
        .unwrap_err(),
        Error::ExplicitZwnj
    );
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::F, UnitPosition::Isol),
                rec(WrittenUnit::Zwnj, UnitPosition::Control),
            ]
        )
        .unwrap_err(),
        Error::ExplicitZwnj
    );

    // 4. Per-record check reports the first offender once no zero-width control is present,
    //    ahead of explicit-MVS right-neighbor checks.
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Isol),
                rec(WrittenUnit::F, UnitPosition::Isol),
            ]
        )
        .unwrap_err(),
        Error::ControlRequiresControlPosition {
            index: 0,
            unit: WrittenUnit::Mvs,
        }
    );
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
                rec(WrittenUnit::F, UnitPosition::Isol),
            ]
        )
        .unwrap_err(),
        Error::UnsupportedPositionedUnit {
            index: 2,
            unit: WrittenUnit::F,
            position: UnitPosition::Isol,
        }
    );

    // 5. Explicit Mvs:control right-neighbor check runs left-to-right, reporting whichever
    //    Mvs:control violation comes first.
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Fina),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ]
        )
        .unwrap_err(),
        Error::RedundantChachlagMvs { index: 3 }
    );
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
            ]
        )
        .unwrap_err(),
        Error::RedundantChachlagMvs { index: 0 }
    );
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ]
        )
        .unwrap_err(),
        Error::ChainPositionMismatch
    );
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::I, UnitPosition::Isol),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ]
        )
        .unwrap_err(),
        Error::RedundantChachlagMvs { index: 2 }
    );
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::N, UnitPosition::Medi),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ]
        )
        .unwrap_err(),
        Error::RedundantChachlagMvs { index: 2 }
    );
    assert_eq!(
        positioned(
            &shaper,
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
            ]
        )
        .unwrap_err(),
        Error::ChainPositionMismatch
    );
}

#[test]
fn test_rejects_unsupported_f_isol_pair() {
    let shaper = shaper();
    let error = positioned(&shaper, &[rec(WrittenUnit::F, UnitPosition::Isol)]).unwrap_err();
    assert_eq!(
        error,
        Error::UnsupportedPositionedUnit {
            index: 0,
            unit: WrittenUnit::F,
            position: UnitPosition::Isol
        }
    );
    assert_eq!(
        error.to_string(),
        "unsupported positioned written unit 'F:isol'"
    );
}

#[test]
fn test_i_isol_uses_the_plain_i_canonical() {
    let shaper = shaper();
    let result = positioned(&shaper, &[rec(WrittenUnit::I, UnitPosition::Isol)]).unwrap();
    assert_eq!(result, plain(&shaper, &[WrittenUnit::I]));
    assert!(!result.contains(ZWJ));
}

/// `A` and `I` are the letters the HUD inventory also carries at `isol`, under the same bare
/// spelling. Written bare, a lone `A:init` / `I:init` would read back as `A:isol` / `I:isol` — a
/// different record and a different glyph — so it takes the trailing ZWJ that keeps it initial,
/// exactly the spelling `normalize_written_units` gives `[unit, Zwj]` (Satsrag/meco-rust#45).
#[test]
fn test_a_and_i_init_take_a_trailing_zwj() {
    let shaper = shaper();
    for (unit, expected) in [
        (WrittenUnit::A, [0x1820, 0x180B, 0x200D]),
        (WrittenUnit::I, [0x1822, 0x180B, 0x200D]),
    ] {
        let result = positioned(&shaper, &[rec(unit, UnitPosition::Init)]).unwrap();
        assert_eq!(
            result.chars().map(|c| c as u32).collect::<Vec<_>>(),
            expected,
            "{unit}"
        );
        assert_eq!(result, plain(&shaper, &[unit, WrittenUnit::Zwj]), "{unit}");
        assert_eq!(
            shaper.shape(&result).unwrap(),
            [unit, WrittenUnit::Zwj],
            "{unit}"
        );
    }
}

/// The isolated form of a consonant is its initial written unit, so the bare letter already
/// reads back as `init` and must not take a ZWJ — `Ch`, and `D` too, although its isolated glyph
/// differs in ink from its joined initial one.
#[test]
fn test_isolated_consonants_stay_bare_at_init() {
    let shaper = shaper();
    for (unit, expected) in [(WrittenUnit::Ch, "\u{1834}"), (WrittenUnit::D, "\u{1833}")] {
        assert_eq!(
            positioned(&shaper, &[rec(unit, UnitPosition::Init)]).unwrap(),
            expected,
            "{unit}"
        );
    }
}

#[test]
fn test_isolated_consonant_borrows_its_initial_written_unit() {
    let shaper = shaper();
    // Isolated B unifies to U (`u+FVS1`), while P stays bare `p`.
    let b_result = positioned(&shaper, &[rec(WrittenUnit::B, UnitPosition::Init)]).unwrap();
    assert_eq!(b_result, "\u{1824}\u{180B}");
    assert!(!b_result.contains(ZWJ));
    let p_result = positioned(&shaper, &[rec(WrittenUnit::P, UnitPosition::Init)]).unwrap();
    assert_eq!(p_result, "\u{182B}");
    assert!(!p_result.contains(ZWJ));
}

#[test]
fn test_isolated_fa_borrows_the_initial_f_written_unit() {
    let shaper = shaper();
    assert_eq!(shaper.shape("\u{1839}").unwrap(), [WrittenUnit::F]);
    let result = positioned(&shaper, &[rec(WrittenUnit::F, UnitPosition::Init)]).unwrap();
    assert_eq!(result, "\u{1839}");
    assert!(!result.contains(ZWJ));
}

#[test]
fn test_o_init_gets_its_required_trailing_zwj() {
    let shaper = shaper();
    let result = positioned(&shaper, &[rec(WrittenUnit::O, UnitPosition::Init)]).unwrap();
    let oa = positioned(
        &shaper,
        &[
            rec(WrittenUnit::O, UnitPosition::Init),
            rec(WrittenUnit::A, UnitPosition::Fina),
        ],
    )
    .unwrap();
    let result_cps: Vec<u32> = result.chars().map(|c| c as u32).collect();
    let oa_cps: Vec<u32> = oa.chars().map(|c| c as u32).collect();
    assert_eq!(result_cps[..result_cps.len() - 1], oa_cps[..2]);
    assert_eq!(result_cps, [0x1824, 0x180B, 0x200D]);
}

/// With a nirugu on the *right* (`[X:init, Nirugu:control]`), the nirugu supplies the
/// right-hand joining context, so `A:init` / `I:init` / `O:init` need no trailing ZWJ.
#[test]
fn test_init_then_nirugu_gets_no_trailing_zwj() {
    let shaper = shaper();
    for (unit, expected) in [
        (WrittenUnit::A, "\u{1820}\u{180B}\u{180A}"),
        (WrittenUnit::I, "\u{1822}\u{180B}\u{180A}"),
        (WrittenUnit::O, "\u{1824}\u{180B}\u{180A}"),
    ] {
        let records = [
            rec(unit, UnitPosition::Init),
            rec(WrittenUnit::Nirugu, UnitPosition::Control),
        ];
        let result = positioned(&shaper, &records).unwrap();
        assert_eq!(
            result,
            plain(&shaper, &[unit, WrittenUnit::Nirugu]),
            "{unit}"
        );
        assert!(
            !result.contains(ZWJ),
            "{unit}: {result:?} must not contain U+200D"
        );
        assert_eq!(result, expected, "{unit}");
    }
}

/// With a nirugu on the *left* (`[Nirugu:control, X:init]`), `init` cannot join leftward into
/// the nirugu, so an implicit `Zwnj` separates them and `A:init` / `I:init` / `O:init` still
/// receive their lone-`init` trailing `Zwj` before canonical control reduction:
/// - `A:init`: neither control is redundant (`\u{180A}\u{200C}\u{1820}\u{180B}\u{200D}`);
/// - `I:init`: `I:init ≡ I:medi` drops the `Zwnj`, keeping the `Zwj` (`\u{180A}\u{1822}\u{180D}\u{200D}`);
/// - `O:init`: `O:init ≡ O:medi ≡ O:fina` drops both controls (`\u{180A}\u{1823}\u{180B}`).
#[test]
fn test_nirugu_then_a_i_o_init_synthesizes_zwnj_and_lone_init_zwj() {
    let shaper = shaper();
    for (unit, expected) in [
        (WrittenUnit::A, "\u{180A}\u{200C}\u{1820}\u{180B}\u{200D}"),
        (WrittenUnit::I, "\u{180A}\u{1822}\u{180D}\u{200D}"),
        (WrittenUnit::O, "\u{180A}\u{1823}\u{180B}"),
    ] {
        let records = [
            rec(WrittenUnit::Nirugu, UnitPosition::Control),
            rec(unit, UnitPosition::Init),
        ];
        let result = positioned(&shaper, &records).unwrap();
        assert_eq!(
            result,
            plain(
                &shaper,
                &[
                    WrittenUnit::Nirugu,
                    WrittenUnit::Zwnj,
                    unit,
                    WrittenUnit::Zwj,
                ]
            ),
            "{unit}"
        );
        assert_eq!(result, expected, "{unit}");
    }
}

/// Every lone `init` record must read back as `init`. Joined on the right, a one-unit chain is
/// `init`. Bare, it is `isol` — which is still the `init` record wherever the inventory has no
/// separate `isol` for the letter and borrows the initial unit (every consonant). So the trailing
/// ZWJ belongs to exactly the letters whose bare spelling is another record: `A` and `I`, which
/// the inventory also carries at `isol`, and `O`, which has no bare spelling of its own.
#[test]
fn test_every_singleton_init_reads_back_as_init() {
    let shaper = shaper();
    let inventory = shaper.positioned_written_units().unwrap();
    let mut joined = Vec::new();
    let mut accepted = 0;
    for unit in WrittenUnit::ALL {
        let result = match positioned(&shaper, &[rec(unit, UnitPosition::Init)]) {
            Ok(result) => result,
            Err(
                Error::UnsupportedPositionedUnit { .. }
                | Error::ControlRequiresControlPosition { .. }
                | Error::ExplicitZwj
                | Error::ExplicitZwnj,
            ) => continue,
            Err(other) => panic!("{unit}: {other}"),
        };
        accepted += 1;
        let shape = shaper.shape(&result).unwrap();
        if shape == [unit, WrittenUnit::Zwj] {
            joined.push(unit);
        } else {
            let expected: &[WrittenUnit] = match unit {
                WrittenUnit::Cr => &[WrittenUnit::O, WrittenUnit::O],
                WrittenUnit::B => &[WrittenUnit::U],
                WrittenUnit::G => &[WrittenUnit::I],
                WrittenUnit::Zr => &[WrittenUnit::Hr],
                _ => std::slice::from_ref(&unit),
            };
            assert_eq!(shape, expected, "{unit}: {result:?}");
            assert!(
                !inventory.contains(&(unit, Position::Isol)),
                "{unit}: bare {result:?} reads back as {unit}:isol, not {unit}:init"
            );
        }
    }
    joined.sort_by_key(|unit| unit.as_str());
    assert_eq!(
        accepted, 29,
        "the HUD inventory has 29 init units (including Hr:init)"
    );
    assert_eq!(joined, [WrittenUnit::A, WrittenUnit::I, WrittenUnit::O]);
}

#[test]
fn test_empty_sequence_returns_empty_string() {
    let shaper = shaper();
    assert_eq!(positioned(&shaper, &[]).unwrap(), "");
}

#[test]
fn test_complete_compound_needs_no_implicit_zwj() {
    let shaper = shaper();
    let records = [
        rec(WrittenUnit::B, UnitPosition::Init),
        rec(WrittenUnit::O, UnitPosition::Medi),
        rec(WrittenUnit::G, UnitPosition::Fina),
    ];
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        plain(&shaper, &[WrittenUnit::B, WrittenUnit::O, WrittenUnit::G])
    );
}

#[test]
fn test_medi_started_compound_gets_a_leading_zwj() {
    let shaper = shaper();
    let records = [
        rec(WrittenUnit::B, UnitPosition::Medi),
        rec(WrittenUnit::O, UnitPosition::Medi),
        rec(WrittenUnit::G, UnitPosition::Fina),
    ];
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        plain(
            &shaper,
            &[
                WrittenUnit::Zwj,
                WrittenUnit::B,
                WrittenUnit::O,
                WrittenUnit::G
            ]
        )
    );
}

#[test]
fn test_mvs_splits_letter_position_chains_without_joining() {
    let shaper = shaper();
    for (records, units) in [
        (
            vec![
                rec(WrittenUnit::T, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Medi),
                rec(WrittenUnit::L, UnitPosition::Fina),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::I, UnitPosition::Isol),
            ],
            vec![
                WrittenUnit::T,
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Mvs,
                WrittenUnit::I,
            ],
        ),
        (
            vec![
                rec(WrittenUnit::T, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Medi),
                rec(WrittenUnit::L, UnitPosition::Fina),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::D, UnitPosition::Init),
                rec(WrittenUnit::U, UnitPosition::Fina),
            ],
            vec![
                WrittenUnit::T,
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Mvs,
                WrittenUnit::D,
                WrittenUnit::U,
            ],
        ),
    ] {
        assert_eq!(
            positioned(&shaper, &records).unwrap(),
            plain(&shaper, &units)
        );
    }
}

#[test]
fn test_controls_require_control_position_and_letters_reject_it() {
    let shaper = shaper();
    let error = positioned(&shaper, &[rec(WrittenUnit::Mvs, UnitPosition::Isol)]).unwrap_err();
    assert_eq!(
        error,
        Error::ControlRequiresControlPosition {
            index: 0,
            unit: WrittenUnit::Mvs
        }
    );
    assert!(error.to_string().contains("requires position 'control'"));
    let error = positioned(&shaper, &[rec(WrittenUnit::B, UnitPosition::Control)]).unwrap_err();
    assert_eq!(
        error,
        Error::UnsupportedPositionedUnit {
            index: 0,
            unit: WrittenUnit::B,
            position: UnitPosition::Control
        }
    );
    assert!(error.to_string().contains("unsupported positioned"));
}

#[test]
fn test_rejects_unknown_unit_position_pair() {
    let shaper = shaper();
    // Isolated FA borrows `F:init`: `F:isol` is not in the HUD inventory.
    let error = positioned(&shaper, &[rec(WrittenUnit::F, UnitPosition::Isol)]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "unsupported positioned written unit 'F:isol'"
    );
}

#[test]
fn test_explicit_nirugu_controls_make_a_medi_position_valid() {
    let shaper = shaper();
    let records = [
        rec(WrittenUnit::Nirugu, UnitPosition::Control),
        rec(WrittenUnit::O, UnitPosition::Medi),
        rec(WrittenUnit::Nirugu, UnitPosition::Control),
    ];
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        plain(
            &shaper,
            &[WrittenUnit::Nirugu, WrittenUnit::O, WrittenUnit::Nirugu]
        )
    );
}

#[test]
fn test_one_sided_joiners_and_repeated_controls() {
    let shaper = shaper();
    let cases: Vec<(Vec<PositionedWrittenUnit>, Vec<WrittenUnit>)> = vec![
        (
            vec![
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::U, UnitPosition::Fina),
            ],
            vec![WrittenUnit::Nirugu, WrittenUnit::U],
        ),
        (
            vec![
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            vec![WrittenUnit::A, WrittenUnit::Nirugu],
        ),
        (
            vec![
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::U, UnitPosition::Fina),
            ],
            vec![WrittenUnit::Nirugu, WrittenUnit::Nirugu, WrittenUnit::U],
        ),
    ];
    for (records, units) in &cases {
        assert_eq!(
            positioned(&shaper, records).unwrap(),
            plain(&shaper, units),
            "{units:?}"
        );
    }
}

#[test]
fn test_long_chains_stay_iterative_and_invalid_ones_fail_closed() {
    let shaper = shaper();
    let mut mvs_medi_chain = vec![rec(WrittenUnit::Mvs, UnitPosition::Control)];
    mvs_medi_chain.extend(vec![rec(WrittenUnit::A, UnitPosition::Medi); 998]);
    mvs_medi_chain.push(rec(WrittenUnit::A, UnitPosition::Fina));
    let mut expected_mvs_units = vec![WrittenUnit::Mvs, WrittenUnit::Zwj];
    expected_mvs_units.extend(vec![WrittenUnit::A; 999]);
    assert_eq!(
        positioned(&shaper, &mvs_medi_chain).unwrap(),
        plain(&shaper, &expected_mvs_units)
    );

    let mut invalid = vec![rec(WrittenUnit::A, UnitPosition::Init)];
    invalid.extend(vec![rec(WrittenUnit::A, UnitPosition::Medi); 998]);
    invalid.push(rec(WrittenUnit::A, UnitPosition::Fina));
    invalid.push(rec(WrittenUnit::Mvs, UnitPosition::Control));
    let error = positioned(&shaper, &invalid).unwrap_err();
    assert_eq!(error, Error::ChainPositionMismatch);
    assert!(error
        .to_string()
        .contains("no canonical MNG encoding in the supplied context"));

    let mut nirugu_chain = vec![rec(WrittenUnit::Nirugu, UnitPosition::Control)];
    nirugu_chain.push(rec(WrittenUnit::A, UnitPosition::Init));
    nirugu_chain.extend(vec![rec(WrittenUnit::A, UnitPosition::Medi); 997]);
    nirugu_chain.push(rec(WrittenUnit::A, UnitPosition::Fina));
    let mut expected_units = vec![WrittenUnit::Nirugu, WrittenUnit::Zwnj];
    expected_units.extend(vec![WrittenUnit::A; 999]);
    assert_eq!(
        positioned(&shaper, &nirugu_chain).unwrap(),
        plain(&shaper, &expected_units)
    );
}

#[test]
fn test_long_control_sequence_stays_iterative() {
    let shaper = shaper();
    let mut nirugus = vec![rec(WrittenUnit::Nirugu, UnitPosition::Control); 1000];
    nirugus.push(rec(WrittenUnit::U, UnitPosition::Fina));
    let mut units = vec![WrittenUnit::Nirugu; 1000];
    units.push(WrittenUnit::U);
    assert_eq!(
        positioned(&shaper, &nirugus).unwrap(),
        plain(&shaper, &units)
    );

    let mut repeated_mvs = vec![rec(WrittenUnit::Mvs, UnitPosition::Control); 1000];
    repeated_mvs.push(rec(WrittenUnit::F, UnitPosition::Init));
    assert_eq!(
        positioned(&shaper, &repeated_mvs).unwrap_err(),
        Error::ChainPositionMismatch
    );
}

#[test]
fn test_record_limit_fails_closed() {
    let shaper = shaper();
    let records = vec![rec(WrittenUnit::Mvs, UnitPosition::Control); 1025];
    let error = positioned(&shaper, &records).unwrap_err();
    assert_eq!(error, Error::TooManyRecords { max: 1024 });
    assert!(error.to_string().contains("at most 1024 records"));
}

#[test]
fn test_singleton_medi_and_fina_insert_zwj_by_position() {
    // The implicit joiners are inserted by position, then folded exactly as
    // `normalize_written_units` folds an explicit `Zwj`: `N:medi` keeps both (`N:init` and
    // `N:fina` are different shapes), `O:medi` keeps only the trailing one (`O:init` is the
    // medial form), and a lone `U:fina` is the isolated `U`.
    let shaper = shaper();
    let cases: [(WrittenUnit, UnitPosition, &[WrittenUnit], usize); 3] = [
        (
            WrittenUnit::N,
            UnitPosition::Medi,
            &[WrittenUnit::Zwj, WrittenUnit::N, WrittenUnit::Zwj],
            2,
        ),
        (
            WrittenUnit::O,
            UnitPosition::Medi,
            &[WrittenUnit::Zwj, WrittenUnit::O, WrittenUnit::Zwj],
            1,
        ),
        (
            WrittenUnit::U,
            UnitPosition::Fina,
            &[WrittenUnit::Zwj, WrittenUnit::U],
            0,
        ),
    ];
    for (unit, position, units, zwj_count) in cases {
        let result = positioned(&shaper, &[rec(unit, position)]).unwrap();
        assert_eq!(result, plain(&shaper, units), "{unit}:{position}");
        assert_eq!(result.matches(ZWJ).count(), zwj_count);
    }
}

#[test]
fn test_encodes_a_valid_positioned_sequence() {
    let shaper = shaper();
    let records = [
        rec(WrittenUnit::B, UnitPosition::Init),
        rec(WrittenUnit::Aa, UnitPosition::Fina),
    ];
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        plain(&shaper, &[WrittenUnit::B, WrittenUnit::Aa])
    );
}

#[test]
fn test_synthesizes_zwnj_across_sub_chain_boundaries() {
    let shaper = shaper();
    // Issue #68 Example 1: [A:init, A:medi, L:fina] + [M:init, A:fina] -> ᠠ᠋ᠠᠯ‌ᠮᠠ᠌
    let records = [
        rec(WrittenUnit::A, UnitPosition::Init),
        rec(WrittenUnit::A, UnitPosition::Medi),
        rec(WrittenUnit::L, UnitPosition::Fina),
        rec(WrittenUnit::M, UnitPosition::Init),
        rec(WrittenUnit::A, UnitPosition::Fina),
    ];
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        "\u{1820}\u{180B}\u{1820}\u{182F}\u{200C}\u{182E}\u{1820}\u{180C}"
    );
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        plain(
            &shaper,
            &[
                WrittenUnit::A,
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Zwnj,
                WrittenUnit::M,
                WrittenUnit::A,
            ]
        )
    );

    // Issue #68 Example 2: lone consonant [B:init] + [A:init, A:fina] (from ᠪ‌ᠠ, where lone B -> U)
    let records = [
        rec(WrittenUnit::B, UnitPosition::Init),
        rec(WrittenUnit::A, UnitPosition::Init),
        rec(WrittenUnit::A, UnitPosition::Fina),
    ];
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        shaper.normalize("\u{182A}\u{200C}\u{1820}").unwrap()
    );
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        "\u{1824}\u{180B}\u{200C}\u{1820}\u{180B}\u{1820}\u{180C}"
    );
    assert_eq!(
        positioned(&shaper, &records).unwrap(),
        plain(
            &shaper,
            &[
                WrittenUnit::B,
                WrittenUnit::Zwnj,
                WrittenUnit::A,
                WrittenUnit::A,
            ]
        )
    );
}

#[test]
fn test_sub_chain_zwnj_drops_when_redundant_and_pads_open_edges() {
    let shaper = shaper();
    let cases: &[(&[PositionedWrittenUnit], &[WrittenUnit], &str)] = &[
        // Redundant synthesized ZWNJ is omitted by canonical control reduction.
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::O, UnitPosition::Fina),
                rec(WrittenUnit::O, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::O,
                WrittenUnit::O,
                WrittenUnit::A,
            ],
            "\u{1820}\u{180B}\u{1823}\u{1823}\u{1820}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::N, UnitPosition::Init),
                rec(WrittenUnit::B, UnitPosition::Init),
                rec(WrittenUnit::Aa, UnitPosition::Fina),
            ],
            &[WrittenUnit::N, WrittenUnit::B, WrittenUnit::Aa],
            "\u{1828}\u{182A}\u{1820}\u{180B}",
        ),
        // Lone A:init / O:init sub-chains still get their trailing ZWJ before a sub-chain break.
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::M, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::Zwj,
                WrittenUnit::Zwnj,
                WrittenUnit::M,
                WrittenUnit::A,
            ],
            "\u{1820}\u{180B}\u{200D}\u{200C}\u{182E}\u{1820}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::O, UnitPosition::Init),
                rec(WrittenUnit::M, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::O,
                WrittenUnit::Zwj,
                WrittenUnit::Zwnj,
                WrittenUnit::M,
                WrittenUnit::A,
            ],
            "\u{1824}\u{180B}\u{200D}\u{200C}\u{182E}\u{1820}\u{180C}",
        ),
        // Open medi edges on sub-chains get ZWJ alongside the synthesized ZWNJ.
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::L, UnitPosition::Medi),
                rec(WrittenUnit::M, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Zwj,
                WrittenUnit::Zwnj,
                WrittenUnit::M,
                WrittenUnit::A,
            ],
            "\u{1820}\u{180B}\u{182F}\u{200D}\u{200C}\u{182E}\u{1820}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::L, UnitPosition::Fina),
                rec(WrittenUnit::N, UnitPosition::Medi),
                rec(WrittenUnit::A, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Zwnj,
                WrittenUnit::Zwj,
                WrittenUnit::N,
                WrittenUnit::A,
            ],
            "\u{1820}\u{180B}\u{182F}\u{200C}\u{200D}\u{1828}\u{180B}\u{1820}\u{180C}",
        ),
        // Adjacent isol sub-chains.
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Isol),
                rec(WrittenUnit::A, UnitPosition::Isol),
            ],
            &[WrittenUnit::A, WrittenUnit::Zwnj, WrittenUnit::A],
            "\u{1820}\u{180B}\u{200C}\u{1820}\u{180B}",
        ),
    ];
    for &(records, units, expected) in cases {
        let actual = positioned(&shaper, records).unwrap();
        assert_eq!(actual, plain(&shaper, units), "{records:?}");
        assert_eq!(actual, expected, "{records:?}");
    }
}

#[test]
fn test_aa_isol_synthesizes_leading_mvs() {
    let shaper = shaper();
    let cases: &[(&[PositionedWrittenUnit], &[WrittenUnit], &str)] = &[
        (
            &[rec(WrittenUnit::Aa, UnitPosition::Isol)],
            &[WrittenUnit::Mvs, WrittenUnit::Aa],
            "\u{180E}\u{1820}",
        ),
        (
            &[
                rec(WrittenUnit::S, UnitPosition::Init),
                rec(WrittenUnit::I, UnitPosition::Medi),
                rec(WrittenUnit::N, UnitPosition::Fina),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            &[
                WrittenUnit::S,
                WrittenUnit::I,
                WrittenUnit::N,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
            ],
            "\u{1830}\u{1822}\u{180D}\u{1828}\u{180B}\u{180E}\u{1820}",
        ),
        (
            &[
                rec(WrittenUnit::Ch, UnitPosition::Init),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            &[WrittenUnit::Ch, WrittenUnit::Mvs, WrittenUnit::Aa],
            "\u{1834}\u{180E}\u{1820}",
        ),
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Medi),
                rec(WrittenUnit::J, UnitPosition::Fina),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::A,
                WrittenUnit::J,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
            ],
            "\u{1820}\u{180B}\u{1820}\u{1835}\u{180E}\u{1820}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Medi),
                rec(WrittenUnit::W, UnitPosition::Fina),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::A,
                WrittenUnit::W,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
            ],
            "\u{1820}\u{180B}\u{1820}\u{1838}\u{180E}\u{1820}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::L, UnitPosition::Medi),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Zwj,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
            ],
            "\u{1820}\u{180B}\u{182F}\u{200D}\u{180E}\u{1820}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Mvs, WrittenUnit::Aa],
            "\u{180A}\u{180E}\u{1820}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Fina),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Aa],
            "\u{180A}\u{1820}\u{180B}",
        ),
        (
            &[
                rec(WrittenUnit::Aa, UnitPosition::Isol),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
            ],
            "\u{180E}\u{1820}\u{180E}\u{1820}",
        ),
        (
            &[
                rec(WrittenUnit::Aa, UnitPosition::Isol),
                rec(WrittenUnit::B, UnitPosition::Init),
                rec(WrittenUnit::Aa, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
                WrittenUnit::Zwnj,
                WrittenUnit::B,
                WrittenUnit::Aa,
            ],
            "\u{180E}\u{1820}\u{200C}\u{182A}\u{1820}\u{180B}",
        ),
        (
            &[
                rec(WrittenUnit::S, UnitPosition::Init),
                rec(WrittenUnit::I, UnitPosition::Medi),
                rec(WrittenUnit::N, UnitPosition::Fina),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::I, UnitPosition::Init),
                rec(WrittenUnit::I, UnitPosition::Medi),
                rec(WrittenUnit::A, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::S,
                WrittenUnit::I,
                WrittenUnit::N,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
                WrittenUnit::Mvs,
                WrittenUnit::I,
                WrittenUnit::I,
                WrittenUnit::A,
            ],
            "\u{1830}\u{1822}\u{180D}\u{1828}\u{180B}\u{180E}\u{1820}\u{180E}\u{1822}\u{180B}\u{1822}\u{180D}\u{1820}\u{180C}",
        ),
    ];
    for &(records, units, expected) in cases {
        let actual = positioned(&shaper, records).unwrap();
        assert_eq!(actual, plain(&shaper, units), "{records:?}");
        assert_eq!(actual, expected, "{records:?}");
    }

    for unit in [
        WrittenUnit::A,
        WrittenUnit::I,
        WrittenUnit::Ix,
        WrittenUnit::U,
        WrittenUnit::Ux,
    ] {
        let actual = positioned(&shaper, &[rec(unit, UnitPosition::Isol)]).unwrap();
        assert!(!actual.contains('\u{180E}'), "{unit}: {actual:?}");
    }
}

#[test]
fn test_rejects_invalid_and_redundant_explicit_mvs() {
    let shaper = shaper();
    for (records, index) in [
        (
            vec![
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            0,
        ),
        (
            vec![
                rec(WrittenUnit::T, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Medi),
                rec(WrittenUnit::L, UnitPosition::Fina),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            3,
        ),
        (
            vec![
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            1,
        ),
    ] {
        let error = positioned(&shaper, &records).unwrap_err();
        assert_eq!(error, Error::RedundantChachlagMvs { index }, "{records:?}");
        assert_eq!(
            error.to_string(),
            format!("positioned_units[{index}] has redundant 'Mvs' before 'Aa:isol'")
        );
    }

    for records in [
        vec![rec(WrittenUnit::Mvs, UnitPosition::Control)],
        vec![
            rec(WrittenUnit::B, UnitPosition::Init),
            rec(WrittenUnit::Aa, UnitPosition::Fina),
            rec(WrittenUnit::Mvs, UnitPosition::Control),
        ],
        vec![
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::Nirugu, UnitPosition::Control),
            rec(WrittenUnit::Mvs, UnitPosition::Control),
        ],
        vec![
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::Mvs, UnitPosition::Control),
        ],
        vec![
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::I, UnitPosition::Isol),
        ],
    ] {
        let error = positioned(&shaper, &records).unwrap_err();
        assert_eq!(error, Error::ChainPositionMismatch, "{records:?}");
    }
}

#[test]
fn test_explicit_mvs_before_medi_fina_and_nirugu() {
    type MvsCase<'a> = (
        &'a [PositionedWrittenUnit],
        &'a [WrittenUnit],
        &'a [WrittenUnit],
        &'a str,
    );
    let shaper = shaper();
    let cases: &[MvsCase<'_>] = &[
        // `[Mvs:control, Aa:fina]` inserts implicit leading Zwj, which drops as redundant (`Aa:fina ≡ Aa:isol`).
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Fina),
            ],
            &[WrittenUnit::Mvs, WrittenUnit::Zwj, WrittenUnit::Aa],
            &[WrittenUnit::Mvs, WrittenUnit::Aa],
            "\u{180E}\u{1820}",
        ),
        (
            &[
                rec(WrittenUnit::T, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Medi),
                rec(WrittenUnit::L, UnitPosition::Fina),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::T,
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Mvs,
                WrittenUnit::Zwj,
                WrittenUnit::Aa,
            ],
            &[
                WrittenUnit::T,
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
            ],
            "\u{1832}\u{1820}\u{182F}\u{180E}\u{1820}",
        ),
        // `A:fina` and `N:fina` after MVS keep their leading Zwj (`A:fina ≠ A:isol`, `N:fina ≠ N:isol`).
        (
            &[
                rec(WrittenUnit::T, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Medi),
                rec(WrittenUnit::L, UnitPosition::Fina),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::T,
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Mvs,
                WrittenUnit::Zwj,
                WrittenUnit::A,
            ],
            &[
                WrittenUnit::T,
                WrittenUnit::A,
                WrittenUnit::L,
                WrittenUnit::Mvs,
                WrittenUnit::Zwj,
                WrittenUnit::A,
            ],
            "\u{1832}\u{1820}\u{182F}\u{180E}\u{200D}\u{1820}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Isol),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::N, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::Mvs,
                WrittenUnit::Zwj,
                WrittenUnit::N,
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::Aa,
                WrittenUnit::Mvs,
                WrittenUnit::Zwj,
                WrittenUnit::N,
            ],
            "\u{1820}\u{180B}\u{180E}\u{200D}\u{1828}\u{180B}",
        ),
        // `N:medi` keeps both Zwjs; `B:medi, O:medi, G:fina` drops its redundant leading Zwj (`B:medi ≡ B:init`).
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::N, UnitPosition::Medi),
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Zwj,
                WrittenUnit::N,
                WrittenUnit::Zwj,
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Zwj,
                WrittenUnit::N,
                WrittenUnit::Zwj,
            ],
            "\u{180E}\u{200D}\u{1828}\u{180B}\u{200D}",
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::B, UnitPosition::Medi),
                rec(WrittenUnit::O, UnitPosition::Medi),
                rec(WrittenUnit::G, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Zwj,
                WrittenUnit::B,
                WrittenUnit::O,
                WrittenUnit::G,
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::B,
                WrittenUnit::O,
                WrittenUnit::I,
                WrittenUnit::Aa,
            ],
            "\u{180E}\u{182A}\u{1823}\u{182D}\u{180C}",
        ),
        // `Mvs:control` followed by `Nirugu:control` (alone or followed by letters).
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::U, UnitPosition::Fina),
            ],
            &[WrittenUnit::Mvs, WrittenUnit::Nirugu, WrittenUnit::U],
            &[WrittenUnit::Mvs, WrittenUnit::Nirugu, WrittenUnit::U],
            "\u{180E}\u{180A}\u{1823}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Isol),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::Mvs,
                WrittenUnit::Nirugu,
                WrittenUnit::Aa,
            ],
            &[
                WrittenUnit::A,
                WrittenUnit::Aa,
                WrittenUnit::Mvs,
                WrittenUnit::Nirugu,
                WrittenUnit::Aa,
            ],
            "\u{1820}\u{180B}\u{180E}\u{180A}\u{1820}\u{180B}",
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[WrittenUnit::Mvs, WrittenUnit::Nirugu],
            &[WrittenUnit::Mvs, WrittenUnit::Nirugu],
            "\u{180E}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Init),
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::A,
                WrittenUnit::Zwj,
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::A,
                WrittenUnit::Zwj,
            ],
            "\u{180E}\u{180A}\u{200C}\u{1820}\u{180B}\u{200D}",
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Nirugu,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Nirugu,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
            ],
            "\u{180E}\u{180A}\u{180E}\u{1820}",
        ),
    ];

    for &(records, plain_units, expected_canonical, expected_text) in cases {
        let canonical = shaper.canonical_positioned_units(records).unwrap();
        assert_eq!(canonical, expected_canonical, "canonical {records:?}");
        assert_eq!(
            canonical,
            shaper.canonical_units(plain_units),
            "canonical_units parity {records:?}"
        );
        let actual = positioned(&shaper, records).unwrap();
        assert_eq!(
            actual,
            plain(&shaper, plain_units),
            "plain parity {records:?}"
        );
        assert_eq!(actual, expected_text, "text {records:?}");
        assert_eq!(
            shaper.shape(&actual).unwrap(),
            canonical,
            "round-trip {records:?}"
        );
        assert_eq!(
            shaper.normalize(&actual).unwrap(),
            actual,
            "idempotence {records:?}"
        );
    }

    // Exhaustive sweep: every `(unit, position)` in the HUD inventory succeeds after `Mvs:control`
    // (except `Aa:isol`, which is rejected with `RedundantChachlagMvs`) and after
    // `[Mvs:control, Nirugu:control]` (including `Aa:isol`), with exact `canonical_positioned_units`
    // / `normalize_written_units` / `shape` parity.
    for (unit, pos) in shaper.positioned_written_units().unwrap() {
        let up = match pos {
            Position::Isol => UnitPosition::Isol,
            Position::Init => UnitPosition::Init,
            Position::Medi => UnitPosition::Medi,
            Position::Fina => UnitPosition::Fina,
        };
        if !(unit == WrittenUnit::Aa && pos == Position::Isol) {
            for records in [
                vec![rec(WrittenUnit::Mvs, UnitPosition::Control), rec(unit, up)],
                vec![
                    rec(WrittenUnit::A, UnitPosition::Isol),
                    rec(WrittenUnit::Mvs, UnitPosition::Control),
                    rec(unit, up),
                ],
            ] {
                let canonical = shaper.canonical_positioned_units(&records).unwrap();
                let normalized = positioned(&shaper, &records).unwrap();
                assert_eq!(shaper.shape(&normalized).unwrap(), canonical, "{records:?}");
                assert_eq!(plain(&shaper, &canonical), normalized, "{records:?}");
            }
        }
        let nirugu_records = [
            rec(WrittenUnit::Mvs, UnitPosition::Control),
            rec(WrittenUnit::Nirugu, UnitPosition::Control),
            rec(unit, up),
        ];
        let canonical = shaper.canonical_positioned_units(&nirugu_records).unwrap();
        let normalized = positioned(&shaper, &nirugu_records).unwrap();
        assert_eq!(
            shaper.shape(&normalized).unwrap(),
            canonical,
            "{nirugu_records:?}"
        );
        assert_eq!(plain(&shaper, &canonical), normalized, "{nirugu_records:?}");
    }
}

#[test]
fn test_synthesizes_zwnj_across_nirugu_boundaries() {
    let shaper = shaper();
    let cases: &[(&[PositionedWrittenUnit], &[WrittenUnit], &str)] = &[
        // Nirugu followed by `isol`: ZWNJ prevents silent mutation to `fina`.
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Isol),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Zwnj, WrittenUnit::A],
            "\u{180A}\u{200C}\u{1820}\u{180B}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Ix, UnitPosition::Isol),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Zwnj, WrittenUnit::Ix],
            "\u{180A}\u{200C}\u{1822}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Ux, UnitPosition::Isol),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Zwnj, WrittenUnit::Ux],
            "\u{180A}\u{200C}\u{1824}\u{180C}",
        ),
        // `I:isol` and `U:isol` have `isol ≡ fina`, so canonical control reduction drops ZWNJ.
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::I, UnitPosition::Isol),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Zwnj, WrittenUnit::I],
            "\u{180A}\u{1822}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::U, UnitPosition::Isol),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Zwnj, WrittenUnit::U],
            "\u{180A}\u{1823}\u{180C}",
        ),
        // `isol` followed by Nirugu: ZWNJ prevents silent mutation to `init` (including chachlag `Aa:isol`).
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Isol),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[WrittenUnit::A, WrittenUnit::Zwnj, WrittenUnit::Nirugu],
            "\u{1820}\u{180B}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::I, UnitPosition::Isol),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[WrittenUnit::I, WrittenUnit::Zwnj, WrittenUnit::Nirugu],
            "\u{1822}\u{180B}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Ix, UnitPosition::Isol),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[WrittenUnit::Ix, WrittenUnit::Zwnj, WrittenUnit::Nirugu],
            "\u{1822}\u{180C}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::U, UnitPosition::Isol),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[WrittenUnit::U, WrittenUnit::Zwnj, WrittenUnit::Nirugu],
            "\u{1824}\u{180B}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Ux, UnitPosition::Isol),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[WrittenUnit::Ux, WrittenUnit::Zwnj, WrittenUnit::Nirugu],
            "\u{1824}\u{180C}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Aa, UnitPosition::Isol),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
                WrittenUnit::Zwnj,
                WrittenUnit::Nirugu,
            ],
            "\u{180E}\u{1820}\u{200C}\u{180A}",
        ),
        // `fina` followed by Nirugu (single-record and multi-record): ZWNJ prevents mutation to `medi`.
        (
            &[
                rec(WrittenUnit::A, UnitPosition::Fina),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Zwj,
                WrittenUnit::A,
                WrittenUnit::Zwnj,
                WrittenUnit::Nirugu,
            ],
            "\u{200D}\u{1820}\u{180C}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::B, UnitPosition::Fina),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Zwj,
                WrittenUnit::B,
                WrittenUnit::Zwnj,
                WrittenUnit::Nirugu,
            ],
            "\u{200D}\u{182A}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::B2, UnitPosition::Fina),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Zwj,
                WrittenUnit::B2,
                WrittenUnit::Zwnj,
                WrittenUnit::Nirugu,
            ],
            "\u{200D}\u{182A}\u{180B}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::T, UnitPosition::Init),
                rec(WrittenUnit::G, UnitPosition::Fina),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::O, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::T,
                WrittenUnit::G,
                WrittenUnit::Zwnj,
                WrittenUnit::Nirugu,
                WrittenUnit::O,
            ],
            "\u{1832}\u{182D}\u{180C}\u{200C}\u{180A}\u{1823}\u{180B}",
        ),
        // Nirugu followed by `init` (single-record, multi-record, and borrowed `Zr:init` / `Cr:init`).
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::B, UnitPosition::Init),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Zwnj, WrittenUnit::B],
            "\u{180A}\u{1823}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::A, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::A,
                WrittenUnit::A,
            ],
            "\u{180A}\u{200C}\u{1820}\u{180B}\u{1820}\u{180C}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Zr, UnitPosition::Init),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Zwnj, WrittenUnit::Zr],
            "\u{180A}\u{200C}\u{1841}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Zr, UnitPosition::Init),
                rec(WrittenUnit::I, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::Zr,
                WrittenUnit::I,
            ],
            "\u{180A}\u{183E}\u{1822}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Cr, UnitPosition::Init),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::Zwnj, WrittenUnit::Cr],
            "\u{180A}\u{1823}\u{1823}\u{180B}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Cr, UnitPosition::Init),
                rec(WrittenUnit::I, UnitPosition::Fina),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::Cr,
                WrittenUnit::I,
            ],
            "\u{180A}\u{1823}\u{1823}\u{1822}",
        ),
        // All four positions of `A` (plus `Zr:init` / `Cr:init` / `Aa:isol`) flanked by Nirugu on both sides.
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Isol),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::A,
                WrittenUnit::Zwnj,
                WrittenUnit::Nirugu,
            ],
            "\u{180A}\u{200C}\u{1820}\u{180B}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Init),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::A,
                WrittenUnit::Nirugu,
            ],
            "\u{180A}\u{200C}\u{1820}\u{180B}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Medi),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[WrittenUnit::Nirugu, WrittenUnit::A, WrittenUnit::Nirugu],
            "\u{180A}\u{1820}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::A, UnitPosition::Fina),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::A,
                WrittenUnit::Zwnj,
                WrittenUnit::Nirugu,
            ],
            "\u{180A}\u{1820}\u{180C}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::Mvs,
                WrittenUnit::Aa,
                WrittenUnit::Zwnj,
                WrittenUnit::Nirugu,
            ],
            "\u{180A}\u{180E}\u{1820}\u{200C}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Zr, UnitPosition::Init),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::Zr,
                WrittenUnit::Nirugu,
            ],
            "\u{180A}\u{183E}\u{180A}",
        ),
        (
            &[
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
                rec(WrittenUnit::Cr, UnitPosition::Init),
                rec(WrittenUnit::Nirugu, UnitPosition::Control),
            ],
            &[
                WrittenUnit::Nirugu,
                WrittenUnit::Zwnj,
                WrittenUnit::Cr,
                WrittenUnit::Nirugu,
            ],
            "\u{180A}\u{1823}\u{1823}\u{180A}",
        ),
    ];
    for &(records, units, expected) in cases {
        let actual = positioned(&shaper, records).unwrap();
        assert_eq!(actual, plain(&shaper, units), "{records:?}");
        assert_eq!(actual, expected, "{records:?}");
    }
}

#[test]
fn test_canonical_positioned_units_public_api() {
    use WrittenUnit::{
        Aa, Cr, Dd, Hx, Mvs, Nirugu, Zwj, Zwnj, A, B, B2, G, H, I, L, M, N, O, R, S, T, U,
    };

    let shaper = shaper();
    assert_eq!(
        shaper.canonical_positioned_units(&[]).unwrap(),
        Vec::<WrittenUnit>::new()
    );

    let cases: &[(&[PositionedWrittenUnit], &[WrittenUnit])] = &[
        // Ordinary chain & chachlag `Aa:isol`
        (
            &[
                rec(B, UnitPosition::Init),
                rec(A, UnitPosition::Medi),
                rec(I, UnitPosition::Medi),
                rec(I, UnitPosition::Medi),
                rec(N, UnitPosition::Fina),
                rec(Aa, UnitPosition::Isol),
            ],
            &[B, A, I, I, N, Mvs, Aa],
        ),
        (&[rec(Aa, UnitPosition::Isol)], &[Mvs, Aa]),
        // Duplicate expansion & chain-tail contractions
        (
            &[
                rec(A, UnitPosition::Init),
                rec(A, UnitPosition::Medi),
                rec(R, UnitPosition::Medi),
                rec(A, UnitPosition::Medi),
                rec(Dd, UnitPosition::Fina),
            ],
            &[A, A, R, A, O, A],
        ),
        (
            &[
                rec(B, UnitPosition::Init),
                rec(A, UnitPosition::Medi),
                rec(H, UnitPosition::Medi),
                rec(S, UnitPosition::Medi),
                rec(A, UnitPosition::Fina),
            ],
            &[B, A, A, A, S, A],
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(A, UnitPosition::Medi),
                rec(R, UnitPosition::Medi),
                rec(Hx, UnitPosition::Medi),
                rec(A, UnitPosition::Medi),
                rec(L, UnitPosition::Fina),
            ],
            &[A, A, R, N, N, A, L],
        ),
        (&[rec(Cr, UnitPosition::Init)], &[O, O]),
        (
            &[
                rec(T, UnitPosition::Init),
                rec(A, UnitPosition::Medi),
                rec(H, UnitPosition::Fina),
                rec(Aa, UnitPosition::Isol),
            ],
            &[T, A, H, Mvs, Aa],
        ),
        (&[rec(A, UnitPosition::Isol)], &[A, Aa]),
        (
            &[rec(A, UnitPosition::Init), rec(Aa, UnitPosition::Fina)],
            &[A, Aa],
        ),
        (
            &[rec(B, UnitPosition::Init), rec(Aa, UnitPosition::Fina)],
            &[B, A, Aa],
        ),
        (
            &[
                rec(B, UnitPosition::Init),
                rec(A, UnitPosition::Medi),
                rec(Aa, UnitPosition::Fina),
            ],
            &[B, A, Aa],
        ),
        (
            &[rec(A, UnitPosition::Init), rec(B2, UnitPosition::Fina)],
            &[A, O, Aa],
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(O, UnitPosition::Medi),
                rec(Aa, UnitPosition::Fina),
            ],
            &[A, O, Aa],
        ),
        (
            &[rec(B, UnitPosition::Init), rec(G, UnitPosition::Fina)],
            &[B, I, Aa],
        ),
        (
            &[
                rec(B, UnitPosition::Init),
                rec(I, UnitPosition::Medi),
                rec(Aa, UnitPosition::Fina),
            ],
            &[B, I, Aa],
        ),
        (
            &[
                rec(Nirugu, UnitPosition::Control),
                rec(B2, UnitPosition::Fina),
            ],
            &[Nirugu, O, Aa],
        ),
        (
            &[
                rec(Nirugu, UnitPosition::Control),
                rec(G, UnitPosition::Fina),
            ],
            &[Nirugu, I, Aa],
        ),
        // Lone Zwj+G / Zwj+B2 expand via E6/E7 and drop the now-redundant leading Zwj
        (&[rec(G, UnitPosition::Fina)], &[I, Aa]),
        (&[rec(B2, UnitPosition::Fina)], &[O, Aa]),
        // Incomplete edges & lone init rules (including cross-unit visual merges B/G/Zr)
        (&[rec(A, UnitPosition::Init)], &[A, Zwj]),
        (&[rec(I, UnitPosition::Init)], &[I, Zwj]),
        (&[rec(I, UnitPosition::Medi)], &[I, Zwj]),
        (&[rec(O, UnitPosition::Init)], &[O, Zwj]),
        (&[rec(B, UnitPosition::Init)], &[U]),
        (&[rec(B, UnitPosition::Medi)], &[U]),
        (&[rec(B, UnitPosition::Fina)], &[Zwj, B]),
        (&[rec(U, UnitPosition::Isol)], &[U]),
        (&[rec(U, UnitPosition::Fina)], &[U]),
        (&[rec(G, UnitPosition::Init)], &[I]),
        (&[rec(G, UnitPosition::Medi)], &[I]),
        (&[rec(I, UnitPosition::Isol)], &[I]),
        (&[rec(I, UnitPosition::Fina)], &[I]),
        (
            &[rec(WrittenUnit::Hr, UnitPosition::Init)],
            &[WrittenUnit::Hr],
        ),
        (
            &[
                rec(WrittenUnit::Hr, UnitPosition::Init),
                rec(A, UnitPosition::Fina),
            ],
            &[WrittenUnit::Hr, A],
        ),
        (
            &[rec(WrittenUnit::Zr, UnitPosition::Init)],
            &[WrittenUnit::Hr],
        ),
        (
            &[
                rec(WrittenUnit::Zr, UnitPosition::Init),
                rec(A, UnitPosition::Fina),
            ],
            &[WrittenUnit::Hr, A],
        ),
        (
            &[rec(WrittenUnit::Hr, UnitPosition::Medi)],
            &[WrittenUnit::Hr],
        ),
        (
            &[rec(WrittenUnit::Hr, UnitPosition::Fina)],
            &[Zwj, WrittenUnit::Hr],
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(WrittenUnit::Hr, UnitPosition::Medi),
            ],
            &[A, WrittenUnit::Hr, Zwj],
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(WrittenUnit::Hr, UnitPosition::Fina),
            ],
            &[A, WrittenUnit::Hr],
        ),
        (&[rec(N, UnitPosition::Medi)], &[Zwj, N, Zwj]),
        (&[rec(O, UnitPosition::Medi)], &[O, Zwj]),
        // Sub-chain & Nirugu boundary ZWNJ synthesis + redundant-control folding
        (
            &[rec(A, UnitPosition::Isol), rec(A, UnitPosition::Isol)],
            &[A, Aa, Zwnj, A, Aa],
        ),
        (
            &[
                rec(A, UnitPosition::Init),
                rec(A, UnitPosition::Medi),
                rec(L, UnitPosition::Fina),
                rec(M, UnitPosition::Init),
                rec(A, UnitPosition::Fina),
            ],
            &[A, A, L, Zwnj, M, A],
        ),
        (
            &[
                rec(N, UnitPosition::Init),
                rec(B, UnitPosition::Init),
                rec(Aa, UnitPosition::Fina),
            ],
            &[N, B, A, Aa],
        ),
        (
            &[
                rec(Nirugu, UnitPosition::Control),
                rec(A, UnitPosition::Isol),
            ],
            &[Nirugu, Zwnj, A, Aa],
        ),
        (
            &[
                rec(Nirugu, UnitPosition::Control),
                rec(I, UnitPosition::Isol),
            ],
            &[Nirugu, I],
        ),
        // Explicit Mvs:control before medi / fina / Nirugu:control
        (
            &[rec(Mvs, UnitPosition::Control), rec(Aa, UnitPosition::Fina)],
            &[Mvs, Aa],
        ),
        (
            &[rec(Mvs, UnitPosition::Control), rec(N, UnitPosition::Medi)],
            &[Mvs, Zwj, N, Zwj],
        ),
        (
            &[
                rec(Mvs, UnitPosition::Control),
                rec(Nirugu, UnitPosition::Control),
                rec(A, UnitPosition::Init),
            ],
            &[Mvs, Nirugu, Zwnj, A, Zwj],
        ),
    ];

    for &(records, expected) in cases {
        let canonical = shaper.canonical_positioned_units(records).unwrap();
        assert_eq!(canonical, expected, "records={records:?}");
        assert_eq!(
            shaper.canonical_units(&canonical),
            canonical,
            "idempotence on {records:?}"
        );
        let text = shaper.normalize_positioned_written_units(records).unwrap();
        assert_eq!(
            shaper.shape(&text).unwrap(),
            canonical,
            "reshape parity on {records:?}"
        );
    }

    // Standalone G:fina / B2:fina expand to [I, Aa] / [O, Aa] in canonical shape, and contract
    // back to [Zwj, G] / [Zwj, B2] (‍ᠭ᠌ / ‍ᠪ᠋) for uniform suffix encoding in normalize.
    assert_eq!(
        shaper
            .normalize_positioned_written_units(&[rec(G, UnitPosition::Fina)])
            .unwrap(),
        "\u{200D}\u{182D}\u{180C}"
    );
    assert_eq!(
        shaper
            .normalize_positioned_written_units(&[rec(B2, UnitPosition::Fina)])
            .unwrap(),
        "\u{200D}\u{182A}\u{180B}"
    );
}

#[test]
fn test_canonical_positioned_units_validation_precedence_matches_normalize() {
    let shaper = shaper();
    let too_many = vec![rec(WrittenUnit::Zwj, UnitPosition::Isol); 1025];

    let error_cases: &[(&[PositionedWrittenUnit], Error)] = &[
        (&too_many, Error::TooManyRecords { max: 1024 }),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Isol),
                rec(WrittenUnit::Zwj, UnitPosition::Isol),
                rec(WrittenUnit::Zwnj, UnitPosition::Control),
            ],
            Error::ExplicitZwj,
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Isol),
                rec(WrittenUnit::Zwnj, UnitPosition::Isol),
                rec(WrittenUnit::Zwj, UnitPosition::Control),
            ],
            Error::ExplicitZwnj,
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Isol),
                rec(WrittenUnit::F, UnitPosition::Isol),
            ],
            Error::ControlRequiresControlPosition {
                index: 0,
                unit: WrittenUnit::Mvs,
            },
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
                rec(WrittenUnit::F, UnitPosition::Isol),
            ],
            Error::UnsupportedPositionedUnit {
                index: 2,
                unit: WrittenUnit::F,
                position: UnitPosition::Isol,
            },
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Aa, UnitPosition::Isol),
            ],
            Error::RedundantChachlagMvs { index: 0 },
        ),
        (
            &[rec(WrittenUnit::Mvs, UnitPosition::Control)],
            Error::ChainPositionMismatch,
        ),
        (
            &[
                rec(WrittenUnit::B, UnitPosition::Init),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
            ],
            Error::ChainPositionMismatch,
        ),
        (
            &[
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::Mvs, UnitPosition::Control),
                rec(WrittenUnit::I, UnitPosition::Isol),
            ],
            Error::ChainPositionMismatch,
        ),
    ];

    for &(records, ref expected) in error_cases {
        assert_eq!(
            shaper.canonical_positioned_units(records).unwrap_err(),
            *expected,
            "records={records:?}"
        );
        assert_eq!(
            shaper
                .normalize_positioned_written_units(records)
                .unwrap_err(),
            *expected,
            "parity on records={records:?}"
        );
    }
}
