//! Painting the shell: desktop, taskbar, start menu and window buttons.
//! Takes a `Surface`, so tests drive it with a recorder and the real binary
//! drives it with an Orbital window.

use crate::context;
use crate::desktop::{self, DesktopState};
use crate::settings;
use crate::startmenu::{self, MenuLayout};
use crate::surface::Surface;
use crate::taskbar::{self, TaskbarLayout};
use crate::theme::{self, Palette};

pub struct ShellView {
    pub w: i32,
    pub h: i32,
    pub palette: Palette,
    pub taskbar: TaskbarLayout,
    pub menu_open: bool,
    pub menu: MenuLayout,
    pub desktop: DesktopState,
    pub clock: (u8, u8),
    /// Day and month for the date line under the clock, 1-based.
    pub date: (u8, u8),
    /// Which menu entry the keyboard is on, when the menu is open.
    pub menu_selected: Option<usize>,
    /// What has been typed into the Start panel's search field.
    pub menu_query: String,
    /// The theme the user picked. The palette follows it.
    pub theme: theme::Theme,
    /// 24-hour clock, or 12-hour with am/pm. Set from Settings.
    pub clock24: bool,
    /// Which wallpaper is painted. Set from Settings.
    pub wallpaper: u8,
    /// The Settings panel, which shares the panel window with Start.
    pub settings_open: bool,
    /// The Settings category showing in the sidebar.
    pub settings_cat: settings::Category,
    /// The desktop's right-click menu, when it is open.
    pub context: Option<context::ContextLayout>,
    /// The apps launched from the shell, most recent first, at most five. The
    /// Start panel lists them under the grid.
    pub recent: Vec<usize>,
    /// Which desktop icon each cell shows. "Arrange icons" reorders this, so
    /// the icons move without the icon table itself changing.
    pub desktop_order: Vec<usize>,
}

/// One desktop icon: the 16x16 mask from `icons_data`, scaled to the tile and
/// drawn one rectangle per lit pixel. `ink` is the shape, `paper` is unused by
/// the masks today and kept so a two-tone icon can be added without changing
/// every call site.
fn draw_icon_glyph(s: &mut dyn Surface, r: crate::panel::Rect, id: u8, ink: u32, paper: u32) {
    let _ = paper;
    let Some(icon) = crate::icons_data::icon(id) else {
        return;
    };
    let unit = (r.w / crate::icons_data::SIZE).max(1);
    let drawn = unit * crate::icons_data::SIZE;
    let ox = r.x + (r.w - drawn) / 2;
    let oy = r.y + (r.h - drawn) / 2;
    for y in 0..crate::icons_data::SIZE {
        for x in 0..crate::icons_data::SIZE {
            if crate::icons_data::lit(icon, x, y) {
                s.rect(ox + x * unit, oy + y * unit, unit, unit, ink);
            }
        }
    }
}

fn draw_start_mark(s: &mut dyn Surface, r: crate::panel::Rect, ink: u32) {
    let gap = (r.w / 8).max(1);
    let pane = ((r.w - gap) / 2).max(2);
    let x = r.x + (r.w - (pane * 2 + gap)) / 2;
    let y = r.y + (r.h - (pane * 2 + gap)) / 2;
    for row in 0..2 {
        for col in 0..2 {
            s.rect(x + col * (pane + gap), y + row * (pane + gap), pane, pane, ink);
        }
    }
}

/// Shorten a window title until it fits `width` pixels, ending in an ellipsis.
/// `measure` is the surface's own text width, so the bitmap fallback and a real
/// face both fit their own glyphs.
fn fit_title(title: &str, width: i32, measure: impl Fn(&str) -> i32) -> String {
    if width <= 0 {
        return String::new();
    }
    if measure(title) <= width {
        return title.to_string();
    }
    let mut out: String = String::new();
    for ch in title.chars() {
        let mut next = out.clone();
        next.push(ch);
        next.push('\u{2026}');
        if measure(&next) > width {
            break;
        }
        out.push(ch);
    }
    out.push('\u{2026}');
    out
}

impl ShellView {
    pub fn new(w: i32, h: i32, windows: &[(u64, bool, bool, String)], theme: theme::Theme) -> Self {
        let taskbar = taskbar::layout(w, h, windows);
        let menu = startmenu::layout(w, h, taskbar.start);
        ShellView {
            w,
            h,
            palette: theme.palette(),
            taskbar,
            menu_open: false,
            menu,
            desktop: DesktopState::default(),
            clock: (0, 0),
            date: (1, 1),
            menu_selected: None,
            menu_query: String::new(),
            theme,
            clock24: true,
            wallpaper: 0,
            settings_open: false,
            settings_cat: settings::Category::Appearance,
            context: None,
            recent: Vec::new(),
            desktop_order: (0..desktop::ICONS.len()).collect(),
        }
    }

    /// Take a fresh window list. Returns true when the taskbar's buttons
    /// changed, so the caller repaints only then. The list comes from the
    /// window server and is the only thing that says what is on the screen.
    pub fn set_windows(&mut self, windows: &[(u64, bool, bool, String)]) -> bool {
        let same = self.taskbar.windows.len() == windows.len()
            && self
                .taskbar
                .windows
                .iter()
                .zip(windows.iter())
                .all(|(b, (id, focused, minimised, title))| {
                    b.id == *id
                        && b.focused == *focused
                        && b.minimised == *minimised
                        && b.title == *title
                });
        if same {
            return false;
        }
        self.taskbar = taskbar::layout(self.w, self.h, windows);
        self.relayout();
        true
    }

