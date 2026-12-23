//! Information about errors (`org.jdesktop.swingx.error`).

use std::cell::RefCell;
use std::error::Error;
use std::rc::Rc;

/// Severity of an error (`java.util.logging.Level` and `ErrorLevel`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ErrorLevel {
    Finest = 300,
    Finer = 400,
    Fine = 500,
    Config = 700,
    Info = 800,
    Warning = 900,
    #[default]
    Severe = 1000,
    /// The application can not continue.
    Fatal = 1100,
}

impl ErrorLevel {
    pub fn name(self) -> &'static str {
        match self {
            ErrorLevel::Finest => "FINEST",
            ErrorLevel::Finer => "FINER",
            ErrorLevel::Fine => "FINE",
            ErrorLevel::Config => "CONFIG",
            ErrorLevel::Info => "INFO",
            ErrorLevel::Warning => "WARNING",
            ErrorLevel::Severe => "SEVERE",
            ErrorLevel::Fatal => "FATAL",
        }
    }
    /// Value used to compare levels (`Level.intValue()`).
    pub fn value(self) -> i32 {
        self as i32
    }
}

/// Describes an error for the user and for reports (`ErrorInfo`).
#[derive(Clone, Default)]
pub struct ErrorInfo {
    pub title: String,
    /// Text or HTML that is always shown.
    pub basic_message: Option<String>,
    /// Text or HTML that is shown on request.
    pub detailed_message: Option<String>,
    pub category: Option<String>,
    pub error: Option<Rc<dyn Error>>,
    pub level: ErrorLevel,
    /// State of the application, e.g. for reports.
    pub state: Vec<(String, String)>,
}

impl ErrorInfo {
    /// Creates the information. The state contains facts about the system.
    pub fn new(title: &str, basic_message: &str) -> ErrorInfo {
        let mut state = vec![
            ("os.name".to_string(), std::env::consts::OS.to_string()),
            ("os.arch".into(), std::env::consts::ARCH.into()),
            ("os.family".into(), std::env::consts::FAMILY.into()),
        ];
        if let Ok(d) = std::env::current_dir() {
            state.push(("user.dir".into(), d.display().to_string()));
        }
        ErrorInfo { title: title.into(), basic_message: Some(basic_message.into()), state, ..Default::default() }
    }
    pub fn with_details(self, details: &str) -> ErrorInfo {
        ErrorInfo { detailed_message: Some(details.into()), ..self }
    }
    pub fn with_error(self, error: Rc<dyn Error>) -> ErrorInfo {
        ErrorInfo { error: Some(error), ..self }
    }
    pub fn with_level(self, level: ErrorLevel) -> ErrorInfo {
        ErrorInfo { level, ..self }
    }
    pub fn with_category(self, category: &str) -> ErrorInfo {
        ErrorInfo { category: Some(category.into()), ..self }
    }
    /// The error and its causes; one per line.
    pub fn error_text(&self) -> String {
        let mut s = String::new();
        let mut e: Option<&dyn Error> = self.error.as_deref();
        while let Some(x) = e {
            s.push_str(if s.is_empty() { "" } else { "\nCaused by: " });
            s.push_str(&x.to_string());
            e = x.source();
        }
        s
    }
}

/// Sends an error report, e.g. by mail (`ErrorReporter`).
pub trait ErrorReporter {
    fn report_error(&self, info: &ErrorInfo);
}

impl<F: Fn(&ErrorInfo)> ErrorReporter for F {
    fn report_error(&self, info: &ErrorInfo) {
        self(info);
    }
}

type ErrorListener = Rc<dyn Fn(&dyn Error)>;

/// Notifies listeners about errors (`ErrorSupport`).
#[derive(Default)]
pub struct ErrorSupport {
    listeners: RefCell<Vec<(u64, ErrorListener)>>,
}

impl ErrorSupport {
    /// Adds a listener and returns its ID.
    pub fn add_listener(&self, f: impl Fn(&dyn Error) + 'static) -> u64 {
        let mut l = self.listeners.borrow_mut();
        let id = l.last().map_or(1, |x| x.0 + 1);
        l.push((id, Rc::new(f)));
        id
    }
    pub fn remove_listener(&self, id: u64) {
        self.listeners.borrow_mut().retain(|x| x.0 != id);
    }
    pub fn fire(&self, e: &dyn Error) {
        let l = self.listeners.borrow().clone();
        l.iter().for_each(|x| x.1(e));
    }
}
