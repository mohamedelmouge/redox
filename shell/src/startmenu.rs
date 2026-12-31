//! Start menu: the panel that opens above the Start button, with a search box,
//! a grid of pinned apps and a footer holding the user and power.
//! Geometry and item model only; drawing lives in `render`.

use crate::panel::Rect;
use crate::theme;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Launch(&'static str),
    Power,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub label: &'static str,
    pub icon: u8,
    pub action: Action,
}

/// What the shipped image can actually launch. A menu entry exists only if the
/// program is in the image, so nothing here opens a missing file.
pub const APPS: &[Item] = &[
    Item { label: "Terminal", icon: 1, action: Action::Launch("/usr/bin/ion") },
    Item { label: "Files", icon: 2, action: Action::Launch("/usr/bin/orbital-files") },
    Item { label: "Editor", icon: 3, action: Action::Launch("/usr/bin/cosmic-edit") },
    Item { label: "Images", icon: 4, action: Action::Launch("/usr/bin/orbital-image") },
    Item { label: "Settings", icon: 5, action: Action::Launch("/usr/bin/settings") },
];

pub const COLUMNS: usize = 3;

pub struct MenuLayout {
    pub panel: Rect,
    /// Search field at the top of the panel.
    pub search: Rect,
    /// One rect per app, in reading order, so keyboard order matches the grid.
    pub rows: Vec<Rect>,
    pub power: Rect,
    /// Footer strip at the bottom, holding the user and the power control.
    pub footer: Rect,
}

pub fn layout(screen_w: i32, screen_h: i32, start: Rect) -> MenuLayout {
    let w = theme::MENU_W.min(screen_w - theme::PAD * 2);
    let h = theme::MENU_H.min(screen_h - theme::PAD);
    // Centred over the Start button, opening upward, kept on screen.
    let x = (start.x + start.w / 2 - w / 2).clamp(theme::PAD, (screen_w - w - theme::PAD).max(theme::PAD));
    let y = (start.y - h - theme::PAD).max(theme::PAD);
    let panel = Rect::new(x, y, w, h);

    let search = Rect::new(panel.x + theme::PAD * 2, panel.y + theme::PAD * 2, panel.w - theme::PAD * 4, 9 * theme::UNIT);
    let grid_top = search.bottom() + theme::PAD * 3;
    let footer = Rect::new(panel.x, panel.bottom() - 12 * theme::UNIT, panel.w, 12 * theme::UNIT);

    let cols = COLUMNS as i32;
    let cell_w = (panel.w - theme::PAD * 4 - (cols - 1) * theme::PAD) / cols;
    let cell_h = 20 * theme::UNIT;
    let mut rows = Vec::with_capacity(APPS.len());
    for i in 0..APPS.len() {
        let col = (i as i32) % cols;
        let row = (i as i32) / cols;
        rows.push(Rect::new(
            panel.x + theme::PAD * 2 + col * (cell_w + theme::PAD),
            grid_top + row * (cell_h + theme::PAD),
            cell_w,
            cell_h,
        ));
    }

    let power = Rect::new(footer.right() - theme::PAD * 2 - 8 * theme::UNIT, footer.y + theme::PAD, 8 * theme::UNIT, 8 * theme::UNIT);
    MenuLayout { panel, search, rows, power, footer }
}

impl MenuLayout {
    /// What the pointer at (x, y) is over: an app cell, the power control, or
    /// nothing.
    pub fn hit(&self, x: i32, y: i32) -> Option<Action> {
        self.hit_index(x, y).and_then(|i| self.action_at(i))
    }

    /// The same answer as an index, in the order the keyboard moves through.
    pub fn hit_index(&self, x: i32, y: i32) -> Option<usize> {
        for (i, r) in self.rows.iter().enumerate() {
            if r.contains(x, y) {
                return Some(i);
            }
        }
        if self.power.contains(x, y) {
            return Some(APPS.len());
        }
        None
    }

    /// The action for a keyboard selection: the app cells in reading order,
    /// then Power.
    pub fn action_at(&self, index: usize) -> Option<Action> {
        if index < APPS.len() {
            Some(APPS[index].action)
        } else if index == APPS.len() {
            Some(Action::Power)
        } else {
            None
        }
    }

    /// How many entries the keyboard can move through, Power included.
    pub fn selectable(&self) -> usize {
        APPS.len() + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taskbar;

    #[test]
    fn panel_opens_above_the_start_button_and_stays_on_screen() {
        let t = taskbar::layout(1280, 768, &[]);
        let m = layout(1280, 768, t.start);
        assert!(m.panel.bottom() <= t.start.y);
        assert!(m.panel.x >= 0);
        assert!(m.panel.right() <= 1280);
        assert!(m.panel.y >= 0);
    }

    #[test]
    fn panel_is_centred_over_the_start_button() {
        let t = taskbar::layout(1280, 768, &[]);
        let m = layout(1280, 768, t.start);
        let start_centre = t.start.x + t.start.w / 2;
        let panel_centre = m.panel.x + m.panel.w / 2;
        assert!((start_centre - panel_centre).abs() <= 1);
    }

    #[test]
    fn every_app_has_a_cell_and_power_sits_in_the_footer() {
        let t = taskbar::layout(1280, 768, &[]);
        let m = layout(1280, 768, t.start);
        assert_eq!(m.rows.len(), APPS.len());
        assert!(m.power.bottom() <= m.panel.bottom());
        assert!(m.power.y >= m.footer.y);
        assert_eq!(m.selectable(), APPS.len() + 1);
    }

    #[test]
    fn hit_finds_a_cell_and_the_power_control() {
        let t = taskbar::layout(1280, 768, &[]);
        let m = layout(1280, 768, t.start);
        let r = m.rows[1];
        assert_eq!(m.hit_index(r.x + 1, r.y + 1), Some(1));
        assert_eq!(m.hit(r.x + 1, r.y + 1), Some(APPS[1].action));
        assert_eq!(m.hit(m.power.x + 1, m.power.y + 1), Some(Action::Power));
        assert_eq!(m.hit(m.panel.x + 1, m.panel.y + 1), None);
    }

    #[test]
    fn cells_do_not_overlap() {
        let t = taskbar::layout(1280, 768, &[]);
        let m = layout(1280, 768, t.start);
        for (i, a) in m.rows.iter().enumerate() {
            for b in m.rows.iter().skip(i + 1) {
                let overlap = a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom();
                assert!(!overlap, "{a:?} overlaps {b:?}");
            }
        }
    }
}