    /// The time the taskbar shows, in the format Settings has chosen.
    pub fn clock_label(&self) -> String {
        let (h, m) = self.clock;
        if self.clock24 {
            format!("{:02}:{:02}", h, m)
        } else {
            // 12-hour: midnight and noon are both 12, the way a clock face
            // reads, and the marker is lower case the way Windows shows it.
            let hour = h % 12;
            let hour = if hour == 0 { 12 } else { hour };
            let marker = if h < 12 { "am" } else { "pm" };
            format!("{}:{:02} {}", hour, m, marker)
        }
    }

    /// Apply one change from the Settings panel. Returns whether anything
    /// changed, so the caller only repaints when it did.
    pub fn apply(&mut self, change: settings::Change) -> bool {
        match change {
            settings::Change::SetTheme(t) => {
                if self.theme == t {
                    return false;
                }
                self.theme = t;
                self.palette = t.palette();
                true
            }
            settings::Change::Toggle24Hour(on) => {
                if self.clock24 == on {
                    return false;
                }
                self.clock24 = on;
                true
            }
            settings::Change::SetWallpaper(i) => {
                if self.wallpaper == i {
                    return false;
                }
                self.wallpaper = i;
                true
            }
            // The rest are named by the model but not wired to a control yet,
            // so nothing in the panel can ask for them.
            settings::Change::SetAccent(_)
            | settings::Change::SetMode(_, _)
            | settings::Change::SetTimezone(_)
            | settings::Change::ChangePassword => false,
        }
    }

    /// Whether a point is inside the panel window, whichever panel it shows.
    pub fn front_panel_contains(&self, x: i32, y: i32) -> bool {
        (self.menu_open || self.settings_open) && self.front_panel().contains(x, y)
    }

    /// The rectangle the panel window occupies: the Settings panel when it is
    /// open, otherwise the Start panel.
    pub fn front_panel(&self) -> crate::panel::Rect {
        if self.settings_open {
            settings::layout(self.w, self.h).panel
        } else {
            self.menu.panel
        }
    }

    /// The desktop icon a screen point falls on, by icon index rather than
    /// cell index, because the icons can be arranged.
    pub fn icon_at(&self, x: i32, y: i32) -> Option<usize> {
        let area = crate::panel::Rect::new(0, 0, self.w, self.h - theme::TASKBAR_H);
        (0..self.desktop_order.len())
            .find(|i| desktop::cell(*i, area).contains(x, y))
            .map(|cell| self.desktop_order[cell])
    }

    pub fn open_context(&mut self, x: i32, y: i32) {
        self.context = Some(context::layout(x, y, self.w, self.h));
        self.menu_open = false;
        self.settings_open = false;
    }

    pub fn close_context(&mut self) {
        self.context = None;
    }

    /// A click with the menu open: an entry runs, anywhere else just closes it.
    /// Returns the action when the click landed on one.
    pub fn context_click(&mut self, x: i32, y: i32) -> Option<context::ContextAction> {
        let l = self.context.take()?;
        l.hit(x, y)
    }

    /// Sort the desktop icons by their label, keeping the shell's own order for
    /// two labels that match.
    pub fn arrange_icons(&mut self) {
        let mut order = self.desktop_order.clone();
        order.sort_by(|a, b| {
            desktop::ICONS[*a]
                .label
                .to_lowercase()
                .cmp(&desktop::ICONS[*b].label.to_lowercase())
        });
        self.desktop_order = order;
    }

    /// The next wallpaper, cycling through the ones the paint code carries.
    pub fn next_wallpaper(&mut self) {
        let next = (self.wallpaper + 1) % 3;
        self.apply(settings::Change::SetWallpaper(next));
    }

    /// Remember an app the shell just started. A program that is not in the
    /// Start list is not remembered: the list has to be able to launch what it
    /// shows, and it can only launch what it knows.
    pub fn note_launch(&mut self, path: &str) {
        let Some(app) = startmenu::APPS.iter().position(|a| match a.action {
            startmenu::Action::Launch(p) => p == path,
            _ => false,
        }) else {
            return;
        };
        self.recent.retain(|a| *a != app);
        self.recent.insert(0, app);
        self.recent.truncate(5);
        self.relayout();
    }

    /// Rebuild the panel layout from the current query and recent list.
    fn relayout(&mut self) {
        self.menu = startmenu::layout_with(self.w, self.h, self.taskbar.start, &self.menu_query, &self.recent);
    }

    pub fn open_settings(&mut self) {
        self.settings_open = true;
        self.menu_open = false;
        self.menu_query.clear();
    }

    /// A click inside the panel window. Returns true when it was on the
    /// Settings panel at all, so the caller knows not to treat it as a click
    /// on the desktop behind it.
    pub fn settings_click(&mut self, x: i32, y: i32) -> bool {
        if !self.settings_open {
            return false;
        }
        let l = settings::layout(self.w, self.h);
        if !l.panel.contains(x, y) {
            return false;
        }
        if l.close.contains(x, y) {
            self.settings_open = false;
            return true;
        }
        if let Some(cat) = l.hit_sidebar(x, y) {
            self.settings_cat = cat;
            return true;
        }
        let controls = settings::controls(self.settings_cat);
        if let Some(i) = l.hit_row(x, y, controls.len()) {
            self.apply(controls[i].change);
        }
        true
    }

