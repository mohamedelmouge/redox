# redox-desktop-shell

The Windows-like desktop for Redox: a bottom panel with a start button and a clock, one
taskbar button per open window, a start menu of installed apps, and desktop icons.

Status: the geometry and click-routing layers are written and tested on the host
(`cargo test -p redox-desktop-shell`); the orbital client that draws them and talks to
the display scheme is the next piece.

Nothing here is compiled for Redox yet - the cross toolchain is being built on CI.
