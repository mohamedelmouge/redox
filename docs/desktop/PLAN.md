# Development plan: a Windows-like desktop on Redox

Written 31 Dec 2026 from the code in this fork. Claims about Redox itself are file:line
in the tree; claims about our shell are the module and test names. Nothing here promises
something the platform cannot give.

## Where things stand

- `shell/` is a real crate: `main.rs` opens one full-screen Orbital window, `render.rs`
  paints the desktop, taskbar and start menu onto it, and the layout/click modules are
  covered by 51 host tests. It compiles for `x86_64-unknown-redox`, installs as the
  package `redox-desktop-shell`, and `20_orbital` starts it in place of the orbutils
  launcher.
- `shell/preview/` renders the same drawing path on the host to PPM files, so the
  appearance can be reviewed without a boot. `docs/desktop/preview-*.png` come from it.
- The image is built on branch `oldbase` (Redox 2025-12-25 plus our shell). Current
  master does not bring up a display under QEMU at all: `inputd` never receives a display
  handoff, so orbital exits with EINVAL and no `display` scheme exists. That is upstream's
  to fix; we pin the older tree, which is the one whose official image shows a desktop on
  the same QEMU.
- Nothing here has been seen on a real screen yet. That is the first milestone, and until
  it lands every other item is unverified.

## Who owns what

| Work | Owner | Why |
| --- | --- | --- |
| Desktop, taskbar, start menu, settings window | us, `shell/` | ordinary Orbital client |
| Window buttons on the taskbar, focus and minimise from the taskbar | us + a small orbital patch | needs a window-list message in the protocol |
| Minimise button in the title bar | orbital patch | close and maximise already exist; minimise does not |
| Window decorations, drag, resize, hover on window chrome | orbital | not the shell's windows |
| Display bring-up on current master | upstream | the inputd/display handoff is inside their driver and init protocol |

## Phases

Each item says what done looks like and how big it is: **S** is one sitting, **M** is one
or two, **L** is a day or more, and anything that depends on someone else says so.

### Phase 0 - the shell on a screen (in progress)

- Build the `oldbase` image and boot it. **Done** when a screenshot from a real boot shows
  our taskbar instead of the orbutils launcher. Size: **M**, mostly waiting on CI.
- If the shell cannot start, it already falls back to `/usr/bin/launcher`, so a boot can
  never leave an empty screen. **Done** when a boot with the shell binary removed still
  shows a desktop. Size: **S**.

### Phase 1 - make what exists behave

- Clock that ticks. Today it is set when the shell repaints, and a repaint needs an event.
  **Done** when the tray clock advances by itself across a minute without any input.
  Size: **S** (needs an orbclient timeout or a timer thread).
- Hover on the start button, pinned slots and menu rows. **Done** when the pointer moving
  over each one repaints it in the hover colour. Size: **S**.
- Desktop icons: single click selects, double click opens, and a failed launch is visible
  rather than silent. **Done** when a double click on Terminal opens a terminal and a
  double click on a missing path shows a message. Size: **S**.
- Start menu closes on an outside click and on Escape. **Done** when both work. Size: **S**.
- Power entry: shut down and reboot through the system's own path. **Done** when the
  entry either performs the action or is not shown - a control that does nothing is not
  allowed on screen. Size: **S** if the image has a shutdown command, **M** if not.

### Phase 2 - Settings as a real window

- The shell opens a Settings window of its own, with the sidebar and panel that
  `settings.rs` already lays out. **Done** when Settings opens from the start menu and the
  sidebar switches panels. Size: **M**.
- Every row acts. Candidates that are genuinely ours: theme light/dark, clock offset,
  wallpaper choice. **Done** when each row changes the shell immediately and the choice
  survives a restart. Size: **M**.
- Rows the platform cannot back are not drawn. **Done** when the list matches what the
  shell can actually do. Size: **S**, and it is a rule, not a feature.

### Phase 3 - the taskbar knows about windows

- Add a read-only window-list message to `orbital/src/scheme.rs` returning id, title,
  rect, hidden and focused for each window in `WindowZOrder`. Read-only on purpose: it
  cannot destabilise the compositor. **Done** when a client can query it and get every
  open window. Size: **M**, orbital patch.
- Taskbar buttons from that list, with the focused window highlighted. **Done** when a
  button appears for each open window and the focused one looks different. Size: **M**.
- Clicking a button focuses its window; clicking the focused one minimises it. **Done**
  when both round-trip. Size: **M**, needs the focus/minimise request below.
- A focus-and-unhide request from a client. **Done** when the shell can raise a window it
  did not open. Size: **S**, orbital patch.

### Phase 4 - minimise in the title bar

- Third button, glyph, hit target, and the hidden/restore path orbital already has for
  `Window::hidden`. **Done** when the middle button hides a window and the taskbar brings
  it back. Size: **M**, orbital patch plus two image assets.

### Phase 5 - looks

- Wallpaper: a real image or a drawn gradient instead of the flat colour. **Done** when
  it survives a resolution change. Size: **S**.
- Icon artwork: the five glyphs are drawn from rects today; refine them, and add glyphs
  for whatever apps the image actually ships. **Done** when each icon is recognisable at
  64 px in both themes. Size: **M**.
- Window chrome for our own windows (settings, dialogs) so they match the shell. **Done**
  when our windows look like they belong to the same desktop. Size: **M**.

## Limits we are living with

- The shell carries no timezone database. The clock reads an offset from
  `/etc/tz_offset_minutes`, so daylight saving is a config line, not something automatic.
- The font is a 5x7 bitmap table in `font5x7.rs`. Text is legible, not typographic; real
  fonts would need a font file and a rasteriser.
- There is no window list in the protocol yet, which is why the taskbar has no window
  buttons today.
- Minimise does not exist in orbital, so no window can be hidden from its own title bar.
- The current Redox master cannot bring up a display under QEMU; this tree is pinned to
  2025-12-25 until that changes.
- Everything is single-monitor, integer-scaled, and drawn without anti-aliasing.

## How to check any of this

- Modules and their tests: `cd shell && cargo test` (needs SDL2 for the binary target on a
  host; the tests themselves live in the modules).
- Appearance without a boot: `cd shell/preview && cargo run --release` writes
  `desktop.ppm` and `startmenu.ppm` from the same drawing code.
- The whole image: dispatch `.github/workflows/publish2.yml` on `oldbase`, then boot the
  ISO under QEMU with `-device virtio-vga -m 1000` and log in as `user`.