    /// The desktop background: a blue field with a soft bloom in the middle, the
    /// way the current Windows wallpaper reads. Painted in bands so it needs
    /// nothing but `rect`.
    fn paint_wallpaper(&self, s: &mut dyn Surface) {
        // A flat fill first, so the whole screen is painted even if a band is
        // skipped, then the gradient over it.
        s.rect(0, 0, self.w, self.h, self.palette.desktop_bg);
        // Three wallpapers, chosen in Settings. The field colours are the
        // difference; the bloom and the banding are the same drawing for all
        // of them, so a new one is a colour, not a second painter.
        let (top, bottom) = match self.wallpaper {
            1 => ((6.0, 26.0, 40.0), (40.0, 74.0, 96.0)),
            2 => ((10.0, 40.0, 44.0), (36.0, 104.0, 96.0)),
            _ => ((8.0, 48.0, 110.0), (30.0, 118.0, 190.0)),
        };
        let bands = 48;
        let (w, h) = (self.w, self.h);
        for i in 0..bands {
            let t = i as f32 / (bands - 1) as f32;
            // top is the deeper colour, bottom the lighter one, like a lit
            // surface. `t` runs 0 at the top to 1 at the bottom.
            let r = (top.0 + (bottom.0 - top.0) * t) as u32;
            let g = (top.1 + (bottom.1 - top.1) * t) as u32;
            let b = (top.2 + (bottom.2 - top.2) * t) as u32;
            let col = (r << 16) | (g << 8) | b;
            let y = (i as i32 * h) / bands;
            let y2 = (((i + 1) as i32 * h) / bands).max(y + 1);
            s.rect(0, y, w, y2 - y, col);
        }
        // The bloom: a soft radial light in the lower middle, drawn as one
        // rect per scan line so the edge steps by a pixel, not by a band. The
        // light is added to the field colour, so it can only brighten it.
        let cx = w / 2;
        let cy = (h as f32 * 0.60) as i32;
        let rx = (w as f32 * 0.40) as i32;
        let ry = (h as f32 * 0.26) as i32;
        for dy in -ry..ry {
            let t = dy as f32 / ry as f32;
            let half = ((1.0 - t * t).max(0.0)).sqrt();
            let iw = (rx as f32 * half) as i32;
            if iw <= 0 { continue; }
            let y = cy + dy;
            // field colour for this row, the same ramp the bands use
            let f = ((y as f32 / h as f32) * (bands - 1) as f32) as i32;
            let ft = f as f32 / (bands - 1) as f32;
            let fr = 8.0 + 22.0 * (1.0 - ft);
            let fg = 48.0 + 70.0 * (1.0 - ft);
            let fb = 110.0 + 80.0 * (1.0 - ft);
            let glow = half.powf(1.8);
            let r = (fr + 70.0 * glow) as u32;
            let g = (fg + 90.0 * glow) as u32;
            let b = (fb + 70.0 * glow) as u32;
            s.rect(cx - iw, y, iw * 2, 1, (r.min(255) << 16) | (g.min(255) << 8) | b.min(255));
        }
    }

    /// Everything behind the windows: wallpaper, desktop icons and the Start
    /// panel when it is open. Painted into the desktop window.
    pub fn paint_desktop(&self, s: &mut dyn Surface) {
        let p = self.palette;
        self.paint_wallpaper(s);

        // Desktop icons: a glyph and a label, no tile behind them, the way the
        // current Windows desktop shows them.
        let area = crate::panel::Rect::new(0, 0, self.w, self.h - theme::TASKBAR_H);
        for cell_index in 0..self.desktop_order.len() {
            let i = self.desktop_order[cell_index];
            let cell = desktop::cell(cell_index, area);
            let sel = self.desktop.selected == Some(i);
            if sel {
                s.rect(cell.x + 2, cell.y + 2, cell.w - 4, cell.h - 4, p.accent);
            }
            let ir = desktop::icon_rect(cell);
            // Selected: white on the accent tile. Unselected: the ordinary text
            // colour over the wallpaper, which is what is actually behind it.
            // White on both, because the wallpaper is blue and the palette's
            // text colour is meant for the light panels: what differs is what
            // sits behind the label, the accent tile or the wallpaper.
            // Selected: pure white on the accent tile. Unselected: a muted
            // white, so the two states read differently on the wallpaper.
            let ink = if sel { p.on_accent } else { p.desktop_label };
            let paper = if sel { p.accent } else { p.desktop_bg };
            draw_icon_glyph(s, ir, desktop::ICONS[i].icon, ink, paper);
            let lr = desktop::label_rect(cell);
            s.text_on(lr.x + 2, lr.y, 11, ink, paper, desktop::ICONS[i].label);
        }

        if self.menu_open {
            self.paint_menu(s);
        }
        if let Some(l) = &self.context {
            self.paint_context(s, l);
        }
    }

    fn paint_context(&self, s: &mut dyn Surface, l: &context::ContextLayout) {
        let p = self.palette;
        s.rect(l.panel.x, l.panel.y, l.panel.w, l.panel.h, p.surface);
        s.rect(l.panel.x, l.panel.y, l.panel.w, 1, p.border);
        for (i, r) in l.rows.iter().enumerate() {
            let Some(item) = context::ITEMS.get(i) else { break };
            s.text_on(r.x + theme::PAD * 2, r.y + (r.h - 13) / 2, 13, p.text, p.surface, item.label);
        }
    }

