//! Extras for FlatLaf (port of `flatlaf-extras`).
//!
//! - [`FlatSVGIcon`]: SVG icons that adapt their colors to the current theme
//! - [`svg_utils`]: window icons and images from SVG files
//! - [`animated_laf_change`]: blends the old and the new theme when switching themes
//! - [`components`]: components with typed access to client properties
//! - [`inspector`]: shows information about components in the running application
//! - [`ui_defaults_inspector`]: window that shows all UI defaults
//! - [`prefs`]: stores user preferences
//! - [`desktop`]: handlers for items of the macOS application menu

pub mod animated_laf_change;
pub mod components;
pub use flatlaf::swing::desktop;
pub mod inspector;
pub mod prefs;
pub mod resources;
pub mod ui_defaults_inspector;
mod svg_document;
mod svg_icon;
pub mod svg_utils;

pub use svg_document::SvgDocument;
pub use svg_icon::{ColorFilter, FlatSVGIcon};
