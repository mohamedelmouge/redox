//! Desktop icons and clock text for the Redox desktop shell.

use crate::panel::Rect;

/// Icon cells in reading order: down a column first, then the next column, which is
/// how every desktop people already know behaves.
pub fn icon_grid(area: Rect, count: usize, cell_w: i32, cell_h: i32, pad_x: i32, pad_y: i32) -> Vec<Rect> {
    let mut out = Vec::new();
    // Negative padding would place cells off the top or left edge, outside the
    // area they are supposed to sit in. There is no sensible reading of it, so
    // it is refused rather than clamped.
    if cell_w <= 0 || cell_h <= 0 || area.w <= 0 || area.h <= 0 || pad_x < 0 || pad_y < 0 {
        return out;
    }
    // i64 throughout: `count` is a usize and a cell can be any size, so the
    // column index times the cell width can pass i32 before the edge check
    // gets a chance to stop the loop.
    let per_col = (((area.h as i64 - pad_y as i64) / cell_h as i64).max(1)) as i64;
    let (ax, ay) = (area.x as i64, area.y as i64);
    let (aw, ah) = (cell_w as i64, cell_h as i64);
    let (right, bottom) = (area.right() as i64, area.bottom() as i64);
    for i in 0..count {
        let x = ax + pad_x as i64 + (i as i64 / per_col) * aw;
        let y = ay + pad_y as i64 + (i as i64 % per_col) * ah;
        if x + aw > right || y + ah > bottom {
            break;
        }
        out.push(Rect::new(x as i32, y as i32, cell_w, cell_h));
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
///
/// This counts characters, not pixels, and that is deliberate: it is the
/// taskbar's label, drawn at one size in a button that has slack at both ends,
/// so a wide title loses a few pixels rather than overflowing. The title bar
/// uses `fit_title` in `render`, which measures the pixels of the face actually
/// loaded, because there the label has to fit between the buttons exactly.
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
    fn negative_padding_is_refused_rather_than_placing_cells_off_the_edge() {
        let area = desktop_rect(1024, 768);
        assert!(icon_grid(area, 4, 96, 96, -8, 8).is_empty());
        assert!(icon_grid(area, 4, 96, 96, 8, -8).is_empty());
        assert!(icon_grid(area, 4, 96, 96, -1000, -1000).is_empty());
        // Zero is not negative: a grid with no padding is still a grid.
        assert_eq!(icon_grid(area, 4, 96, 96, 0, 0).len(), 4);
    }

    #[test]
    fn an_enormous_count_cannot_overflow_the_cell_position() {
        let area = desktop_rect(1024, 768);
        // Enough cells to run past the edge of the area many times over; the
        // loop must stop at the edge instead of computing a wrapped position.
        let cells = icon_grid(area, usize::MAX, 96, 96, 8, 8);
        assert!(!cells.is_empty());
        assert!(cells.len() < 100, "only the cells that fit are placed, got {}", cells.len());
        for c in &cells {
            assert!(c.right() <= area.right() && c.bottom() <= area.bottom(), "{c:?} leaves {area:?}");
            assert!(c.x >= area.x && c.y >= area.y, "{c:?} starts before {area:?}");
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