    /// The taskbar on its own, painted into its own window so it stays above
    /// the app windows. Coordinates are screen coordinates; the caller's
    /// surface shifts them into the bar window.
    pub fn paint_bar(&self, s: &mut dyn Surface) {
        let p = self.palette;
        // Taskbar: one flat strip with a hairline on top, controls centred.
        s.rect(self.taskbar.bar.x, self.taskbar.bar.y, self.taskbar.bar.w, self.taskbar.bar.h, p.surface);
        s.rect(self.taskbar.bar.x, self.taskbar.bar.y, self.taskbar.bar.w, 1, p.border);

        // Start: the mark on its own, no filled block.
        let mark = crate::panel::Rect::new(
            self.taskbar.start.x + 4,
            self.taskbar.start.y + 4,
            self.taskbar.start.w - 8,
            self.taskbar.start.h - 8,
        );
        draw_start_mark(s, mark, p.accent);

        for (i, r) in self.taskbar.pinned.iter().enumerate() {
            let tile = crate::panel::Rect::new(r.x + 4, r.y + 4, r.w - 8, r.h - 8);
            let icon = startmenu::APPS.get(i).map(|a| a.icon).unwrap_or(1);
            draw_icon_glyph(s, tile, icon, p.text, p.surface);
        }

        for b in &self.taskbar.windows {
            let bg = if b.focused {
                p.surface_active
            } else if b.minimised {
                p.surface
            } else {
                p.surface_hover
            };
            s.rect(b.rect.x, b.rect.y, b.rect.w, b.rect.h, bg);
            // The app's glyph, then its name, the way the bar shows a running
            // window. The window server's list carries no icon, so every
            // window gets the same generic tile; the name is what tells them
            // apart, trimmed with an ellipsis to the space that is left.
            let glyph = (b.rect.h - 16).max(10);
            let icon = crate::panel::Rect::new(
                b.rect.x + 6,
                b.rect.y + (b.rect.h - glyph) / 2,
                glyph,
                glyph,
            );
            draw_icon_glyph(s, icon, taskbar::glyph_for(&b.title), p.text, bg);
            let text_x = icon.right() + 6;
            let text_w = b.rect.right() - 6 - text_x;
            if text_w > 20 {
                let size = (b.rect.h / 3).max(9);
                let label = fit_title(&b.title, text_w, |t| s.text_width(size, t));
                // `text_on` takes the top of the em box, but the ink only fills
                // about three quarters of it, so centre the ink, not the box.
                let ink = (size * 3) / 4;
                let ty = b.rect.y + (b.rect.h - ink) / 2 - (size - ink);
                s.text_on(text_x, ty, size, p.text, bg, &label);
            }
            // A short accent bar under a focused window, the way the bar marks
            // the running app.
            if b.focused {
                s.rect(b.rect.x + b.rect.w / 4, b.rect.y + b.rect.h - 3, b.rect.w / 2, 3, p.accent);
            }
        }

        // Tray: network, volume and battery, in the strip left of the clock.
        {
            let cell_w = self.taskbar.tray.w / crate::icons_data::TRAY.len() as i32;
            let unit = (cell_w.min(self.taskbar.tray.h) / crate::icons_data::SIZE).max(1);
            let drawn = unit * crate::icons_data::SIZE;
            for (i, rows) in crate::icons_data::TRAY.iter().enumerate() {
                let cell_x = self.taskbar.tray.x + i as i32 * cell_w;
                let ox = cell_x + (cell_w - drawn) / 2;
                let oy = self.taskbar.tray.y + (self.taskbar.tray.h - drawn) / 2;
                for y in 0..crate::icons_data::SIZE {
                    for x in 0..crate::icons_data::SIZE {
                        if rows[y as usize].as_bytes()[x as usize] == b'#' {
                            s.rect(ox + x * unit, oy + y * unit, unit, unit, p.text_muted);
                        }
                    }
                }
            }
        }

        // Clock: time over date, right aligned in the tray.
        let (dd, mo) = self.date;
        let time = self.clock_label();
        let date = format!("{:02}/{:02}", dd, mo);
        let time_w = s.text_width(13, &time);
        let date_w = s.text_width(11, &date);
        s.text_on(self.taskbar.clock.x + self.taskbar.clock.w - time_w - 6, self.taskbar.clock.y + 4, 13, p.text, p.surface, &time);
        s.text_on(self.taskbar.clock.x + self.taskbar.clock.w - date_w - 6, self.taskbar.clock.y + 20, 11, p.text_muted, p.surface, &date);
    }

    /// Both parts into one surface. The binary paints them into two windows;
    /// this keeps the tests and any single-window caller working.
    pub fn paint(&self, s: &mut dyn Surface) {
        self.paint_desktop(s);
        self.paint_bar(s);
    }

    /// The panel window on its own: Settings when it is open, otherwise the
    /// Start panel. One window serves both, so opening Settings over a running
    /// app costs nothing new.
    pub fn paint_menu_panel(&self, s: &mut dyn Surface) {
        if self.settings_open {
            self.paint_settings(s);
        } else if self.menu_open {
            self.paint_menu(s);
        }
    }

