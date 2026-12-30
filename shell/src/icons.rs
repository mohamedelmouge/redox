//! Desktop icons and clock text for the Redox desktop shell.

use crate::panel::Rect;

/// Icon cells in reading order: down a column first, then the next column, which is
/// how every desktop people already know behaves.
pub fn icon_grid(area: Rect, count: usize, cell_w: i32, cell_h: i32, pad_x: i32, pad_y: i32) -> Vec<Rect> {
    let mut out = Vec::new();
    if cell_w <= 0 || cell_h <= 0 || area.w <= 0 || area.h <= 0 {
        return out;
    }
    let per_col = ((area.h - pad_y) / cell_h).max(1) as usize;
    for i in 0..count {
        let x = area.x + pad_x + (i / per_col) as i32 * cell_w;
        let y = area.y + pad_y + (i % per_col) as i32 * cell_h;
        if x + cell_w > area.right() || y + cell_h > area.bottom() {
            break;
        }
        out.push(Rect::new(x, y, cell_w, cell_h));
    }
    out
}

/// Taskbar clock text, 24-hour, zero padded, optionally with seconds.
pub fn clock_text(hours: u8, minutes: u8, seconds: u8, show_seconds: bool) -> String {
    if show_seconds {
        format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
    } else {
        format!("{:02}:{:02}", hours, minutes)
    }
}

/// Shorten a window title to fit a taskbar button, with a real ellipsis character.
pub fn truncate_label(title: &str, max_chars: usize) -> String {
    if title.chars().count() <= max_chars {
        return title.to_string();
    }
    if max_chars == 0 {
        return String::new();
    }
    let mut out: String = title.chars().take(max_chars - 1).collect();
    out.push('\u{2026}');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::desktop_rect;

    #[test]
    fn icons_fill_a_column_first() {
        let area = desktop_rect(1024, 768);
        let cells = icon_grid(area, 5, 96, 96, 8, 8);
        assert_eq!(cells.len(), 5);
        assert_eq!(cells[0].x, cells[1].x);
        assert!(cells[1].y > cells[0].y);
        assert!(cells.iter().all(|c| area.contains(c.x, c.y)));
    }

    #[test]
    fn grid_stops_at_the_edge() {
        let area = desktop_rect(200, 200);
        let cells = icon_grid(area, 50, 96, 96, 8, 8);
        assert!(cells.len() < 50);
        for c in &cells {
            assert!(c.right() <= area.right() && c.bottom() <= area.bottom());
        }
    }

    #[test]
    fn clock_is_zero_padded() {
        assert_eq!(clock_text(9, 5, 7, false), "09:05");
        assert_eq!(clock_text(23, 59, 59, true), "23:59:59");
    }

    #[test]
    fn long_titles_are_truncated() {
        assert_eq!(truncate_label("Files", 10), "Files");
        assert_eq!(truncate_label("abcdefgh", 3).chars().count(), 3);
        assert_eq!(truncate_label("", 4), "");
    }
}
