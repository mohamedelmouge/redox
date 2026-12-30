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

struct OrbitalSurface<'a> {
    window: &'a mut Window,
    font: orbfont::Font,
}

fn to_color(c: ShellColor) -> Color {
    Color::rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

impl<'a> Surface for OrbitalSurface<'a> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: ShellColor) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.window.rect(x as u32, y as u32, w as u32, h as u32, to_color(color));
    }

    fn text(&mut self, x: i32, y: i32, size: i32, color: ShellColor, text: &str) {
        let img = self.font.render(text, size as f32);
        self.window
            .image(x as u32, y as u32, img.width(), img.height(), img.data());
        let _ = color;
    }
}

/// Ask Orbital for the windows it is compositing: (id, focused, minimised).
/// Until the window-list request exists in the scheme this is empty, which is
/// why the taskbar starts with no window buttons.
fn window_list() -> Vec<(u64, bool, bool)> {
    Vec::new()
}

fn launch(path: &str) {
    let _ = std::process::Command::new(path).spawn();
}

fn main() {
    let mut window = Window::new(0, 0, 0, 0, "shell").expect("open shell window");
    window.set(to_color(theme::LIGHT.desktop_bg));
    let font = orbfont::Font::find(None, None, None).expect("find a font");

    let mut view = ShellView::new(
        window.width() as i32,
        window.height() as i32,
        &window_list(),
        theme::Theme::Light,
    );
    let mut dirty = true;

    'outer: loop {
        if dirty {
            let mut s = OrbitalSurface { window: &mut window, font: font.clone() };
            view.paint(&mut s);
            window.update();
            dirty = false;
        }

        for event in window.events() {
            match event.to_option() {
                EventOption::Mouse(mouse) => {
                    let (x, y) = (mouse.x, mouse.y);
                    if !mouse.left {
                        continue;
                    }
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
                EventOption::Quit(_) => break 'outer,
                _ => {}
            }
        }
    }
}
