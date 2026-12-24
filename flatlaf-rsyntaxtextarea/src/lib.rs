//! Text area with syntax highlighting: a port of [RSyntaxTextArea](https://github.com/bobbylight/RSyntaxTextArea) 3.4.0
//! and of [AutoComplete](https://github.com/bobbylight/AutoComplete) 3.3.1, see [`autocomplete`].
//!
//! Both libraries are written by Robert Futrell. Their license (BSD 3-clause) is in the file `LICENSE.md` of this crate.

pub mod actions;
pub mod autocomplete;
pub mod clipboard_history;
pub mod error_strip;
pub mod file_type;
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
pub mod printing;
pub mod rtf;
pub mod scheme;
pub mod search;
pub mod syntax;
pub mod templates;
pub mod text_area;
pub mod text_editor_pane;
pub mod theme;
mod tips;
pub mod token;
pub mod token_maker;
pub mod unicode;
mod xml;

pub use error_strip::ErrorStrip;
pub use gutter::{Gutter, TextScrollPane};
pub use lexer::{set_e4x_supported, set_javascript_version};
pub use occurrences::requires_closing_tag;
pub use scheme::{Style, SyntaxScheme};
pub use text_area::RSyntaxTextArea;
pub use text_editor_pane::TextEditorPane;
pub use theme::Theme;
