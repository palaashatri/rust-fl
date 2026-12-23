//! # FlatLaf for Rust
//!
//! A port of [FlatLaf](https://www.formdev.com/flatlaf/), the modern
//! open-source cross-platform look and feel for Java Swing, to Rust.
//!
//! The crate contains:
//!
//! - the theme engine: properties based UI defaults, color functions,
//!   IntelliJ themes (`.theme.json`), scaling and fonts ([`laf`], [`defaults`])
//! - a 2D painting layer on top of `tiny-skia` ([`graphics`])
//! - the Flat icons, borders and UI delegates ([`icons`], [`ui`])
//!
//! ```no_run
//! flatlaf::laf::themes::FlatLightLaf::setup();
//! let c = flatlaf::defaults::ui_manager::get_color("Button.background");
//! ```

pub mod defaults;
pub mod fonts;
pub mod graphics;
pub mod icons;
pub mod json;
pub mod laf;
pub mod registry;
pub mod swing;
pub mod ui;
pub mod util;

pub use defaults::ui_manager as ui_manager;
pub use defaults::value::Value;
pub use defaults::UIDefaults;
pub use laf::{FlatLaf, LookAndFeel};
pub use ui::component::Component;
pub use util::color::Color;
pub use util::font::Font;
pub use util::geom::{Dimension, Insets, Point, Rectangle};
