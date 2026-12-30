# Windows-like desktop on Redox: what exists, what is missing

Written from the source in this fork, 30 Dec 2026. Every claim below is a file:line in the tree, not an assumption.

## Correction to an earlier claim

An earlier note said orbital has no window control buttons. That was wrong. Reading `orbital/src/window.rs`:

- `Window::max_contains(x, y)` (window.rs:177) and `Window::close_contains(x, y)` (window.rs:181) are real hit targets in the title bar, built on `btn_contains(x, y, nth)` (window.rs:186), which already handles two buttons by index.
- `Window::draw_title` (window.rs:196) paints the title text, then the maximise glyph from `window_max` when the window is resizable (window.rs:239-260), then the close glyph from `window_close` unless the window is `unclosable` (window.rs:262-280).
- The button images come from the config: `window_max`, `window_max_unfocused`, `window_close`, `window_close_unfocused` (config.rs:31-34, defaults at config.rs:149-152).
- Maximise state already exists: `Window::restore: Option<(Rect, TilePosition)>` (window.rs:41) plus `TilePosition::{Maximized, FullScreen}` (scheme.rs:67) and the tile toggle at scheme.rs:530-544.

So close and maximise are implemented end to end. What is genuinely missing is smaller than it looked.

## What is actually missing

1. Minimise. There is no third button, no glyph, no `min_contains`, and no way to hide a window from its title bar and get it back. `Window::hidden` exists (window.rs:36) and the compositor respects it, so the state is there; the trigger and the restore path are not.
2. A shell. Nothing in orbital or in the recipes draws a panel, a taskbar, a start menu, desktop icons or a wallpaper. `orbital/src/scheme.rs` (1,991 lines) is the display protocol; `compositor/mod.rs` (363) composes; `window_order.rs` (80) keeps z-order. A taskbar is a new userspace client of that protocol, not a change to the compositor.
3. A window list in the protocol. `WindowZOrder` (window_order.rs) tracks every window inside the server; there is no message that hands a client the list of open windows with titles. That message has to be added to scheme.rs before a taskbar can be written.

## Order of work

Step 1 - minimise (smallest, and it makes step 2 possible):
- `orbital/src/config.rs`: add `window_min` / `window_min_unfocused` alongside the existing four images.
- `orbital/src/window.rs`: `min_contains(x, y)` as `btn_contains(x, y, 3)`, and shift the glyph positions in `draw_title` so three buttons fit (close at `-18*scale`, max at `-36*scale`, min at `-54*scale`).
- `orbital/src/scheme.rs`: on a click inside `min_contains`, set `hidden = true`, using the same event path as `handle_window_close` minus the close.
- Artwork: `window_min.png`, `window_min_unfocused.png` next to the existing files in the ui assets recipe.

Step 2 - window list in the protocol:
- `orbital/src/scheme.rs`: a read-only query returning `(WindowId, title, rect, hidden, focused)` for every window in `WindowZOrder`. Read-only, so it cannot destabilise the compositor.

Step 3 - the shell program (new crate plus a recipe entry, e.g. `shell/`):
- a normal orbital client that owns one borderless always-on-bottom window for the desktop (wallpaper and icon grid) and one borderless always-on-top strip for the panel;
- the panel draws a start button, one button per window from the step-2 query, and a clock read from the `time` scheme;
- clicking a taskbar button asks orbital to focus or unhide that window; the start menu lists a small fixed set of apps to begin with.

Step 4 - apps: reuse what Redox ships (smith editor, calc, files, terminal, settings where the recipes have them) rather than writing replacements; only the shell and the minimise button are new code.

## Verification status

None of this is compiled. The Redox cross toolchain cannot be downloaded from this build environment (static.redox-os.org answers 403 through Cloudflare), so the workflow in this fork waits for three toolchain tarballs to be attached to a release tagged `toolchain`. Until that exists, every line above is read-from-source and written-by-hand, not built and not run.
