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

use orbclient::{Color, EventOption, Renderer, Window, WindowFlag, K_DOWN, K_ENTER, K_ESC, K_F1, K_SUPER, K_UP};
use redox_desktop_shell::font5x7;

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

/// Hours and minutes for the taskbar. Redox keeps UTC, so an offset in /etc/tz
/// (a whole number of hours, written by whoever built the image) is added when
/// it is there. Without that file the clock is UTC.
fn wall_clock() -> (u8, u8) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let offset = std::fs::read_to_string("/etc/tz")
        .ok()
        .and_then(|s| s.trim().parse::<i64>().ok())
        .unwrap_or(0);
    let minutes = (secs / 60) as i64 + offset * 60;
    let day = 24 * 60;
    let local = minutes.rem_euclid(day) as u64;
    ((local / 60) as u8, (local % 60) as u8)
}

fn launch(path: &str) {
    let _ = std::process::Command::new(path).spawn();
}

/// If the shell cannot start or dies, the desktop must not be left empty: fall
/// back to the launcher this image shipped before the shell existed.
fn fallback() {
    let _ = std::process::Command::new("/usr/bin/launcher").spawn();
}

fn main() {
    // orbclient maps the window buffer inside Window::new, so a zero-sized
    // window asks for a zero-length mapping and the kernel refuses it
    // (EINVAL). Ask the display for its size first.
    let (screen_w, screen_h) = match orbclient::get_display_size() {
        Ok((w, h)) if w > 0 && h > 0 => (w, h),
        _ => (1024, 768),
    };
    // Ask to be the front window: without a window manager nothing else hands
    // the desktop window keyboard focus, and an unfocused window gets no keys.
    let mut window = match Window::new_flags(0, 0, screen_w, screen_h, "shell", &[WindowFlag::Front]) {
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
    let mut shown_clock = (0u8, 0u8);

    'outer: loop {
        // The taskbar clock is the wall clock, not a placeholder: recompute it
        // every pass and repaint when the minute turns over.
        view.clock = wall_clock();
        if view.clock != shown_clock {
            shown_clock = view.clock;
            dirty = true;
        }

        if dirty {
            let mut s = OrbitalSurface { window: &mut window };
            view.paint(&mut s);
            window.update();
            dirty = false;
        }

        for event in window.events() {
            match event.to_option() {
                EventOption::Mouse(mouse) => {
                    pointer = (mouse.x, mouse.y);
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
                            view.menu_toggle();
                            dirty = true;
                        }
                        TaskbarHit::Window(_) => {
                            dirty = true;
                        }
                        _ => {
                            if view.menu_open {
                                if let Some(action) = view.menu.hit(x, y) {
                                    match action {
                                        Action::Launch(path) => launch(path),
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
                                if let Some(i) = view.desktop.click(hit, 0) {
                                    launch(desktop::ICONS[i].path);
                                }
                                dirty = true;
                            }
                        }
                    }
                }
                EventOption::Key(key) => {
                    // Keyboard reaches the shell even when no pointer is
                    // available, so the menu has to be usable from it: Super or
                    // Escape toggles, the arrows move, Enter launches.
                    if !key.pressed {
                        continue;
                    }
                    view.last_keys.push(key.scancode);
                    if view.last_keys.len() > 4 {
                        view.last_keys.remove(0);
                    }
                    dirty = true;
                    match key.scancode {
                        // Super is the usual key, but a window server that
                        // does not deliver modifier keys leaves the menu
                        // unreachable, so F1 opens it as well.
                        K_SUPER | K_F1 => {
                            view.menu_toggle();
                            dirty = true;
                        }
                        K_ESC => {
                            if view.menu_open {
                                view.menu_toggle();
                                dirty = true;
                            }
                        }
                        K_UP if view.menu_open => {
                            view.menu_move(-1);
                            dirty = true;
                        }
                        K_DOWN if view.menu_open => {
                            view.menu_move(1);
                            dirty = true;
                        }
                        K_ENTER if view.menu_open => {
                            if let Some(action) = view.menu_activate() {
                                match action {
                                    Action::Launch(path) => launch(path),
                                    Action::Power => {}
                                }
                            }
                            view.menu_toggle();
                            dirty = true;
                        }
                        _ => {}
                    }
                }
                EventOption::Quit(_) => break 'outer,
                _ => {}
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    // The loop only ends if the window server went away; do not leave the
    // screen empty behind us.
    fallback();
}
