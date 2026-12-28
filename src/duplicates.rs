//! Duplicate written-unit expansion (`expand`, E1–E9) and normalization contraction
//! (`contract`, C1–C5).
//!
//! UTN #57 / GB/T 25914-2023 keep these as distinct written units — its EAC conformance
//! vectors spell ᠠᠷᠭᠠᠯ as `A A R Hx A L` — but in the reference font (Noto Sans Mongolian 3.002 /
//! mongfontbuilder `hudum.otf`) each pair is the same ink. Left in, they break this crate's one
//! promise: ᠠᠷᠠᠳ and ᠠᠷᠠᠤᠠ are the same visible word yet shaped to `A A R A Dd` and `A A R A O A`,
//! so `same_shape` said `false` and `normalize` gave two canonical texts for one word.
//!
//! Shaping and normalization keep their passes strictly separated:
//!
//! ```text
//! Shaping (src/shaper.rs):
//!     raw ─► 1. expand (E1–E9, src/duplicates.rs)
//!         ─► 2. replace (R1–R4, src/replace.rs)
//!         ─► 3. canonical_controls (src/controls.rs + src/equivalence.rs)
//! Normalization (src/normalize.rs):
//!     shape ─► contract (C1–C5, src/duplicates.rs) ─► encode & verify (MNG.normalize.json)
//! ```
//!
//! So the public [`Shaper::shape`](crate::Shaper::shape) — and everything built on it:
//! `same_shape`, `shape_detailed`, `canonical_units`, `canonical_positioned_units`, `trace.shape`,
//! `FontShaper::shape` — sees the expanded / visually unified sequence and never merges two
//! letters. The engine's own pre-expansion output, which is what the standard's vectors describe,
//! remains available as [`Shaper::shape_raw`](crate::Shaper::shape_raw) (and per token as
//! [`Shaper::shape_detailed_raw`](crate::Shaper::shape_detailed_raw)).
//!
//! # Shaping Stage 1: pure compound-unit expansion (`expand`, E1–E9)
//!
//! All nine duplicate encodings expand 1→2 in one forward pass before [`crate::replace::replace`]
//! (R1–R4) and [`crate::controls::canonical_controls`]:
//!
//! | Rule | Source | Rewrites to | Condition | Witness |
//! |---|---|---|---|---|
//! | E1 | `Dd:medi` | `O A` | Always (`Dd` only occurs at `medi` / `fina`) | ᠣᠳᠪᠣ / ᠠ᠋ᠣᠣᠠᠪᠣ᠋ |
//! | E2 | `Dd:fina` | `O A` | Always | ᠠᠷᠠᠳ / ᠠᠷᠠᠤᠠ |
//! | E3 | `H:medi`  | `A A` | `medi` only; keep `H:init` and `H:fina` | ᠪᠠᠭᠰᠢ / ᠪᠠᠠᠠᠰᠢ |
//! | E4 | `Hx:medi` | `N N` | `medi` only; keep `Hx:init` and `Hx:fina` | ᠠᠷᠭᠠᠯ / ᠠ᠋ᠠᠷᠨ᠋ᠨ᠋ᠠᠯ |
//! | E5 | `Cr`      | `O O` | All positions (`isol` / `init` / `medi` / `fina`) | ᡂ᠊ / ᠤ᠋ᠤ᠊ |
//! | E6 | `G:fina`  | `I Aa` | All `fina` positions (including lone `Zwj G`) | ᠯᠭ᠌ / ᠯᠢᠡ᠋, ‍ᠭ / ᠢ᠋ᠠ᠋ |
//! | E7 | `B2`      | `O Aa` | All positions (including lone `Zwj B2`) | ᠊ᠪ᠋ / ᠊ᠤᠠ᠋, ‍ᠪ᠋ / ᠤ᠋ᠠ᠋ |
//! | E8 | `<bowed> [Zwj*] Aa:fina` | `<bowed> [Zwj*] A Aa` | Chain-final (`pad_right == 0`), immediately preceded by `<bowed>` in the same chain or across `Zwj+` (never crossing `Nirugu`/`Mvs`/`Zwnj`) | ᠪᠠ / ᠪᠠᠠ᠋ / ᠪ‍ᠠ᠋ |
//! | E9 | `A:isol`  | `A Aa` | Standalone `A` with no adjacent joiner (`pad_left == 0 && pad_right == 0`) | ᠡ / ᠡᠠ᠋ |
//!
//! Running `expand` (E1–E9), then pure single-position `replace` (R1–R4), then
//! `canonical_controls` (consulting [`crate::equivalence::equivalent_unit`]) automatically lets
//! the unified control tables handle expanded, replaced, and cross-unit forms uniformly (for
//! example `Zwj G → Zwj I Aa → I Aa`, `Zwj B2 → Zwj O Aa → O Aa`, `B Zwj → U`, `A B Zwj → A U`,
//! `Zwj Zr → Zwj Hr Zwj → Hr`, `Nirugu Zwnj B → Nirugu Zwnj U → Nirugu U`, and
//! `U Zwnj Nirugu → B Nirugu`), while [`crate::redundant_zwnj`]'s Z-Keep guard retains any `Zwnj`
//! between `<bowed>` (or a unit rewriting into `<bowed>`) and a chain-final `Aa` (even across
//! `Zwj*`) — keeping the three-step pipeline strictly idempotent in one pass with no outer fixpoint
//! loop.
//!
//! # Normalization: contraction before table lookup (`contract`, C1–C5)
//!
//! Called only by `crate::normalize` before table lookup (never by shaping), contracting the four
//! chain-final expansions back to their compact `MNG.normalize.json` forms (`mng-canonical/7`) and
//! mapping `Hr:isol`/`Hr:init` to `Zr` so `MNG.normalize.json` stays unchanged:
//!
//! | Rule | Source | Contracts to | Condition |
//! |---|---|---|---|
//! | C1 | `A + Aa` | `A:isol` | Entire chain is `A Aa`, no adjacent joiner (`pad_left == 0 && pad_right == 0`) |
//! | C2 | `<bowed> + A + Aa` | `<bowed> + Aa:fina` | Preceded immediately in the same chain by `<bowed>`, `pad_right == 0` |
//! | C3 | `O + Aa` | `B2:fina` (or `Zwj + B2` if standalone) | Chain tail (`pad_right == 0`) |
//! | C4 | `I + Aa` | `G:fina` (or `Zwj + G` if standalone) | Chain tail (`pad_right == 0`) |
//! | C5 | `Hr:isol` / `Hr:init` | `Zr` | Chain-initial `Hr` (`pad_left == 0`) encodes via `MNG.normalize.json`'s `Zr` (`ᡁ`) entry |
//!
//! For C3 and C4, when `O + Aa` or `I + Aa` stands alone as a 2-unit chain with no left joiner
//! (`chain.len() == 2 && pad_left == 0`, e.g. word start or directly after `Mvs` / `Zwnj`),
//! `contract` prepends `Zwj` so `B2` / `G` lands at `Position::Fina`. This keeps suffix encoding
//! uniform (`‍ᠪ᠋` / `‍ᠭ᠌`, matching `...ᠪ᠋` / `...ᠭ᠌` in longer chains) rather than switching to the
//! uncommon `ᠤ᠋ᠠ᠋` / `ᠢ᠋ᠠ᠋` spelling. Because `expand` unconditionally expands `B2` and `G:fina`,
//! `replace` maps `Zr` back to `Hr`, and `canonical_controls` drops the leading `Zwj` before
//! `O`/`I`, `canonical_units(&contract(&s)) == s` holds across every boundary (`None`, `Mvs`,
//! `Zwnj`).
//!
//! # Bowed written units, termination, and round-trip
//!
//! The Hudum bowed written units are `B`, `P`, `F`, `G`, `Gx`, `K`, `K2`: see the Hudum
//! written-unit ligated variants at <https://mongfontbuilder.pages.dev/hudum/>, mongfontbuilder
//! `data/ligatures.ts` (required `BAa`/`PAa`/`FAa`/`GAa`/`GxAa`/`KAa`/`K2Aa`), and this crate's
//! `rules::iii5_post_bowed_at`.
//!
//! `expand` (E1–E9) and `replace` (R1–R4) eliminate all `Dd`, `Cr`, `B2`, `Zr`, `H:medi`,
//! `Hx:medi`, `G:fina`, `A:isol`, `<bowed> [Zwj*] Aa:fina`, `B:isol`, and `G:isol` in one pass,
//! and `canonical_controls` (with the unified equivalence table and Z-Keep guard) can never
//! recreate any of them. Hence
//! `canonical_units(canonical_units(u)) == canonical_units(u)` holds in one pass, and for every
//! canonical output `s`, `canonical_units(&contract(&s)) == s`.

