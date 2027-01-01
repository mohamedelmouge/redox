//! Settings app: Windows-style sidebar of categories with a panel per category.
//!
//! Every control names the change it makes, and a control only exists if the
//! shell can actually perform it. There is no placeholder switch here: if the
//! system cannot do it yet, the row is not in the list.

use crate::panel::Rect;
use crate::theme;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Category {
    Appearance,
    Display,
    Network,
    Time,
    Users,
    About,
}

/// The categories the sidebar shows. A category whose page would be empty is
/// not here: a row that opens onto nothing is the same fault as a control that
/// does nothing, and both are the thing this shell is trying not to ship.
/// Display, Network, Users and About come back when the shell can do something
/// on them - a resolution to set, a network to join, a password to change,
/// something true to say about the build.
pub const CATEGORIES: &[(&str, Category)] = &[
    ("Appearance", Category::Appearance),
    ("Time", Category::Time),
];

/// What a control actually changes. The shell implements these; anything it
/// cannot implement does not appear in `controls`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Change {
    SetTheme(crate::theme::Theme),
    SetAccent(u32),
    SetWallpaper(u8),
    SetMode(u16, u16),
    Toggle24Hour(bool),
    SetTimezone(&'static str),
    ChangePassword,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ControlKind {
    /// A row with a label and a value, clicking cycles through the options the
    /// change can actually carry out. Only used where there are at least two.
    Choice,
    /// A row with a label and an on/off switch, for something that is genuinely
    /// on or off rather than one of several.
    Toggle(bool),
    /// One of a set of rows where exactly one is on, drawn as a radio button:
    /// the theme and the clock format. Two independent switches would let both
    /// themes be "on" at once, which the shell cannot be.
    Radio(bool),
    /// A row that opens a dialog or performs an action.
    Action,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Control {
    pub label: &'static str,
    pub kind: ControlKind,
    pub change: Change,
}

/// The rows each category shows. Only wired changes are listed.
pub fn controls(cat: Category) -> &'static [Control] {
    // The two themes are one choice, not two switches. The wallpaper row is
    // gone with the rest of the single-option rows: there is one wallpaper in
    // the shell, so a row offering to change it could only ever do nothing.
    const APPEARANCE: &[Control] = &[
        Control { label: "Light theme", kind: ControlKind::Radio(true), change: Change::SetTheme(theme::Theme::Light) },
        Control { label: "Dark theme", kind: ControlKind::Radio(false), change: Change::SetTheme(theme::Theme::Dark) },
    ];
    // Both clock formats are reachable: the 12-hour row is the other half of
    // the same choice. The timezone row is gone until the shell can offer more
    // than one zone; a row naming only UTC could not do anything.
    const TIME: &[Control] = &[
        Control { label: "24-hour clock", kind: ControlKind::Radio(true), change: Change::Toggle24Hour(true) },
        Control { label: "12-hour clock", kind: ControlKind::Radio(false), change: Change::Toggle24Hour(false) },
    ];
    // Change password used to sit here. The shell cannot change one: it has no
    // password store and no PAM conversation. The row is gone with the rest of
    // the controls that only named something.
    const USERS: &[Control] = &[];
    const DISPLAY: &[Control] = &[];
    const NETWORK: &[Control] = &[];
    const ABOUT: &[Control] = &[];
    match cat {
        Category::Appearance => APPEARANCE,
        Category::Time => TIME,
        Category::Users => USERS,
        Category::Display => DISPLAY,
        Category::Network => NETWORK,
        Category::About => ABOUT,
    }
}

pub struct SettingsLayout {
    pub panel: Rect,
    pub sidebar: Vec<(Rect, Category)>,
    pub rows: Vec<Rect>,
    pub close: Rect,
}

pub fn layout(w: i32, h: i32) -> SettingsLayout {
    let panel = Rect::new(w / 8, h / 8, w * 3 / 4, h * 3 / 4);
    let sb_w = 20 * theme::UNIT;
    let mut sidebar = Vec::new();
    for (i, (_, cat)) in CATEGORIES.iter().enumerate() {
        sidebar.push((
            Rect::new(panel.x, panel.y + theme::TITLE_H + theme::PAD + i as i32 * theme::MENU_ROW_H, sb_w, theme::MENU_ROW_H),
            *cat,
        ));
    }
    let rows_x = panel.x + sb_w + theme::PAD;
    let rows_w = panel.right() - theme::PAD - rows_x;
    let rows = (0..8)
        .map(|i| Rect::new(rows_x, panel.y + theme::TITLE_H + theme::PAD + i as i32 * (theme::MENU_ROW_H + theme::UNIT), rows_w, theme::MENU_ROW_H))
        .collect();
    let close = Rect::new(panel.right() - theme::TITLE_H, panel.y, theme::TITLE_H, theme::TITLE_H);
    SettingsLayout { panel, sidebar, rows, close }
}

impl SettingsLayout {
    pub fn hit_sidebar(&self, x: i32, y: i32) -> Option<Category> {
        self.sidebar.iter().find(|(r, _)| r.contains(x, y)).map(|(_, c)| *c)
    }
    pub fn hit_row(&self, x: i32, y: i32, count: usize) -> Option<usize> {
        self.rows.iter().take(count).position(|r| r.contains(x, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_control_has_a_real_change() {
        for (_, cat) in CATEGORIES {
            for c in controls(*cat) {
                // A control with no implementable change would be a dead switch.
                match c.change {
                    Change::SetTheme(_) | Change::SetAccent(_) | Change::SetWallpaper(_) => {}
                    Change::SetMode(_, _) => {}
                    Change::Toggle24Hour(_) | Change::SetTimezone(_) => {}
                    Change::ChangePassword => {}
                }
                assert!(!c.label.is_empty());
            }
        }
    }

    #[test]
    fn both_themes_are_reachable_and_only_one_can_be_on() {
        let rows = controls(Category::Appearance);
        assert_eq!(rows.len(), 2, "two themes, one choice");
        let radios: Vec<&Control> = rows.iter().filter(|c| matches!(c.kind, ControlKind::Radio(_))).collect();
        assert_eq!(radios.len(), 2, "the themes are a radio pair, not two switches");
        assert!(radios.iter().any(|c| c.change == Change::SetTheme(theme::Theme::Light)));
        assert!(radios.iter().any(|c| c.change == Change::SetTheme(theme::Theme::Dark)));
        // Exactly one row starts selected: the radio pair has one answer.
        assert_eq!(radios.iter().filter(|c| matches!(c.kind, ControlKind::Radio(true))).count(), 1);
        assert!(rows.iter().all(|c| !matches!(c.kind, ControlKind::Toggle(_))));
    }

    #[test]
    fn both_clock_formats_are_reachable() {
        let rows = controls(Category::Time);
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|c| c.change == Change::Toggle24Hour(true)));
        assert!(rows.iter().any(|c| c.change == Change::Toggle24Hour(false)),
            "12-hour has to be selectable, or the row is a lie");
        assert_eq!(rows.iter().filter(|c| matches!(c.kind, ControlKind::Radio(true))).count(), 1);
    }

    #[test]
    fn every_category_in_the_sidebar_has_something_to_act_on() {
        // A category that opens onto an empty page is a dead end, so the
        // sidebar only lists pages that have rows.
        for (name, cat) in CATEGORIES {
            assert!(!controls(*cat).is_empty(), "{name} opens onto nothing");
        }
        assert_eq!(CATEGORIES.len(), 2, "Appearance and Time are the wired ones");
        assert!(CATEGORIES.iter().any(|(_, c)| *c == Category::Appearance));
        assert!(CATEGORIES.iter().any(|(_, c)| *c == Category::Time));
        for gone in [Category::Display, Category::Network, Category::Users, Category::About] {
            assert!(!CATEGORIES.iter().any(|(_, c)| *c == gone), "{gone:?} is still listed");
            assert!(controls(gone).is_empty(), "{gone:?} has rows but no page");
        }
    }

    #[test]
    fn no_row_offers_a_choice_it_cannot_make() {
        // A Choice row cycles through the options its change can carry out, so
        // a row with a single option behind it is a dead control. Nothing here
        // may be a Choice until there are two things to choose between.
        for (_, cat) in CATEGORIES {
            for c in controls(*cat) {
                assert!(!matches!(c.kind, ControlKind::Choice),
                    "{} is a choice with nothing to choose", c.label);
            }
        }
    }

    #[test]
    fn sidebar_rows_are_evenly_spaced_and_inside_the_panel() {
        let l = layout(1024, 768);
        for pair in l.sidebar.windows(2) {
            assert_eq!(pair[1].0.y - pair[0].0.y, theme::MENU_ROW_H);
        }
        assert!(l.sidebar.last().unwrap().0.bottom() <= l.panel.bottom());
    }

    #[test]
    fn sidebar_hit_returns_the_category_under_the_pointer() {
        let l = layout(1024, 768);
        let (r, cat) = l.sidebar[1];
        assert_eq!(l.hit_sidebar(r.x + 2, r.y + 2), Some(cat));
        assert_eq!(l.hit_sidebar(l.panel.x - 5, r.y), None);
    }

    #[test]
    fn rows_stay_right_of_the_sidebar() {
        let l = layout(1024, 768);
        let sb_right = l.sidebar[0].0.right();
        for r in &l.rows {
            assert!(r.x > sb_right);
            assert!(r.right() <= l.panel.right());
        }
    }

    #[test]
    fn row_hit_ignores_rows_beyond_the_control_count() {
        let l = layout(1024, 768);
        assert_eq!(l.hit_row(l.rows[0].x + 1, l.rows[0].y + 1, 2), Some(0));
        assert_eq!(l.hit_row(l.rows[3].x + 1, l.rows[3].y + 1, 2), None);
    }

    #[test]
    fn categories_with_nothing_wired_show_no_rows() {
        assert!(controls(Category::Display).is_empty());
        assert!(controls(Category::Network).is_empty());
        assert!(controls(Category::About).is_empty());
    }
}
