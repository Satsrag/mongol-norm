//! Read-only consistency checks keeping `docs/written-units.md` in sync with
//! `WrittenUnit::ALL`, `Shaper::shape()`, `Shaper::shape_raw()`, `Shaper::shape_detailed()`,
//! and `Shaper::normalize()`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use mongol_norm::{Locale, Shaper, WrittenUnit};

const EXPANDED_AWAY: [WrittenUnit; 4] = [
    WrittenUnit::B2,
    WrittenUnit::Cr,
    WrittenUnit::Dd,
    WrittenUnit::Zr,
];

fn read_written_units_doc() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/written-units.md");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}

/// Extract markdown table rows under `heading` up to the next `## ` or `---` separator.
/// Each returned row is the list of trimmed pipe-separated cells.
fn table_rows_under<'a>(doc: &'a str, heading: &str) -> Vec<Vec<&'a str>> {
    let mut in_section = false;
    let mut saw_separator = false;
    let mut rows = Vec::new();
    for line in doc.lines() {
        let trimmed = line.trim();
        if !in_section {
            if trimmed == heading {
                in_section = true;
            }
            continue;
        }
        if trimmed.starts_with("## ") || trimmed == "---" {
            break;
        }
        if !trimmed.starts_with('|') {
            if saw_separator {
                break;
            }
            continue;
        }
        let cells: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if !saw_separator {
            if cells
                .iter()
                .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))
            {
                saw_separator = true;
            }
            continue;
        }
        rows.push(cells);
    }
    assert!(
        in_section,
        "heading not found in docs/written-units.md: {heading}"
    );
    assert!(
        !rows.is_empty(),
        "no table rows parsed under heading: {heading}"
    );
    rows
}

/// Parse the first column `` `WrittenUnit::Foo` / `Foo` `` into a `WrittenUnit`.
fn parse_unit_cell(cell: &str) -> WrittenUnit {
    let parts: Vec<&str> = cell.split('/').map(str::trim).collect();
    assert_eq!(parts.len(), 2, "unexpected unit cell format: {cell:?}");
    let enum_part = parts[0]
        .strip_prefix("`WrittenUnit::")
        .and_then(|s| s.strip_suffix('`'))
        .unwrap_or_else(|| panic!("unexpected enum syntax in cell: {cell:?}"));
    let str_part = parts[1]
        .strip_prefix('`')
        .and_then(|s| s.strip_suffix('`'))
        .unwrap_or_else(|| panic!("unexpected string syntax in cell: {cell:?}"));
    assert_eq!(
        enum_part, str_part,
        "enum name and contract string mismatch in cell: {cell:?}"
    );
    let unit: WrittenUnit = str_part
        .parse()
        .unwrap_or_else(|e| panic!("failed to parse WrittenUnit {str_part:?}: {e}"));
    assert_eq!(unit.as_str(), str_part);
    unit
}

/// Extract backtick-delimited spans from a markdown cell.
fn backtick_spans(cell: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = cell;
    while let Some(start) = rest.find('`') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('`') else {
            panic!("unclosed backtick in cell: {cell:?}");
        };
        out.push(&rest[..end]);
        rest = &rest[end + 1..];
    }
    out
}

#[test]
fn written_unit_partition_matches_doc() {
    let doc = read_written_units_doc();

    let letter_rows = table_rows_under(&doc, "### Complete table of reachable letter units (34)");
    let control_rows = table_rows_under(
        &doc,
        "## Reachable structural control units in `Shaper::shape()` (4)",
    );
    let expanded_rows =
        table_rows_under(&doc, "## Units that never appear in `Shaper::shape()` (4)");

    let letters: Vec<WrittenUnit> = letter_rows.iter().map(|r| parse_unit_cell(r[0])).collect();
    let controls: Vec<WrittenUnit> = control_rows.iter().map(|r| parse_unit_cell(r[0])).collect();
    let expanded: Vec<WrittenUnit> = expanded_rows
        .iter()
        .map(|r| parse_unit_cell(r[0]))
        .collect();

    assert_eq!(WrittenUnit::ALL.len(), 42);
    assert_eq!(letters.len(), 34);
    assert_eq!(controls.len(), 4);
    assert_eq!(expanded.len(), 4);

    // Every table is strictly sorted without duplicates.
    let letter_set: BTreeSet<WrittenUnit> = letters.iter().copied().collect();
    let control_set: BTreeSet<WrittenUnit> = controls.iter().copied().collect();
    let expanded_set: BTreeSet<WrittenUnit> = expanded.iter().copied().collect();
    assert_eq!(letter_set.len(), letters.len());
    assert_eq!(control_set.len(), controls.len());
    assert_eq!(expanded_set.len(), expanded.len());

    // Exact match against `WrittenUnit::is_structural()` and `EXPANDED_AWAY`.
    let expected_controls: BTreeSet<WrittenUnit> = WrittenUnit::ALL
        .iter()
        .copied()
        .filter(|u| u.is_structural())
        .collect();
    assert_eq!(control_set, expected_controls);

    let expected_expanded: BTreeSet<WrittenUnit> = EXPANDED_AWAY.iter().copied().collect();
    assert_eq!(expanded_set, expected_expanded);

    // Disjoint union equals `WrittenUnit::ALL`.
    assert!(letter_set.is_disjoint(&control_set));
    assert!(letter_set.is_disjoint(&expanded_set));
    assert!(control_set.is_disjoint(&expanded_set));

    let mut union = BTreeSet::new();
    union.extend(&letter_set);
    union.extend(&control_set);
    union.extend(&expanded_set);
    let all_set: BTreeSet<WrittenUnit> = WrittenUnit::ALL.iter().copied().collect();
    assert_eq!(union, all_set);
}

