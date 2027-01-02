//! The shell binary: one full-screen Orbital window, painted by `render`, driven
//! by Orbital's events.
//!
//! Everything that decides what to draw lives in the library modules, which are
//! tested on the host. This file only moves pixels and turns events into calls.

use redox_desktop_shell::panel::Rect;
use redox_desktop_shell::render::ShellView;
use redox_desktop_shell::context;
use redox_desktop_shell::startmenu::{self, Action};
use redox_desktop_shell::surface::{Color as ShellColor, Surface};
use redox_desktop_shell::taskbar::TaskbarHit;
use redox_desktop_shell::theme;
use redox_desktop_shell::desktop;

use orbclient::{
    Color, Event, EventOption, MouseEvent, Renderer, Window, WindowFlag, K_0, K_1, K_2, K_3, K_4, K_5, K_6, K_7, K_8,
    K_9, K_A, K_B, K_BKSP, K_C, K_D, K_DOWN, K_E, K_ENTER, K_ESC, K_F, K_F1, K_G, K_H, K_I, K_J,
    K_K, K_L, K_M, K_N, K_O, K_P, K_Q, K_R, K_S, K_SUPER, K_T, K_U, K_UP, K_V, K_W, K_X, K_Y, K_Z,
};
use redox_desktop_shell::face;
use redox_desktop_shell::font5x7;

struct OrbitalSurface<'a> {
    window: &'a mut Window,
    /// Screen x minus window x: 0 for the desktop window, the bar's left edge
    /// for the bar window, and the panel's origin for the panel window.
    dx: i32,
    /// Screen y minus window y: 0 for the desktop window, and the bar's top
    /// edge for the bar window, which sits at the bottom of the screen.
    dy: i32,
    /// The typeface the chrome draws with. `None` when the image carries no
    /// font file, and then every label falls back to the 5x7 bitmap table.
    face: Option<&'a face::Face>,
}

/// `backdrop` where the glyph covers nothing, `ink` where it covers fully, and
/// a straight blend of the two in between.
fn blend(backdrop: ShellColor, ink: ShellColor, cov: u8) -> ShellColor {
    let a = cov as u32;
    let mix = |shift: u32| {
        let b = (backdrop >> shift) & 0xFF;
        let i = (ink >> shift) & 0xFF;
        ((b * (255 - a) + i * a) / 255) & 0xFF
    };
    (mix(16) << 16) | (mix(8) << 8) | mix(0)
}

fn to_color(c: ShellColor) -> Color {
    Color::rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

impl<'a> Surface for OrbitalSurface<'a> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: ShellColor) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.window.rect(x + self.dx, y + self.dy, w as u32, h as u32, to_color(color));
    }

    /// The bitmap fallback: one scaled rect per lit pixel, used only when the
    /// image has no font file.
    fn text(&mut self, x: i32, y: i32, size: i32, color: ShellColor, text: &str) {
        let scale = (size / font5x7::GLYPH_H).max(1);
        let mut cx = x;
        for ch in text.chars() {
            if let Some(g) = font5x7::glyph(ch) {
                for (row, bits) in g.iter().enumerate() {
                    for col in 0..font5x7::GLYPH_W {
                        if bits & (1 << (font5x7::GLYPH_W - 1 - col)) != 0 {
                            self.window.rect(
                                cx + col * scale + self.dx,
                                y + self.dy + row as i32 * scale,
                                scale as u32,
                                scale as u32,
                                to_color(color),
                            );
                        }
                    }
                }
            }
            cx += font5x7::ADVANCE * scale;
        }
    }

    fn text_width(&self, size: i32, text: &str) -> i32 {
        match &self.face {
            Some(f) => f.text_width(size, text),
            None => font5x7::text_width(text, (size / font5x7::GLYPH_H).max(1)),
        }
    }

    /// Real text: the face's coverage blended into the colour already under it,
    /// one pixel at a time, so the edges are smooth instead of stepped.
    fn text_on(&mut self, x: i32, y: i32, size: i32, color: ShellColor, backdrop: ShellColor, text: &str) {
        let Some(f) = self.face else {
            self.text(x, y, size, color, text);
            return;
        };
        let baseline = y + f.ascent(size);
        let mut px: Vec<(i32, i32, ShellColor)> = Vec::new();
        f.draw(size, x, baseline, text, |gx, gy, cov| {
            px.push((gx, gy, blend(backdrop, color, cov)));
        });
        for (gx, gy, c) in px {
            self.window.rect(gx + self.dx, gy + self.dy, 1, 1, to_color(c));
        }
    }
}

