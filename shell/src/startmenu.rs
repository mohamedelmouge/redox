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
    Item { label: "Terminal", icon: 1, action: Action::Launch("/usr/bin/cosmic-term") },
    Item { label: "Files", icon: 2, action: Action::Launch("/usr/bin/cosmic-files") },
    Item { label: "Editor", icon: 3, action: Action::Launch("/usr/bin/cosmic-edit") },
    Item { label: "Images", icon: 4, action: Action::Launch("/usr/bin/viewer") },
];

pub const COLUMNS: usize = 3;

pub struct MenuLayout {
    pub panel: Rect,
    /// Indices into `APPS` that the query left visible, in grid order.
    pub items: Vec<usize>,
    /// Search field at the top of the panel.
    pub search: Rect,
    /// One rect per app, in reading order, so keyboard order matches the grid.
    pub rows: Vec<Rect>,
    pub power: Rect,
    /// Footer strip at the bottom, holding the user and the power control.
    pub footer: Rect,
}

/// The apps whose label contains the query, case-insensitively. An empty query
/// matches everything, so the unfiltered panel is just `matches("")`.
pub fn matches(query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    APPS.iter()
        .enumerate()
        .filter(|(_, a)| q.is_empty() || a.label.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}

pub fn layout(screen_w: i32, screen_h: i32, start: Rect) -> MenuLayout {
    layout_for(screen_w, screen_h, start, "")
}

pub fn layout_for(screen_w: i32, screen_h: i32, start: Rect, query: &str) -> MenuLayout {
    let items = matches(query);
    let w = theme::MENU_W.min(screen_w - theme::PAD * 2);
    let h = theme::MENU_H.min(screen_h - theme::PAD);
    // Windows 11 centres the panel over the taskbar, not over the Start
    // button, so it is centred on the screen; `start` only says which edge the
    // panel opens from.
    let _ = start;
    let x = (screen_w / 2 - w / 2).clamp(theme::PAD, (screen_w - w - theme::PAD).max(theme::PAD));
    let y = (start.y - h - theme::PAD).max(theme::PAD);
    let panel = Rect::new(x, y, w, h);

    let search = Rect::new(panel.x + theme::PAD * 2, panel.y + theme::PAD * 2, panel.w - theme::PAD * 4, 9 * theme::UNIT);
    // Room for the "Pinned" caption drawn above the grid: a real typeface is
    // taller than the 5x7 table was, and the caption must not touch the tiles.
    let grid_top = search.bottom() + theme::PAD * 4;
    let footer = Rect::new(panel.x, panel.bottom() - 12 * theme::UNIT, panel.w, 12 * theme::UNIT);

    let cols = COLUMNS as i32;
    let cell_w = (panel.w - theme::PAD * 4 - (cols - 1) * theme::PAD) / cols;
    let cell_h = 20 * theme::UNIT;
    let mut rows = Vec::with_capacity(items.len());
    for i in 0..items.len() {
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
    MenuLayout { panel, items, search, rows, power, footer }
}

impl MenuLayout {
    /// What the pointer at (x, y) is over: an app cell, the power control, or
    /// nothing.
    pub fn hit(&self, x: i32, y: i32) -> Option<Action> {
        self.hit_index(x, y).and_then(|i| self.action_at(i))
    }

    /// The app index (into `APPS`) a grid row shows.
    pub fn app_at(&self, row: usize) -> Option<usize> {
        self.items.get(row).copied()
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
        if let Some(app) = self.items.get(index) {
            Some(APPS[*app].action)
        } else if index == self.items.len() {
            Some(Action::Power)
        } else {
            None
        }
    }

    /// How many entries the keyboard can move through, Power included.
    pub fn selectable(&self) -> usize {
        self.items.len() + 1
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
    fn panel_is_centred_on_the_screen() {
        // Windows 11 centres the Start panel over the taskbar, not over the
        // Start button, so the two are deliberately not the same point.
        let t = taskbar::layout(1280, 768, &[]);
        let m = layout(1280, 768, t.start);
        let screen_centre = 1280 / 2;
        let panel_centre = m.panel.x + m.panel.w / 2;
        assert!((screen_centre - panel_centre).abs() <= 1);
        assert!(m.panel.right() <= 1280 && m.panel.x >= 0);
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
    fn a_query_filters_the_grid_and_the_keyboard_follows_it() {
        let t = taskbar::layout(1280, 768, &[]);
        let m = layout_for(1280, 768, t.start, "fi");
        assert_eq!(m.rows.len(), 1);
        assert_eq!(m.app_at(0), Some(1)); // Files
        assert_eq!(m.selectable(), 2); // the one app and Power
        assert_eq!(m.action_at(1), Some(Action::Power));
        let all = layout_for(1280, 768, t.start, "");
        assert_eq!(all.rows.len(), APPS.len());
        assert!(layout_for(1280, 768, t.start, "zzz").rows.is_empty());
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
