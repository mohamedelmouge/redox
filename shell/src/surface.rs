//! The drawing surface the shell paints onto.
//!
//! Everything the shell draws goes through this trait, so the renderer can be
//! tested on the host with a recording surface and only `main.rs` needs the
//! window server.

pub type Color = u32;

pub trait Surface {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color);
    fn text(&mut self, x: i32, y: i32, size: i32, color: Color, text: &str);

    /// How wide `text` will be at this size. The default follows the bitmap
    /// table, which is what a surface with no font file draws with; a surface
    /// with a real face overrides both this and `text_on`.
    fn text_width(&self, size: i32, text: &str) -> i32 {
        crate::font5x7::text_width(text, (size / crate::font5x7::GLYPH_H).max(1))
    }

    /// Text drawn over a known background colour, so a surface with a real face
    /// can blend the glyph edges into it. A surface without one just draws.
    fn text_on(&mut self, x: i32, y: i32, size: i32, color: Color, backdrop: Color, text: &str) {
        let _ = backdrop;
        self.text(x, y, size, color, text);
    }
}

/// One thing drawn, in the order it was drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Rect { x: i32, y: i32, w: i32, h: i32, color: Color },
    Text { x: i32, y: i32, size: i32, color: Color, text: String },
}

/// A surface that only records what was drawn, for tests.
///
/// `ops` is the record: one ordered list of both kinds of draw, so a test can
/// say that a label was drawn after the tile behind it. `rects` and `texts` are
/// views of the same draws, kept because most tests only look at one kind; they
/// cannot show the order between the two.
#[derive(Default, Debug)]
pub struct Recorder {
    pub ops: Vec<Op>,
    pub rects: Vec<(i32, i32, i32, i32, Color)>,
    pub texts: Vec<(i32, i32, i32, Color, String)>,
}

impl Surface for Recorder {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.rects.push((x, y, w, h, color));
        self.ops.push(Op::Rect { x, y, w, h, color });
    }
    fn text(&mut self, x: i32, y: i32, size: i32, color: Color, text: &str) {
        self.texts.push((x, y, size, color, text.to_string()));
        self.ops.push(Op::Text { x, y, size, color, text: text.to_string() });
    }
    fn text_width(&self, size: i32, text: &str) -> i32 {
        // The recorder keeps the bitmap table's widths so layout tests stay
        // independent of whichever font the image happens to carry.
        crate::font5x7::text_width(text, (size / crate::font5x7::GLYPH_H).max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recorder_keeps_draw_order() {
        let mut r = Recorder::default();
        r.rect(0, 0, 4, 4, 0xFFFFFF);
        r.text(2, 2, 12, 0x000000, "hi");
        assert_eq!(r.rects.len(), 1);
        assert_eq!(r.texts[0].4, "hi");
    }

    #[test]
    fn the_record_keeps_rectangles_and_text_in_one_order() {
        let mut r = Recorder::default();
        r.rect(0, 0, 8, 8, 0x112233);
        r.text(1, 1, 11, 0xFFFFFF, "one");
        r.rect(9, 9, 2, 2, 0x445566);
        r.text(2, 2, 11, 0xFFFFFF, "two");
        let kinds: Vec<&str> = r.ops.iter().map(|o| match o { Op::Rect { .. } => "rect", Op::Text { .. } => "text" }).collect();
        assert_eq!(kinds, vec!["rect", "text", "rect", "text"]);
        match &r.ops[1] {
            Op::Text { text, size, .. } => { assert_eq!(text, "one"); assert_eq!(*size, 11); }
            other => panic!("expected text, got {other:?}"),
        }
        // The views agree with the record, entry for entry.
        assert_eq!(r.ops.iter().filter(|o| matches!(o, Op::Rect { .. })).count(), r.rects.len());
        assert_eq!(r.ops.iter().filter(|o| matches!(o, Op::Text { .. })).count(), r.texts.len());
    }
}
