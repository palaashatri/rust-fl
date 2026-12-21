//! Logging facade (port of `com.formdev.flatlaf.util.LoggingFacade`).
//!
//! By default messages are written to stderr. Applications can install their own logger.

use std::sync::RwLock;

/// Log level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Config,
    Warning,
    Severe,
}

type Logger = Box<dyn Fn(Level, &str) + Send + Sync>;

static LOGGER: RwLock<Option<Logger>> = RwLock::new(None);

/// Installs a custom logger.
pub fn set_logger(logger: impl Fn(Level, &str) + Send + Sync + 'static) {
    *LOGGER.write().unwrap() = Some(Box::new(logger));
}

/// Restores the default logger.
pub fn reset_logger() {
    *LOGGER.write().unwrap() = None;
}

pub fn log(level: Level, message: &str) {
    if let Some(l) = LOGGER.read().unwrap().as_ref() {
        l(level, message);
        return;
    }
    if level >= Level::Warning {
        eprintln!("[{:?}] {}", level, message);
    }
}

pub fn severe(message: &str) {
    log(Level::Severe, message);
}
pub fn warning(message: &str) {
    log(Level::Warning, message);
}
pub fn config(message: &str) {
    log(Level::Config, message);
}
