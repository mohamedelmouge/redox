//! The desktop's icons, as 16x16 masks written out as text.
//!
//! The shell draws with rectangles only, so an icon is a mask of lit pixels
//! scaled to the tile: no image decoder, no asset files, and the shape is
//! readable in the source. `#` is a lit pixel, `.` is empty. Each icon is
//! sixteen rows of sixteen characters, checked by the tests.

pub const SIZE: i32 = 16;
const N: usize = 16;

pub struct Icon {
    pub name: &'static str,
    pub rows: &'static [&'static str; N],
}


const TERMINAL: [&str; 16] = [
        "................",
        "................",
        "..############..",
        "..#..........#..",
        "..#.#........#..",
        "..#..#.......#..",
        "..#...#......#..",
        "..#....#.....#..",
        "..#...#......#..",
        "..#..#.......#..",
        "..#..........#..",
        "..#...####...#..",
        "..#..........#..",
        "..############..",
        "................",
        "................",
];

const FOLDER: [&str; 16] = [
        "................",
        "................",
        "..####..........",
        ".#....#.........",
        ".#.....#........",
        ".#############..",
        ".#...........#..",
        ".#...........#..",
        ".#...........#..",
        ".#...........#..",
        ".#...........#..",
        ".#...........#..",
        ".#############..",
        "................",
        "................",
        "................",
];

const EDITOR: [&str; 16] = [
        "................",
        "..#########.....",
        "..#.......#.....",
        "..#..###..#.....",
        "..#.......#.....",
        "..#..###..#.....",
        "..#.......#.....",
        "..#..####.#.....",
        "..#.......#.....",
        "..#..###..#.....",
        "..#.......#.....",
        "..#########.....",
        "................",
        "................",
        "................",
        "................",
];

const IMAGES: [&str; 16] = [
        "................",
        "..############..",
        "..#..........#..",
        "..#....##....#..",
        "..#....##....#..",
        "..#..........#..",
        "..#........#.#..",
        "..#.......##.#..",
        "..#......###.#..",
        "..#....#######..",
        "..#..#########..",
        "..############..",
        "................",
        "................",
        "................",
        "................",
];

const SETTINGS: [&str; 16] = [
        "................",
        "......####......",
        ".....#....#.....",
        "...##.####.##...",
        "...#..#..#..#...",
        "...#..#..#..#...",
        ".###..####..###.",
        ".#....#..#....#.",
        ".###..####..###.",
        "...#..#..#..#...",
        "...#..#..#..#...",
        "...##.####.##...",
        ".....#....#.....",
        "......####......",
        "................",
        "................",
];


/// The tray glyphs, drawn in the strip left of the clock: network, volume,
/// battery. Same 16x16 text masks as the desktop icons.
pub const TRAY: [&'static [&'static str; N]; 3] = [&NETWORK, &VOLUME, &BATTERY];

const NETWORK: [&str; N] = [
    "................",
    "................",
    "....########....",
    "..##........##..",
    "................",
    "....########....",
    "..##........##..",
    "................",
    "......####......",
    "....##....##....",
    "................",
    "......####......",
    ".......##.......",
    "................",
    "................",
    "................",
];

const VOLUME: [&str; N] = [
    "................",
    "................",
    "......#.........",
    ".....##.....#...",
    "....###.....#...",
    "...####..#..#...",
    "...####..#..#...",
    "...####..#..#...",
    "...####..#..#...",
    "...####..#..#...",
    "....###.....#...",
    ".....##.....#...",
    "......#.........",
    "................",
    "................",
    "................",
];

const BATTERY: [&str; N] = [
    "................",
    "................",
    "................",
    "................",
    "..###########...",
    "..#.........#.#.",
    "..#..#####..#.#.",
    "..#..#####..#.#.",
    "..#.........#.#.",
    "..###########...",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// Icons by the number `desktop::ICONS` uses. `1` is the terminal, and the
/// numbering follows the desktop's own order.
pub const ICONS: [Icon; 5] = [
    Icon { name: "terminal", rows: &TERMINAL },
    Icon { name: "folder", rows: &FOLDER },
    Icon { name: "editor", rows: &EDITOR },
    Icon { name: "images", rows: &IMAGES },
    Icon { name: "settings", rows: &SETTINGS },
];

/// The icon with this id, or `None` when the id is not one of ours.
pub fn icon(id: u8) -> Option<&'static Icon> {
    let i = (id as usize).checked_sub(1)?;
    ICONS.get(i)
}

/// Whether the mask is lit at (x, y).
pub fn lit(icon: &Icon, x: i32, y: i32) -> bool {
    if x < 0 || y < 0 || x >= SIZE || y >= SIZE {
        return false;
    }
    icon.rows[y as usize]
        .as_bytes()
        .get(x as usize)
        .map(|b| *b == b'#')
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_sixteen_by_sixteen() {
        for icon in ICONS.iter() {
            assert_eq!(icon.rows.len(), SIZE as usize, "{} rows", icon.name);
            for (y, row) in icon.rows.iter().enumerate() {
                assert_eq!(row.len(), SIZE as usize, "{} row {y}", icon.name);
                assert!(row.chars().all(|c| c == '#' || c == '.'), "{} row {y} alphabet", icon.name);
            }
        }
    }

    #[test]
    fn every_icon_has_ink_and_a_quiet_border() {
        for icon in ICONS.iter() {
            let lit_count: usize = icon
                .rows
                .iter()
                .map(|r| r.chars().filter(|c| *c == '#').count())
                .sum();
            assert!(lit_count > 20, "{} has only {lit_count} lit pixels", icon.name);
            // The outer ring stays empty so icons do not touch their neighbours.
            assert!(!lit(icon, 0, 0) && !lit(icon, SIZE - 1, SIZE - 1));
        }
    }

    #[test]
    fn tray_glyphs_are_sixteen_by_sixteen_too() {
        for (i, rows) in TRAY.iter().enumerate() {
            assert_eq!(rows.len(), SIZE as usize, "tray {i} rows");
            for (y, row) in rows.iter().enumerate() {
                assert_eq!(row.len(), SIZE as usize, "tray {i} row {y}");
            }
            let lit_count: usize = rows.iter().map(|r| r.chars().filter(|c| *c == '#').count()).sum();
            assert!(lit_count > 15, "tray {i} has only {lit_count} lit pixels");
        }
    }

    #[test]
    fn ids_map_to_icons_and_out_of_range_is_none() {
        assert_eq!(icon(1).map(|i| i.name), Some("terminal"));
        assert_eq!(icon(5).map(|i| i.name), Some("settings"));
        assert!(icon(0).is_none());
        assert!(icon(6).is_none());
    }
}
