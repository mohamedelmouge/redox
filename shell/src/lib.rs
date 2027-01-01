//! Windows-style desktop shell for Redox's Orbital window server.
//!
//! Layout and state live in small modules that test on the host; `main.rs`
//! draws them and talks to the window server. `bundle.sh` assembles the
//! modules into one file for delivery.

pub mod clock;
pub mod context;
pub mod desktop;
pub mod face;
pub mod font5x7;
pub mod icons;
pub mod icons_data;
pub mod panel;
pub mod render;
pub mod surface;
pub mod settings;
pub mod startmenu;
pub mod state;
pub mod taskbar;
pub mod theme;
