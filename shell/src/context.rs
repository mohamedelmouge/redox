//! The desktop's right-click menu: the short list of things you can do to the
//! desktop itself. Geometry and item model only; drawing lives in `render`.
//!
//! Every entry does something the shell can actually carry out. There is no
//! "Display settings" row here while Settings has no Display page, and no
//! "Refresh" row, because a desktop that repaints itself does not need to be
//! asked to.

use crate::panel::Rect;
use crate::theme;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ContextAction {
    /// Open a terminal window.
    NewWindow,
    /// Sort the desktop icons by name.
    ArrangeIcons,
    /// Move to the next wallpaper. The shell carries three.
    ChangeWallpaper,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ContextItem {
    pub label: &'static str,
    pub action: ContextAction,
}

pub const ITEMS: &[ContextItem] = &[
    ContextItem { label: "New window", action: ContextAction::NewWindow },
    ContextItem { label: "Arrange icons", action: ContextAction::ArrangeIcons },
    ContextItem { label: "Change wallpaper", action: ContextAction::ChangeWallpaper },
];

#[derive(Clone, Debug)]
pub struct ContextLayout {
    pub panel: Rect,
    pub rows: Vec<Rect>,
}

/// A menu whose top-left corner is at the pointer, kept on the screen: a
/// right-click near the bottom or the right edge opens it the other way.
pub fn layout(x: i32, y: i32, screen_w: i32, screen_h: i32) -> ContextLayout {
    let w = theme::CONTEXT_W.min(screen_w - theme::PAD * 2);
    let row_h = theme::MENU_ROW_H;
    let h = ITEMS.len() as i32 * row_h + theme::PAD * 2;
    let px = x.min(screen_w - w - theme::PAD).max(theme::PAD);
    let py = y.min(screen_h - h - theme::PAD).max(theme::PAD);
    let panel = Rect::new(px, py, w, h);
    let rows = (0..ITEMS.len())
        .map(|i| {
            Rect::new(
                panel.x + theme::PAD,
                panel.y + theme::PAD + i as i32 * row_h,
                panel.w - theme::PAD * 2,
                row_h,
            )
        })
        .collect();
    ContextLayout { panel, rows }
}

impl ContextLayout {
    pub fn hit(&self, x: i32, y: i32) -> Option<ContextAction> {
        self.rows
            .iter()
            .enumerate()
            .find(|(_, r)| r.contains(x, y))
            .map(|(i, _)| ITEMS[i].action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_hits_its_own_action() {
        let l = layout(100, 100, 1024, 768);
        for (i, r) in l.rows.iter().enumerate() {
            assert_eq!(l.hit(r.x + 1, r.y + 1), Some(ITEMS[i].action));
        }
        assert_eq!(l.hit(l.panel.x - 5, l.panel.y - 5), None);
    }

    #[test]
    fn the_menu_stays_on_the_screen() {
        // Opened at the bottom right corner it must move up and left rather
        // than hang off the edge.
        let l = layout(1020, 760, 1024, 768);
        assert!(l.panel.right() <= 1024);
        assert!(l.panel.bottom() <= 768);
        assert!(l.panel.x >= 0 && l.panel.y >= 0);
        // And at the top left it does not go negative.
        let l = layout(-40, -40, 1024, 768);
        assert!(l.panel.x >= 0 && l.panel.y >= 0);
    }

    #[test]
    fn rows_do_not_overlap_and_all_three_are_there() {
        let l = layout(100, 100, 1024, 768);
        assert_eq!(l.rows.len(), 3);
        for pair in l.rows.windows(2) {
            assert!(pair[0].bottom() <= pair[1].y);
        }
        assert!(l.rows.last().unwrap().bottom() <= l.panel.bottom());
    }
}