    fn paint_settings(&self, s: &mut dyn Surface) {
        let p = self.palette;
        let l = settings::layout(self.w, self.h);
        let panel = l.panel;
        // The window behind, then the sidebar, so the selected category reads
        // as a different surface rather than a different colour of text.
        s.rect(panel.x, panel.y, panel.w, panel.h, p.surface);
        s.rect(panel.x, panel.y, panel.w, theme::TITLE_H, p.surface_hover);
        s.text_on(panel.x + theme::PAD * 2, panel.y + (theme::TITLE_H - 13) / 2, 13, p.text, p.surface_hover, "Settings");
        // Close button: an X drawn as two diagonals.
        let c = l.close;
        for i in 0..7 {
            s.rect(c.x + c.w / 2 - 5 + i, c.y + c.h / 2 - 5 + i, 2, 1, p.text);
            s.rect(c.x + c.w / 2 + 4 - i, c.y + c.h / 2 - 5 + i, 2, 1, p.text);
        }
        for (r, cat) in &l.sidebar {
            let on = *cat == self.settings_cat;
            if on {
                s.rect(r.x, r.y, r.w, r.h, p.surface_active);
                s.rect(r.x, r.y, 2, r.h, p.accent);
            }
            let name = settings::CATEGORIES
                .iter()
                .find(|(_, c)| c == cat)
                .map(|(n, _)| *n)
                .unwrap_or("");
            s.text_on(r.x + theme::PAD * 2, r.y + (r.h - 13) / 2, 13, p.text, if on { p.surface_active } else { p.surface }, name);
        }
        let controls = settings::controls(self.settings_cat);
        if controls.is_empty() {
            let r = l.rows[0];
            s.text_on(r.x, r.y + 4, 13, p.text_muted, p.surface, "Nothing here yet");
            return;
        }
        for (i, control) in controls.iter().enumerate() {
            let Some(r) = l.rows.get(i) else { break };
            s.rect(r.x, r.y, r.w, r.h, p.surface_hover);
            s.text_on(r.x + theme::PAD * 2, r.y + (r.h - 13) / 2, 13, p.text, p.surface_hover, control.label);
            // The state marker on the right: a filled circle for the chosen
            // one of a radio pair, a box with a tick for a switch, a chevron
            // for a row that opens something.
            let on = match control.kind {
                settings::ControlKind::Radio(on) | settings::ControlKind::Toggle(on) => Some(on),
                settings::ControlKind::Choice | settings::ControlKind::Action => None,
            };
            let cx = r.right() - theme::PAD * 3;
            let cy = r.y + r.h / 2;
            match on {
                Some(true) => {
                    for dy in -4..=4 {
                        let half = ((16 - dy * dy).max(0) as f32).sqrt() as i32;
                        s.rect(cx - half, cy + dy, (half * 2).max(1), 1, p.accent);
                    }
                }
                Some(false) => {
                    // An empty ring, so "not chosen" is visible rather than blank.
                    for dy in -4..=4 {
                        let half = ((16 - dy * dy).max(0) as f32).sqrt() as i32;
                        if half > 0 {
                            s.rect(cx - half, cy + dy, 1, 1, p.text_muted);
                            s.rect(cx + half, cy + dy, 1, 1, p.text_muted);
                        }
                    }
                }
                None => {
                    s.text_on(cx - 3, cy - 7, 13, p.text_muted, p.surface_hover, ">");
                }
            }
        }
    }

    fn paint_menu(&self, s: &mut dyn Surface) {
        let p = self.palette;
        let m = &self.menu;
        // Shadow, panel, hairline.
        s.rect(m.panel.x + 3, m.panel.y + 3, m.panel.w, m.panel.h, p.shadow);
        s.rect(m.panel.x, m.panel.y, m.panel.w, m.panel.h, p.surface);
        s.rect(m.panel.x, m.panel.y, m.panel.w, 1, p.border);

        // Search field: what has been typed, or the placeholder when empty.
        s.rect(m.search.x, m.search.y, m.search.w, m.search.h, p.surface_hover);
        let field_text = if self.menu_query.is_empty() { "Search" } else { self.menu_query.as_str() };
        let field_col = if self.menu_query.is_empty() { p.text_muted } else { p.text };
        s.text_on(m.search.x + 8, m.search.y + (m.search.h - 11) / 2, 11, field_col, p.surface_hover, field_text);

        // "Pinned" caption above the grid.
        s.text_on(m.panel.x + theme::PAD * 2, m.search.bottom() + theme::PAD, 13, p.text, p.surface, "Pinned");

        for (i, r) in m.rows.iter().enumerate() {
            let Some(app) = m.app_at(i) else { continue };
            let selected = self.menu_selected == Some(i);
            if selected {
                s.rect(r.x, r.y, r.w, r.h, p.accent);
            }
            let fg = if selected { p.on_accent } else { p.text };
            let tile = crate::panel::Rect::new(r.x + (r.w - 32) / 2, r.y + 8, 32, 32);
            draw_icon_glyph(s, tile, startmenu::APPS[app].icon, fg, p.surface);
            let label = startmenu::APPS[app].label;
            let label_w = s.text_width(11, label);
            let label_bg = if selected { p.accent } else { p.surface };
            s.text_on(r.x + (r.w - label_w) / 2, tile.bottom() + 8, 11, fg, label_bg, label);
        }

        // Recent apps, under the grid. A caption only when there is a list.
        if !m.recent_rows.is_empty() {
            let top = m.recent_rows[0].0;
            s.text_on(m.panel.x + theme::PAD * 2, top.y - theme::PAD * 2 - 6, 13, p.text, p.surface, "Recent");
            for (r, app) in &m.recent_rows {
                s.rect(r.x, r.y, r.w, r.h, p.surface_hover);
                let tile = crate::panel::Rect::new(r.x + theme::PAD, r.y + (r.h - 24) / 2, 24, 24);
                draw_icon_glyph(s, tile, startmenu::APPS[*app].icon, p.text, p.surface_hover);
                s.text_on(tile.right() + theme::PAD * 2, r.y + (r.h - 13) / 2, 13, p.text, p.surface_hover, startmenu::APPS[*app].label);
            }
        }

        // What the search field found, said in words when it found nothing.
        if m.items.is_empty() {
            s.text_on(m.panel.x + theme::PAD * 2, m.search.bottom() + 4 * theme::UNIT, 13, p.text_muted, p.surface, "No matches");
        }

        // Footer: the user on the left, power on the right.
        s.rect(m.footer.x, m.footer.y, m.footer.w, m.footer.h, p.surface);
        s.rect(m.footer.x, m.footer.y, m.footer.w, 1, p.border);
        // Account row: a filled circle with the first letter, then the name,
        // the way the Windows 11 panel shows the signed-in user.
        let av = 7 * theme::UNIT;
        let ax = m.footer.x + theme::PAD * 2;
        let ay = m.footer.y + (m.footer.h - av) / 2;
        let r = av / 2;
        for dy in -r..=r {
            let half = ((r * r - dy * dy).max(0) as f32).sqrt() as i32;
            s.rect(ax + r - half, ay + r + dy, (half * 2).max(1), 1, p.accent);
        }
        let initial = "user".chars().next().unwrap_or('u').to_uppercase().to_string();
        let iw = s.text_width(11, &initial);
        s.text_on(ax + r - iw / 2, ay + r - 5, 11, p.on_accent, p.accent, &initial);
        s.text_on(ax + av + theme::PAD * 2, m.footer.y + 10, 13, p.text, p.surface, "user");

        let power_selected = self.menu_selected == Some(self.menu.items.len());
        let pbg = if power_selected { p.accent } else { p.surface_hover };
        let pfg = if power_selected { p.on_accent } else { p.text };
        s.rect(m.power.x, m.power.y, m.power.w, m.power.h, pbg);
        // Power glyph: a ring with a gap at the top.
        let (cx, cy) = (m.power.x + m.power.w / 2, m.power.y + m.power.h / 2);
        s.rect(cx - 1, m.power.y + 3, 2, 7, pfg);
        s.rect(cx - 6, cy, 12, 2, pfg);
        s.rect(cx - 6, cy, 2, 8, pfg);
        s.rect(cx + 4, cy, 2, 8, pfg);
        s.rect(cx - 6, cy + 6, 12, 2, pfg);
    }
}


