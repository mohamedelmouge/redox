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

/// A surface that only records what was drawn, for tests.
#[derive(Default, Debug)]
pub struct Recorder {
    pub rects: Vec<(i32, i32, i32, i32, Color)>,
    pub texts: Vec<(i32, i32, i32, Color, String)>,
}

impl Surface for Recorder {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.rects.push((x, y, w, h, color));
    }
    fn text(&mut self, x: i32, y: i32, size: i32, color: Color, text: &str) {
        self.texts.push((x, y, size, color, text.to_string()));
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
}
