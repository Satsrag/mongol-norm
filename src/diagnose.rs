//! UTN #57 (GB/T 25914—2023) word-level input diagnostics ([`Shaper::diagnose`]).
//!
//! Reports every character in a Mongolian word run that the authoritative `mongfontbuilder`
//! Hudum font (`fonts/hudum.otf`) renders as a visible error/placeholder box:
//!
//! * [`DiagnosticKind::InvalidFvs`] — an FVS (`U+180B..=U+180D`, `U+180F`) that does not
//!   immediately follow a Hudum letter with a defined variant at that letter's joining position
//!   (visible `fvs1`–`fvs4` box).
//! * [`DiagnosticKind::InvalidMvs`] — an MVS (`U+180E`) or NNBSP (`U+202F`) left unconsumed by
//!   chachlag, particle, and letter/nirugu separator rules (visible `mvs` / `nnbsp` box, as
//!   opposed to `mvs.narrow` or `nbspace` + `mvs.ignored`).
//! * [`DiagnosticKind::UnsupportedChar`] — a character inside
//!   [`is_mongolian_word_char`](crate::is_mongolian_word_char) with no Hudum written form
//!   (unassigned Mongolian-block code points or non-Hudum Todo / Sibe / Manchu / Ali Gali
//!   characters, drawn as `.notdef`).

use std::fmt;

use crate::generated::enums::Alias;
use crate::shaper::Shaper;
use crate::tables::{Fvs, ParticleSym, Position};
use crate::unicode::{check_word_chars, is_mongolian_letter_cp, MVS, NIRUGU, NNBSP, ZWJ, ZWNJ};
use crate::Error;

/// The category of a UTN #57 input diagnostic reported by [`Shaper::diagnose`] (and
/// [`FontShaper::diagnose`](crate::FontShaper::diagnose) under Cargo feature `font`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiagnosticKind {
    /// An invalid, unsupported-at-position, misplaced, or duplicate Free Variation Selector
    /// (`U+180B..=U+180D`, `U+180F`) drawn as a visible `fvs1`–`fvs4` placeholder box.
    InvalidFvs,
    /// An invalid or misplaced Mongolian Vowel Separator (`U+180E`) or Narrow No-Break Space
    /// (`U+202F`) drawn as a visible `mvs` or `nnbsp` placeholder box (as opposed to a valid
    /// `mvs.narrow` or `nbspace` + `mvs.ignored` separator).
    InvalidMvs,
    /// A character inside [`is_mongolian_word_char`](crate::is_mongolian_word_char) with no
    /// Hudum written form in the reference font (unassigned `U+181A..=U+181F`, `U+1879..=U+187F`,
    /// `U+18AB..=U+18AF`, or non-Hudum Todo / Sibe / Manchu / Ali Gali `U+1843..=U+18AA`),
    /// drawn as `.notdef`.
    UnsupportedChar,
}

impl DiagnosticKind {
    /// Every diagnostic category, in declaration order.
    pub const ALL: [DiagnosticKind; 3] = [
        DiagnosticKind::InvalidFvs,
        DiagnosticKind::InvalidMvs,
        DiagnosticKind::UnsupportedChar,
    ];

    /// The snake_case contract name (`"invalid_fvs"`, `"invalid_mvs"`, `"unsupported_char"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            DiagnosticKind::InvalidFvs => "invalid_fvs",
            DiagnosticKind::InvalidMvs => "invalid_mvs",
            DiagnosticKind::UnsupportedChar => "unsupported_char",
        }
    }
}

impl fmt::Display for DiagnosticKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One UTN #57 input diagnostic reported by [`Shaper::diagnose`] (and
/// [`FontShaper::diagnose`](crate::FontShaper::diagnose) under Cargo feature `font`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Diagnostic {
    /// The 0-based `char` index in the input string (matching [`Error::NonMongolianChar`]).
    pub index: usize,
    /// The offending character at `index` (preserving raw `U+180E` vs `U+202F`).
    pub ch: char,
    /// The diagnostic category.
    pub kind: DiagnosticKind,
}

impl Diagnostic {
    /// Build a diagnostic record.
    pub const fn new(index: usize, ch: char, kind: DiagnosticKind) -> Diagnostic {
        Diagnostic { index, ch, kind }
    }
}