/// Ask Orbital for the windows it is compositing: (id, focused, minimised).
/// The window server answers `/scheme/orbital/list` with one line per window:
/// `<id> <x> <y> <w> <h> <hidden> <title>`. A line without a title is a window
/// the server or this shell owns, so it gets no taskbar button.
fn window_list() -> Vec<(u64, bool, bool, String)> {
    match std::fs::read_to_string("/scheme/orbital/list") {
        Ok(text) => redox_desktop_shell::taskbar::parse_window_list(&text),
        Err(_) => Vec::new(),
    }
}

/// Ask the window server to bring a window forward and un-hide it, which is
/// what a taskbar button does. Best effort: a server without the focus path
/// answers with an error and the click does nothing.
/// The id of the first window the server lists under this title, read from the
/// same list the taskbar uses. Titles are the only names the list carries.
fn titled_window_id(title: &str) -> Option<u64> {
    let text = std::fs::read_to_string("/scheme/orbital/list").ok()?;
    for line in text.lines() {
        let mut parts = line.splitn(7, ' ');
        let id = parts.next().and_then(|s| s.parse::<u64>().ok())?;
        // x, y, w, h, hidden
        for _ in 0..5 {
            parts.next();
        }
        if parts.next().unwrap_or("") == title {
            return Some(id);
        }
    }
    None
}

/// The app window the user was in, so closing the Start panel can hand the
/// front back to it. The shell's own windows are skipped.
fn first_app_id() -> Option<u64> {
    let text = std::fs::read_to_string("/scheme/orbital/list").ok()?;
    for line in text.lines() {
        let mut parts = line.splitn(7, ' ');
        let id = parts.next().and_then(|s| s.parse::<u64>().ok())?;
        for _ in 0..5 {
            parts.next();
        }
        let title = parts.next().unwrap_or("");
        if !title.is_empty() && title != "shell" && title != "shell-bar" {
            return Some(id);
        }
    }
    None
}

fn focus_window(id: u64) {
    let _ = std::fs::write("/scheme/orbital/focus", format!("{id}\n"));
}

/// Give the keyboard back to the front application window.
///
/// Orbital focuses whatever sits at the front of its focus order after a window
/// is created, and the shell's bar and its Start/Settings panel are Front
/// windows. Creating either therefore took the keyboard away from the window
/// the user was working in: the taskbar held focus, and every keystroke went to
/// a window that does nothing with keys. Nothing on the bar or the panel needs
/// typing, so the front app gets it straight back. With no application open
/// there is nothing to hand it to and the desktop keeps focus as before.
///
/// Interim by design. The real fault is that a bar can take keyboard focus at
/// all: a taskbar is not a keyboard target, and the durable fix is a window
/// flag that means "front for drawing, not for input" in orbital. Until that
/// exists this hands focus back, which is correct whatever orbital does later.
/// If the flag arrives, this function is what it replaces.
fn hand_focus_back() {
    if let Some(id) = first_app_id() {
        focus_window(id);
    }
}

/// The UTC offset in whole hours from /etc/tz. A value that is not a plausible
/// offset is ignored and the clock stays on UTC, so a junk file cannot overflow
/// the arithmetic below.
fn tz_offset() -> i64 {
    let text = std::fs::read_to_string("/etc/tz").unwrap_or_default();
    redox_desktop_shell::clock::tz_from(&text)
}

/// Day and month for the clock's date line, from the same seconds as the time.
fn wall_date() -> (u8, u8) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // The date arithmetic lives in clock.rs, where it is tested. Keeping a
    // second copy here is how the two drift apart: the copy that was here had
    // the same cast-before-remainder fault the tested one just lost.
    redox_desktop_shell::clock::date_from(secs, tz_offset())
}

/// Hours and minutes for the taskbar. Redox keeps UTC, so an offset in /etc/tz
/// (a whole number of hours, written by whoever built the image) is added when
/// it is there. Without that file the clock is UTC.
fn wall_clock() -> (u8, u8) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Same arithmetic, and the same reason to keep one copy of it: clock.rs is
    // where the offset is clamped and the widening happens before the maths.
    redox_desktop_shell::clock::clock_from(secs, tz_offset())
}

