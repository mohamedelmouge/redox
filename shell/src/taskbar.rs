//! Taskbar layout: start button, pinned launchers, one button per open window,
//! system tray with the clock on the right. Geometry only; drawing lives in
//! `paint`, which needs the window server.

use crate::theme;
use crate::panel::{Rect, PANEL_HEIGHT};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WindowButton {
    pub id: u64,
    pub rect: Rect,
    pub focused: bool,
    pub minimised: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaskbarLayout {
    pub bar: Rect,
    pub start: Rect,
    pub pinned: Vec<Rect>,
    pub windows: Vec<WindowButton>,
    pub tray: Rect,
    pub clock: Rect,
}

pub const PINNED_COUNT: usize = 4;

pub fn layout(w: i32, h: i32, windows: &[(u64, bool, bool)]) -> TaskbarLayout {
    let bar = Rect::new(0, h - PANEL_HEIGHT, w, PANEL_HEIGHT);
    let start = Rect::new(bar.x + theme::PAD / 2, bar.y + theme::UNIT, theme::CONTROL_H, theme::CONTROL_H);
    let mut x = start.right() + theme::PAD;
    let mut pinned = Vec::with_capacity(PINNED_COUNT);
    for _ in 0..PINNED_COUNT {
        let r = Rect::new(x, bar.y + theme::UNIT, theme::CONTROL_H, theme::CONTROL_H);
        if r.right() > bar.right() - theme::MENU_W { break; }
        pinned.push(r);
        x = r.right() + theme::UNIT;
    }

    let clock_w = 12 * theme::UNIT;
    let clock = Rect::new(bar.right() - clock_w - theme::PAD / 2, bar.y + theme::UNIT, clock_w, theme::CONTROL_H);
    let tray = Rect::new(clock.x - 3 * theme::CONTROL_H, clock.y, 3 * theme::CONTROL_H - theme::UNIT, theme::CONTROL_H);

    // Window buttons take the space between the pinned icons and the tray.
    let left = x + theme::PAD;
    let right = tray.x - theme::PAD;
    let mut buttons = Vec::new();
    let count = windows.len();
    if right > left && count > 0 {
        let gap = theme::UNIT;
        let slot = (right - left - gap * (count as i32 - 1)) / count as i32;
        let width = slot.clamp(theme::CONTROL_H, 45 * theme::UNIT);
        let mut bx = left;
        for (id, focused, minimised) in windows {
            if bx + width > right { break; }
            buttons.push(WindowButton {
                id: *id,
                rect: Rect::new(bx, bar.y + theme::UNIT, width, theme::CONTROL_H),
                focused: *focused,
                minimised: *minimised,
            });
            bx += width + gap;
        }
    }

    TaskbarLayout { bar, start, pinned, windows: buttons, tray, clock }
}

impl TaskbarLayout {
    /// What the pointer at (x, y) is over, in the order the bar draws them.
    pub fn hit(&self, x: i32, y: i32) -> TaskbarHit {
        if !self.bar.contains(x, y) { return TaskbarHit::None; }
        if self.start.contains(x, y) { return TaskbarHit::Start; }
        for b in &self.windows {
            if b.rect.contains(x, y) { return TaskbarHit::Window(b.id); }
        }
        for (i, r) in self.pinned.iter().enumerate() {
            if r.contains(x, y) { return TaskbarHit::Pinned(i); }
        }
        if self.clock.contains(x, y) { return TaskbarHit::Clock; }
        TaskbarHit::Bar
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TaskbarHit { None, Bar, Start, Pinned(usize), Window(u64), Clock }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_button_sits_on_the_left_of_the_bar() {
        let l = layout(1024, 768, &[]);
        assert_eq!(l.start.x, theme::PAD / 2);
        assert!(l.start.right() < l.pinned.first().unwrap().x);
    }

    #[test]
    fn clock_sits_on_the_right_and_tray_is_left_of_it() {
        let l = layout(1024, 768, &[]);
        assert_eq!(l.clock.right(), 1024 - theme::PAD / 2);
        assert!(l.tray.right() <= l.clock.x);
    }

    #[test]
    fn one_button_per_window_and_none_without_windows() {
        assert!(layout(1024, 768, &[]).windows.is_empty());
        let w: Vec<(u64, bool, bool)> = (1..=3).map(|i| (i, i == 2, false)).collect();
        let l = layout(1024, 768, &w);
        assert_eq!(l.windows.len(), 3);
        assert!(l.windows[1].focused);
    }

    #[test]
    fn buttons_never_overlap_and_stay_left_of_the_tray() {
        let w: Vec<(u64, bool, bool)> = (0..12).map(|i| (i, false, false)).collect();
        let l = layout(1024, 768, &w);
        for pair in l.windows.windows(2) {
            assert!(pair[0].rect.right() <= pair[1].rect.x);
        }
        assert!(l.windows.last().unwrap().rect.right() <= l.tray.x);
    }

    #[test]
    fn many_windows_drop_buttons_rather_than_squeeze_them() {
        let w: Vec<(u64, bool, bool)> = (0..60).map(|i| (i, false, false)).collect();
        let l = layout(1024, 768, &w);
        assert!(l.windows.len() < 60);
        for b in &l.windows {
            assert!(b.rect.w >= theme::CONTROL_H);
        }
    }

    #[test]
    fn hit_testing_finds_each_part() {
        let w = vec![(7u64, true, false)];
        let l = layout(1024, 768, &w);
        assert_eq!(l.hit(l.start.x + 1, l.start.y + 1), TaskbarHit::Start);
        assert_eq!(l.hit(l.windows[0].rect.x + 1, l.windows[0].rect.y + 1), TaskbarHit::Window(7));
        assert_eq!(l.hit(l.clock.x + 1, l.clock.y + 1), TaskbarHit::Clock);
        assert_eq!(l.hit(500, 400), TaskbarHit::None);
    }
}