use crate::generated::enums::WrittenUnit;
use crate::normalize::{is_joiner, slot_position};
use crate::shaper::UnitItem;
use crate::tables::Position;

/// Whether `unit` is one of the seven Hudum bowed written units (`B`, `P`, `F`, `G`, `Gx`, `K`,
/// `K2`) after which `Aa:fina` carries a tooth (`<bowed> + Aa:fina` ≡ `<bowed> + A:medi + Aa:fina`).
pub(crate) fn is_bowed(unit: WrittenUnit) -> bool {
    matches!(
        unit,
        WrittenUnit::B
            | WrittenUnit::P
            | WrittenUnit::F
            | WrittenUnit::G
            | WrittenUnit::Gx
            | WrittenUnit::K
            | WrittenUnit::K2
    )
}

/// Position of a unit at `index` within a letter chain of length `len` padded by adjacent joiners.
fn chain_position(index: usize, len: usize, pad_left: usize, pad_right: usize) -> Position {
    slot_position(index + pad_left, 1, len + pad_left + pad_right)
}

/// The 1→2 expansion for one unit at one position in `expand` (rules E1–E7).
///
/// `Dd`, `Cr`, and `B2` expand wherever they occur (`Dd` and `B2` exist only in positions where
/// they are duplicates, and `Cr` is a duplicate in every position); `H` and `Hx` expand in medial
/// position only (their initial and final forms are distinct ink); `G` expands in final position
/// only (unconditionally covering all `G:fina`, including lone `Zwj + G`).
fn unit_expansion(unit: WrittenUnit, position: Position) -> Option<&'static [WrittenUnit]> {
    match (unit, position) {
        (WrittenUnit::Dd, _) => Some(&[WrittenUnit::O, WrittenUnit::A]),
        (WrittenUnit::H, Position::Medi) => Some(&[WrittenUnit::A, WrittenUnit::A]),
        (WrittenUnit::Hx, Position::Medi) => Some(&[WrittenUnit::N, WrittenUnit::N]),
        (WrittenUnit::Cr, _) => Some(&[WrittenUnit::O, WrittenUnit::O]),
        (WrittenUnit::G, Position::Fina) => Some(&[WrittenUnit::I, WrittenUnit::Aa]),
        (WrittenUnit::B2, _) => Some(&[WrittenUnit::O, WrittenUnit::Aa]),
        _ => None,
    }
}

/// Whether `prefix` ends with one or more `Zwj` units immediately preceded by a bowed written unit
/// (never crossing `Nirugu`, `Mvs`, or `Zwnj`).
fn preceded_by_bowed_through_zwj<T: UnitItem>(prefix: &[T]) -> bool {
    let mut i = prefix.len();
    while i > 0 && prefix[i - 1].unit() == WrittenUnit::Zwj {
        i -= 1;
    }
    i > 0 && is_bowed(prefix[i - 1].unit())
}

/// Expand all nine compound-unit duplicate rules (E1–E9) in a single pass into one flat `Vec`.
///
/// Runs as stage 1 of [`crate::shaper::canonical_units`], before [`crate::replace::replace`]
/// (R1–R4) and [`crate::controls::canonical_controls`].
pub(crate) fn expand(shape: &[WrittenUnit]) -> Vec<WrittenUnit> {
    expand_items(shape)
}

/// Generic single-pass expansion (E1–E9) that preserves per-unit metadata carried by `T`.
///
/// Every expanded unit inherits the metadata (e.g. source token index) of the unit that expanded.
pub(crate) fn expand_items<T: UnitItem>(shape: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(shape.len() + 2);
    let mut start = 0;
    while start < shape.len() {
        if shape[start].unit().is_structural() {
            out.push(shape[start]);
            start += 1;
            continue;
        }
        let mut end = start;
        while end < shape.len() && !shape[end].unit().is_structural() {
            end += 1;
        }
        let chain = &shape[start..end];
        let left_tok = start.checked_sub(1).map(|i| shape[i].unit());
        let pad_left = usize::from(left_tok.is_some_and(is_joiner));
        let pad_right = usize::from(end < shape.len() && is_joiner(shape[end].unit()));

        let out_start = out.len();
        for (index, &item) in chain.iter().enumerate() {
            match unit_expansion(
                item.unit(),
                chain_position(index, chain.len(), pad_left, pad_right),
            ) {
                Some(expanded) => {
                    for &unit in expanded {
                        out.push(item.with_unit(unit));
                    }
                }
                None => out.push(item),
            }
        }

        if pad_right == 0 {
            let new_len = out.len() - out_start;
            let last_idx = out.len() - 1;
            let last_item = out[last_idx];
            match last_item.unit() {
                // E8: <bowed> [Zwj*] Aa:fina → <bowed> [Zwj*] A + Aa.
                WrittenUnit::Aa
                    if (new_len >= 2 && is_bowed(out[last_idx - 1].unit()))
                        || (new_len == 1
                            && left_tok == Some(WrittenUnit::Zwj)
                            && preceded_by_bowed_through_zwj(&out[..out_start])) =>
                {
                    out[last_idx] = last_item.with_unit(WrittenUnit::A);
                    out.push(last_item.with_unit(WrittenUnit::Aa));
                }
                // E9: A:isol → A + Aa (standalone A with no adjacent joiner).
                WrittenUnit::A if pad_left == 0 && new_len == 1 => {
                    out.push(last_item.with_unit(WrittenUnit::Aa));
                }
                _ => {}
            }
        }
        start = end;
    }
    out
}

