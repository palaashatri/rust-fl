//! Timers on the UI thread (replacement for `javax.swing.Timer`).
//!
//! The windowing layer calls [`run_due`] and uses [`next_deadline`] to know how
//! long it may sleep. Tests may call [`run_due`] with an arbitrary time.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

struct Entry {
    next: Instant,
    interval: Option<Duration>,
    f: Rc<dyn Fn()>,
}

thread_local! {
    static TIMERS: RefCell<BTreeMap<u64, Entry>> = const { RefCell::new(BTreeMap::new()) };
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

/// Starts a timer that fires after `initial_ms` and then (optionally) every `interval_ms`.
pub fn start(initial_ms: u64, interval_ms: Option<u64>, f: impl Fn() + 'static) -> u64 {
    let id = NEXT_ID.with(|n| n.replace(n.get() + 1));
    let e = Entry { next: Instant::now() + Duration::from_millis(initial_ms), interval: interval_ms.map(|i| Duration::from_millis(i.max(1))), f: Rc::new(f) };
    TIMERS.with(|t| t.borrow_mut().insert(id, e));
    id
}

/// Runs a function later on the UI thread (`EventQueue.invokeLater()`).
pub fn invoke_later(f: impl FnOnce() + 'static) {
    let f = Cell::new(Some(f));
    start(0, None, move || {
        if let Some(f) = f.take() {
            f();
        }
    });
}

pub fn stop(id: u64) {
    TIMERS.with(|t| t.borrow_mut().remove(&id));
}

pub fn is_running(id: u64) -> bool {
    TIMERS.with(|t| t.borrow().contains_key(&id))
}

/// Time at which the next timer fires.
pub fn next_deadline() -> Option<Instant> {
    TIMERS.with(|t| t.borrow().values().map(|e| e.next).min())
}

/// Runs all timers that are due at `now`; returns whether any has fired.
pub fn run_due(now: Instant) -> bool {
    let due: Vec<u64> = TIMERS.with(|t| t.borrow().iter().filter(|(_, e)| e.next <= now).map(|(id, _)| *id).collect());
    let mut fired = false;
    for id in due {
        // may have been stopped by another timer
        let f = TIMERS.with(|t| {
            let mut t = t.borrow_mut();
            let e = t.get_mut(&id)?;
            let f = e.f.clone();
            match e.interval {
                Some(i) => e.next = now + i,
                None => {
                    t.remove(&id);
                }
            }
            Some(f)
        });
        if let Some(f) = f {
            f();
            fired = true;
        }
    }
    fired
}

/// A timer that can be restarted and is stopped when dropped.
#[derive(Default)]
pub struct Timer(Cell<Option<u64>>);

impl Timer {
    pub const fn new() -> Timer {
        Timer(Cell::new(None))
    }
    /// (Re)starts the timer.
    pub fn start(&self, initial_ms: u64, interval_ms: Option<u64>, f: impl Fn() + 'static) {
        self.stop();
        self.0.set(Some(start(initial_ms, interval_ms, f)));
    }
    pub fn stop(&self) {
        if let Some(id) = self.0.take() {
            stop(id);
        }
    }
    pub fn is_running(&self) -> bool {
        self.0.get().map(is_running).unwrap_or(false)
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Some(id) = self.0.take() {
            let _ = TIMERS.try_with(|t| {
                if let Ok(mut t) = t.try_borrow_mut() {
                    t.remove(&id);
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeat_and_stop() {
        let n = Rc::new(Cell::new(0));
        let n2 = n.clone();
        let t = Timer::new();
        t.start(100, Some(50), move || n2.set(n2.get() + 1));
        let now = Instant::now();
        assert!(!run_due(now));
        assert!(run_due(now + Duration::from_millis(150)));
        assert!(!run_due(now + Duration::from_millis(160)));
        assert!(run_due(now + Duration::from_millis(210)));
        assert_eq!(n.get(), 2);
        drop(t);
        assert!(next_deadline().is_none());
    }
}
