//! Text area with syntax highlighting: a port of [RSyntaxTextArea](https://github.com/bobbylight/RSyntaxTextArea) 3.4.0.

mod lexer;
mod modes;
pub mod token;
pub mod token_maker;

pub use lexer::{set_e4x_supported, set_javascript_version};
