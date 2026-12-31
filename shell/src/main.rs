//! The shell binary: one full-screen Orbital window, painted by `render`, driven
//! by Orbital's events.
//!
//! Everything that decides what to draw lives in the library modules, which are
//! tested on the host. This file only moves pixels and turns events into calls.

use redox_desktop_shell::panel::Rect;
use redox_desktop_shell::render::ShellView;
use redox_desktop_shell::startmenu::Action;
use redox_desktop_shell::surface::{Color as ShellColor, Surface};
use redox_desktop_shell::taskbar::TaskbarHit;
use redox_desktop_shell::theme;
use redox_desktop_shell::desktop;

use orbclient::{Color, EventOption, Renderer, Window};
use redox_desktop_shell::font5x7;
use redox_desktop_shell::icons;

struct OrbitalSurface<'a> {
    window: &'a mut Window,
}

fn to_color(c: ShellColor) -> Color {
    Color::rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

impl<'a> Surface for OrbitalSurface<'a> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: ShellColor) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.window.rect(x, y, w as u32, h as u32, to_color(color));
    }

    /// Text is drawn from the shell's own 5x7 glyph table, one scaled rect per
    /// lit pixel, so the chrome never depends on a font file being installed.
    fn text(&mut self, x: i32, y: i32, size: i32, color: ShellColor, text: &str) {
        let scale = (size / font5x7::GLYPH_H).max(1);
        let mut cx = x;
        for ch in text.chars() {
            if let Some(g) = font5x7::glyph(ch) {
                for (row, bits) in g.iter().enumerate() {
                    for col in 0..font5x7::GLYPH_W {
                        if bits & (1 << (font5x7::GLYPH_W - 1 - col)) != 0 {
                            self.window.rect(
                                cx + col * scale,
                                y + row as i32 * scale,
                                scale as u32,
                                scale as u32,
                                to_color(color),
                            );
                        }
                    }
                }
            }
            cx += font5x7::ADVANCE * scale;
        }
    }
}

/// Ask Orbital for the windows it is compositing: (id, focused, minimised).
/// Until the window-list request exists in the scheme this is empty, which is
/// why the taskbar starts with no window buttons.
fn window_list() -> Vec<(u64, bool, bool)> {
    Vec::new()
}

/// Milliseconds since the Unix epoch, for the desktop's double-click window.
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Start a program. Returns false when it could not be started at all, so the
/// shell can say so instead of leaving the click unanswered.
fn launch(path: &str) -> bool {
    std::process::Command::new(path).spawn().is_ok()
}

/// If the shell cannot start or dies, the desktop must not be left empty: fall
/// back to the launcher this image shipped before the shell existed.
fn fallback() {
    let _ = std::process::Command::new("/usr/bin/launcher").spawn();
}

fn main() {
    let mut window = match Window::new(0, 0, 0, 0, "shell") {
        Some(w) => w,
        None => {
            eprintln!("redox-desktop-shell: could not open a window, starting the launcher");
            fallback();
            return;
        }
    };
    window.set(to_color(theme::LIGHT.desktop_bg));

    let mut view = ShellView::new(
        window.width() as i32,
        window.height() as i32,
        &window_list(),
        theme::Theme::Light,
    );
    let mut dirty = true;
    let mut pointer = (0i32, 0i32);
    let mut left_down = false;

    'outer: loop {
        if dirty {
            // Wall clock for the tray: the image sets the offset in
            // /etc/tz_offset_minutes, and the shell carries no timezone database.
            let secs = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            view.clock = icons::hm_from_epoch(secs, icons::tz_offset_minutes());
            let mut s = OrbitalSurface { window: &mut window };
            view.paint(&mut s);
            window.update();
            dirty = false;
        }

        for event in window.events() {
            match event.to_option() {
                EventOption::Mouse(mouse) => {
                    pointer = (mouse.x, mouse.y);
                    // Hover follows the pointer: work out what it is over and
                    // repaint only when that changes.
                    let (x, y) = pointer;
                    let start = view.taskbar.start.contains(x, y);
                    let pinned = view.taskbar.pinned.iter().position(|r| r.contains(x, y));
                    let row = if view.menu_open {
                        view.menu.rows.iter().position(|r| r.contains(x, y))
                    } else {
                        None
                    };
                    if start != view.hover_start || pinned != view.hover_pinned || row != view.hover_row {
                        view.hover_start = start;
                        view.hover_pinned = pinned;
                        view.hover_row = row;
                        dirty = true;
                    }
                }
                EventOption::Key(key) => {
                    // Escape closes the start menu, as it does everywhere else.
                    if key.pressed && key.character == '\u{1b}' && view.menu_open {
                        view.menu_open = false;
                        view.hover_row = None;
                        dirty = true;
                    }
                }
                EventOption::Button(button) => {
                    // A click is a left press: orbclient reports position and
                    // button state as separate events.
                    let was_down = left_down;
                    left_down = button.left;
                    if !left_down || was_down {
                        continue;
                    }
                    let (x, y) = pointer;
                    match view.taskbar.hit(x, y) {
                        TaskbarHit::Start => {
                            view.menu_open = !view.menu_open;
                            dirty = true;
                        }
                        TaskbarHit::Window(_) => {
                            dirty = true;
                        }
                        _ => {
                            if view.menu_open {
                                if let Some(action) = view.menu.hit(x, y) {
                                    match action {
                                        Action::Launch(path) => {
                                            if !launch(path) {
                                                view.status = Some(format!("could not open {}", path));
                                            } else {
                                                view.status = None;
                                            }
                                        }
                                        Action::Power => {}
                                    }
                                }
                                view.menu_open = false;
                                dirty = true;
                            } else if !view.taskbar.bar.contains(x, y) {
                                let area = Rect::new(0, 0, view.w, view.h - theme::TASKBAR_H);
                                let hit = desktop::ICONS
                                    .iter()
                                    .enumerate()
                                    .find(|(i, _)| desktop::cell(*i, area).contains(x, y))
                                    .map(|(i, _)| i);
                                if let Some(i) = view.desktop.click(hit, now_ms()) {
                                    let path = desktop::ICONS[i].path;
                                    if !launch(path) {
                                        view.status = Some(format!("could not open {}", path));
                                    } else {
                                        view.status = None;
                                    }
                                }
                                dirty = true;
                            }
                        }
                    }
                }
                EventOption::Quit(_) => break 'outer,
                _ => {}
            }
        }
    }

    // The loop only ends if the window server went away; do not leave the
    // screen empty behind us.
    fallback();
}