/// Unicode Mongolian joining behavior (matches HarfBuzz / `ArabicShaping.txt` for every
/// code point accepted by [`is_mongolian_word_char`](crate::is_mongolian_word_char)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JoiningType {
    /// Joins on both sides (`D` / `C`): Hudum letters, Dual_Joining non-Hudum letters, nirugu,
    /// ZWJ.
    Joining,
    /// Transparent to joining (`T`): FVS1–FVS4 and Mn Ali Gali marks (`U+1885`, `U+1886`,
    /// `U+18A9`).
    Transparent,
    /// Breaks joining (`U`): MVS, NNBSP, ZWNJ, non-joining Ali Gali signs (`U+1880..=U+1884`),
    /// and unassigned Mongolian-block code points.
    NonJoining,
}

const fn joining_type(cp: u32) -> JoiningType {
    match cp {
        NIRUGU | ZWJ => JoiningType::Joining,
        0x180B..=0x180D | 0x180F => JoiningType::Transparent,
        MVS | NNBSP | ZWNJ => JoiningType::NonJoining,
        // Hudum (`U+1820..=U+1842`), Todo, Sibe, and Manchu Dual_Joining letters.
        0x1820..=0x1878 => JoiningType::Joining,
        // Ali Gali combining marks (General_Category = Mn -> Joining_Type = T).
        0x1885 | 0x1886 | 0x18A9 => JoiningType::Transparent,
        // Ali Gali Dual_Joining letters.
        0x1887..=0x18A8 | 0x18AA => JoiningType::Joining,
        // Unassigned (`U+181A..=U+181F`, `U+1879..=U+187F`, `U+18AB..=U+18AF`) and non-joining
        // Ali Gali signs (`U+1880..=U+1884`).
        _ => JoiningType::NonJoining,
    }
}

/// Compute HarfBuzz joining positions for each character in `chars`.
///
/// On strings containing only Hudum letters and controls, this agrees identically with
/// `token::assign_positions`; when unsupported Mongolian-block code points are present, it also
/// matches HarfBuzz's Unicode `Joining_Type` classification so FVS / MVS diagnostics on adjacent
/// Hudum letters stay exact.
fn compute_positions(chars: &[char]) -> Vec<Position> {
    let n = chars.len();
    let mut joins_left = vec![false; n];
    let mut prev_joins = false;
    for (i, &ch) in chars.iter().enumerate() {
        match joining_type(ch as u32) {
            JoiningType::Joining => {
                joins_left[i] = prev_joins;
                prev_joins = true;
            }
            JoiningType::Transparent => {}
            JoiningType::NonJoining => {
                prev_joins = false;
            }
        }
    }
    let mut positions = vec![Position::Isol; n];
    let mut next_joins = false;
    for i in (0..n).rev() {
        match joining_type(chars[i] as u32) {
            JoiningType::Joining => {
                positions[i] = match (joins_left[i], next_joins) {
                    (false, false) => Position::Isol,
                    (false, true) => Position::Init,
                    (true, true) => Position::Medi,
                    (true, false) => Position::Fina,
                };
                next_joins = true;
            }
            JoiningType::Transparent => {}
            JoiningType::NonJoining => {
                next_joins = false;
            }
        }
    }
    positions
}

/// GDEF class 3 (Mark) in `hudum.otf` after Lookup 23 (`fvs1..4`, `nirugu`, `zwj`, `zwnj` all
/// become `.ignored` marks; letters, `mvs`, `nnbsp`, and `.notdef` are non-marks).
const fn is_gdef_mark(cp: u32) -> bool {
    Fvs::from_cp(cp).is_some() || matches!(cp, NIRUGU | ZWJ | ZWNJ)
}

/// GDEF marks ignored by `UseMarkFilteringSet @fvs` lookups in `hudum.otf` (Lookups 46 and 67):
/// `nirugu.ignored`, `zwj.ignored`, and `zwnj.ignored`.
const fn is_non_fvs_gdef_mark(cp: u32) -> bool {
    matches!(cp, NIRUGU | ZWJ | ZWNJ)
}