/// The letter or digit a scancode types, when it is one. The window server does
/// not always fill in the character for a key, so the shell reads the scancode
/// itself; letters come out lower case.
fn typed_char(scancode: u8) -> Option<char> {
    Some(match scancode {
        K_A => 'a', K_B => 'b', K_C => 'c', K_D => 'd', K_E => 'e', K_F => 'f',
        K_G => 'g', K_H => 'h', K_I => 'i', K_J => 'j', K_K => 'k', K_L => 'l',
        K_M => 'm', K_N => 'n', K_O => 'o', K_P => 'p', K_Q => 'q', K_R => 'r',
        K_S => 's', K_T => 't', K_U => 'u', K_V => 'v', K_W => 'w', K_X => 'x',
        K_Y => 'y', K_Z => 'z',
        K_0 => '0', K_1 => '1', K_2 => '2', K_3 => '3', K_4 => '4',
        K_5 => '5', K_6 => '6', K_7 => '7', K_8 => '8', K_9 => '9',
        _ => return None,
    })
}

fn launch(path: &str) {
    let _ = std::process::Command::new(path).spawn();
}

/// If the shell cannot start or dies, the desktop must not be left empty: fall
/// back to the launcher this image shipped before the shell existed.
fn fallback() {
    let _ = std::process::Command::new("/usr/bin/launcher").spawn();
}

