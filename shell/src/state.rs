//! Shell state and click routing for the Redox desktop shell.
//!
//! Everything here is pure: give it a click position and it says what the shell should
//! do. That keeps the decision logic testable on the host, away from the orbital client.

use crate::icons::icon_grid;
use crate::panel::{self, Rect, PANEL_HEIGHT};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Nothing,
    ToggleStart,
    LaunchApp(usize),
    FocusWindow(usize),
    MinimiseWindow(usize),
    CloseStart,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WinInfo {
    pub id: usize,
    pub minimised: bool,
}

pub struct Shell {
    pub apps: Vec<&'static str>,
    pub windows: Vec<WinInfo>,
    pub start_open: bool,
    pub screen_w: i32,
    pub screen_h: i32,
    pub icon_cell: i32,
}

impl Shell {
    pub fn new(screen_w: i32, screen_h: i32) -> Self {
        Shell { apps: Vec::new(), windows: Vec::new(), start_open: false, screen_w, screen_h, icon_cell: 96 }
    }

    pub fn panel(&self) -> Rect {
        panel::panel_rect(self.screen_w, self.screen_h)
    }

    pub fn taskbar(&self) -> Vec<Rect> {
        panel::taskbar_buttons(self.panel(), self.windows.len())
    }

    pub fn menu(&self) -> Vec<Rect> {
        panel::start_menu(panel::start_button(self.panel()), self.apps.len(), 28)
    }

    pub fn icons(&self) -> Vec<Rect> {
        icon_grid(panel::desktop_rect(self.screen_w, self.screen_h), self.apps.len(), self.icon_cell, self.icon_cell, 8, 8)
    }

    /// Which taskbar button a click landed on, if any.
    pub fn taskbar_hit(&self, x: i32, y: i32) -> Option<usize> {
        self.taskbar().iter().position(|r| r.contains(x, y))
    }

    /// Route one click. Order matters: the start menu sits above the panel, the panel
    /// above the desktop, and a click on the desktop closes an open start menu.
    pub fn click(&mut self, x: i32, y: i32) -> Action {
        if self.start_open {
            if let Some(i) = self.menu().iter().position(|r| r.contains(x, y)) {
                self.start_open = false;
                return Action::LaunchApp(i);
            }
        }
        if panel::start_button(self.panel()).contains(x, y) {
            self.start_open = !self.start_open;
            return Action::ToggleStart;
        }
        if self.panel().contains(x, y) {
            return match self.taskbar_hit(x, y) {
                Some(i) => {
                    // A taskbar button restores the window if it was minimised.
                    let id = self.windows[i].id;
                    self.focus(id);
                    Action::FocusWindow(id)
                }
                None => Action::Nothing,
            };
        }
        if let Some(i) = self.icons().iter().position(|r| r.contains(x, y)) {
            return Action::LaunchApp(i);
        }
        if self.start_open {
            self.start_open = false;
            return Action::CloseStart;
        }
        Action::Nothing
    }

    /// The window a taskbar button should focus: restore it if it was minimised.
    pub fn focus(&mut self, id: usize) -> bool {
        if let Some(w) = self.windows.iter_mut().find(|w| w.id == id) {
            w.minimised = false;
            return true;
        }
        false
    }

    pub fn window_count_label(&self) -> String {
        format!("{} windows", self.windows.len())
    }

    pub fn panel_height(&self) -> i32 {
        PANEL_HEIGHT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell() -> Shell {
        let mut s = Shell::new(1024, 768);
        s.apps = vec!["terminal", "files", "editor"];
        s.windows = vec![WinInfo { id: 7, minimised: false }, WinInfo { id: 9, minimised: true }];
        s
    }

    #[test]
    fn start_button_toggles_the_menu() {
        let mut s = shell();
        let b = panel::start_button(s.panel());
        assert_eq!(s.click(b.x + 2, b.y + 2), Action::ToggleStart);
        assert!(s.start_open);
        assert_eq!(s.click(b.x + 2, b.y + 2), Action::ToggleStart);
        assert!(!s.start_open);
    }

    #[test]
    fn menu_item_launches_and_closes_the_menu() {
        let mut s = shell();
        s.start_open = true;
        let item = s.menu()[1];
        assert_eq!(s.click(item.x + 4, item.y + 4), Action::LaunchApp(1));
        assert!(!s.start_open);
    }

    #[test]
    fn taskbar_button_focuses_its_window() {
        let mut s = shell();
        let btn = s.taskbar()[1];
        assert_eq!(s.click(btn.x + 4, btn.y + 4), Action::FocusWindow(9));
        assert!(!s.windows[1].minimised);
    }

    #[test]
    fn desktop_click_closes_the_menu() {
        let mut s = shell();
        s.start_open = true;
        assert_eq!(s.click(600, 200), Action::CloseStart);
        assert!(!s.start_open);
    }

    #[test]
    fn icon_launches_the_app() {
        let mut s = shell();
        let icon = s.icons()[0];
        assert_eq!(s.click(icon.x + 4, icon.y + 4), Action::LaunchApp(0));
    }
}
