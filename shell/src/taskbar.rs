//! Taskbar layout: the Start button, pinned launchers and one button per open
//! window in one group centred on the bar, with the clock on the right.
//! Geometry only; drawing lives in `paint`, which needs the window server.

use crate::theme;
use crate::panel::{Rect, PANEL_HEIGHT};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowButton {
    pub id: u64,
    pub rect: Rect,
    pub focused: bool,
    pub minimised: bool,
    /// The window's title, as the server reported it.
    pub title: String,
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
/// The clock needs room for a time and a date line.
pub const CLOCK_W: i32 = 22 * theme::UNIT;

/// The glyph a window's button shows, from its title. The window server's list
/// carries no icon, so the title is the only clue; an unknown title gets the
/// generic app tile.
pub fn glyph_for(title: &str) -> u8 {
    let t = title.to_lowercase();
    if t.contains("cosmic term") || t.contains("cosmic-term") || t.contains("terminal") {
        1
    } else if t.contains("cosmic files") || t.contains("files") {
        2
    } else if t.contains("cosmic edit") || t.contains("editor") {
        3
    } else if t.contains("viewer") || t.contains("image") {
        4
    } else {
        1
    }
}

/// Parse what the window server answers on `/scheme/orbital/list`: one window
/// per line, in focus order, `<id> <x> <y> <w> <h> <hidden> <title>`. The
/// first line is the focused window. A window with no title, or the shell's own
/// window, gets no taskbar button.
pub fn parse_window_list(text: &str) -> Vec<(u64, bool, bool, String)> {
    let mut out: Vec<(u64, bool, bool, String)> = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(7, ' ');
        let Some(id) = parts.next().and_then(|s| s.parse::<u64>().ok()) else { continue };
        // x, y, w, h
        for _ in 0..4 {
            if parts.next().is_none() {
                break;
            }
        }
        let hidden = parts.next().map(|s| s == "1").unwrap_or(false);
        let title = parts.next().unwrap_or("");
        if title.is_empty() || title == "shell" || title == "shell-bar" || title == "shell-menu" {
            continue;
        }
        let focused = out.is_empty();
        out.push((id, focused, hidden, title.to_string()));
    }
    out
}

