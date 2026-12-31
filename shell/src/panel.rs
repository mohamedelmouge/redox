//! Panel (taskbar) geometry for the Redox desktop shell.
//! Pure arithmetic: no syscalls, no orbital types, so it tests on the host.

use crate::theme;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self { Rect { x, y, w, h } }
    pub fn right(&self) -> i32 { self.x + self.w }
    pub fn bottom(&self) -> i32 { self.y + self.h }
    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }
}

pub const PANEL_HEIGHT: i32 = theme::TASKBAR_H;
pub const START_WIDTH: i32 = theme::START_W;
pub const CLOCK_WIDTH: i32 = 22 * theme::UNIT;
pub const TASKBAR_BUTTON_MIN: i32 = theme::CONTROL_W;
pub const TASKBAR_BUTTON_MAX: i32 = 44 * theme::UNIT;
pub const TASKBAR_GAP: i32 = theme::UNIT;

pub fn panel_rect(w: i32, h: i32) -> Rect { Rect::new(0, h - PANEL_HEIGHT, w, PANEL_HEIGHT) }
pub fn desktop_rect(w: i32, h: i32) -> Rect { Rect::new(0, 0, w, h - PANEL_HEIGHT) }
/// The Start button sits in the centred group; this is its place when the bar
/// has nothing else on it.
pub fn start_button(p: Rect) -> Rect {
    Rect::new((p.x + (p.w - START_WIDTH) / 2).max(p.x), p.y + (p.h - theme::CONTROL_H) / 2, START_WIDTH, theme::CONTROL_H)
}
pub fn clock_rect(p: Rect) -> Rect {
    Rect::new(p.right() - CLOCK_WIDTH - theme::PAD, p.y + (p.h - theme::CONTROL_H) / 2, CLOCK_WIDTH, theme::CONTROL_H)
}

/// One button per open window, filling from the Start button to the clock.
/// Buttons shrink to TASKBAR_BUTTON_MIN with many windows; the ones that no
/// longer fit are dropped rather than drawn over the clock.
pub fn taskbar_buttons(p: Rect, count: usize) -> Vec<Rect> {
    let start = start_button(p).right();
    let clock = clock_rect(p).x;
    let available = clock - start - TASKBAR_GAP;
    if available <= 0 || count == 0 { return Vec::new(); }
    let width = (available / count as i32 - TASKBAR_GAP).clamp(TASKBAR_BUTTON_MIN, TASKBAR_BUTTON_MAX);
    let mut out = Vec::new();
    let mut x = start + TASKBAR_GAP;
    for _ in 0..count {
        if x + width > clock - TASKBAR_GAP { break; }
        out.push(Rect::new(x, p.y + (p.h - theme::CONTROL_H) / 2, width, theme::CONTROL_H));
        x += width + TASKBAR_GAP;
    }
    out
}

/// Start menu rows, opening upwards from the start button.
pub fn start_menu(anchor: Rect, items: usize, item_h: i32) -> Vec<Rect> {
    let mut out = Vec::new();
    let mut bottom = anchor.y;
    let w = theme::MENU_W;
    for _ in 0..items {
        let top = bottom - item_h;
        if top < 0 { break; }
        out.push(Rect::new(anchor.x, top, w, item_h));
        bottom = top;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_sits_on_the_bottom_edge() {
        let p = panel_rect(1024, 768);
        assert_eq!(p, Rect::new(0, 768 - PANEL_HEIGHT, 1024, PANEL_HEIGHT));
        assert_eq!(desktop_rect(1024, 768).bottom(), p.y);
        assert_eq!(clock_rect(p).right(), 1024 - theme::PAD);
    }

    #[test]
    fn start_button_is_centred_when_the_bar_is_empty() {
        let p = panel_rect(1024, 768);
        let s = start_button(p);
        assert_eq!(s.x + s.w / 2, p.w / 2);
        assert!(s.y > p.y && s.bottom() < p.bottom());
    }

    #[test]
    fn buttons_fit_between_start_and_clock() {
        let p = panel_rect(1024, 768);
        let b = taskbar_buttons(p, 3);
        assert_eq!(b.len(), 3);
        assert!(b[0].x >= start_button(p).right());
        assert!(b[2].right() <= clock_rect(p).x);
        for pair in b.windows(2) { assert!(pair[0].right() <= pair[1].x); }
    }

    #[test]
    fn overflow_is_dropped_not_overlapped() {
        let p = panel_rect(320, 240);
        let b = taskbar_buttons(p, 40);
        assert!(b.len() < 40);
        for r in &b { assert!(r.right() <= clock_rect(p).x && r.w >= TASKBAR_BUTTON_MIN); }
    }

    #[test]
    fn menu_opens_upwards_on_screen() {
        let p = panel_rect(1024, 768);
        let m = start_menu(start_button(p), 5, 28);
        assert_eq!(m.len(), 5);
        assert_eq!(m[0].bottom(), start_button(p).y);
        assert!(m[4].y >= 0);
    }
}