impl Shaper {
    /// Diagnose UTN #57 (GB/T 25914—2023) input issues in a single Mongolian word.
    ///
    /// Enforces the same strict word contract as [`Shaper::shape`], rejecting any character
    /// outside [`is_mongolian_word_char`](crate::is_mongolian_word_char) with
    /// [`Error::NonMongolianChar`]. Returns `Ok(Vec::new())` for `""` or any clean UTN #57 word;
    /// otherwise returns diagnostics in ascending `char` index order matching the visible error /
    /// placeholder boxes of the bundled authoritative `mongfontbuilder` Hudum font
    /// (`fonts/hudum.otf`):
    ///
    /// * [`DiagnosticKind::InvalidFvs`] — an FVS (`U+180B..=U+180D`, `U+180F`) that does not
    ///   immediately follow a Hudum letter with a defined variant at that letter's joining
    ///   position (including invalid, duplicate, leading, or post-control FVS).
    /// * [`DiagnosticKind::InvalidMvs`] — an MVS (`U+180E`) or NNBSP (`U+202F`) not consumed by
    ///   chachlag, particle, or letter/nirugu separator rules (leaving a visible `mvs` / `nnbsp`
    ///   box). [`Diagnostic::ch`] preserves the raw input character (`'\u{180E}'` vs `'\u{202F}'`).
    /// * [`DiagnosticKind::UnsupportedChar`] — a Mongolian-block character accepted by
    ///   [`is_mongolian_word_char`](crate::is_mongolian_word_char) with no Hudum support
    ///   (unassigned code points or non-Hudum Todo / Sibe / Manchu / Ali Gali characters).
    ///
    /// # Example
    ///
    /// ```
    /// use mongol_norm::{Diagnostic, DiagnosticKind, Locale, Shaper};
    ///
    /// let shaper = Shaper::new(Locale::Mng);
    /// assert!(shaper.diagnose("ᠰᠠᠢᠨ")?.is_empty());
    /// assert!(shaper.diagnose("ᠲᠠᠯ\u{180E}ᠠ")?.is_empty());
    /// assert_eq!(
    ///     shaper.diagnose("ᠠ\u{180F}")?,
    ///     vec![Diagnostic::new(1, '\u{180F}', DiagnosticKind::InvalidFvs)]
    /// );
    /// assert_eq!(
    ///     shaper.diagnose("ᠲᠠᠨ\u{180E}")?,
    ///     vec![Diagnostic::new(3, '\u{180E}', DiagnosticKind::InvalidMvs)]
    /// );
    /// assert_eq!(
    ///     shaper.diagnose("ᠰ\u{1843}ᠠ")?,
    ///     vec![Diagnostic::new(1, '\u{1843}', DiagnosticKind::UnsupportedChar)]
    /// );
    /// # Ok::<(), mongol_norm::Error>(())
    /// ```
    pub fn diagnose(&self, text: &str) -> Result<Vec<Diagnostic>, Error> {
        check_word_chars(text)?;
        if text.is_empty() {
            return Ok(Vec::new());
        }
        let chars: Vec<char> = text.chars().collect();
        let positions = compute_positions(&chars);
        let mut diagnostics = Vec::new();

        for (i, &ch) in chars.iter().enumerate() {
            let cp = ch as u32;
            if is_mongolian_letter_cp(cp) {
                if self.alias_of(cp).is_none() {
                    diagnostics.push(Diagnostic::new(i, ch, DiagnosticKind::UnsupportedChar));
                }
            } else if let Some(fvs) = Fvs::from_cp(cp) {
                // Lookup 80 (flag=0x0000): consumes `<hudum_letter> <fvsN.ignored>` only when
                // strictly adjacent and `(cp, joining_position, fvs)` is a defined Hudum variant;
                // Lookup 81 converts every surviving `fvsN.ignored` back to a visible `fvsN` box.
                let valid = i > 0 && {
                    let prev_cp = chars[i - 1] as u32;
                    self.alias_of(prev_cp).is_some()
                        && self.has_variant(prev_cp, positions[i - 1], fvs)
                };
                if !valid {
                    diagnostics.push(Diagnostic::new(i, ch, DiagnosticKind::InvalidFvs));
                }
            } else if (cp == MVS || cp == NNBSP) && !self.mvs_is_consumed(&chars, &positions, i) {
                diagnostics.push(Diagnostic::new(i, ch, DiagnosticKind::InvalidMvs));
            }
        }
        Ok(diagnostics)
    }

