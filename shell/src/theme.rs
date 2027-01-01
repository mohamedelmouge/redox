//! One palette and one spacing scale for the whole shell.
//! Every surface, control and label takes its colours from here, so a dark theme
//! is a different `Palette` value rather than a second set of drawing code.
//!
//! The palette follows the current Windows look: a light bar with a blue
//! accent, near-black text, and a red close hover. The colours are ours, picked
//! to match the look, not taken from any Microsoft theme file.

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    pub desktop_bg: u32,
    /// Label under a desktop icon that is not selected: a muted white that
    /// still reads on the blue wallpaper.
    pub desktop_label: u32,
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
    // The wallpaper is painted as a gradient over this, so this is the fallback.
    desktop_bg: 0x0A5CA8,
    desktop_label: 0xD8_E6_F4,
    surface: 0xF3F3F3,
    surface_hover: 0xE6E6E6,
    surface_active: 0xD6D6D6,
    border: 0xDADADA,
    text: 0x1A1A1A,
    text_muted: 0x5C5C5C,
    accent: 0x0067C0,
    accent_hover: 0x1975C5,
    on_accent: 0xFFFFFF,
    close_hover: 0xC42B1C,
    shadow: 0x000000,
};

pub const DARK: Palette = Palette {
    desktop_bg: 0x0A2A44,
    desktop_label: 0xC8D2DC,
    surface: 0x202020,
    surface_hover: 0x2C2C2C,
    surface_active: 0x383838,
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
/// A 48 pixel bar, the height the current Windows taskbar uses.
pub const TASKBAR_H: i32 = 12 * UNIT;
/// Taskbar controls are 40 pixel squares, centered in the bar.
pub const CONTROL_H: i32 = 10 * UNIT;
pub const CONTROL_W: i32 = 10 * UNIT;
/// The Start button is the same square as the other taskbar controls: the
/// mark inside it says what it is, the way the current Windows bar does.
pub const START_W: i32 = 10 * UNIT;
pub const TITLE_H: i32 = 8 * UNIT;
pub const BUTTON_W: i32 = 11 * UNIT;
pub const ICON_CELL_W: i32 = 24 * UNIT;
pub const ICON_CELL_H: i32 = 25 * UNIT;
pub const ICON_SIZE: i32 = 12 * UNIT;
/// The Start panel: wider than tall, centered over the Start button.
pub const MENU_W: i32 = 140 * UNIT;
pub const MENU_H: i32 = 130 * UNIT;
pub const MENU_ROW_H: i32 = 8 * UNIT;
/// The desktop's right-click menu: wide enough for "Change wallpaper" with
/// room around it, and one row per entry.
pub const CONTEXT_W: i32 = 50 * UNIT;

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
        for v in [PAD, TASKBAR_H, CONTROL_H, CONTROL_W, TITLE_H, BUTTON_W, ICON_CELL_W, ICON_CELL_H, MENU_W, MENU_H, MENU_ROW_H, CONTEXT_W] {
            assert_eq!(v % UNIT, 0, "{v} is not a multiple of {UNIT}");
        }
    }

    #[test]
    fn icon_fits_inside_its_cell() {
        assert!(ICON_SIZE < ICON_CELL_W);
        assert!(ICON_SIZE < ICON_CELL_H);
    }

    #[test]
    fn taskbar_controls_fit_inside_the_bar() {
        assert!(CONTROL_H < TASKBAR_H);
        assert_eq!((TASKBAR_H - CONTROL_H) / 2, UNIT);
    }
}
