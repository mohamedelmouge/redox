//! Host-side preview of the shell's real drawing path.
//!
//! Every module below is the shell crate's own source, taken unchanged; the only
//! new code here is a `Surface` that rasterises into a buffer and writes a PPM,
//! standing in for the Orbital window `main.rs` paints into.

#[path = "../../src/desktop.rs"] mod desktop;
#[path = "../../src/font5x7.rs"] mod font5x7;
#[path = "../../src/glyphs.rs"] mod glyphs;
#[path = "../../src/icons.rs"] mod icons;
#[path = "../../src/panel.rs"] mod panel;
#[path = "../../src/render.rs"] mod render;
#[path = "../../src/settings.rs"] mod settings;
#[path = "../../src/startmenu.rs"] mod startmenu;
#[path = "../../src/state.rs"] mod state;
#[path = "../../src/surface.rs"] mod surface;
#[path = "../../src/taskbar.rs"] mod taskbar;
#[path = "../../src/theme.rs"] mod theme;

use render::ShellView;
use surface::{Color, Surface};

struct Buffer {
    w: i32,
    h: i32,
    px: Vec<u32>,
}

impl Buffer {
    fn new(w: i32, h: i32) -> Self {
        Buffer { w, h, px: vec![0u32; (w * h) as usize] }
    }
    fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for yy in y..(y + h) {
            if yy < 0 || yy >= self.h {
                continue;
            }
            for xx in x..(x + w) {
                if xx < 0 || xx >= self.w {
                    continue;
                }
                self.px[(yy * self.w + xx) as usize] = c & 0xFFFFFF;
            }
        }
    }
    fn write_ppm(&self, path: &str) {
        let mut out = Vec::with_capacity((self.w * self.h * 3 + 32) as usize);
        out.extend_from_slice(format!("P6\n{} {}\n255\n", self.w, self.h).as_bytes());
        for p in &self.px {
            out.push((p >> 16) as u8);
            out.push((p >> 8) as u8);
            out.push(*p as u8);
        }
        std::fs::write(path, out).expect("write ppm");
    }
}

impl Surface for Buffer {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.fill(x, y, w, h, color);
    }

    // Same glyph path as main.rs: 5x7 table, one scaled rect per lit pixel.
    fn text(&mut self, x: i32, y: i32, size: i32, color: Color, text: &str) {
        let scale = (size / font5x7::GLYPH_H).max(1);
        let mut cx = x;
        for ch in text.chars() {
            if let Some(g) = font5x7::glyph(ch) {
                for (row, bits) in g.iter().enumerate() {
                    for col in 0..font5x7::GLYPH_W {
                        if bits & (1 << (font5x7::GLYPH_W - 1 - col)) != 0 {
                            self.fill(cx + col * scale, y + row as i32 * scale, scale, scale, color);
                        }
                    }
                }
            }
            cx += font5x7::ADVANCE * scale;
        }
    }
}

fn main() {
    let w = 1024;
    let h = 768;
    // Exactly what main.rs builds at startup: the window list the scheme returns
    // today is empty, so there are no window buttons yet.
    let mut view = ShellView::new(w, h, &[], theme::Theme::Light);
    // Same clock path the binary uses; TZ_OFFSET_MINUTES stands in for the
    // image's /etc/tz_offset_minutes on the host.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    view.clock = icons::hm_from_epoch(secs, icons::tz_offset_minutes());

    let mut buf = Buffer::new(w, h);
    view.paint(&mut buf);
    let out1 = std::env::args().nth(1).unwrap_or_else(|| "desktop.ppm".to_string());
    buf.write_ppm(&out1);

    view.menu_open = true;
    let mut buf2 = Buffer::new(w, h);
    view.paint(&mut buf2);
    let out2 = std::env::args().nth(2).unwrap_or_else(|| "startmenu.ppm".to_string());
    buf2.write_ppm(&out2);

    // A third frame with the tray message the shell shows when a launcher fails.
    view.menu_open = false;
    view.status = Some("could not open /usr/bin/nothing".to_string());
    let mut buf3 = Buffer::new(w, h);
    view.paint(&mut buf3);
    let out3 = std::env::args().nth(3).unwrap_or_else(|| "status.ppm".to_string());
    buf3.write_ppm(&out3);

    println!("wrote desktop.ppm, startmenu.ppm and status.ppm at {}x{}", w, h);
}
