//! One palette and one spacing scale for the whole shell.
//! Every surface, control and label takes its colours from here, so a dark theme
//! is a different `Palette` value rather than a second set of drawing code.

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    pub desktop_bg: u32,
    pub surface: u32,
    pub surface_hover: u32,
    pub surface_active: u32,
    pub border: u32,
    pub text: u32,
    pub text_muted: u32,
    pub accent: u32,
    pub accent_hover: u32,
    pub on_accent: u32,
    pub close_hover: u32,
    pub shadow: u32,
}

pub const LIGHT: Palette = Palette {
    desktop_bg: 0x0F5E8C,
    surface: 0xF3F3F3,
    surface_hover: 0xE8E8E8,
    surface_active: 0xDCDCDC,
    border: 0xCFCFCF,
    text: 0x1A1A1A,
    text_muted: 0x5F5F5F,
    accent: 0x0F6CBD,
    accent_hover: 0x115EA3,
    on_accent: 0xFFFFFF,
    close_hover: 0xC42B1C,
    shadow: 0x000000,
};

pub const DARK: Palette = Palette {
    desktop_bg: 0x0B2A3D,
    surface: 0x202020,
    surface_hover: 0x2B2B2B,
    surface_active: 0x353535,
    border: 0x3A3A3A,
    text: 0xF2F2F2,
    text_muted: 0xA6A6A6,
    accent: 0x4CC2FF,
    accent_hover: 0x6FD0FF,
    on_accent: 0x0A0A0A,
    close_hover: 0xC42B1C,
    shadow: 0x000000,
};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Theme { Light, Dark }

impl Theme {
    pub fn palette(self) -> Palette {
        match self { Theme::Light => LIGHT, Theme::Dark => DARK }
    }
}

/// Spacing scale in pixels. Every gap in the shell is a multiple of `UNIT`
/// so controls line up across programs.
pub const UNIT: i32 = 4;
pub const PAD: i32 = 2 * UNIT;
pub const TASKBAR_H: i32 = 8 * UNIT;
pub const CONTROL_H: i32 = 7 * UNIT;
/// The Start button carries a word, so it is wider than a square control.
pub const START_W: i32 = 12 * UNIT;
pub const TITLE_H: i32 = 7 * UNIT;
pub const BUTTON_W: i32 = 11 * UNIT;
pub const ICON_CELL_W: i32 = 24 * UNIT;
pub const ICON_CELL_H: i32 = 25 * UNIT;
pub const ICON_SIZE: i32 = 16 * UNIT;
pub const MENU_W: i32 = 90 * UNIT;
pub const MENU_ROW_H: i32 = 8 * UNIT;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_palettes_are_distinct() {
        assert_ne!(LIGHT.surface, DARK.surface);
        assert_ne!(LIGHT.text, DARK.text);
    }

    #[test]
    fn spacing_is_a_multiple_of_the_unit() {
        for v in [PAD, TASKBAR_H, CONTROL_H, TITLE_H, BUTTON_W, ICON_CELL_W, ICON_CELL_H, MENU_W, MENU_ROW_H] {
            assert_eq!(v % UNIT, 0, "{v} is not a multiple of {UNIT}");
        }
    }

    #[test]
    fn icon_fits_inside_its_cell() {
        assert!(ICON_SIZE < ICON_CELL_W);
        assert!(ICON_SIZE < ICON_CELL_H);
    }
}
