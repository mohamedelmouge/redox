//! Icon shapes, drawn from rects so the shell never depends on image files.
//!
//! Each glyph is a small arrangement of rectangles inside the icon box: a
//! terminal prompt, a folder, a document, a picture and a gear. They take their
//! colours from the palette, so both themes get the same shapes.

use crate::panel::Rect;
use crate::surface::Surface;
use crate::theme::Palette;

/// Pinned taskbar slots, in order: terminal, files, editor, settings.
pub const PINNED: [u8; 4] = [1, 2, 3, 5];

/// Draw the glyph for `kind` filling `r`. Unknown kinds get a plain tile.
pub fn draw(s: &mut dyn Surface, kind: u8, r: Rect, p: &Palette) {
    if r.w < 8 || r.h < 8 {
        return;
    }
    match kind {
        1 => terminal(s, r, p),
        2 => folder(s, r, p),
        3 => document(s, r, p),
        4 => picture(s, r, p),
        5 => gear(s, r, p),
        _ => s.rect(r.x, r.y, r.w, r.h, p.surface),
    }
}

/// The body every glyph sits in, so icons read as one set.
fn tile(s: &mut dyn Surface, r: Rect, p: &Palette) {
    s.rect(r.x, r.y, r.w, r.h, p.surface);
    s.rect(r.x, r.y, r.w, 1, p.border);
    s.rect(r.x, r.y + r.h - 1, r.w, 1, p.border);
}

/// A dark screen with a prompt and a cursor: the terminal.
fn terminal(s: &mut dyn Surface, r: Rect, p: &Palette) {
    tile(s, r, p);
    let pad = (r.w / 8).max(2);
    let body = Rect::new(r.x + pad, r.y + pad, r.w - pad * 2, r.h - pad * 2);
    s.rect(body.x, body.y, body.w, body.h, p.text);
    let stroke = (body.w / 12).max(1);
    // ">" chevron.
    let cx = body.x + stroke * 2;
    let cy = body.y + body.h / 2 - stroke * 2;
    for i in 0..4 {
        s.rect(cx + i * stroke, cy + i * stroke, stroke, stroke, p.on_accent);
        s.rect(cx + i * stroke, cy + (7 - i) * stroke, stroke, stroke, p.on_accent);
    }
    // "_" cursor.
    s.rect(body.x + body.w / 2, body.y + body.h - stroke * 3, stroke * 4, stroke, p.on_accent);
}

/// A folder with its tab: files.
fn folder(s: &mut dyn Surface, r: Rect, p: &Palette) {
    tile(s, r, p);
    let pad = (r.w / 8).max(2);
    let w = r.w - pad * 2;
    let h = r.h - pad * 2;
    let tab_h = (h / 4).max(2);
    s.rect(r.x + pad, r.y + pad, w / 2, tab_h, p.accent_hover);
    s.rect(r.x + pad, r.y + pad + tab_h, w, h - tab_h, p.accent);
    s.rect(r.x + pad, r.y + pad + tab_h, w, 1, p.on_accent);
}

/// A page with lines and a folded corner: a document.
fn document(s: &mut dyn Surface, r: Rect, p: &Palette) {
    tile(s, r, p);
    let pad = (r.w / 7).max(2);
    let page = Rect::new(r.x + pad, r.y + pad, r.w - pad * 2, r.h - pad * 2);
    s.rect(page.x, page.y, page.w, page.h, p.on_accent);
    s.rect(page.x, page.y, page.w, 1, p.border);
    s.rect(page.x, page.y, 1, page.h, p.border);
    s.rect(page.x + page.w - 1, page.y, 1, page.h, p.border);
    s.rect(page.x, page.y + page.h - 1, page.w, 1, p.border);
    // Folded corner.
    let f = (page.w / 4).max(2);
    s.rect(page.x + page.w - f, page.y, f, f, p.surface_hover);
    // Text lines.
    let line_h = (page.h / 12).max(1);
    for i in 0..4 {
        let y = page.y + f + line_h * (2 + i * 2);
        let len = if i == 3 { page.w / 2 } else { page.w - f };
        s.rect(page.x + line_h, y, len - line_h, line_h, p.text_muted);
    }
}

