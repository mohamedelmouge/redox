//! Painting the shell: desktop, taskbar, start menu and window buttons.
//! Takes a `Surface`, so tests drive it with a recorder and the real binary
//! drives it with an Orbital window.

use crate::desktop::{self, DesktopState};
use crate::startmenu::{self, MenuLayout};
use crate::surface::Surface;
use crate::taskbar::{self, TaskbarLayout};
use crate::theme::{self, Palette};

pub struct ShellView {
    pub w: i32,
    pub h: i32,
    pub palette: Palette,
    pub taskbar: TaskbarLayout,
    pub menu_open: bool,
    pub menu: MenuLayout,
    pub desktop: DesktopState,
    pub clock: (u8, u8),
    /// Which menu entry the keyboard is on, when the menu is open.
    pub menu_selected: Option<usize>,
    /// The last few scancodes the window received, shown in the panel.
    /// Diagnostic while the keyboard path is being proven on a real image.
    pub last_keys: Vec<u8>,
}

/// One mark per desktop icon, drawn from rectangles so the shell needs no image
/// files and no font beyond its own. `id` is the number in `desktop::ICONS`.
fn draw_icon_glyph(s: &mut dyn Surface, r: crate::panel::Rect, id: u8, p: Palette) {
    let u = (r.w / 16).max(1);
    let ink = p.accent;
    match id {
        // Terminal: a chevron and a cursor line.
        1 => {
            for i in 0..3 {
                s.rect(r.x + 4 * u + i * u, r.y + 4 * u + i * u, u, u, ink);
                s.rect(r.x + 4 * u + i * u, r.y + 10 * u - i * u, u, u, ink);
            }
            s.rect(r.x + 8 * u, r.y + 11 * u, 5 * u, u, ink);
        }
        // Files: a folder with a tab.
        2 => {
            s.rect(r.x + 3 * u, r.y + 4 * u, 5 * u, 2 * u, ink);
            s.rect(r.x + 3 * u, r.y + 5 * u, 10 * u, 7 * u, ink);
            s.rect(r.x + 4 * u, r.y + 7 * u, 8 * u, 4 * u, p.surface);
        }
        // Editor: a pencil.
        3 => {
            for i in 0..8 {
                s.rect(r.x + 4 * u + i * u, r.y + 11 * u - i * u, u, u, ink);
            }
            s.rect(r.x + 3 * u, r.y + 11 * u, 2 * u, 2 * u, ink);
        }
        // Images: a frame with a sun and a hill.
        4 => {
            s.rect(r.x + 3 * u, r.y + 4 * u, 10 * u, u, ink);
            s.rect(r.x + 3 * u, r.y + 10 * u, 10 * u, u, ink);
            s.rect(r.x + 3 * u, r.y + 4 * u, u, 7 * u, ink);
            s.rect(r.x + 12 * u, r.y + 4 * u, u, 7 * u, ink);
            s.rect(r.x + 5 * u, r.y + 6 * u, 2 * u, 2 * u, ink);
            for i in 0..4 {
                s.rect(r.x + 6 * u + i * u, r.y + 9 * u - i * u, u, u, ink);
            }
        }
        // Settings: a ring with four teeth and a hollow centre.
        _ => {
            // ring: outer square minus the middle
            s.rect(r.x + 5 * u, r.y + 4 * u, 6 * u, 8 * u, ink);
            s.rect(r.x + 4 * u, r.y + 5 * u, 8 * u, 6 * u, ink);
            s.rect(r.x + 6 * u, r.y + 6 * u, 4 * u, 4 * u, p.surface);
            // teeth at the four compass points
            s.rect(r.x + 7 * u, r.y + 2 * u, 2 * u, 2 * u, ink);
            s.rect(r.x + 7 * u, r.y + 12 * u, 2 * u, 2 * u, ink);
            s.rect(r.x + 2 * u, r.y + 7 * u, 2 * u, 2 * u, ink);
            s.rect(r.x + 12 * u, r.y + 7 * u, 2 * u, 2 * u, ink);
        }
    }
}

impl ShellView {
    pub fn new(w: i32, h: i32, windows: &[(u64, bool, bool)], theme: theme::Theme) -> Self {
        let taskbar = taskbar::layout(w, h, windows);
        let menu = startmenu::layout(w, h, taskbar.start);
        ShellView {
            w,
            h,
            palette: theme.palette(),
            taskbar,
            menu_open: false,
            menu,
            desktop: DesktopState::default(),
            clock: (0, 0),
            menu_selected: None,
            last_keys: Vec::new(),
        }
    }

