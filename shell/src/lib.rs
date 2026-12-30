//! The Redox desktop shell: the piece that turns Redox's window server into something
//! that looks like a desktop people already know.
//!
//! `panel`  - taskbar, start button, clock and start menu geometry
//! `icons`  - desktop icon grid, clock text, label truncation
//! `state`  - what a click means: toggle the menu, launch an app, focus or restore a window
//!
//! All three modules are pure: no syscalls, no orbital types, no I/O. The orbital client
//! that draws this and talks to the display scheme comes next and lives outside them.

pub mod icons;
pub mod panel;
pub mod state;
