//! Start menu: the panel that opens above the Start button, with a search box,
//! a grid of pinned apps and a footer holding the user and power.
//! Geometry and item model only; drawing lives in `render`.

use crate::panel::Rect;
use crate::theme;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Launch(&'static str),
    /// Open the shell's own Settings panel, which is a panel, not a program.
    Settings,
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
    Item { label: "Settings", icon: 5, action: Action::Settings },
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
    /// The recent-app rows, paired with the app each one launches.
    pub recent_rows: Vec<(Rect, usize)>,
    /// The recent-apps rows under the grid, in the order they are shown. Each
    /// one is an index into `APPS`, so a click launches the app it names.
    pub recent: Vec<usize>,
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
    layout_with(screen_w, screen_h, start, query, &[])
}

/// The same, with the recent-apps list the shell keeps. Recent apps are hidden
/// while a search is running: the search is the user asking for something
/// specific, and a list of what they used last is noise next to the answer.
pub fn layout_with(
    screen_w: i32,
    screen_h: i32,
    start: Rect,
    query: &str,
    recent: &[usize],
) -> MenuLayout {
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
    // The grid has to stop above the footer. On a screen too short for the
    // panel's full height the footer moves up into the grid, and a cell under
    // it would be covered by the footer yet still take clicks. Shrink the
    // cells until the grid fits, and never below the icon they hold.
    let mut items = items;
    let grid_rows = ((items.len() as i32) + cols - 1) / cols;
    let grid_h = (footer.y - theme::PAD - grid_top).max(0);
    let cell_h = if grid_rows > 0 {
        let fit = (grid_h - (grid_rows - 1) * theme::PAD) / grid_rows;
        fit.clamp(theme::ICON_SIZE + theme::PAD, 20 * theme::UNIT)
    } else {
        20 * theme::UNIT
    };
    let mut rows = Vec::with_capacity(items.len());
    for i in 0..items.len() {
        let col = (i as i32) % cols;
        let row = (i as i32) / cols;
        let r = Rect::new(
            panel.x + theme::PAD * 2 + col * (cell_w + theme::PAD),
            grid_top + row * (cell_h + theme::PAD),
            cell_w,
            cell_h,
        );
        // Even at the smallest cell height a very short screen can run out of
        // room; a cell that would sit under the footer is dropped, and the
        // app it stood for goes with it, so nothing is drawn but unreachable.
        if r.bottom() > footer.y - theme::PAD {
            break;
        }
        rows.push(r);
    }
    items.truncate(rows.len());

    let power = Rect::new(footer.right() - theme::PAD * 2 - 8 * theme::UNIT, footer.y + theme::PAD, 8 * theme::UNIT, 8 * theme::UNIT);

    // Recent apps sit under the grid, and only when the grid leaves room for
    // them: a short screen keeps the app grid whole and drops the list rather
    // than overlapping the footer.
    let mut recent_rows = Vec::new();
    let shown: Vec<usize> = if query.trim().is_empty() { recent.to_vec() } else { Vec::new() };
    let grid_bottom = rows.last().map(|r| r.bottom()).unwrap_or(grid_top);
    let recent_top = grid_bottom + theme::PAD * 3;
    let recent_h = theme::MENU_ROW_H;
    let room = footer.y - theme::PAD - recent_top;
    let fit = if recent_h > 0 { (room / recent_h).max(0) as usize } else { 0 };
    for (i, app) in shown.iter().take(fit).enumerate() {
        recent_rows.push((
            Rect::new(
                panel.x + theme::PAD * 2,
                recent_top + i as i32 * recent_h,
                panel.w - theme::PAD * 4,
                recent_h,
            ),
            *app,
        ));
    }
    let recent_apps: Vec<usize> = recent_rows.iter().map(|(_, a)| *a).collect();
    MenuLayout { panel, items, search, rows, power, footer, recent: recent_apps, recent_rows }
}

impl MenuLayout {
    /// What the pointer at (x, y) is over: an app cell, the power control, or
    /// nothing.
    pub fn hit(&self, x: i32, y: i32) -> Option<Action> {
        for (r, app) in &self.recent_rows {
            if r.contains(x, y) {
                return Some(APPS[*app].action);
            }
        }
        self.hit_index(x, y).and_then(|i| self.action_at(i))
    }

    /// The app index (into `APPS`) a grid row shows.
    pub fn app_at(&self, row: usize) -> Option<usize> {
        self.items.get(row).copied()
    }

    /// The same answer as an index, in the order the keyboard moves through:
    /// the visible app cells first, then Power at `items.len()`.
    pub fn hit_index(&self, x: i32, y: i32) -> Option<usize> {
        for (i, r) in self.rows.iter().enumerate() {
            if r.contains(x, y) {
                return Some(i);
            }
        }
        if self.power.contains(x, y) {
            // Power's index is where the visible cells end, not the length of
            // the whole app list: a filtered panel has fewer cells, and
            // `action_at` reads this index against `items`.
            return Some(self.items.len());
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
    fn clicking_power_works_with_any_number_of_matches() {
        // Power's index has to be where the visible cells end. It used to be
        // the length of the whole app list, which `action_at` reads against
        // `items`, so a filtered panel made the power control dead.
        let t = taskbar::layout(1280, 768, &[]);
        for query in ["", "fi", "zzz"] {
            let m = layout_for(1280, 768, t.start, query);
            let hit = m.hit_index(m.power.x + 1, m.power.y + 1);
            assert_eq!(hit, Some(m.items.len()), "query {query:?}");
            assert_eq!(m.action_at(hit.unwrap()), Some(Action::Power), "query {query:?}");
            assert_eq!(m.hit(m.power.x + 1, m.power.y + 1), Some(Action::Power), "query {query:?}");
        }
        // And with exactly one result left, the cell before Power still works.
        let m = layout_for(1280, 768, t.start, "fi");
        assert_eq!(m.items.len(), 1);
        let r = m.rows[0];
        assert_eq!(m.hit(r.x + 1, r.y + 1), Some(APPS[m.items[0]].action));
    }

    #[test]
    fn the_grid_never_runs_under_the_footer() {
        // A screen too short for the panel's full height pulls the footer up
        // into the grid; no cell may end up under it, and no app may be left
        // in the list without a cell to click.
        for h in [200, 240, 280, 300, 320, 360, 420, 600, 768, 1080] {
            let t = taskbar::layout(1024, h, &[]);
            let m = layout(1024, h, t.start);
            assert_eq!(m.rows.len(), m.items.len(), "screen height {h}");
            for r in &m.rows {
                assert!(r.bottom() <= m.footer.y, "a cell ends at {} under a footer at {} on a {h} pixel screen", r.bottom(), m.footer.y);
                assert!(r.bottom() <= m.panel.bottom(), "a cell ends below the panel on a {h} pixel screen");
            }
            for pair in m.rows.windows(2) {
                assert!(pair[0].bottom() <= pair[1].y || pair[0].x != pair[1].x, "cells overlap on a {h} pixel screen");
            }
        }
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
