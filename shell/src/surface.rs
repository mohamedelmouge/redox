//! The drawing surface the shell paints onto.
//!
//! Everything the shell draws goes through this trait, so the renderer can be
//! tested on the host with a recording surface and only `main.rs` needs the
//! window server.

pub type Color = u32;

pub trait Surface {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color);
    fn text(&mut self, x: i32, y: i32, size: i32, color: Color, text: &str);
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