/// Contract the four chain-ending tail pairs (`A Aa`, `<bowed> A Aa`, `O Aa`, `I Aa`) and map
/// `Hr:isol`/`Hr:init` → `Zr` for normalization table lookup (rules C1–C5).
///
/// Called only by `crate::normalize`, never by shaping. For C3 (`O Aa`) and C4 (`I Aa`) with
/// `pad_right == 0`, a standalone 2-unit chain (`pad_left == 0 && chain.len() == 2`) contracts to
/// `[Zwj, B2]` / `[Zwj, G]` so the merged unit lands at `Position::Fina` and encodes uniformly as
/// `‍ᠪ᠋` / `‍ᠭ᠌`. For C5, chain-initial `Hr` (`pad_left == 0`, i.e. `Hr:isol` or `Hr:init`) maps
/// to `Zr` so `MNG.normalize.json` encodes short-hook `Hr:isol`/`Hr:init` directly as `ᡁ` without
/// changing the generated normalize table.
pub(crate) fn contract(shape: &[WrittenUnit]) -> Vec<WrittenUnit> {
    let mut out = Vec::with_capacity(shape.len());
    let mut start = 0;
    while start < shape.len() {
        if shape[start].is_structural() {
            out.push(shape[start]);
            start += 1;
            continue;
        }
        let mut end = start;
        while end < shape.len() && !shape[end].is_structural() {
            end += 1;
        }
        let chain = &shape[start..end];
        let pad_left = usize::from(start > 0 && is_joiner(shape[start - 1]));
        let pad_right = usize::from(end < shape.len() && is_joiner(shape[end]));
        let out_start = out.len();
        out.extend_from_slice(chain);
        // C5: Hr at isol or init (index 0 with no left joiner) → Zr for MNG.normalize.json lookup.
        if pad_left == 0 && chain[0] == WrittenUnit::Hr {
            out[out_start] = WrittenUnit::Zr;
        }
        // Every tail contraction (C1–C4) requires the pair to end the chain with no right joiner.
        // Inspect that pair once; a newly merged Aa must not be fed back to consume another A.
        if pad_right == 0 {
            if let Some(index) = chain.len().checked_sub(2) {
                if chain[index + 1] == WrittenUnit::Aa {
                    let result_pos = chain_position(index, chain.len() - 1, pad_left, 0);
                    let preceding = index.checked_sub(1).map(|previous| chain[previous]);
                    match (chain[index], result_pos) {
                        // C1: standalone A + Aa → A:isol.
                        (WrittenUnit::A, Position::Isol) => {
                            out[out_start + index] = WrittenUnit::A;
                            out.pop();
                        }
                        // C2: <bowed> + A + Aa → <bowed> + Aa:fina.
                        (WrittenUnit::A, Position::Fina) if preceding.is_some_and(is_bowed) => {
                            out[out_start + index] = WrittenUnit::Aa;
                            out.pop();
                        }
                        // C3: O + Aa → B2:fina (prepend Zwj when standalone so B2 lands at fina).
                        (WrittenUnit::O, Position::Fina) => {
                            out[out_start + index] = WrittenUnit::B2;
                            out.pop();
                        }
                        (WrittenUnit::O, Position::Isol) => {
                            out[out_start] = WrittenUnit::Zwj;
                            out[out_start + 1] = WrittenUnit::B2;
                        }
                        // C4: I + Aa → G:fina (prepend Zwj when standalone so G lands at fina).
                        (WrittenUnit::I, Position::Fina) => {
                            out[out_start + index] = WrittenUnit::G;
                            out.pop();
                        }
                        (WrittenUnit::I, Position::Isol) => {
                            out[out_start] = WrittenUnit::Zwj;
                            out[out_start + 1] = WrittenUnit::G;
                        }
                        _ => {}
                    }
                }
            }
        }
        start = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::canonical_controls;
    use crate::replace::replace;
    use crate::shaper::canonical_units;
    use crate::{Locale, Shaper};
    use WrittenUnit::{
        Aa, Ch, Cr, Dd, Gx, Hr, Hx, Mvs, Nirugu, Zr, Zwj, Zwnj, A, B, B2, D, F, G, H, I, K, K2, L,
        M, N, O, P, R, S, T, U,
    };

    const FULL_ALPHABET: [WrittenUnit; 24] = [
        A, Aa, O, U, I, N, B, P, F, Gx, K, K2, B2, G, Dd, H, Hx, Cr, Zr, Hr, Nirugu, Zwj, Zwnj, Mvs,
    ];

    fn for_each_sequence(
        alphabet: &[WrittenUnit],
        length: u32,
        mut visit: impl FnMut(&[WrittenUnit]),
    ) {
        let mut seq = Vec::with_capacity(length as usize);
        for index in 0..alphabet.len().pow(length) {
            seq.clear();
            let mut rest = index;
            for _ in 0..length {
                seq.push(alphabet[rest % alphabet.len()]);
                rest /= alphabet.len();
            }
            visit(&seq);
        }
    }

    /// Assert that `units` has no residual E1–E9 expansion or R1–R4 replacement target anywhere.
    fn assert_expansion_complete(units: &[WrittenUnit], context: &[WrittenUnit]) {
        assert!(
            !units.contains(&Dd)
                && !units.contains(&Cr)
                && !units.contains(&B2)
                && !units.contains(&Zr),
            "Dd, Cr, B2, or Zr survived canonical_units: {context:?} -> {units:?}"
        );
        let mut start = 0;
        while start < units.len() {
            if units[start].is_structural() {
                start += 1;
                continue;
            }
            let mut end = start;
            while end < units.len() && !units[end].is_structural() {
                end += 1;
            }
            let chain = &units[start..end];
            let left_tok = start.checked_sub(1).map(|i| units[i]);
            let pad_left = usize::from(left_tok.is_some_and(is_joiner));
            let pad_right = usize::from(end < units.len() && is_joiner(units[end]));
            let mut left_idx = start;
            while left_idx > 0 && units[left_idx - 1] == Zwj {
                left_idx -= 1;
            }
            let mut right_idx = end;
            while right_idx < units.len() && units[right_idx] == Zwj {
                right_idx += 1;
            }
            let has_left_zwj = left_idx < start;
            let has_right_zwj = right_idx > end;
            let is_edge = |unit: WrittenUnit| matches!(unit, Mvs | Zwnj);
            let left_is_edge = left_idx == 0 || is_edge(units[left_idx - 1]);
            let right_is_edge = right_idx == units.len() || is_edge(units[right_idx]);
            if chain.len() == 1 && matches!(chain[0], B | G) {
                assert!(
                    !(left_is_edge && right_is_edge && (!has_left_zwj || has_right_zwj)),
                    "lone B/G survived: {context:?} -> {units:?}"
                );
            }
            for (index, &unit) in chain.iter().enumerate() {
                let pos = chain_position(index, chain.len(), pad_left, pad_right);
                assert!(
                    !(unit == H && pos == Position::Medi),
                    "H:medi survived: {context:?} -> {units:?}"
                );
                assert!(
                    !(unit == Hx && pos == Position::Medi),
                    "Hx:medi survived: {context:?} -> {units:?}"
                );
                assert!(
                    !(unit == G && pos == Position::Fina),
                    "G:fina survived: {context:?} -> {units:?}"
                );
                assert!(
                    !(unit == A && pos == Position::Isol),
                    "A:isol survived: {context:?} -> {units:?}"
                );
                assert!(
                    !(unit == B && pos == Position::Isol),
                    "B:isol survived: {context:?} -> {units:?}"
                );
                assert!(
                    !(unit == G && pos == Position::Isol),
                    "G:isol survived: {context:?} -> {units:?}"
                );
            }
            if pad_right == 0 && chain.last() == Some(&Aa) {
                let same_chain_bowed = chain.len() >= 2 && is_bowed(chain[chain.len() - 2]);
                let across_zwj_bowed = chain.len() == 1
                    && left_tok == Some(Zwj)
                    && preceded_by_bowed_through_zwj(&units[..start]);
                assert!(
                    !same_chain_bowed && !across_zwj_bowed,
                    "<bowed>[Zwj*]Aa:fina survived: {context:?} -> {units:?}"
                );
            }
            start = end;
        }
    }

    #[test]
    fn expand_covers_e1_through_e9_by_position_and_context() {
        // E1–E5
        assert_eq!(expand(&[A, A, R, A, Dd]), [A, A, R, A, O, A]); // E2 Dd:fina ᠠᠷᠠᠳ
        assert_eq!(expand(&[A, O, Dd, B, O]), [A, O, O, A, B, O]); // E1 Dd:medi
        assert_eq!(expand(&[B, A, H, S, A]), [B, A, A, A, S, A]); // E3 H:medi  ᠪᠠᠭᠰᠢ
        assert_eq!(expand(&[A, A, R, Hx, A, L]), [A, A, R, N, N, A, L]); // E4 Hx:medi ᠠᠷᠭᠠᠯ
        assert_eq!(expand(&[Cr]), [O, O]); // E5 Cr:isol
        assert_eq!(expand(&[Cr, Nirugu]), [O, O, Nirugu]); // E5 Cr:init ᡂ᠊
        assert_eq!(expand(&[Nirugu, Cr, Nirugu]), [Nirugu, O, O, Nirugu]); // E5 Cr:medi
        assert_eq!(expand(&[Nirugu, Cr]), [Nirugu, O, O]); // E5 Cr:fina

        // E6: G:fina → I + Aa (unconditionally for all Fina, including lone Zwj+G)
        assert_eq!(expand(&[L, G]), [L, I, Aa]);
        assert_eq!(expand(&[Nirugu, G]), [Nirugu, I, Aa]);
        assert_eq!(expand(&[Zwj, N, G]), [Zwj, N, I, Aa]);
        assert_eq!(expand(&[Zwj, G]), [Zwj, I, Aa]); // lone Zwj+G expands (E6)
        assert_eq!(expand(&[G]), [G]); // pure expand leaves G:isol to replace (R2)
        assert_eq!(expand(&[L, G, Zwj]), [L, G, Zwj]); // G:medi kept

        // E7: B2 → O + Aa (unconditionally across all positions, including lone Zwj+B2)
        assert_eq!(expand(&[A, B2]), [A, O, Aa]);
        assert_eq!(expand(&[Nirugu, B2]), [Nirugu, O, Aa]);
        assert_eq!(expand(&[Zwj, N, B2]), [Zwj, N, O, Aa]);
        assert_eq!(expand(&[Zwj, B2]), [Zwj, O, Aa]); // lone Zwj+B2 expands
        assert_eq!(expand(&[B2]), [O, Aa]); // B2:isol expands
        assert_eq!(expand(&[A, B2, Zwj]), [A, O, Aa, Zwj]); // B2:medi expands

        // E8: <bowed> [Zwj*] Aa:fina → <bowed> [Zwj*] A + Aa
        for bowed_unit in [B, P, F, G, Gx, K, K2] {
            assert_eq!(expand(&[bowed_unit, Aa]), [bowed_unit, A, Aa]);
            assert_eq!(expand(&[N, bowed_unit, Aa]), [N, bowed_unit, A, Aa]);
            assert_eq!(expand(&[bowed_unit, A, Aa]), [bowed_unit, A, Aa]);
            assert_eq!(expand(&[bowed_unit, Zwj, Aa]), [bowed_unit, Zwj, A, Aa]);
            assert_eq!(
                expand(&[bowed_unit, Zwj, Zwj, Aa]),
                [bowed_unit, Zwj, Zwj, A, Aa]
            );
            // Never crosses Nirugu, Mvs, or Zwnj (expand does not perform R1/R2).
            assert_eq!(expand(&[bowed_unit, Nirugu, Aa]), [bowed_unit, Nirugu, Aa]);
            assert_eq!(
                expand(&[bowed_unit, Nirugu, Zwj, Aa]),
                [bowed_unit, Nirugu, Zwj, Aa]
            );
            assert_eq!(expand(&[bowed_unit, Mvs, Aa]), [bowed_unit, Mvs, Aa]);
            assert_eq!(
                expand(&[bowed_unit, Mvs, Zwj, Aa]),
                [bowed_unit, Mvs, Zwj, Aa]
            );
            assert_eq!(expand(&[bowed_unit, Zwnj, Aa]), [bowed_unit, Zwnj, Aa]);
            assert_eq!(
                expand(&[bowed_unit, Zwnj, Zwj, Aa]),
                [bowed_unit, Zwnj, Zwj, Aa]
            );
        }
        for non_bowed_unit in [A, N, O, I, D, R] {
            assert_eq!(expand(&[non_bowed_unit, Aa]), [non_bowed_unit, Aa]);
            assert_eq!(
                expand(&[non_bowed_unit, Zwj, Aa]),
                [non_bowed_unit, Zwj, Aa]
            );
        }
        assert_eq!(expand(&[Nirugu, Aa]), [Nirugu, Aa]);
        assert_eq!(expand(&[Zwj, Aa]), [Zwj, Aa]);
        assert_eq!(expand(&[B, Aa, Zwj]), [B, Aa, Zwj]);
        assert_eq!(expand(&[Aa]), [Aa]);
        assert_eq!(expand(&[Mvs, Aa]), [Mvs, Aa]);

        // E9: A:isol → A + Aa
        assert_eq!(expand(&[A]), [A, Aa]);
        assert_eq!(expand(&[Mvs, A]), [Mvs, A, Aa]);
        assert_eq!(expand(&[P, Zwnj, A]), [P, Zwnj, A, Aa]);
        assert_eq!(expand(&[B, Zwnj, A]), [B, Zwnj, A, Aa]);
        assert_eq!(expand(&[A, Aa]), [A, Aa]);
        assert_eq!(expand(&[A, Zwj]), [A, Zwj]);
        assert_eq!(expand(&[Zwj, A]), [Zwj, A]);
        assert_eq!(expand(&[Nirugu, A]), [Nirugu, A]);
        assert_eq!(expand(&[A, Nirugu]), [A, Nirugu]);
    }

    #[test]
    fn initial_and_final_h_and_hx_are_distinct_ink_and_stay() {
        assert_eq!(canonical_units(&[H, O, D, A]), [H, O, D, A]); // H:init
        assert_eq!(canonical_units(&[T, A, H]), [T, A, H]); // H:fina
        assert_eq!(canonical_units(&[Hx, A]), [Hx, A]); // Hx:init
        assert_eq!(canonical_units(&[A, N, A, Hx]), [A, N, A, Hx]); // Hx:fina
    }

    #[test]
    fn c1_through_c4_contract_by_position_and_context() {
        assert_eq!(contract(&[A, Aa]), [A]); // C1 A:isol
        assert_eq!(contract(&[B, A, Aa]), [B, Aa]); // C2 <bowed>+Aa:fina
        assert_eq!(contract(&[Nirugu, O, Aa]), [Nirugu, B2]); // C3 B2:fina
        assert_eq!(contract(&[Nirugu, I, Aa]), [Nirugu, G]); // C4 G:fina

        // Standalone O+Aa / I+Aa prepend Zwj so the contracted B2/G lands at fina (suffix stability).
        assert_eq!(contract(&[O, Aa]), [Zwj, B2]);
        assert_eq!(contract(&[I, Aa]), [Zwj, G]);
        assert_eq!(contract(&[Mvs, O, Aa]), [Mvs, Zwj, B2]);
        assert_eq!(contract(&[Mvs, I, Aa]), [Mvs, Zwj, G]);
        assert_eq!(contract(&[A, H, Zwnj, I, Aa]), [A, H, Zwnj, Zwj, G]);
        assert_eq!(contract(&[I, Aa, Zwnj, B]), [Zwj, G, Zwnj, B]);
        assert_eq!(contract(&[O, Aa, Zwnj, Nirugu]), [Zwj, B2, Zwnj, Nirugu]);
        // Right-hand joiner keeps Aa medial (no contraction).
        assert_eq!(contract(&[A, Aa, Zwj]), [A, Aa, Zwj]);
        assert_eq!(contract(&[B, A, Aa, Zwj]), [B, A, Aa, Zwj]);
        assert_eq!(contract(&[O, Aa, Zwj]), [O, Aa, Zwj]);
        assert_eq!(contract(&[I, Aa, Zwj]), [I, Aa, Zwj]);
        // Bare Aa is isol (chachlag), not a tail pair.
        assert_eq!(contract(&[Aa]), [Aa]);
        assert_eq!(contract(&[Mvs, Aa]), [Mvs, Aa]);

        // C2 requires an immediately preceding bowed unit in the same chain.
        for bowed_unit in [B, P, F, G, Gx, K, K2] {
            assert_eq!(contract(&[bowed_unit, A, Aa]), [bowed_unit, Aa]);
            assert_eq!(contract(&[N, bowed_unit, A, Aa]), [N, bowed_unit, Aa]);
            assert_eq!(contract(&[bowed_unit, A, A, Aa]), [bowed_unit, A, A, Aa]);
        }
        for non_bowed_unit in [A, N, O, I, B2, D, R] {
            assert_eq!(contract(&[non_bowed_unit, A, Aa]), [non_bowed_unit, A, Aa]);
        }
        assert_eq!(contract(&[B, Zwj, A, Aa]), [B, Zwj, A, Aa]);
        assert_eq!(contract(&[Nirugu, A, Aa]), [Nirugu, A, Aa]);

        // C5: Hr:isol / Hr:init → Zr (while Hr:medi / Hr:fina stay Hr).
        assert_eq!(contract(&[Hr]), [Zr]);
        assert_eq!(contract(&[Hr, A]), [Zr, A]);
        assert_eq!(contract(&[Hr, Nirugu]), [Zr, Nirugu]);
        assert_eq!(contract(&[N, Zwnj, Hr]), [N, Zwnj, Zr]);
        assert_eq!(contract(&[Mvs, Hr]), [Mvs, Zr]);
        assert_eq!(contract(&[Hr, O, Aa]), [Zr, B2]);
        assert_eq!(contract(&[Hr, I, Aa]), [Zr, G]);
        assert_eq!(contract(&[Zwj, Hr]), [Zwj, Hr]); // Hr:fina stays Hr
        assert_eq!(contract(&[A, Hr]), [A, Hr]); // Hr:fina stays Hr
        assert_eq!(contract(&[A, Hr, Zwj]), [A, Hr, Zwj]); // Hr:medi stays Hr
        assert_eq!(contract(&[Nirugu, Hr, A]), [Nirugu, Hr, A]); // Hr:medi stays Hr
    }

    #[test]
    fn structural_units_split_chains_and_joiners_pad_them() {
        // Word-final H before MVS is final in its own chain, not medial.
        assert_eq!(canonical_units(&[T, A, H, Mvs, Aa]), [T, A, H, Mvs, Aa]);
        // ZWJ after H makes it medial, so E3 expands it.
        assert_eq!(canonical_units(&[T, A, H, Zwj]), [T, A, A, A, Zwj]);
        assert_eq!(canonical_units(&[Nirugu, H, A]), [Nirugu, A, A, A]);
        // Dd expands in every position it exists in.
        assert_eq!(canonical_units(&[M, O, Dd, Mvs, Aa]), [M, O, O, A, Mvs, Aa]);
        // Each chain expands on its own.
        assert_eq!(canonical_units(&[B, Aa, Mvs, A]), [B, A, Aa, Mvs, A, Aa]);
        // Expansion does not manufacture bowed context for E8.
        assert_eq!(canonical_units(&[B, H, Aa]), [B, A, A, Aa]);
        assert_eq!(canonical_units(&[B, O, Dd, Aa]), [B, O, O, A, Aa]);
        assert_eq!(canonical_units(&[B, H, Zwj, Aa]), [B, A, A, Aa]);
        assert_eq!(canonical_units(&[B, Dd, Zwj, Aa]), [B, O, A, Aa]);
        assert_eq!(canonical_units(&[S, A, G, A]), [S, A, G, A]);
        assert_eq!(canonical_units(&[]), []);
        assert_eq!(canonical_units(&[Mvs]), [Mvs]);
    }

    #[test]
    fn single_pass_edge_cases_zwj_g_b2_and_bowed_zwnj_aa() {
        // Lone Zwj+G / Zwj+B2 expand via E6/E7 and drop the now-redundant leading Zwj.
        assert_eq!(canonical_units(&[Zwj, G]), [I, Aa]);
        assert_eq!(canonical_units(&[Zwj, B2]), [O, Aa]);
        // Bowed + Zwj* + Aa:fina expands via E8 and drops interior Zwj.
        assert_eq!(canonical_units(&[B, Zwj, Aa]), [B, A, Aa]);
        assert_eq!(canonical_units(&[B, Zwj, Zwj, Aa]), [B, A, Aa]);
        // Bowed + Zwnj + Aa: lone B/G expand to U/I first, and A+B/G+Zwj+Zwnj+Aa drops Zwj via
        // cross-unit B:medi→U:fina / G:medi→I:fina; Z-Keep preserves the break against tooth
        // ligatures, and canonical_controls promotes every surviving interior Zwnj before
        // chain-final Aa to Mvs (#79).
        assert_eq!(canonical_units(&[B, Zwnj, Aa]), [U, Mvs, Aa]);
        assert_eq!(canonical_units(&[G, Zwnj, Aa]), [I, Mvs, Aa]);
        assert_eq!(canonical_units(&[A, B, Zwj, Zwnj, Aa]), [A, U, Mvs, Aa]);
        assert_eq!(canonical_units(&[A, G, Zwj, Zwnj, Aa]), [A, I, Mvs, Aa]);
        assert_eq!(canonical_units(&[B, Zwnj, Zwj, Aa]), [U, Mvs, Aa]);
        assert_eq!(canonical_units(&[B, Nirugu, Zwj, Aa]), [B, Nirugu, Aa]);

        for bowed_unit in [B, P, F, G, Gx, K, K2] {
            let lone_unit = match bowed_unit {
                B => U,
                G => I,
                other => other,
            };
            assert_eq!(canonical_units(&[bowed_unit, Zwj, Aa]), [bowed_unit, A, Aa]);
            assert_eq!(
                canonical_units(&[bowed_unit, Zwnj, Aa]),
                [lone_unit, Mvs, Aa]
            );
            let expected_after_a: Vec<WrittenUnit> = match bowed_unit {
                B => vec![A, U, Mvs, Aa],
                G => vec![A, I, Mvs, Aa],
                other => vec![A, other, Zwj, Mvs, Aa],
            };
            assert_eq!(
                canonical_units(&[A, bowed_unit, Zwj, Zwnj, Aa]),
                expected_after_a
            );
            assert_eq!(
                canonical_units(&[bowed_unit, Zwnj, Zwj, Aa]),
                [lone_unit, Mvs, Aa]
            );
        }
    }

    /// Exhaustive single-pass invariant regression over every sequence of up to length 4 across
    /// the 21-unit alphabet (204,205 inputs) and length 5 across the 11-unit tail-interaction
    /// alphabet (161,051 inputs):
    /// 1. Strict idempotence: `canonical_units(&canonical_units(&u)) == canonical_units(&u)`.
    /// 2. Control completeness: `canonical_controls(&s) == s`.
    /// 3. Expansion completeness: no `Dd`, `Cr`, `B2`, `H:medi`, `Hx:medi`, `G:fina`, `A:isol`,
    ///    or `<bowed>[Zwj*]Aa:fina` survives (`expand(&s) == s`).
    /// 4. Contraction round-trip: `canonical_units(&contract(&s)) == s`.
    #[test]
    fn single_pass_invariants_hold_exhaustively() {
        let check = |input: &[WrittenUnit]| {
            let s = canonical_units(input);
            // 1. Strict single-pass idempotence.
            assert_eq!(
                canonical_units(&s),
                s,
                "canonical_units not idempotent: {input:?} -> {s:?}"
            );
            // 2. Control completeness.
            assert_eq!(
                canonical_controls(&s),
                s,
                "canonical_controls not stable on canonical output: {input:?} -> {s:?}"
            );
            // 3. Expansion and replacement completeness.
            assert_eq!(
                expand(&s),
                s,
                "expand not stable on canonical output: {input:?} -> {s:?}"
            );
            assert_eq!(
                replace(&s),
                s,
                "replace not stable on canonical output: {input:?} -> {s:?}"
            );
            assert_expansion_complete(&s, input);
            // 4. Contraction round-trip.
            let contracted = contract(&s);
            assert_eq!(
                canonical_units(&contracted),
                s,
                "canonical_units(contract(s)) != s: {input:?} -> s={s:?} -> contracted={contracted:?}"
            );
        };

        for length in 0..=4u32 {
            for_each_sequence(&FULL_ALPHABET, length, check);
        }

        const TAIL_ALPHABET: [WrittenUnit; 13] =
            [A, Aa, O, U, I, B, B2, G, Zr, Hr, Nirugu, Zwj, Zwnj];
        for_each_sequence(&TAIL_ALPHABET, 4, check);
        const SHORT_TAIL_ALPHABET: [WrittenUnit; 11] =
            [A, Aa, O, I, B, B2, G, Zr, Nirugu, Zwj, Zwnj];
        for_each_sequence(&SHORT_TAIL_ALPHABET, 5, check);
    }

    /// Regression coverage for issue #76 and single-pass `expand` + Z-Keep word examples.
    #[test]
    fn issue_76_and_single_pass_examples_shape_and_normalize() {
        let shaper = Shaper::new(Locale::Mng);
        let cases: &[(&[&str], &[WrittenUnit], &str)] = &[
            // ᠠᠷᠠᠳ
            (
                &["\u{1820}\u{1837}\u{1820}\u{1833}"],
                &[A, A, R, A, O, A],
                "\u{1820}\u{180B}\u{1820}\u{1837}\u{1820}\u{1823}\u{1820}\u{180C}",
            ),
            // ᠡ / ᠡᠠ᠋
            (
                &["\u{1821}", "\u{1821}\u{1820}\u{180B}"],
                &[A, Aa],
                "\u{1820}\u{180B}",
            ),
            // ᠪᠠ / ᠪᠠᠠ᠋ / ᠪ‍ᠠ᠋ (1 tooth: ligature B+Aa ≡ B+A+Aa)
            (
                &[
                    "\u{182A}\u{1820}",
                    "\u{182A}\u{1820}\u{1820}\u{180B}",
                    "\u{182A}\u{200D}\u{1820}\u{180B}",
                ],
                &[B, A, Aa],
                "\u{182A}\u{1820}\u{180B}",
            ),
            // ᠪ‌ᠠ᠌ / ᠪ‌‍ᠠ / ᠤ᠋‌ᠠ᠌ / ᠪ᠎ᠠ / ᠤ᠋᠎ᠠ (0 teeth: lone B → U and ZWNJ before final Aa promotes to Mvs, #79)
            (
                &[
                    "\u{182A}\u{200C}\u{1820}\u{180C}",
                    "\u{182A}\u{200C}\u{200D}\u{1820}",
                    "\u{1824}\u{180B}\u{200C}\u{1820}\u{180C}",
                    "\u{182A}\u{180E}\u{1820}",
                    "\u{1824}\u{180B}\u{180E}\u{1820}",
                ],
                &[U, Mvs, Aa],
                "\u{1824}\u{180B}\u{180E}\u{1820}",
            ),
            // ᠠ᠋ᠪ᠋ / ᠣᠠ᠋
            (
                &[
                    "\u{1820}\u{180B}\u{182A}\u{180B}",
                    "\u{1823}\u{1820}\u{180B}",
                ],
                &[A, O, Aa],
                "\u{1820}\u{180B}\u{182A}\u{180B}",
            ),
            // ᠊ᠪ᠋ / ᠊ᠤᠠ᠋
            (
                &[
                    "\u{180A}\u{182A}\u{180B}",
                    "\u{180A}\u{1824}\u{1820}\u{180B}",
                ],
                &[Nirugu, O, Aa],
                "\u{180A}\u{182A}\u{180B}",
            ),
            // ᠯᠭ᠌ / ᠯᠢᠡ᠋ / ᠯᠢ‍ᠡ᠋
            (
                &[
                    "\u{182F}\u{182D}\u{180C}",
                    "\u{182F}\u{1822}\u{1821}\u{180B}",
                    "\u{182F}\u{1822}\u{200D}\u{1821}\u{180B}",
                ],
                &[L, I, Aa],
                "\u{182F}\u{182D}\u{180C}",
            ),
            // ᠪᠢᠴᠢᠭ
            (
                &["\u{182A}\u{1822}\u{1834}\u{1822}\u{182D}"],
                &[B, I, Ch, I, I, Aa],
                "\u{182A}\u{1822}\u{180D}\u{1834}\u{1822}\u{180D}\u{182D}\u{180C}",
            ),
            // ‍ᠭ / ‍ᠭ᠌ / ‍ᠢᠠ᠋ / ᠢ᠋ᠠ᠋ → shape [I, Aa], norm "‍ᠭ᠌" (C4 standalone → [Zwj, G])
            (
                &[
                    "\u{200D}\u{182D}",
                    "\u{200D}\u{182D}\u{180C}",
                    "\u{200D}\u{1822}\u{1820}\u{180B}",
                    "\u{1822}\u{180B}\u{1820}\u{180B}",
                ],
                &[I, Aa],
                "\u{200D}\u{182D}\u{180C}",
            ),
            // ‍ᠪ᠋ / ‍ᠤᠠ᠋ / ᠤ᠋ᠠ᠋ → shape [O, Aa], norm "‍ᠪ᠋" (C3 standalone → [Zwj, B2])
            (
                &[
                    "\u{200D}\u{182A}\u{180B}",
                    "\u{200D}\u{1824}\u{1820}\u{180B}",
                    "\u{1824}\u{180B}\u{1820}\u{180B}",
                ],
                &[O, Aa],
                "\u{200D}\u{182A}\u{180B}",
            ),
            // Lone G (ᠭ᠌ / ᠬ᠌ / ᠭ᠌‍ / ‍ᠭ᠌‍) → [I] → "ᠢ᠋"; lone B (ᠪ / ᠪ᠋ / ᠪ‍ / ‍ᠪ‍) → [U] → "ᠤ᠋".
            (
                &[
                    "\u{182D}\u{180C}",
                    "\u{182C}\u{180C}",
                    "\u{182D}\u{180C}\u{200D}",
                    "\u{200D}\u{182D}\u{180C}\u{200D}",
                    "\u{1822}\u{180B}",
                ],
                &[I],
                "\u{1822}\u{180B}",
            ),
            (
                &[
                    "\u{182A}\u{180B}",
                    "\u{182A}",
                    "\u{182A}\u{200D}",
                    "\u{200D}\u{182A}\u{200D}",
                    "\u{1824}\u{180B}",
                    "\u{1826}\u{180C}",
                ],
                &[U],
                "\u{1824}\u{180B}",
            ),
            // All Zr forms unify into Hr (short hook at isol/init/medi, long tail at fina).
            (
                &[
                    "\u{1841}",
                    "\u{1841}\u{200D}",
                    "\u{200D}\u{1841}",
                    "\u{200D}\u{1841}\u{200D}",
                    "\u{200D}\u{183E}\u{200D}",
                ],
                &[Hr],
                "\u{1841}",
            ),
            (
                &[
                    "\u{1841}\u{1820}",
                    "\u{200D}\u{1841}\u{1820}",
                    "\u{200D}\u{183E}\u{1820}",
                ],
                &[Hr, A],
                "\u{1841}\u{1820}\u{180C}",
            ),
            (&["\u{200D}\u{183E}"], &[Zwj, Hr], "\u{200D}\u{183E}"),
            (
                &["\u{1820}\u{1841}\u{1820}", "\u{1820}\u{183E}\u{1820}"],
                &[A, A, Hr, A],
                "\u{1820}\u{180B}\u{1820}\u{183E}\u{1820}\u{180C}",
            ),
            (
                &[
                    "\u{1820}\u{1841}",
                    "\u{1820}\u{1841}\u{200D}",
                    "\u{1820}\u{183E}\u{200D}",
                ],
                &[A, A, Hr, Zwj],
                "\u{1820}\u{180B}\u{1820}\u{183E}\u{200D}",
            ),
        ];

        for &(inputs, expected_shape, expected_norm) in cases {
            for &word in inputs {
                assert_eq!(
                    shaper.shape(word).unwrap(),
                    expected_shape,
                    "shape({word:?})"
                );
                let norm = shaper.normalize(word).unwrap();
                assert_eq!(norm, expected_norm, "normalize({word:?})");
                assert_eq!(
                    shaper.shape(&norm).unwrap(),
                    expected_shape,
                    "round-trip({word:?})"
                );
                assert!(shaper.same_shape(word, &norm).unwrap());
                assert_eq!(
                    shaper.normalize_written_units(expected_shape).unwrap(),
                    expected_norm,
                    "normalize_written_units({expected_shape:?})"
                );
            }
            for pair in inputs.windows(2) {
                assert!(
                    shaper.same_shape(pair[0], pair[1]).unwrap(),
                    "same_shape({:?}, {:?})",
                    pair[0],
                    pair[1]
                );
            }
        }
    }

    /// `FontShaper` and `Shaper` agree unit-for-unit on `ᠭ`, `‍ᠭ`, `ᠪ᠋`, `‍ᠪ᠋`, and all 7 bowed
    /// consonants separated from `Aa` by `ZWNJ` (with and without `ZWJ`).
    #[cfg(feature = "font")]
    #[test]
    fn font_shaper_matches_rule_engine_on_expanded_and_z_keep_cases() {
        let engine = Shaper::new(Locale::Mng);
        let font = crate::FontShaper::new();

        // Bare and ZWJ-prefixed G / B / B2 / Zr.
        for (word, expected) in [
            ("\u{182D}", &[Hx][..]),                          // ᠭ (isolated g → Hx)
            ("\u{182D}\u{180C}", &[I][..]),                   // ᠭ᠌ (isolated G → I)
            ("\u{200D}\u{182D}", &[I, Aa][..]),               // ‍ᠭ (lone Zwj+G → I+Aa)
            ("\u{182A}\u{180B}", &[U][..]),                   // ᠪ᠋ (isolated B → U)
            ("\u{200D}\u{182A}\u{180B}", &[O, Aa][..]),       // ‍ᠪ᠋ (lone Zwj+B2 → O+Aa)
            ("\u{1841}", &[Hr][..]),                          // ᡁ (isolated Zr → Hr)
            ("\u{1841}\u{1820}", &[Hr, A][..]),               // ᡁᠠ (initial Zr → Hr)
            ("\u{1820}\u{1841}\u{1820}", &[A, A, Hr, A][..]), // ᠠᡁᠠ (medial Zr → Hr)
            ("\u{1820}\u{1841}", &[A, A, Hr, Zwj][..]),       // ᠠᡁ (final Zr → Hr+Zwj)
            ("\u{200D}\u{1841}", &[Hr][..]),                  // ‍ᡁ (lone short hook → Hr)
            ("\u{200D}\u{183E}\u{200D}", &[Hr][..]),          // ‍ᠾ‍ (lone Hr:medi → Hr)
            ("\u{200D}\u{183E}", &[Zwj, Hr][..]),             // ‍ᠾ (long-tailed Hr:fina)
            ("\u{200D}\u{183E}\u{1820}", &[Hr, A][..]),       // ‍ᠾᠠ (initial Hr:medi+A → Hr+A)
            ("\u{200D}\u{1841}\u{1820}", &[Hr, A][..]),       // ‍ᡁᠠ (initial Zr+A → Hr+A)
        ] {
            assert_eq!(engine.shape(word).unwrap(), expected, "engine({word:?})");
            assert_eq!(font.shape(word).unwrap(), expected, "font({word:?})");
        }

        // All 7 Hudum bowed consonants with ZWNJ + Aa (isol a+FVS2 = U+1820 U+180C),
        // plus ZWJ+ZWNJ after initial A and ZWNJ+ZWJ before post-bowed a.
        let bowed_spellings: &[(WrittenUnit, WrittenUnit, &str)] = &[
            (B, U, "\u{182A}"),
            (P, P, "\u{182B}"),
            (F, F, "\u{1839}"),
            (G, I, "\u{182D}\u{180C}"),
            (Gx, Gx, "\u{182C}\u{180F}"),
            (K, K, "\u{183B}"),
            (K2, K2, "\u{183A}"),
        ];
        for &(unit, lone_unit, bowed) in bowed_spellings {
            let zwnj_aa = format!("{bowed}\u{200C}\u{1820}\u{180C}");
            assert_eq!(
                engine.shape(&zwnj_aa).unwrap(),
                [lone_unit, Mvs, Aa],
                "engine({unit:?} + ZWNJ + Aa)"
            );
            assert_eq!(
                font.shape(&zwnj_aa).unwrap(),
                engine.shape(&zwnj_aa).unwrap(),
                "font vs engine({unit:?} + ZWNJ + Aa)"
            );

            let a_bowed_zwj_zwnj_aa =
                format!("\u{1820}\u{180B}{bowed}\u{200D}\u{200C}\u{1820}\u{180C}");
            let expected_a_bowed: Vec<WrittenUnit> = match unit {
                B => vec![A, U, Mvs, Aa],
                G => vec![A, I, Mvs, Aa],
                other => vec![A, other, Zwj, Mvs, Aa],
            };
            assert_eq!(
                engine.shape(&a_bowed_zwj_zwnj_aa).unwrap(),
                expected_a_bowed,
                "engine(A + {unit:?} + ZWJ + ZWNJ + Aa)"
            );
            assert_eq!(
                font.shape(&a_bowed_zwj_zwnj_aa).unwrap(),
                engine.shape(&a_bowed_zwj_zwnj_aa).unwrap(),
                "font vs engine(A + {unit:?} + ZWJ + ZWNJ + Aa)"
            );

            let bowed_zwj_aa = format!("{bowed}\u{200D}\u{1820}\u{180B}");
            assert_eq!(
                engine.shape(&bowed_zwj_aa).unwrap(),
                [unit, A, Aa],
                "engine({unit:?} + ZWJ + Aa)"
            );
            assert_eq!(
                font.shape(&bowed_zwj_aa).unwrap(),
                engine.shape(&bowed_zwj_aa).unwrap(),
                "font vs engine({unit:?} + ZWJ + Aa)"
            );
        }

        // B + ZWNJ + ZWJ + a: post_bowed resolves a:fina → Aa; lone B → U and ZWNJ promotes to Mvs.
        let b_zwnj_zwj_a = "\u{182A}\u{200C}\u{200D}\u{1820}";
        assert_eq!(engine.shape(b_zwnj_zwj_a).unwrap(), [U, Mvs, Aa]);
        assert_eq!(font.shape(b_zwnj_zwj_a).unwrap(), [U, Mvs, Aa]);
    }
}
