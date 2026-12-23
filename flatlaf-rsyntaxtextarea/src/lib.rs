//! Text area with syntax highlighting: a port of [RSyntaxTextArea](https://github.com/bobbylight/RSyntaxTextArea) 3.4.0.

pub mod actions;
pub mod clipboard_history;
pub mod fold;
pub mod gutter;
mod html_pane;
pub mod html_util;
mod lexer;
pub mod macros;
mod messages;
mod modes;
mod occurrences;
mod painting;
pub mod parser;
pub mod rtf;
pub mod scheme;
pub mod search;
pub mod syntax;
pub mod templates;
pub mod text_area;
pub mod theme;
mod tips;
pub mod token;
pub mod token_maker;
mod xml;

pub use gutter::{Gutter, TextScrollPane};
pub use lexer::{set_e4x_supported, set_javascript_version};
pub use occurrences::requires_closing_tag;
pub use scheme::{Style, SyntaxScheme};
pub use text_area::RSyntaxTextArea;
pub use theme::Theme;