pub fn layout(w: i32, h: i32, windows: &[(u64, bool, bool, String)]) -> TaskbarLayout {
    let bar = Rect::new(0, h - PANEL_HEIGHT, w, PANEL_HEIGHT);
    let control_h = theme::CONTROL_H;
    let y = bar.y + (bar.h - control_h) / 2;

    let clock = Rect::new(bar.right() - CLOCK_W - theme::PAD, y, CLOCK_W, control_h);
    // A wider gap before the clock than between the tray glyphs, the way the
    // Windows 11 bar separates the two.
    let tray = Rect::new(clock.x - 3 * control_h - theme::PAD * 3, y, 3 * control_h, control_h);

    // Everything between the tray and the left edge is the centred group.
    let gap = theme::UNIT;
    let mut widths: Vec<i32> = Vec::new();
    widths.push(theme::START_W);
    for _ in 0..PINNED_COUNT {
        widths.push(theme::CONTROL_W);
    }
    // Window buttons: a fixed width that grows a little with the count, but
    // never past the space the group is allowed to take.
    let avail = (tray.x - theme::PAD * 2).max(0);
    let fixed: i32 = widths.iter().sum::<i32>() + gap * (widths.len() as i32 - 1);
    let room_for_windows = (avail - fixed).max(0);
    let count = windows.len() as i32;
    let win_w = if count > 0 {
        ((room_for_windows - gap * (count - 1)) / count).clamp(theme::CONTROL_W, 44 * theme::UNIT)
    } else {
        0
    };
    let mut group_w = fixed;
    if count > 0 {
        group_w += gap + win_w * count + gap * (count - 1);
    }
    // Centre the group in the space left of the tray, not in the whole bar.
    let region = (tray.x - theme::PAD * 2).max(0);
    let mut x = (theme::PAD + (region - group_w) / 2).max(theme::PAD);

    let start = Rect::new(x, y, theme::START_W, control_h);
    x = start.right() + gap;

    let mut pinned = Vec::with_capacity(PINNED_COUNT);
    for _ in 0..PINNED_COUNT {
        let r = Rect::new(x, y, theme::CONTROL_W, control_h);
        if r.right() > tray.x - theme::PAD { break; }
        pinned.push(r);
        x = r.right() + gap;
    }

    let mut buttons = Vec::new();
    for (id, focused, minimised, title) in windows {
        if win_w <= 0 || x + win_w > tray.x - theme::PAD { break; }
        buttons.push(WindowButton {
            id: *id,
            rect: Rect::new(x, y, win_w, control_h),
            focused: *focused,
            minimised: *minimised,
            title: title.clone(),
        });
        x += win_w + gap;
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
    fn the_group_is_centred_left_of_the_tray() {
        let l = layout(1280, 768, &[]);
        let last = l.pinned.last().unwrap();
        let left_margin = l.start.x - theme::PAD;
        let right_margin = l.tray.x - theme::PAD - last.right();
        assert!((left_margin - right_margin).abs() <= 1, "left {left_margin} right {right_margin}");
    }

    #[test]
    fn clock_sits_on_the_right_and_tray_is_left_of_it() {
        let l = layout(1024, 768, &[]);
        assert_eq!(l.clock.right(), 1024 - theme::PAD);
        assert!(l.tray.right() <= l.clock.x);
        assert_eq!(l.clock.y + l.clock.h, l.bar.y + (l.bar.h + theme::CONTROL_H) / 2);
    }

    #[test]
    fn one_button_per_window_and_none_without_windows() {
        assert!(layout(1024, 768, &[]).windows.is_empty());
        let w: Vec<(u64, bool, bool, String)> = (1..=3).map(|i| (i, i == 2, false, format!("w{i}"))).collect();
        let l = layout(1024, 768, &w);
        assert_eq!(l.windows.len(), 3);
        assert!(l.windows[1].focused);
    }

    #[test]
    fn buttons_never_overlap_and_stay_left_of_the_tray() {
        let w: Vec<(u64, bool, bool, String)> = (0..12).map(|i| (i, false, false, format!("w{i}"))).collect();
        let l = layout(1024, 768, &w);
        for pair in l.windows.windows(2) {
            assert!(pair[0].rect.right() <= pair[1].rect.x);
        }
        assert!(l.windows.last().unwrap().rect.right() <= l.tray.x);
    }


    #[test]
    fn the_list_marks_the_focused_window_and_skips_untitled_ones() {
        let text = "7 0 0 640 480 0 cosmic-term\n3 10 10 300 200 1 editor\n9 0 0 1024 768 0 \n5 0 0 1024 768 0 shell\n";
        let got = parse_window_list(text);
        assert_eq!(got, vec![(7, true, false, "cosmic-term".to_string()), (3, false, true, "editor".to_string())]);
    }

    #[test]
    fn the_button_glyph_follows_the_title() {
        assert_eq!(glyph_for("user:/home/user - COSMIC Term"), 1);
        assert_eq!(glyph_for("/usr/share/ui/background.jpg - 26.7% - Viewer"), 4);
        assert_eq!(glyph_for("COSMIC Files"), 2);
        assert_eq!(glyph_for("COSMIC Editor"), 3);
        assert_eq!(glyph_for("something else"), 1);
    }

    #[test]
    fn a_broken_line_is_skipped_rather_than_hiding_the_rest() {
        let text = "not-a-window\n7 0 0 640 480 0 term\n";
        assert_eq!(parse_window_list(text), vec![(7, true, false, "term".to_string())]);
        assert!(parse_window_list("").is_empty());
    }

    #[test]
    fn many_windows_drop_buttons_rather_than_squeeze_them() {
        let w: Vec<(u64, bool, bool, String)> = (0..60).map(|i| (i, false, false, format!("w{i}"))).collect();
        let l = layout(1024, 768, &w);
        assert!(l.windows.len() < 60);
        for b in &l.windows {
            assert!(b.rect.w >= theme::CONTROL_W);
        }
    }

    #[test]
    fn hit_testing_finds_each_part() {
        let w = vec![(7u64, true, false, "term".to_string())];
        let l = layout(1024, 768, &w);
        assert_eq!(l.hit(l.start.x + 1, l.start.y + 1), TaskbarHit::Start);
        assert_eq!(l.hit(l.windows[0].rect.x + 1, l.windows[0].rect.y + 1), TaskbarHit::Window(7));
        assert_eq!(l.hit(l.clock.x + 1, l.clock.y + 1), TaskbarHit::Clock);
        assert_eq!(l.hit(500, 400), TaskbarHit::None);
    }
}
