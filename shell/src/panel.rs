//! Panel (taskbar) geometry for the Redox desktop shell.
//! Pure arithmetic: no syscalls, no orbital types, so it tests on the host.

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

pub const PANEL_HEIGHT: i32 = 32;
pub const START_WIDTH: i32 = 72;
pub const CLOCK_WIDTH: i32 = 64;
pub const TASKBAR_BUTTON_MIN: i32 = 48;
pub const TASKBAR_BUTTON_MAX: i32 = 180;
pub const TASKBAR_GAP: i32 = 2;

pub fn panel_rect(w: i32, h: i32) -> Rect { Rect::new(0, h - PANEL_HEIGHT, w, PANEL_HEIGHT) }
pub fn desktop_rect(w: i32, h: i32) -> Rect { Rect::new(0, 0, w, h - PANEL_HEIGHT) }
pub fn start_button(p: Rect) -> Rect { Rect::new(p.x, p.y, START_WIDTH, p.h) }
pub fn clock_rect(p: Rect) -> Rect { Rect::new(p.right() - CLOCK_WIDTH, p.y, CLOCK_WIDTH, p.h) }

/// One button per open window between the start button and the clock. Buttons shrink
/// to TASKBAR_BUTTON_MIN with many windows; the ones that no longer fit are dropped
/// rather than drawn over the clock.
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
        out.push(Rect::new(x, p.y, width, p.h));
        x += width + TASKBAR_GAP;
    }
    out
}

/// Start menu rows, opening upwards from the start button.
pub fn start_menu(anchor: Rect, items: usize, item_h: i32) -> Vec<Rect> {
    let mut out = Vec::new();
    let mut bottom = anchor.y;
    for _ in 0..items {
        let top = bottom - item_h;
        if top < 0 { break; }
        out.push(Rect::new(anchor.x, top, START_WIDTH.max(180), item_h));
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
        assert_eq!(clock_rect(p).right(), 1024);
        assert_eq!(start_button(p).x, 0);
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
