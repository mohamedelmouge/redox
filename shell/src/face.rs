//! A real typeface for the chrome.
//!
//! The shell used to draw every label from a 5x7 bitmap table, which is why its
//! text looked nothing like a desktop font. This module rasterizes a TrueType
//! face with `rusttype`, keeps the coverage of each glyph for each pixel size,
//! and measures real advances, so the chrome can lay text out from the font
//! instead of from a fixed 6-pixel step.
//!
//! `rusttype` is used directly rather than `orbfont`: orbfont 0.4 depends on
//! orbclient 0.4, and the shell draws into an orbclient 0.3 window.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rusttype::{point, Font, Scale};

/// One rasterized glyph: where it sits relative to the pen and the baseline,
/// and its coverage, row-major, `w * h` bytes.
pub struct Glyph {
    pub advance: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub cov: Vec<u8>,
}

/// The glyph cache is bounded. The shell draws a handful of strings at a
/// handful of sizes, so it normally holds a few dozen entries; a cap only
/// matters if something draws a lot of different text at many sizes, and then
/// a bounded cache is the difference between a slow shell and a dead one.
const MAX_CACHED_GLYPHS: usize = 1024;
/// Coverage bytes are the expensive half: one glyph at 20 px is a few hundred
/// bytes, at 60 px a few thousand.
const MAX_CACHED_BYTES: usize = 4 << 20;
/// Sizes outside this range are drawn but not kept: a size of zero has no
/// glyph, and a size in the thousands would make one entry cost megabytes.
const CACHE_MIN_PX: i32 = 1;
const CACHE_MAX_PX: i32 = 96;

/// Whether a glyph at this size may be cached at all.
fn cacheable_px(px: i32) -> bool {
    (CACHE_MIN_PX..=CACHE_MAX_PX).contains(&px)
}

/// Whether a cache holding `entries` glyphs and `bytes` of coverage has room
/// for one more of `add` bytes.
fn has_room(entries: usize, bytes: usize, add: usize) -> bool {
    entries < MAX_CACHED_GLYPHS && bytes.saturating_add(add) <= MAX_CACHED_BYTES
}

pub struct Face {
    font: Font<'static>,
    glyphs: RefCell<HashMap<(char, i32), Rc<Glyph>>>,
    ascents: RefCell<HashMap<i32, i32>>,
    /// Running total of coverage bytes in `glyphs`, kept so the cap can be
    /// checked without summing the map on every glyph.
    cache_bytes: std::cell::Cell<usize>,
    /// Size of the font file this face was built from, kept so the shell can
    /// say what the face actually costs it.
    data_len: usize,
}

/// Font files the image already carries, best first. The first one that parses
/// wins; a shell with none of them falls back to the bitmap table.
pub const IMAGE_FONTS: [&str; 4] = [
    // Selawik is Microsoft's open replacement for Segoe UI, drawn to the same
    // metrics; it is the closest free face to what Windows ships.
    "/usr/share/fonts/selawik.ttf",
    "/usr/share/fonts/Sans/Fira/Regular.ttf",
    "/usr/share/fonts/Sans/Fira/Medium.ttf",
    "/usr/share/fonts/Mono/Fira/Regular.ttf",
];

impl Face {
    pub fn from_bytes(data: Vec<u8>) -> Option<Face> {
        let data_len = data.len();
        let font = Font::try_from_vec(data)?;
        Some(Face {
            font,
            glyphs: RefCell::new(HashMap::new()),
            ascents: RefCell::new(HashMap::new()),
            cache_bytes: std::cell::Cell::new(0),
            data_len,
        })
    }

    /// Bytes of font file held in memory.
    pub fn data_len(&self) -> usize {
        self.data_len
    }

    /// Bytes of rasterized glyph coverage cached so far. Grows with the number
    /// of distinct characters drawn at each size, and is capped: see
    /// `MAX_CACHED_GLYPHS` and `MAX_CACHED_BYTES`.
    pub fn cache_len(&self) -> usize {
        self.cache_bytes.get()
    }

    /// Distinct glyphs cached, for the same line of accounting.
    pub fn cache_count(&self) -> usize {
        self.glyphs.borrow().len()
    }

    pub fn from_path(path: &str) -> Option<Face> {
        Face::from_bytes(std::fs::read(path).ok()?)
    }

    /// The first face the image has, or `None` when there is no font file at all.
    pub fn from_image() -> Option<(Face, String)> {
        for path in IMAGE_FONTS {
            if let Some(face) = Face::from_path(path) {
                return Some((face, path.to_string()));
            }
        }
        None
    }

    /// Distance from the top of a line to the baseline, in pixels.
    pub fn ascent(&self, px: i32) -> i32 {
        if let Some(a) = self.ascents.borrow().get(&px) {
            return *a;
        }
        let v = self.font.v_metrics(Scale::uniform(px as f32));
        let a = v.ascent.round() as i32;
        self.ascents.borrow_mut().insert(px, a);
        a
    }

