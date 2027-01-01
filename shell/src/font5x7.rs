//! A 5x7 bitmap font drawn by the shell itself.
//!
//! The shell's own chrome (start button, clock, menu labels) must not depend on
//! a font file being present, so the glyphs are data here. Uppercase, digits and
//! the few punctuation marks the chrome uses; each glyph is seven rows of five
//! bits, top row first.
//!
//! This is the fallback, not the face: when any font file in the image parses,
//! the shell draws with that and this table is only used by a shell that found
//! no font at all. Two limits follow, and both are deliberate rather than
//! unfinished work:
//!
//! - There is no lowercase of its own. `glyph` upper-cases its argument, so
//!   "Files" draws as "FILES". Seven rows of five bits cannot carry a
//!   lowercase alphabet that reads well at this size, and a fallback that
//!   looks consistent beats one that looks half drawn.
//! - There are no non-Latin glyphs. A character with no glyph here draws
//!   nothing and still takes an advance, so a label in a script this table does
//!   not cover comes out blank rather than garbled. Covering other scripts
//!   needs a real face, which is why `face::IMAGE_FONTS` is tried first.

pub const GLYPH_W: i32 = 5;
pub const GLYPH_H: i32 = 7;
pub const ADVANCE: i32 = 6;

pub fn glyph(c: char) -> Option<[u8; 7]> {
    let g = match c.to_ascii_uppercase() {
        ' ' => [0b00000, 0, 0, 0, 0, 0, 0],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        '3' => [0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        _ => return None,
    };
    Some(g)
}

/// Width in pixels of `text` at the given scale.
pub fn text_width(text: &str, scale: i32) -> i32 {
    text.chars().count() as i32 * ADVANCE * scale
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_seven_rows_of_five_bits() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789:. -".chars() {
            let g = glyph(c).unwrap_or_else(|| panic!("missing glyph for {c}"));
            assert_eq!(g.len(), GLYPH_H as usize);
            for row in g {
                assert_eq!(row & !0b11111, 0, "row wider than five bits in {c}");
            }
        }
    }

    #[test]
    fn lower_case_uses_the_upper_case_glyph() {
        assert_eq!(glyph('a'), glyph('A'));
    }

    #[test]
    fn unknown_characters_have_no_glyph() {
        assert!(glyph('@').is_none());
    }

    #[test]
    fn a_character_the_table_does_not_have_draws_nothing_but_still_takes_space() {
        // The documented limit: no glyph for a non-Latin character, but the
        // width still counts it, so layout stays predictable.
        assert!(glyph('\u{4e2d}').is_none());
        assert!(glyph('\u{0416}').is_none());
        assert_eq!(text_width("\u{4e2d}", 1), ADVANCE);
        // Lowercase is drawn as uppercase rather than dropped.
        assert_eq!(glyph('f'), glyph('F'));
    }

    #[test]
    fn text_width_scales_with_length_and_scale() {
        assert_eq!(text_width("AB", 1), 12);
        assert_eq!(text_width("AB", 2), 24);
        assert_eq!(text_width("", 3), 0);
    }
}