/// A framed picture with a sun and a hill: images.
fn picture(s: &mut dyn Surface, r: Rect, p: &Palette) {
    tile(s, r, p);
    let pad = (r.w / 8).max(2);
    let frame = Rect::new(r.x + pad, r.y + pad, r.w - pad * 2, r.h - pad * 2);
    // White frame, sky inside.
    s.rect(frame.x, frame.y, frame.w, frame.h, p.on_accent);
    let b = (frame.w / 16).max(1);
    let sky = Rect::new(frame.x + b, frame.y + b, frame.w - b * 2, frame.h - b * 2);
    s.rect(sky.x, sky.y, sky.w, sky.h, p.accent);
    // Sun in the corner.
    let sun = (sky.w / 6).max(2);
    s.rect(sky.x + sky.w - sun * 2, sky.y + sun / 2, sun, sun, p.on_accent);
    // Two hills, stepped so they read as slopes at any size.
    let base = sky.y + sky.h;
    let steps = 6;
    let sw = (sky.w / steps).max(1);
    for i in 0..steps {
        let x = sky.x + i * sw;
        let h = ((i + 1) * (sky.h / 2)) / steps;
        s.rect(x, base - h, sw, h, p.accent_hover);
    }
    for i in 0..steps {
        let x = sky.x + sky.w / 2 + i * sw;
        if x + sw > sky.x + sky.w {
            break;
        }
        let h = ((steps - i) * (sky.h / 2)) / steps;
        s.rect(x, base - h, sw, h, p.surface_active);
    }
}

/// A gear: a ring with teeth and a hole through the middle.
fn gear(s: &mut dyn Surface, r: Rect, p: &Palette) {
    tile(s, r, p);
    let cx = r.x + r.w / 2;
    let cy = r.y + r.h / 2;
    let rad = (r.w.min(r.h) / 3).max(5);
    let tooth = (rad / 2).max(2);
    let mut disc = |s: &mut dyn Surface, col: u32| {
        // A disc built from three overlapping rects, so no curve maths is needed.
        s.rect(cx - rad, cy - rad * 3 / 4, rad * 2, rad * 3 / 2, col);
        s.rect(cx - rad * 3 / 4, cy - rad, rad * 3 / 2, rad * 2, col);
        s.rect(cx - rad * 4 / 5, cy - rad * 4 / 5, rad * 8 / 5, rad * 8 / 5, col);
    };
    disc(s, p.text_muted);
    // Teeth sit outside the disc, at the four axes and four diagonals.
    for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
        let t = if dx == 0 || dy == 0 { tooth } else { tooth * 3 / 4 };
        let x = cx + dx * (rad + t / 2) - t / 2;
        let y = cy + dy * (rad + t / 2) - t / 2;
        s.rect(x, y, t, t, p.text_muted);
    }
    disc(s, p.text_muted);
    // Hole.
    let hole = (rad / 2).max(3);
    s.rect(cx - hole / 2, cy - hole / 2, hole, hole, p.surface);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::Recorder;
    use crate::theme;

    #[test]
    fn every_kind_draws_something() {
        for kind in 1..=5u8 {
            let mut r = Recorder::default();
            draw(&mut r, kind, Rect::new(0, 0, 64, 64), &theme::LIGHT);
            assert!(r.rects.len() > 3, "kind {} drew {} rects", kind, r.rects.len());
        }
    }

    #[test]
    fn glyphs_stay_inside_the_box() {
        let box_ = Rect::new(10, 20, 64, 64);
        for kind in 1..=5u8 {
            let mut r = Recorder::default();
            draw(&mut r, kind, box_, &theme::LIGHT);
            for (x, y, w, h, _) in &r.rects {
                assert!(*x >= box_.x && *y >= box_.y, "kind {} starts outside", kind);
                assert!(*x + *w <= box_.right(), "kind {} spills right", kind);
                assert!(*y + *h <= box_.bottom(), "kind {} spills down", kind);
            }
        }
    }
}
