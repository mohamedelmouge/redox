# redox-desktop-shell

The Windows-like desktop for Redox: a bottom panel with a start button and a clock, one
taskbar button per open window, a start menu of installed apps, and desktop icons.

Status: the crate builds for the Redox target and `main.rs` is the Orbital session
binary - one full-screen window, painted by `render`, driven by Orbital's events. It
installs into the image as the package `redox-desktop-shell` and `20_orbital` starts it
in place of the orbutils launcher.

The geometry and click-routing modules are covered by host tests (`cargo test`); the last
shell-only CI run finished with `Finished release profile` and `test result: ok. 48 passed`.

Not yet seen on a real screen: the image this ships in has not reached a running desktop
session, so the first screenshot is still owed.