#[test]
fn reachable_table_examples_match_shaper_output() {
    let shaper = Shaper::new(Locale::Mng);
    let doc = read_written_units_doc();

    let letter_rows = table_rows_under(&doc, "### Complete table of reachable letter units (34)");
    let control_rows = table_rows_under(
        &doc,
        "## Reachable structural control units in `Shaper::shape()` (4)",
    );

    for row in letter_rows.into_iter().chain(control_rows) {
        let unit = parse_unit_cell(row[0]);
        let example_cell = row[4];
        let mut saw_unit = false;
        let mut example_count = 0usize;
        for entry in example_cell.split(';') {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            let (lhs, rhs) = entry
                .split_once('→')
                .unwrap_or_else(|| panic!("expected `→` in example {entry:?} for {unit:?}"));
            let input = backtick_spans(lhs)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("missing input span in {entry:?}"));
            let expected_str = backtick_spans(rhs)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("missing expected shape span in {entry:?}"));

            let actual = shaper
                .shape(input)
                .unwrap_or_else(|e| panic!("shape failed on {input:?} ({unit:?}): {e}"));
            let actual_str = shaper.shape_str(input).unwrap();
            assert_eq!(
                actual_str, expected_str,
                "example mismatch for {unit:?} on {input:?}"
            );

            // `shape_detailed` must align 1:1 with `shape`.
            let detailed_units: Vec<WrittenUnit> = shaper
                .shape_detailed(input)
                .unwrap()
                .into_iter()
                .flat_map(|d| d.written)
                .collect();
            assert_eq!(detailed_units, actual);

            if actual.contains(&unit) {
                saw_unit = true;
            }
            example_count += 1;
        }
        assert!(example_count >= 1, "no examples found for {unit:?}");
        assert!(
            saw_unit,
            "none of the documented examples for {unit:?} actually produced it in shape(): {example_cell}"
        );
    }
}

#[test]
fn expanded_away_units_witnesses_and_absence() {
    let shaper = Shaper::new(Locale::Mng);
    let doc = read_written_units_doc();
    let rows = table_rows_under(&doc, "## Units that never appear in `Shaper::shape()` (4)");

    for row in rows {
        let unit = parse_unit_cell(row[0]);
        let witness_cell = row[5];
        for entry in witness_cell.split(';') {
            let entry = entry.trim();
            if entry.is_empty() {
                continue;
            }
            let (lhs, rhs) = entry
                .split_once(':')
                .unwrap_or_else(|| panic!("expected `:` in witness {entry:?} for {unit:?}"));
            let input = backtick_spans(lhs)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("missing witness input in {entry:?}"));
            let parts: Vec<&str> = rhs.split('→').map(str::trim).collect();
            assert_eq!(parts.len(), 3, "expected raw → shape → norm in {entry:?}");

            let expected_raw = backtick_spans(parts[0])[0];
            let expected_shape = backtick_spans(parts[1])[0];
            let expected_norm = backtick_spans(parts[2])[0];

            let actual_raw_units = shaper.shape_raw(input).unwrap();
            let actual_raw: String = actual_raw_units
                .iter()
                .map(|u| u.as_str())
                .collect::<Vec<_>>()
                .join("+");
            assert_eq!(
                actual_raw, expected_raw,
                "shape_raw mismatch for {unit:?} on {input:?}"
            );
            assert!(
                actual_raw_units.contains(&unit),
                "witness {input:?} did not produce {unit:?} in shape_raw"
            );

            let actual_shape_units = shaper.shape(input).unwrap();
            let actual_shape = shaper.shape_str(input).unwrap();
            assert_eq!(
                actual_shape, expected_shape,
                "shape mismatch for {unit:?} on {input:?}"
            );
            assert!(
                !actual_shape_units.contains(&unit),
                "{unit:?} leaked into shape() on {input:?}"
            );

            let actual_norm = shaper.normalize(input).unwrap();
            assert_eq!(
                actual_norm, expected_norm,
                "normalize mismatch for {unit:?} on {input:?}"
            );
        }

        // Verify `canonical_units` eliminates `unit` in every position context.
        for probe in [
            vec![unit],
            vec![WrittenUnit::Zwj, unit],
            vec![unit, WrittenUnit::Zwj],
            vec![WrittenUnit::Zwj, unit, WrittenUnit::Zwj],
            vec![WrittenUnit::A, unit],
            vec![unit, WrittenUnit::A],
            vec![WrittenUnit::A, unit, WrittenUnit::A],
            vec![WrittenUnit::Nirugu, unit, WrittenUnit::Nirugu],
        ] {
            let folded = shaper.canonical_units(&probe);
            assert!(
                !folded.contains(&unit),
                "{unit:?} survived canonical_units({probe:?}) -> {folded:?}"
            );
        }
    }
}