impl ShellView {
    /// Move the keyboard selection through the menu, wrapping at both ends.
    pub fn menu_move(&mut self, delta: i32) {
        let n = self.menu.selectable() as i32;
        let current = self.menu_selected.map(|i| i as i32).unwrap_or(-1);
        let next = (current + delta).rem_euclid(n);
        self.menu_selected = Some(next as usize);
    }

    /// The action the keyboard selection points at.
    pub fn menu_activate(&self) -> Option<startmenu::Action> {
        self.menu_selected.and_then(|i| self.menu.action_at(i))
    }

    /// Open or close the menu from the keyboard, keeping the selection honest.
    /// Closing also clears the search, so the panel opens whole next time.
    pub fn menu_toggle(&mut self) {
        self.menu_open = !self.menu_open;
        self.menu_selected = if self.menu_open { Some(0) } else { None };
        if !self.menu_open {
            self.menu_query.clear();
            self.relayout();
        }
    }

    /// Type into the search field: the grid narrows as the query grows, and the
    /// keyboard selection goes back to the first match.
    pub fn menu_type(&mut self, ch: char) {
        if !self.menu_open || !ch.is_ascii_graphic() {
            return;
        }
        self.menu_query.push(ch);
        self.relayout();
        self.menu_selected = self.first_selection();
    }

    /// Delete the last typed character.
    pub fn menu_backspace(&mut self) {
        if !self.menu_open {
            return;
        }
        self.menu_query.pop();
        self.relayout();
        self.menu_selected = self.first_selection();
    }

    /// The selection a relayout starts on: the first cell, or nothing at all
    /// when the query matched no app. Index zero with no results would point at
    /// Power, which is the one control the search was not asking for, and Enter
    /// would fire it.
    fn first_selection(&self) -> Option<usize> {
        if self.menu.items.is_empty() { None } else { Some(0) }
    }
}

