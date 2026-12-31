//! Painting the shell: desktop, taskbar, start menu and window buttons.
//! Takes a `Surface`, so tests drive it with a recorder and the real binary
//! drives it with an Orbital window.

use crate::desktop::{self, DesktopState};
use crate::startmenu::{self, MenuLayout};
use crate::surface::Surface;
use crate::taskbar::{self, TaskbarLayout};
use crate::panel::Rect;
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
    /// What the pointer is over, so the controls can show it.
    pub hover_start: bool,
    pub hover_pinned: Option<usize>,
    pub hover_row: Option<usize>,
    /// A short message for the tray, e.g. when a launcher could not start.
    pub status: Option<String>,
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
            hover_start: false,
            hover_pinned: None,
            hover_row: None,
            status: None,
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
            crate::glyphs::draw(s, desktop::ICONS[i].icon, ir, &p);
            let lr = desktop::label_rect(cell);
            let col = if sel { p.on_accent } else { p.text };
            s.text(lr.x + 2, lr.y, 11, col, desktop::ICONS[i].label);
        }

        // Taskbar.
        s.rect(self.taskbar.bar.x, self.taskbar.bar.y, self.taskbar.bar.w, self.taskbar.bar.h, p.surface);
        s.rect(self.taskbar.bar.x, self.taskbar.bar.y, self.taskbar.bar.w, 1, p.border);
        let start_bg = if self.hover_start { p.accent_hover } else { p.accent };
        s.rect(self.taskbar.start.x, self.taskbar.start.y, self.taskbar.start.w, self.taskbar.start.h, start_bg);
        s.text(self.taskbar.start.x + 8, self.taskbar.start.y + 7, 13, p.on_accent, "Start");

        for (i, r) in self.taskbar.pinned.iter().enumerate() {
            if self.hover_pinned == Some(i) {
                s.rect(r.x, r.y, r.w, r.h, p.surface_hover);
            }
            let kind = crate::glyphs::PINNED.get(i).copied().unwrap_or(0);
            crate::glyphs::draw(s, kind, *r, &p);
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
        if let Some(msg) = &self.status {
            // Right-aligned against the clock, so the tray reads: message, clock.
            let width = crate::font5x7::text_width(msg, 13 / crate::font5x7::GLYPH_H);
            let x = (self.taskbar.tray.x - width - theme::PAD).max(self.taskbar.start.right() + theme::PAD);
            s.text(x, self.taskbar.tray.y + 7, 13, p.text_muted, msg);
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
            let row_bg = if self.hover_row == Some(i) { p.surface_hover } else { p.surface };
            s.rect(r.x, r.y, r.w, r.h, row_bg);
            let glyph = Rect::new(r.x + 4, r.y + 4, 16, 16);
            crate::glyphs::draw(s, startmenu::APPS[i].icon, glyph, &p);
            s.text(r.x + 28, r.y + 8, 13, p.text, startmenu::APPS[i].label);
        }
        s.rect(m.power.x, m.power.y, m.power.w, m.power.h, p.surface_hover);
        s.text(m.power.x + 8, m.power.y + 8, 13, p.text, "Power");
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

    fn painted(view: &ShellView) -> Recorder {
        let mut r = Recorder::default();
        view.paint(&mut r);
        r
    }

    #[test]
    fn hovering_the_start_button_changes_its_colour() {
        let plain = ShellView::new(1024, 768, &[], theme::Theme::Light);
        let mut hot = ShellView::new(1024, 768, &[], theme::Theme::Light);
        hot.hover_start = true;

        let find_start = |r: &Recorder, v: &ShellView| {
            let s = v.taskbar.start;
            r.rects
                .iter()
                .find(|(x, y, w, h, _)| *x == s.x && *y == s.y && *w == s.w && *h == s.h)
                .map(|(_, _, _, _, c)| *c)
                .expect("the start button is painted")
        };

        assert_eq!(find_start(&painted(&plain), &plain), theme::LIGHT.accent);
        assert_eq!(find_start(&painted(&hot), &hot), theme::LIGHT.accent_hover);
    }

    #[test]
    fn a_status_message_is_drawn_in_the_tray() {
        let mut view = ShellView::new(1024, 768, &[], theme::Theme::Light);
        view.status = Some("could not open /usr/bin/nope".to_string());
        let r = painted(&view);
        assert!(
            r.texts.iter().any(|(_, _, _, _, t)| t == "could not open /usr/bin/nope"),
            "the status line reaches the surface"
        );
    }

    #[test]
    fn a_hovered_menu_row_uses_the_hover_colour() {
        let mut view = ShellView::new(1024, 768, &[], theme::Theme::Light);
        view.menu_open = true;
        view.hover_row = Some(0);
        let r = painted(&view);
        let row = view.menu.rows[0];
        let colour = r
            .rects
            .iter()
            .find(|(x, y, w, h, _)| *x == row.x && *y == row.y && *w == row.w && *h == row.h)
            .map(|(_, _, _, _, c)| *c)
            .expect("the first row is painted");
        assert_eq!(colour, theme::LIGHT.surface_hover);
    }
}