    pub fn paint(&self, s: &mut dyn Surface) {
        let p = self.palette;
        s.rect(0, 0, self.w, self.h, p.desktop_bg);

        // Desktop icons: selected one gets a highlight behind icon and label.
        let area = crate::panel::Rect::new(0, 0, self.w, self.h - theme::TASKBAR_H);
        for (i, _icon) in desktop::ICONS.iter().enumerate() {
            let cell = desktop::cell(i, area);
            let sel = self.desktop.selected == Some(i);
            if sel {
                s.rect(cell.x + 2, cell.y + 2, cell.w - 4, cell.h - 4, p.accent);
            }
            let ir = desktop::icon_rect(cell);
            s.rect(ir.x, ir.y, ir.w, ir.h, p.surface);
            draw_icon_glyph(s, ir, desktop::ICONS[i].icon, p);
            let lr = desktop::label_rect(cell);
            let col = if sel { p.on_accent } else { p.text };
            s.text(lr.x + 2, lr.y, 11, col, desktop::ICONS[i].label);
        }

        // Taskbar.
        s.rect(self.taskbar.bar.x, self.taskbar.bar.y, self.taskbar.bar.w, self.taskbar.bar.h, p.surface);
        s.rect(self.taskbar.bar.x, self.taskbar.bar.y, self.taskbar.bar.w, 1, p.border);
        s.rect(self.taskbar.start.x, self.taskbar.start.y, self.taskbar.start.w, self.taskbar.start.h, p.accent);
        // Centred on the button, measured in the shell's own 5x7 glyphs.
        let label_w = 5 * crate::font5x7::ADVANCE;
        let label_x = self.taskbar.start.x + (self.taskbar.start.w - label_w) / 2;
        let label_y = self.taskbar.start.y + (self.taskbar.start.h - crate::font5x7::GLYPH_H) / 2;
        s.text(label_x, label_y, crate::font5x7::GLYPH_H, p.on_accent, "Start");

        for r in &self.taskbar.pinned {
            s.rect(r.x, r.y, r.w, r.h, p.surface_hover);
        }

        for b in &self.taskbar.windows {
            let bg = if b.focused {
                p.surface_active
            } else if b.minimised {
                p.surface
            } else {
                p.surface_hover
            };
            s.rect(b.rect.x, b.rect.y, b.rect.w, b.rect.h, bg);
            s.rect(b.rect.x, b.rect.y, 2, b.rect.h, if b.focused { p.accent } else { p.border });
        }

        s.rect(self.taskbar.tray.x, self.taskbar.tray.y, self.taskbar.tray.w, self.taskbar.tray.h, p.surface);
        if !self.last_keys.is_empty() {
            let label = self
                .last_keys
                .iter()
                .map(|c| format!("{:02X}", c))
                .collect::<Vec<_>>()
                .join(" ");
            s.text(self.taskbar.tray.x + 2, self.taskbar.tray.y + 7, 13, p.text_muted, &label);
        }
        let (hh, mm) = self.clock;
        s.text(self.taskbar.clock.x + 4, self.taskbar.clock.y + 7, 13, p.text, &format!("{:02}:{:02}", hh, mm));

        if self.menu_open {
            self.paint_menu(s);
        }
    }

    fn paint_menu(&self, s: &mut dyn Surface) {
        let p = self.palette;
        let m = &self.menu;
        s.rect(m.panel.x + 2, m.panel.y + 2, m.panel.w, m.panel.h, p.shadow);
        s.rect(m.panel.x, m.panel.y, m.panel.w, m.panel.h, p.surface);
        s.rect(m.panel.x, m.panel.y, m.panel.w, 1, p.border);
        for (i, r) in m.rows.iter().enumerate() {
            let selected = self.menu_selected == Some(i);
            let bg = if selected { p.accent } else { p.surface };
            let fg = if selected { p.on_accent } else { p.text };
            s.rect(r.x, r.y, r.w, r.h, bg);
            s.rect(r.x + 4, r.y + 6, 16, 16, fg);
            s.text(r.x + 28, r.y + 8, 13, fg, startmenu::APPS[i].label);
        }
        let power_selected = self.menu_selected == Some(startmenu::APPS.len());
        let pbg = if power_selected { p.accent } else { p.surface_hover };
        let pfg = if power_selected { p.on_accent } else { p.text };
        s.rect(m.power.x, m.power.y, m.power.w, m.power.h, pbg);
        s.text(m.power.x + 8, m.power.y + 8, 13, pfg, "Power");
    }
}

