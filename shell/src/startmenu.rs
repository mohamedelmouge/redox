//! Start menu: the app list that opens above the start button, with a power
//! entry pinned at the bottom. Geometry and item model only.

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

pub struct MenuLayout {
    pub panel: Rect,
    pub rows: Vec<Rect>,
    pub power: Rect,
}

pub fn layout(screen_w: i32, screen_h: i32, start: Rect) -> MenuLayout {
    let w = theme::MENU_W.min(screen_w - theme::PAD);
    let rows_h = APPS.len() as i32 * theme::MENU_ROW_H;
    let h = rows_h + theme::MENU_ROW_H + theme::PAD * 2;
    let x = start.x.clamp(0, (screen_w - w).max(0));
    let y = (start.y - h).max(0);
    let panel = Rect::new(x, y, w, h);
    let mut rows = Vec::with_capacity(APPS.len());
    for i in 0..APPS.len() {
        rows.push(Rect::new(
            panel.x + theme::PAD,
            panel.y + theme::PAD + i as i32 * theme::MENU_ROW_H,
            panel.w - theme::PAD * 2,
            theme::MENU_ROW_H,
        ));
    }
    let power = Rect::new(
        panel.x + theme::PAD,
        panel.bottom() - theme::PAD - theme::MENU_ROW_H,
        panel.w - theme::PAD * 2,
        theme::MENU_ROW_H,
    );
    let _ = screen_h;
    MenuLayout { panel, rows, power }
}

impl MenuLayout {
    /// The action for a keyboard selection: the app rows in order, then Power.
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

    pub fn hit(&self, x: i32, y: i32) -> Option<Action> {
        for (i, r) in self.rows.iter().enumerate() {
            if r.contains(x, y) { return Some(APPS[i].action); }
        }
        if self.power.contains(x, y) { return Some(Action::Power); }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu() -> (MenuLayout, Rect) {
        let start = Rect::new(2, 768 - theme::PAD - theme::CONTROL_H, theme::CONTROL_H, theme::CONTROL_H);
        (layout(1024, 768, start), start)
    }

    #[test]
    fn menu_opens_above_the_start_button() {
        let (m, start) = menu();
        assert!(m.panel.bottom() <= start.y);
        assert_eq!(m.panel.x, start.x);
    }

    #[test]
    fn rows_do_not_overlap_and_power_is_last() {
        let (m, _) = menu();
        for pair in m.rows.windows(2) {
            assert!(pair[0].bottom() <= pair[1].y);
        }
        assert!(m.power.y >= m.rows.last().unwrap().bottom());
        assert!(m.power.bottom() <= m.panel.bottom());
    }

    #[test]
    fn every_row_hits_its_own_app() {
        let (m, _) = menu();
        for (i, r) in m.rows.iter().enumerate() {
            assert_eq!(m.hit(r.x + 1, r.y + 1), Some(APPS[i].action));
        }
        assert_eq!(m.hit(m.power.x + 1, m.power.y + 1), Some(Action::Power));
        assert_eq!(m.hit(m.panel.x - 5, m.panel.y - 5), None);
    }

    #[test]
    fn menu_fits_a_narrow_screen() {
        let start = Rect::new(0, 100, theme::CONTROL_H, theme::CONTROL_H);
        let m = layout(120, 200, start);
        assert!(m.panel.right() <= 120);
        assert!(m.panel.y >= 0);
    }

    #[test]
    fn keyboard_selection_reaches_every_entry_once() {
        let (m, _) = menu();
        assert_eq!(m.selectable(), APPS.len() + 1);
        for i in 0..APPS.len() {
            assert_eq!(m.action_at(i), Some(APPS[i].action));
        }
        assert_eq!(m.action_at(APPS.len()), Some(Action::Power));
        assert_eq!(m.action_at(APPS.len() + 1), None);
    }
}