    fn glyph(&self, ch: char, px: i32) -> Rc<Glyph> {
        if let Some(g) = self.glyphs.borrow().get(&(ch, px)) {
            return Rc::clone(g);
        }
        let scale = Scale::uniform(px as f32);
        let ascent = self.ascent(px) as f32;
        let mut buf = [0u8; 4];
        let text = ch.encode_utf8(&mut buf);
        let mut advance = 0;
        let mut placed = None;
        for g in self.font.layout(text, scale, point(0.0, ascent)) {
            advance = g.unpositioned().h_metrics().advance_width.round() as i32;
            if let Some(bb) = g.pixel_bounding_box() {
                let (w, h) = (bb.width(), bb.height());
                let mut cov = vec![0u8; (w * h) as usize];
                g.draw(|gx, gy, c| {
                    let (gx, gy) = (gx as i32, gy as i32);
                    if gx < w && gy < h {
                        cov[(gy * w + gx) as usize] = (c * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                });
                placed = Some(Glyph { advance, x: bb.min.x, y: bb.min.y, w, h, cov });
            }
        }
        let g = Rc::new(placed.unwrap_or(Glyph { advance, x: 0, y: 0, w: 0, h: 0, cov: Vec::new() }));
        if cacheable_px(px) {
            let mut map = self.glyphs.borrow_mut();
            // A full cache is dropped whole rather than evicted one entry at a
            // time: the working set is a few dozen glyphs, so a full cache means
            // something unusual drew a lot of text, and refilling costs one
            // pass. Dropping everything keeps the bookkeeping at one counter.
            if !has_room(map.len(), self.cache_bytes.get(), g.cov.len()) {
                map.clear();
                self.cache_bytes.set(0);
            }
            self.cache_bytes.set(self.cache_bytes.get() + g.cov.len());
            map.insert((ch, px), Rc::clone(&g));
        }
        g
    }

    /// How wide `text` is at this pixel size, in pixels.
    pub fn text_width(&self, px: i32, text: &str) -> i32 {
        text.chars().map(|ch| self.glyph(ch, px).advance).sum()
    }

    /// Visit every lit pixel of `text` with its coverage, positioned for a pen
    /// at `x` on baseline `baseline`.
    pub fn draw(&self, px: i32, x: i32, baseline: i32, text: &str, mut f: impl FnMut(i32, i32, u8)) {
        let mut pen = x;
        for ch in text.chars() {
            let g = self.glyph(ch, px);
            for row in 0..g.h {
                for col in 0..g.w {
                    let c = g.cov[(row * g.w + col) as usize];
                    if c != 0 {
                        f(pen + g.x + col, baseline + g.y + row, c);
                    }
                }
            }
            pen += g.advance;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glyph_cache_is_bounded() {
        // The cap is a policy, so it is tested as one: a cache at the entry
        // limit has no room, a cache at the byte limit has no room, and one
        // byte under either still does.
        assert!(has_room(0, 0, 1));
        assert!(!has_room(MAX_CACHED_GLYPHS, 0, 1));
        assert!(has_room(MAX_CACHED_GLYPHS - 1, 0, 1));
        assert!(!has_room(0, MAX_CACHED_BYTES, 1));
        assert!(has_room(0, MAX_CACHED_BYTES - 1, 1));
        // Adding a size that would overflow the counter must not panic.
        assert!(!has_room(0, usize::MAX, 1));
    }

    #[test]
    fn only_plausible_sizes_are_cached() {
        assert!(!cacheable_px(0));
        assert!(!cacheable_px(-12));
        assert!(cacheable_px(11));
        assert!(cacheable_px(CACHE_MAX_PX));
        assert!(!cacheable_px(CACHE_MAX_PX + 1));
        assert!(!cacheable_px(i32::MAX));
    }

    /// A face from the host's own fonts, so the tests need nothing from the
    /// image. Returns `None` when the host has no TrueType file to try.
    fn host_face() -> Option<Face> {
        for p in [
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/noto/NotoSerif-Regular.ttf",
        ] {
            if let Some(f) = Face::from_path(p) {
                return Some(f);
            }
        }
        None
    }

    #[test]
    fn widths_follow_the_font_not_a_fixed_step() {
        let Some(face) = host_face() else { return };
        let narrow = face.text_width(13, "iii");
        let wide = face.text_width(13, "WWW");
        assert!(narrow < wide, "iii {narrow} should be narrower than WWW {wide}");
        assert_eq!(face.text_width(13, ""), 0);
    }

    #[test]
    fn a_letter_has_lit_pixels() {
        let Some(face) = host_face() else { return };
        let mut lit = 0;
        face.draw(13, 0, 12, "A", |_, _, _| lit += 1);
        assert!(lit > 10, "only {lit} lit pixels for A");
    }

    #[test]
    fn a_missing_font_is_none_not_a_panic() {
        assert!(Face::from_path("/nonexistent/font.ttf").is_none());
        assert!(Face::from_bytes(vec![0, 1, 2, 3]).is_none());
    }
}
