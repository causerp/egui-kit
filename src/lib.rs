//! egui design system: theme, fonts, icons, and Win32-aligned widgets.
//!
//! This library is self-contained. It depends only on egui and a small
//! set of egui ecosystem libraries.
//!
//! ```sh
//! cargo run --example gallery
//! ```
//!
//! Widgets keep the same public API as egui for the default path. See
//! `docs/widgets.md` for the behaviour contract.

pub mod font;
pub mod icons;
pub mod theme;
pub mod widgets;

pub use egui_extras::install_image_loaders;
pub use font::setup_fonts;
pub use theme::{apply, bold, panel_frame_no_right, warning_color, Theme, ThemePalette};