    /// Does `hudum.otf` convert the MVS / NNBSP at `m` into a non-error separator (`mvs.narrow`
    /// or `mvs.wide` -> `nbspace` + `mvs.ignored`), rather than leaving a visible `mvs` / `nnbsp`
    /// error box? Mirrors Lookups 45, 46, 67, and 68 verbatim.
    fn mvs_is_consumed(&self, chars: &[char], positions: &[Position], m: usize) -> bool {
        let Some(&next_ch) = chars.get(m + 1) else {
            return false;
        };
        let next_cp = next_ch as u32;
        // Lookup 68 (flag=0x0000): immediately followed by any Hudum letter or nirugu -> mvs.wide
        // (or already converted to mvs.narrow / mvs.wide by Lookup 45 / 67).
        if self.alias_of(next_cp).is_some() || next_cp == NIRUGU {
            return true;
        }
        // Only a GDEF mark (FVS, ZWJ, ZWNJ) can be skipped by Lookup 45 (IgnoreMarks) or Lookup
        // 67 (UseMarkFilteringSet @fvs). MVS/NNBSP and unsupported chars (.notdef) are non-marks.
        if !is_gdef_mark(next_cp) {
            return false;
        }

        // Lookup 45 (IgnoreMarks): next non-mark is isolated a/e -> mvs.narrow.
        if let Some(j) = (m + 1..chars.len()).find(|&idx| !is_gdef_mark(chars[idx] as u32)) {
            if matches!(self.alias_of(chars[j] as u32), Some(Alias::A | Alias::E))
                && positions[j] == Position::Isol
            {
                // Lookup 46 (UseMarkFilteringSet @fvs): reverts mvs.narrow -> mvs iff no FVS sits
                // between `m` and `j`, and an FVS immediately follows `j` (skipping
                // nirugu/zwj/zwnj). When reverted, Lookup 67's ignore rule (`look=[fvs]`) also
                // skips it, and Lookup 68 does not match because `chars[m + 1]` is not a
                // letter/nirugu.
                let first_non_control =
                    (m + 1..chars.len()).find(|&idx| !is_non_fvs_gdef_mark(chars[idx] as u32));
                let next_after_vowel =
                    (j + 1..chars.len()).find(|&idx| !is_non_fvs_gdef_mark(chars[idx] as u32));
                let reverted = first_non_control == Some(j)
                    && next_after_vowel
                        .is_some_and(|idx| Fvs::from_cp(chars[idx] as u32).is_some());
                return !reverted;
            }
        }

        // Lookup 67 (UseMarkFilteringSet @fvs): MVS-headed particle skipping nirugu/zwj/zwnj,
        // with no FVS before, inside, or immediately after the particle's joining chain.
        let mut syms = vec![ParticleSym::Mvs];
        let mut cursor = m + 1;
        let last_letter;
        loop {
            let Some(idx) = (cursor..chars.len()).find(|&k| !is_non_fvs_gdef_mark(chars[k] as u32))
            else {
                return false;
            };
            let Some(alias) = self.alias_of(chars[idx] as u32) else {
                return false;
            };
            let pos = positions[idx];
            let is_first = syms.len() == 1;
            match (is_first, pos) {
                (true, Position::Isol) => {
                    syms.push(ParticleSym::Alias(alias));
                    last_letter = idx;
                    break;
                }
                (true, Position::Init) | (false, Position::Medi) => {
                    syms.push(ParticleSym::Alias(alias));
                    cursor = idx + 1;
                }
                (false, Position::Fina) => {
                    syms.push(ParticleSym::Alias(alias));
                    last_letter = idx;
                    break;
                }
                _ => return false,
            }
        }
        if self.particle(&syms).is_none() {
            return false;
        }
        // Lookup 67's ignore rule blocks when an FVS immediately follows the particle's last
        // letter (skipping nirugu/zwj/zwnj).
        let trailing_fvs = (last_letter + 1..chars.len())
            .find(|&k| !is_non_fvs_gdef_mark(chars[k] as u32))
            .is_some_and(|k| Fvs::from_cp(chars[k] as u32).is_some());
        !trailing_fvs
    }
}