impl ShellView {
    /// Move the keyboard selection through the menu, wrapping at both ends.
    pub fn menu_move(&mut self, delta: i32) {
        let n = self.menu.selectable() as i32;
        let current = self.menu_selected.map(|i| i as i32).unwrap_or(-1);
        let next = (current + delta).rem_euclid(n);
        self.menu_selected = Some(next as usize);
    }

    /// The action the keyboard selection points at.
    pub fn menu_activate(&self) -> Option<startmenu::Action> {
        self.menu_selected.and_then(|i| self.menu.action_at(i))
    }

    /// Open or close the menu from the keyboard, keeping the selection honest.
    pub fn menu_toggle(&mut self) {
        self.menu_open = !self.menu_open;
        self.menu_selected = if self.menu_open { Some(0) } else { None };
    }
}

/// The whole screen as one rect list, for callers that want to diff frames.
pub fn frame_rects(view: &ShellView) -> Vec<(i32, i32, i32, i32, u32)> {
    let mut r = crate::surface::Recorder::default();
    view.paint(&mut r);
    r.rects
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::Recorder;

    fn view() -> ShellView {
        ShellView::new(1024, 768, &[(1, true, false), (2, false, true)], theme::Theme::Light)
    }

    #[test]
    fn paints_wallpaper_then_taskbar_then_everything_else() {
        let v = view();
        let mut r = Recorder::default();
        v.paint(&mut r);
        let first = r.rects[0];
        assert_eq!((first.0, first.1, first.2, first.3), (0, 0, 1024, 768));
        assert!(r.rects.len() > 10);
    }

    #[test]
    fn start_button_and_clock_labels_are_drawn() {
        let v = view();
        let mut r = Recorder::default();
        v.paint(&mut r);
        let labels: Vec<&str> = r.texts.iter().map(|t| t.4.as_str()).collect();
        assert!(labels.contains(&"Start"));
        assert!(labels.iter().any(|l| l.contains(':')));
    }

    #[test]
    fn menu_is_only_drawn_when_open() {
        let mut v = view();
        let mut closed = Recorder::default();
        v.paint(&mut closed);
        v.menu_open = true;
        let mut open = Recorder::default();
        v.paint(&mut open);
        assert!(open.rects.len() > closed.rects.len());
        let labels: Vec<&str> = open.texts.iter().map(|t| t.4.as_str()).collect();
        assert!(labels.contains(&"Power"));
    }

    #[test]
    fn focused_window_button_is_highlighted() {
        let v = view();
        let mut r = Recorder::default();
        v.paint(&mut r);
        let accent_strip = r.rects.iter().filter(|x| x.4 == v.palette.accent && x.2 == 2).count();
        assert_eq!(accent_strip, 1);
    }

    #[test]
    fn selected_desktop_icon_gets_a_highlight() {
        let mut v = view();
        v.desktop.selected = Some(0);
        let mut r = Recorder::default();
        v.paint(&mut r);
        assert!(r.rects.iter().any(|x| x.4 == v.palette.accent && x.2 > 2));
    }

    #[test]
    fn keyboard_opens_the_menu_on_the_first_entry() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        assert!(!v.menu_open);
        v.menu_toggle();
        assert!(v.menu_open);
        assert_eq!(v.menu_selected, Some(0));
        v.menu_toggle();
        assert!(!v.menu_open);
        assert_eq!(v.menu_selected, None);
    }

    #[test]
    fn keyboard_selection_wraps_through_power() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        v.menu_toggle();
        v.menu_move(-1);
        assert_eq!(v.menu_selected, Some(startmenu::APPS.len()));
        assert_eq!(v.menu_activate(), Some(startmenu::Action::Power));
        v.menu_move(1);
        assert_eq!(v.menu_selected, Some(0));
        assert_eq!(v.menu_activate(), Some(startmenu::APPS[0].action));
    }

    #[test]
    fn selected_menu_row_is_painted_in_the_accent_colour() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        v.menu_toggle();
        let accent = v.palette.accent;
        let row = v.menu.rows[0];
        let rects = frame_rects(&v);
        assert!(rects.iter().any(|(x, y, w, h, c)| *x == row.x && *y == row.y && *w == row.w && *h == row.h && *c == accent));
    }
}