/// The whole screen as one rect list, for callers that want to diff frames.
pub fn frame_rects(view: &ShellView) -> Vec<(i32, i32, i32, i32, u32)> {
    let mut r = crate::surface::Recorder::default();
    view.paint(&mut r);
    r.rects
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::Recorder;

    fn view() -> ShellView {
        ShellView::new(1024, 768, &[(1, true, false, "term".to_string()), (2, false, true, "editor".to_string())], theme::Theme::Light)
    }

    #[test]
    fn paints_wallpaper_then_taskbar_then_everything_else() {
        let v = view();
        let mut r = Recorder::default();
        v.paint(&mut r);
        let first = r.rects[0];
        assert_eq!((first.0, first.1, first.2, first.3), (0, 0, 1024, 768));
        assert!(r.rects.len() > 10);
    }

    #[test]
    fn clock_shows_a_time_and_a_date() {
        let v = view();
        let mut r = Recorder::default();
        v.paint(&mut r);
        let labels: Vec<&str> = r.texts.iter().map(|t| t.4.as_str()).collect();
        assert!(labels.iter().any(|l| l.contains(':')));
        assert!(labels.iter().any(|l| l.contains('/')));
    }

    #[test]
    fn menu_is_only_drawn_when_open() {
        let mut v = view();
        let mut closed = Recorder::default();
        v.paint(&mut closed);
        v.menu_open = true;
        let mut open = Recorder::default();
        v.paint(&mut open);
        assert!(open.rects.len() > closed.rects.len());
        let labels: Vec<&str> = open.texts.iter().map(|t| t.4.as_str()).collect();
        assert!(labels.contains(&"Pinned"));
        assert!(labels.contains(&"Search"));
    }

    #[test]
    fn the_focused_window_gets_an_accent_mark() {
        let v = view();
        let mut r = Recorder::default();
        v.paint(&mut r);
        assert!(r.rects.iter().any(|x| x.4 == v.palette.accent && x.2 > 2));
    }

    #[test]
    fn selected_desktop_icon_gets_a_highlight() {
        let mut v = view();
        v.desktop.selected = Some(0);
        let mut r = Recorder::default();
        v.paint(&mut r);
        assert!(r.rects.iter().any(|x| x.4 == v.palette.accent && x.2 > 2));
    }

    #[test]
    fn keyboard_opens_the_menu_on_the_first_entry() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        assert!(!v.menu_open);
        v.menu_toggle();
        assert!(v.menu_open);
        assert_eq!(v.menu_selected, Some(0));
        v.menu_toggle();
        assert!(!v.menu_open);
        assert_eq!(v.menu_selected, None);
    }

    #[test]
    fn keyboard_selection_wraps_through_power() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        v.menu_toggle();
        v.menu_move(-1);
        assert_eq!(v.menu_selected, Some(startmenu::APPS.len()));
        assert_eq!(v.menu_activate(), Some(startmenu::Action::Power));
        v.menu_move(1);
        assert_eq!(v.menu_selected, Some(0));
        assert_eq!(v.menu_activate(), Some(startmenu::APPS[0].action));
    }

    #[test]
    fn typing_narrows_the_grid_and_backspace_restores_it() {
        let mut v = ShellView::new(1280, 768, &[], theme::Theme::Light);
        v.menu_toggle();
        assert_eq!(v.menu.rows.len(), startmenu::APPS.len());
        v.menu_type('f');
        v.menu_type('i');
        assert_eq!(v.menu_query, "fi");
        assert_eq!(v.menu.rows.len(), 1);
        assert_eq!(v.menu_activate(), Some(startmenu::APPS[1].action));
        v.menu_backspace();
        assert_eq!(v.menu_query, "f");
        assert!(v.menu.rows.len() >= 1);
        v.menu_toggle();
        assert!(v.menu_query.is_empty(), "closing the menu clears the search");
        assert_eq!(v.menu.rows.len(), startmenu::APPS.len());
    }

    #[test]
    fn the_clock_follows_the_chosen_format() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        v.clock = (13, 5);
        assert_eq!(v.clock_label(), "13:05");
        assert!(v.apply(settings::Change::Toggle24Hour(false)));
        assert_eq!(v.clock_label(), "1:05 pm");
        // Midnight and noon both read as twelve on a clock face.
        v.clock = (0, 9);
        assert_eq!(v.clock_label(), "12:09 am");
        v.clock = (12, 0);
        assert_eq!(v.clock_label(), "12:00 pm");
        // Asking for the format it already has changes nothing.
        assert!(!v.apply(settings::Change::Toggle24Hour(false)));
    }

    #[test]
    fn choosing_a_theme_repaints_in_it() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        let light = v.palette;
        assert!(v.apply(settings::Change::SetTheme(theme::Theme::Dark)));
        assert_eq!(v.theme, theme::Theme::Dark);
        assert_ne!(v.palette.surface, light.surface);
        let mut r = Recorder::default();
        v.paint(&mut r);
        assert!(r.rects.iter().any(|x| x.4 == theme::DARK.surface), "the taskbar is painted in the dark surface");
        assert!(!v.apply(settings::Change::SetTheme(theme::Theme::Dark)), "the same theme twice is not a change");
    }

    #[test]
    fn choosing_a_wallpaper_repaints_the_background() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        let first = frame_rects(&v);
        assert!(v.apply(settings::Change::SetWallpaper(1)));
        let second = frame_rects(&v);
        // Index 0 is the flat fill under everything, which is the palette's
        // desktop colour and does not depend on the choice; the bands start at
        // index 1 and those do.
        assert_ne!(first[1], second[1], "the first band is a different colour");
        assert_eq!(first[0], second[0], "the fill under the bands is unchanged");
        assert!(!v.apply(settings::Change::SetWallpaper(1)));
    }

    #[test]
    fn launching_an_app_puts_it_at_the_top_of_the_recent_list() {
        let mut v = ShellView::new(1280, 768, &[], theme::Theme::Light);
        assert!(v.menu.recent_rows.is_empty(), "nothing launched yet, nothing listed");
        v.note_launch("/usr/bin/cosmic-files");
        v.note_launch("/usr/bin/cosmic-term");
        assert_eq!(v.recent.len(), 2);
        assert_eq!(v.recent[0], 0, "Terminal is the most recent");
        // Launching the same app again moves it up rather than listing it twice.
        v.note_launch("/usr/bin/cosmic-files");
        assert_eq!(v.recent.len(), 2);
        assert_eq!(v.recent[0], 1, "Files is now the most recent");
        // A program the Start list does not know is not remembered.
        v.note_launch("/usr/bin/something-else");
        assert_eq!(v.recent.len(), 2);
        // The list is capped.
        for _ in 0..10 {
            v.note_launch("/usr/bin/cosmic-edit");
            v.note_launch("/usr/bin/viewer");
        }
        assert!(v.recent.len() <= 5);
    }

    #[test]
    fn the_recent_list_is_painted_and_a_click_launches_it() {
        let mut v = ShellView::new(1280, 768, &[], theme::Theme::Light);
        v.note_launch("/usr/bin/cosmic-term");
        v.menu_toggle();
        assert_eq!(v.menu.recent_rows.len(), 1);
        let mut r = Recorder::default();
        v.paint(&mut r);
        let labels: Vec<&str> = r.texts.iter().map(|t| t.4.as_str()).collect();
        assert!(labels.contains(&"Recent"));
        let (row, app) = v.menu.recent_rows[0];
        assert_eq!(startmenu::APPS[app].label, "Terminal");
        assert_eq!(v.menu.hit(row.x + 2, row.y + 2), Some(startmenu::APPS[app].action));
        // A search hides the list: it is not an answer to the query.
        v.menu_type('f');
        assert!(v.menu.recent_rows.is_empty());
    }

    #[test]
    fn the_desktop_menu_opens_where_it_was_asked_and_runs_its_entries() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        v.open_context(300, 300);
        let l = v.context.clone().expect("the menu is open");
        assert_eq!(l.panel.x, 300);
        let mut r = Recorder::default();
        v.paint(&mut r);
        let labels: Vec<&str> = r.texts.iter().map(|t| t.4.as_str()).collect();
        for item in context::ITEMS {
            assert!(labels.contains(&item.label), "{} is not drawn", item.label);
        }
        // Clicking a row returns its action and closes the menu.
        let row = l.rows[2];
        assert_eq!(v.context_click(row.x + 2, row.y + 2), Some(context::ContextAction::ChangeWallpaper));
        assert!(v.context.is_none());
        // A click anywhere else just closes it.
        v.open_context(300, 300);
        assert_eq!(v.context_click(10, 10), None);
        assert!(v.context.is_none());
    }

    #[test]
    fn arrange_icons_sorts_by_label_and_the_clicks_follow() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        let first_cell_icon = v.icon_at(10, 10).expect("a cell at the top left");
        assert_eq!(desktop::ICONS[first_cell_icon].label, "Terminal");
        v.arrange_icons();
        let now = v.icon_at(10, 10).expect("a cell at the top left");
        assert_eq!(desktop::ICONS[now].label, "Editor", "alphabetical, so Editor is first");
        // Every icon is still on the desktop exactly once.
        let mut seen: Vec<usize> = v.desktop_order.clone();
        seen.sort();
        assert_eq!(seen, (0..desktop::ICONS.len()).collect::<Vec<_>>());
    }

    #[test]
    fn change_wallpaper_moves_to_the_next_one_and_wraps() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        assert_eq!(v.wallpaper, 0);
        v.next_wallpaper();
        assert_eq!(v.wallpaper, 1);
        v.next_wallpaper();
        assert_eq!(v.wallpaper, 2);
        v.next_wallpaper();
        assert_eq!(v.wallpaper, 0, "three wallpapers, then back to the first");
    }

    #[test]
    fn the_settings_panel_switches_category_and_applies_a_row() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        v.open_settings();
        assert!(v.settings_open && !v.menu_open);
        let l = settings::layout(v.w, v.h);
        // The Time category is the second row of the sidebar, after Appearance.
        let (r, cat) = l.sidebar[1];
        assert_eq!(cat, settings::Category::Time);
        assert!(v.settings_click(r.x + 2, r.y + 2));
        assert_eq!(v.settings_cat, settings::Category::Time);
        // The second row in Time is the 12-hour clock.
        let row = l.rows[1];
        assert!(v.settings_click(row.x + 2, row.y + 2));
        assert!(!v.clock24, "clicking the 12-hour row selects it");
        // A click outside the panel is not the panel's.
        assert!(!v.settings_click(l.panel.x - 20, l.panel.y - 20));
        // The close button closes it.
        let c = l.close;
        assert!(v.settings_click(c.x + 2, c.y + 2));
        assert!(!v.settings_open);
    }

    #[test]
    fn the_settings_panel_draws_its_categories_and_rows() {
        let mut v = ShellView::new(1280, 768, &[], theme::Theme::Light);
        v.open_settings();
        let mut r = Recorder::default();
        v.paint_menu_panel(&mut r);
        let labels: Vec<&str> = r.texts.iter().map(|t| t.4.as_str()).collect();
        assert!(labels.contains(&"Settings"));
        assert!(labels.contains(&"Appearance"));
        assert!(labels.contains(&"Time"));
        assert!(!labels.contains(&"About"), "an empty page is not in the sidebar");
        assert!(labels.contains(&"Light theme"));
        assert!(labels.contains(&"Dark theme"));
        // And it is the panel window's own paint, not the desktop's.
        assert!(r.rects.len() > 5);
    }

    #[test]
    fn a_query_with_no_matches_selects_nothing() {
        // Zero results leaves nothing to point at. The selection used to fall
        // on index zero, which is Power once the grid is empty, so Enter would
        // have fired the one control the search did not ask for.
        let mut v = ShellView::new(1280, 768, &[], theme::Theme::Light);
        v.menu_toggle();
        for ch in "zzz".chars() { v.menu_type(ch); }
        assert!(v.menu.items.is_empty());
        assert_eq!(v.menu_selected, None);
        assert_eq!(v.menu_activate(), None, "Enter on an empty result must do nothing");
        // Backspacing out of the empty state picks the first cell up again.
        for _ in 0..3 { v.menu_backspace(); }
        assert!(v.menu_query.is_empty());
        assert!(!v.menu.items.is_empty());
        assert_eq!(v.menu_selected, Some(0));
        assert_eq!(v.menu_activate(), Some(startmenu::APPS[v.menu.items[0]].action));
    }

    #[test]
    fn a_query_with_no_matches_says_so() {
        let mut v = ShellView::new(1280, 768, &[], theme::Theme::Light);
        v.menu_toggle();
        for ch in "zzz".chars() { v.menu_type(ch); }
        let mut r = Recorder::default();
        v.paint(&mut r);
        let labels: Vec<&str> = r.texts.iter().map(|t| t.4.as_str()).collect();
        assert!(labels.contains(&"No matches"));
    }

    #[test]
    fn selected_menu_row_is_painted_in_the_accent_colour() {
        let mut v = ShellView::new(1024, 768, &[], theme::Theme::Light);
        v.menu_toggle();
        let accent = v.palette.accent;
        let row = v.menu.rows[0];
        let rects = frame_rects(&v);
        assert!(rects.iter().any(|(x, y, w, h, c)| *x == row.x && *y == row.y && *w == row.w && *h == row.h && *c == accent));
    }

    #[test]
    fn a_new_window_list_repaints_and_an_unchanged_one_does_not() {
        let t = |s: &str| s.to_string();
        let mut v = ShellView::new(1024, 768, &[(1, true, false, t("term"))], theme::Theme::Light);
        assert!(!v.set_windows(&[(1, true, false, t("term"))]));
        assert!(v.set_windows(&[(1, true, false, t("term")), (2, false, false, t("editor"))]));
        assert_eq!(v.taskbar.windows.len(), 2);
        assert!(v.set_windows(&[(1, false, false, t("term")), (2, true, false, t("editor"))]), "focus moved");
        assert!(v.set_windows(&[(1, false, false, t("term")), (2, true, true, t("editor"))]), "minimised");
        assert!(v.set_windows(&[(1, false, false, t("term")), (2, true, false, t("renamed"))]), "title changed");
        assert!(!v.set_windows(&[(1, false, false, t("term")), (2, true, false, t("renamed"))]));
    }
}
