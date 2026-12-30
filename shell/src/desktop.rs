//! Desktop surface: wallpaper, a grid of labelled icons, and the click rules
//! (single click selects, double click opens).

use crate::panel::Rect;
use crate::theme;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DesktopIcon {
    pub label: &'static str,
    pub path: &'static str,
    pub icon: u8,
}

pub const ICONS: &[DesktopIcon] = &[
    DesktopIcon { label: "Terminal", path: "/usr/bin/ion", icon: 1 },
    DesktopIcon { label: "Files", path: "/usr/bin/orbital-files", icon: 2 },
    DesktopIcon { label: "Editor", path: "/usr/bin/cosmic-edit", icon: 3 },
    DesktopIcon { label: "Images", path: "/usr/bin/orbital-image", icon: 4 },
    DesktopIcon { label: "Settings", path: "/usr/bin/settings", icon: 5 },
];

pub fn cell(index: usize, area: Rect) -> Rect {
    let cols = (area.w / theme::ICON_CELL_W).max(1);
    let col = index as i32 % cols;
    let row = index as i32 / cols;
    Rect::new(
        area.x + col * theme::ICON_CELL_W,
        area.y + row * theme::ICON_CELL_H,
        theme::ICON_CELL_W,
        theme::ICON_CELL_H,
    )
}

pub fn icon_rect(c: Rect) -> Rect {
    Rect::new(
        c.x + (c.w - theme::ICON_SIZE) / 2,
        c.y + theme::PAD,
        theme::ICON_SIZE,
        theme::ICON_SIZE,
    )
}

pub fn label_rect(c: Rect) -> Rect {
    Rect::new(c.x + theme::UNIT, icon_rect(c).bottom() + theme::UNIT, c.w - 2 * theme::UNIT, 2 * theme::UNIT * 2)
}

/// Click state for the desktop: which icon is selected, and when the last
/// click landed so a second click on the same icon within the double-click
/// window opens it.
#[derive(Clone, Debug, Default)]
pub struct DesktopState {
    pub selected: Option<usize>,
    last_click: Option<(usize, u64)>,
}

pub const DOUBLE_CLICK_MS: u64 = 500;

impl DesktopState {
    /// Feed a click; returns the icon to open when the click completes a double click.
    pub fn click(&mut self, index: Option<usize>, now_ms: u64) -> Option<usize> {
        self.selected = index;
        let open = match (index, self.last_click) {
            (Some(i), Some((j, t))) if i == j && now_ms.saturating_sub(t) <= DOUBLE_CLICK_MS => Some(i),
            _ => None,
        };
        self.last_click = index.map(|i| (i, now_ms));
        if open.is_some() { self.last_click = None; }
        open
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_fills_columns_then_rows() {
        let area = Rect::new(0, 0, theme::ICON_CELL_W * 3, 600);
        assert_eq!(cell(0, area).x, 0);
        assert_eq!(cell(2, area).x, theme::ICON_CELL_W * 2);
        assert_eq!(cell(3, area).y, theme::ICON_CELL_H);
    }

    #[test]
    fn icon_and_label_sit_inside_their_cell() {
        let area = Rect::new(0, 0, 900, 600);
        let c = cell(1, area);
        let i = icon_rect(c);
        let l = label_rect(c);
        assert!(i.x >= c.x && i.right() <= c.right());
        assert!(l.y > i.bottom() && l.bottom() <= c.bottom());
    }

    #[test]
    fn single_click_selects_without_opening() {
        let mut s = DesktopState::default();
        assert_eq!(s.click(Some(2), 1000), None);
        assert_eq!(s.selected, Some(2));
    }

    #[test]
    fn second_click_on_the_same_icon_opens_it() {
        let mut s = DesktopState::default();
        s.click(Some(1), 1000);
        assert_eq!(s.click(Some(1), 1200), Some(1));
    }

    #[test]
    fn slow_second_click_only_selects_again() {
        let mut s = DesktopState::default();
        s.click(Some(1), 1000);
        assert_eq!(s.click(Some(1), 2000), None);
    }

    #[test]
    fn clicking_empty_desktop_clears_selection() {
        let mut s = DesktopState::default();
        s.click(Some(1), 1000);
        assert_eq!(s.click(None, 1100), None);
        assert_eq!(s.selected, None);
    }
}