fn main() {
    // orbclient maps the window buffer inside Window::new, so a zero-sized
    // window asks for a zero-length mapping and the kernel refuses it
    // (EINVAL). Ask the display for its size first.
    let (screen_w, screen_h) = match orbclient::get_display_size() {
        Ok((w, h)) if w > 0 && h > 0 => (w, h),
        _ => (1024, 768),
    };
    // Two flags, for two reasons. Not Front: that pins the desktop above every
    // other window, so an app started from the taskbar or the console opened
    // behind the wallpaper and was never visible; at boot this is the only
    // window, so the display still gives it focus and the keys arrive. Async,
    // because orbclient's event iterator blocks until an event arrives, which
    // parked the loop here and froze the clock and the window list whenever
    // nothing was being clicked.
    let mut window =
        // Back keeps the desktop behind the applications: a normal window is
        // raised when the user tabs through windows or clicks it, and a
        // full-screen desktop window raised over the apps leaves the screen
        // showing wallpaper while the taskbar still lists every window.
        match Window::new_flags(
            0,
            0,
            screen_w,
            screen_h,
            "shell",
            &[WindowFlag::Async, WindowFlag::Back],
        ) {
        Some(w) => w,
        None => {
            eprintln!("redox-desktop-shell: could not open a window, starting the launcher");
            fallback();
            return;
        }
    };
    window.set(to_color(theme::LIGHT.desktop_bg));

    // The taskbar gets its own window along the bottom edge, asked for as the
    // front window: the desktop window must not be in front of the apps, but
    // the bar must stay above them, which is what Windows does with its
    // taskbar. Async for the same reason as the desktop window.
    let bar_h = theme::TASKBAR_H;
    let bar_top = screen_h as i32 - bar_h;
    let mut bar_window = match Window::new_flags(
        0,
        bar_top,
        screen_w,
        bar_h as u32,
        "shell-bar",
        &[WindowFlag::Front, WindowFlag::Async, WindowFlag::Borderless],
    ) {
        Some(w) => w,
        None => {
            eprintln!("redox-desktop-shell: could not open the taskbar window, starting the launcher");
            fallback();
            return;
        }
    };
    bar_window.set(to_color(theme::LIGHT.surface));
    // The bar is a Front window, so creating it just took the keyboard from
    // whatever the user was in. Hand it back before the loop starts.
    hand_focus_back();

    let face = match face::Face::from_image() {
        Some((f, path)) => {
            eprintln!("redox-desktop-shell: chrome font {path}");
            Some(f)
        }
        None => {
            eprintln!("redox-desktop-shell: no font file in the image, using the bitmap table");
            None
        }
    };

    let mut view = ShellView::new(
        window.width() as i32,
        window.height() as i32,
        &window_list(),
        theme::Theme::Light,
    );
    let mut dirty = true;
    let mut font_reported = false;
    let mut pointer = (0i32, 0i32);
    // The desktop's double-click window is measured against real elapsed time.
    // This is a monotonic clock, read once at start; two clicks that arrive in
    // separate passes of the loop are then compared by the time that actually
    // passed between them, not by a constant.
    let started = std::time::Instant::now();
    let mut left_down = false;
    let mut right_down = false;
    let mut shown_clock = (0u8, 0u8);

    let mut menu_shown = false;
    let mut menu_window: Option<Window> = None;
    // The panel window's geometry, so it is rebuilt when the panel changes
    // size: the Start panel and the Settings panel are different rectangles,
    // and a window made for one clips the other.
    let mut menu_rect: Option<Rect> = None;
    'outer: loop {
        // The taskbar clock is the wall clock, not a placeholder: recompute it
        // every pass and repaint when the minute turns over.
        view.clock = wall_clock();
        view.date = wall_date();
        if view.clock != shown_clock {
            shown_clock = view.clock;
            dirty = true;
        }
        // The window list is the only source for what is on the screen, so it
        // is re-read every pass: a window that opens, closes, is minimised or
        // takes focus shows up in the taskbar within one tick.
        if view.set_windows(&window_list()) {
            dirty = true;
        }


        if dirty {
            {
                let mut s = OrbitalSurface { window: &mut window, dx: 0, dy: 0, face: face.as_ref() };
                view.paint_desktop(&mut s);
            }
            {
                let mut s = OrbitalSurface {
                    window: &mut bar_window,
                    dx: 0,
                    dy: -bar_top,
                    face: face.as_ref(),
                };
                view.paint_bar(&mut s);
            }
            if let Some(w) = menu_window.as_mut() {
                let p = view.front_panel();
                let mut s = OrbitalSurface {
                    window: w,
                    dx: -(p.x - 3),
                    dy: -(p.y - 3),
                    face: face.as_ref(),
                };
                view.paint_menu_panel(&mut s);
                w.sync();
            }
            if !font_reported {
                font_reported = true;
                if let Some(f) = face.as_ref() {
                    eprintln!(
                        "redox-desktop-shell: font resident {} bytes, glyph cache {} bytes in {} glyphs",
                        f.data_len(),
                        f.cache_len(),
                        f.cache_count()
                    );
                }
            }
            window.update();
            bar_window.update();
            dirty = false;
        }

        let mut events: Vec<(bool, Event)> = Vec::new();
        for event in window.events() {
            events.push((false, event));
        }
        for event in bar_window.events() {
            events.push((true, event));
        }
        if let Some(w) = menu_window.as_mut() {
            let p = view.front_panel();
            for event in w.events() {
                // The panel's window has its own origin; the handlers work in
                // screen coordinates.
                let shifted = match event.to_option() {
                    EventOption::Mouse(m) => {
                        MouseEvent { x: m.x + p.x - 3, y: m.y + p.y - 3 }.to_event()
                    }
                    _ => event,
                };
                events.push((false, shifted));
            }
        }
        for (from_bar, event) in events {
            match event.to_option() {
                EventOption::Mouse(mouse) => {
                    pointer = (mouse.x, mouse.y + if from_bar { bar_top } else { 0 });
                }
                EventOption::Button(button) => {
                    // A click is a press: orbclient reports position and
                    // button state as separate events.
                    let was_down = left_down;
                    let right_was_down = right_down;
                    left_down = button.left;
                    right_down = button.right;
                    // A right press on the desktop opens the desktop menu. The
                    // taskbar and the panels are not the desktop: a right click
                    // there does nothing yet.
                    if right_down && !right_was_down {
                        let (x, y) = pointer;
                        let on_desktop = !view.taskbar.bar.contains(x, y)
                            && !view.front_panel_contains(x, y);
                        if on_desktop && !view.menu_open && !view.settings_open {
                            view.open_context(x, y);
                            dirty = true;
                        }
                        continue;
                    }
                    if !left_down || was_down {
                        continue;
                    }
                    let (x, y) = pointer;
                    // With the desktop menu open, a click either runs an entry
                    // or dismisses the menu; it never falls through to the
                    // desktop underneath.
                    if view.context.is_some() {
                        match view.context_click(x, y) {
                            Some(context::ContextAction::NewWindow) => {
                                launch("/usr/bin/cosmic-term");
                                view.note_launch("/usr/bin/cosmic-term");
                            }
                            Some(context::ContextAction::ArrangeIcons) => view.arrange_icons(),
                            Some(context::ContextAction::ChangeWallpaper) => view.next_wallpaper(),
                            None => {}
                        }
                        dirty = true;
                        continue;
                    }
                    match view.taskbar.hit(x, y) {
                        TaskbarHit::Start => {
                            view.menu_toggle();
                            dirty = true;
                        }
                        TaskbarHit::Window(id) => {
                            focus_window(id);
                            dirty = true;
                        }
                        TaskbarHit::Pinned(i) => {
                            // A pinned tile starts the app; it is not a window
                            // to restore, so there is nothing to focus first.
                            if let Some(item) = startmenu::APPS.get(i) {
                                if let Action::Launch(path) = item.action {
                                    launch(path);
                                    view.note_launch(path);
                                }
                            }
                            dirty = true;
                        }
                        _ => {
                            if view.settings_open {
                                view.settings_click(x, y);
                                dirty = true;
                            } else if view.menu_open {
                                if let Some(action) = view.menu.hit(x, y) {
                                    match action {
                                        Action::Launch(path) => {
                                            launch(path);
                                            view.note_launch(path);
                                        }
                                        Action::Settings => view.open_settings(),
                                        Action::Power => {}
                                    }
                                }
                                view.menu_open = false;
                                dirty = true;
                            } else if !view.taskbar.bar.contains(x, y) {
                                let hit = view.icon_at(x, y);
                                if let Some(i) = view.desktop.click(hit, started.elapsed().as_millis() as u64) {
                                    launch(desktop::ICONS[i].path);
                                    view.note_launch(desktop::ICONS[i].path);
                                }
                                dirty = true;
                            }
                        }
                    }
                }
                EventOption::Key(key) => {
                    // Keyboard reaches the shell even when no pointer is
                    // available, so the menu has to be usable from it: Super or
                    // Escape toggles, the arrows move, Enter launches.
                    if !key.pressed {
                        continue;
                    }
                    match key.scancode {
                        // Super is the usual key, but a window server that
                        // does not deliver modifier keys leaves the menu
                        // unreachable, so F1 opens it as well.
                        K_SUPER | K_F1 => {
                            view.menu_toggle();
                            dirty = true;
                        }
                        K_ESC => {
                            if view.settings_open {
                                view.settings_open = false;
                                dirty = true;
                            } else if view.menu_open {
                                view.menu_toggle();
                                dirty = true;
                            }
                        }
                        K_UP if view.menu_open => {
                            view.menu_move(-1);
                            dirty = true;
                        }
                        K_DOWN if view.menu_open => {
                            view.menu_move(1);
                            dirty = true;
                        }
                        K_BKSP if view.menu_open => {
                            view.menu_backspace();
                            dirty = true;
                        }
                        K_ENTER if view.menu_open => {
                            let opened = matches!(view.menu_activate(), Some(Action::Settings));
                            if let Some(action) = view.menu_activate() {
                                match action {
                                    Action::Launch(path) => {
                                        launch(path);
                                        view.note_launch(path);
                                    }
                                    Action::Settings => view.open_settings(),
                                    Action::Power => {}
                                }
                            }
                            if !opened {
                                view.menu_toggle();
                            }
                            dirty = true;
                        }
                        _ => {
                            // While the menu is up, a letter or digit goes into
                            // the search field. The scancode is the reliable
                            // source: `character` is not always filled in.
                            if view.menu_open {
                                let ch = if key.character.is_ascii_graphic() {
                                    Some(key.character)
                                } else {
                                    typed_char(key.scancode)
                                };
                                if let Some(ch) = ch {
                                    view.menu_type(ch);
                                    dirty = true;
                                }
                            }
                        }
                    }
                }
                EventOption::Quit(_) => break 'outer,
                _ => {}
            }
        }

        // The Start panel gets its own window on top, the way the taskbar does.
        // The desktop window sits behind the apps, so a panel painted there is
        // drawn where nothing can see it as soon as an app covers the screen.
        // This runs after the events are handled, on the same pass that flipped
        // the menu: the loop blocks for the next event right after this, and a
        // click that opens the menu would otherwise never get painted.
        // One window serves the Start panel and Settings: whichever is open
        // decides its geometry, and closing both drops it.
        let panel_wanted = view.menu_open || view.settings_open;
        let panel_rect = view.front_panel();
        if panel_wanted != menu_shown || (panel_wanted && menu_rect != Some(panel_rect)) {
            menu_shown = panel_wanted;
            menu_rect = if panel_wanted { Some(panel_rect) } else { None };
            if menu_shown {
                let p = panel_rect;
                menu_window = Window::new_flags(
                    p.x - 3,
                    p.y - 3,
                    (p.w + 6) as u32,
                    (p.h + 6) as u32,
                    "shell-menu",
                    &[WindowFlag::Front, WindowFlag::Async, WindowFlag::Borderless],
                );
                if let Some(w) = menu_window.as_mut() {
                    w.set(to_color(theme::LIGHT.surface));
                    let mut s = OrbitalSurface {
                        window: w,
                        dx: -(p.x - 3),
                        dy: -(p.y - 3),
                        face: face.as_ref(),
                    };
                    view.paint_menu_panel(&mut s);
                    w.sync();
                }
                // The panel is a Front window too: the app the user came from
                // gets the keyboard back the moment the panel is made.
                hand_focus_back();
            } else {
                // Dropping the window closes it.
                menu_window = None;
                hand_focus_back();
            }
            dirty = true;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    // The loop only ends if the window server went away; do not leave the
    // screen empty behind us.
    fallback();
}
