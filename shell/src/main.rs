//! The shell binary: one full-screen Orbital window, painted by `render`, driven
//! by Orbital's events.
//!
//! Everything that decides what to draw lives in the library modules, which are
//! tested on the host. This file only moves pixels and turns events into calls.

use redox_desktop_shell::render::ShellView;
use redox_desktop_shell::startmenu::{self, Action};
use redox_desktop_shell::surface::{Color, Surface};
use redox_desktop_shell::taskbar::TaskbarHit;
use redox_desktop_shell::theme;

use orbclient::{Event, EventOption, Renderer, Window};

struct OrbitalSurface<'a> {
    window: &'a mut Window,
    font: orbfont::Font,
}

impl<'a> Surface for OrbitalSurface<'a> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.window.rect(x, y, w.max(0), h.max(0), Color::rgb((color >> 16) as u8, (color >> 8) as u8, color as u8));
    }

    fn text(&mut self, x: i32, y: i32, size: i32, color: Color, text: &str) {
        let img = self.font.render(text, orbfont::Scale::new(size as f32));
        self.window.image(x, y, &img);
        let _ = color;
    }
}

/// Ask Orbital for the windows it is compositing. Returns (id, focused, minimised).
/// Until the window-list request exists in the scheme this returns an empty list,
/// which is why the taskbar starts with no window buttons.
fn window_list() -> Vec<(u64, bool, bool)> {
    Vec::new()
}

fn launch(path: &str) {
    // Orbital hands the new program a window; the shell only asks for it.
    let _ = std::process::Command::new(path).spawn();
}

fn main() {
    let mut window = Window::new(0, 0, 0, 0, &["shell"]).expect("open shell window");
    window.set(theme::LIGHT.desktop_bg);
    let font = orbfont::Font::find(None, None, None).expect("find a font");

    let mut view = ShellView::new(window.width() as i32, window.height() as i32, &window_list(), theme::Theme::Light);
    let mut dirty = true;

    loop {
        if dirty {
            let mut s = OrbitalSurface { window: &mut window, font: font.clone() };
            view.paint(&mut s);
            window.sync();
            dirty = false;
        }

        for event in window.events() {
            match event.to_event() {
                Event::Mouse { x, y, left, .. } => {
                    let (x, y) = (x as i32, y as i32);
                    match view.taskbar.hit(x, y) {
                        TaskbarHit::Start if left => {
                            view.menu_open = !view.menu_open;
                            dirty = true;
                        }
                        TaskbarHit::Window(_) if left => {
                            // Focus or restore that window once the window list exists.
                            dirty = true;
                        }
                        TaskbarHit::None if left && view.menu_open => {
                            if let Some(action) = view.menu.hit(x, y) {
                                match action {
                                    Action::Launch(path) => launch(path),
                                    Action::Power => {}
                                }
                                view.menu_open = false;
                                dirty = true;
                            } else {
                                view.menu_open = false;
                                dirty = true;
                            }
                        }
                        _ => {}
                    }

                    if !view.taskbar.bar.contains(x, y) && !(view.menu_open && view.menu.panel.contains(x, y)) {
                        let area = redox_desktop_shell::panel::Rect::new(
                            0,
                            0,
                            view.w,
                            view.h - theme::TASKBAR_H,
                        );
                        let hit = redox_desktop_shell::desktop::ICONS
                            .iter()
                            .enumerate()
                            .find(|(i, _)| redox_desktop_shell::desktop::cell(*i, area).contains(x, y))
                            .map(|(i, _)| i);
                        let now = 0u64; // TODO: read the clock once the RTC scheme is wired
                        if let Some(i) = view.desktop.click(hit, now) {
                            launch(redox_desktop_shell::desktop::ICONS[i].path);
                        }
                        dirty = true;
                    }
                }
                Event::Quit | Event::Close(_) => break,
                _ => {}
            }
        }
    }
}
