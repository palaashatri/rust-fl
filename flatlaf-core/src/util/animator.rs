//! Simple animator based on UI timers (port of `Animator` and `CubicBezierEasing`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use crate::laf::system_properties as sp;
use crate::ui::timer::Timer;

/// Whether animation is enabled (system property `flatlaf.animation`).
pub fn use_animation() -> bool {
    sp::get_boolean(sp::ANIMATION, true)
}

/// Interpolates the elapsed fraction of an animation.
pub trait Interpolator {
    /// `fraction` is between 0 and 1; the result as well.
    fn interpolate(&self, fraction: f32) -> f32;
}

impl<F: Fn(f32) -> f32> Interpolator for F {
    fn interpolate(&self, fraction: f32) -> f32 {
        self(fraction)
    }
}

/// Animates a value from 0 to 1.
#[derive(Clone)]
pub struct Animator(Rc<Inner>);

struct Inner {
    duration: Cell<u64>,
    resolution: Cell<u64>,
    interpolator: RefCell<Option<Rc<dyn Interpolator>>>,
    target: Rc<dyn Fn(f32)>,
    end: Option<Rc<dyn Fn()>>,
    start: Cell<Option<Instant>>,
    timer: Timer,
}

impl Animator {
    /// Creates an animator with a duration (in milliseconds) and a function that is
    /// invoked with the elapsed fraction (0-1).
    pub fn new(duration: u64, target: impl Fn(f32) + 'static) -> Animator {
        Animator::build(duration, Rc::new(target), None)
    }
    /// Same as [`Animator::new`], but also invokes a function when the animation ends.
    pub fn with_end(duration: u64, target: impl Fn(f32) + 'static, end: impl Fn() + 'static) -> Animator {
        Animator::build(duration, Rc::new(target), Some(Rc::new(end)))
    }
    fn build(duration: u64, target: Rc<dyn Fn(f32)>, end: Option<Rc<dyn Fn()>>) -> Animator {
        Animator(Rc::new(Inner {
            duration: Cell::new(duration.max(1)),
            resolution: Cell::new(10),
            interpolator: RefCell::new(None),
            target,
            end,
            start: Cell::new(None),
            timer: Timer::new(),
        }))
    }

    pub fn duration(&self) -> u64 {
        self.0.duration.get()
    }
    pub fn set_duration(&self, millis: u64) {
        self.0.duration.set(millis.max(1));
    }
    /// Time between two timing events in milliseconds.
    pub fn resolution(&self) -> u64 {
        self.0.resolution.get()
    }
    pub fn set_resolution(&self, millis: u64) {
        self.0.resolution.set(millis.max(1));
    }
    pub fn set_interpolator(&self, i: Option<Rc<dyn Interpolator>>) {
        *self.0.interpolator.borrow_mut() = i;
    }

    pub fn is_running(&self) -> bool {
        self.0.start.get().is_some()
    }
    /// Starts the animation; does nothing if it is running.
    pub fn start(&self) {
        if self.is_running() {
            return;
        }
        self.0.start.set(Some(Instant::now()));
        let w = Rc::downgrade(&self.0);
        self.0.timer.start(0, Some(self.0.resolution.get()), move || {
            if let Some(i) = w.upgrade() {
                Animator(i).tick();
            }
        });
    }
    /// Stops the animation and invokes the end function.
    pub fn stop(&self) {
        self.finish(true);
    }
    /// Stops the animation without invoking the end function.
    pub fn cancel(&self) {
        self.finish(false);
    }
    pub fn restart(&self) {
        self.cancel();
        self.start();
    }

    fn finish(&self, end: bool) {
        self.0.timer.stop();
        if self.0.start.take().is_some() && end {
            if let Some(e) = &self.0.end {
                e();
            }
        }
    }
    fn tick(&self) {
        let Some(start) = self.0.start.get() else { return };
        let f = (start.elapsed().as_millis() as f32 / self.0.duration.get() as f32).clamp(0.0, 1.0);
        let i = self.0.interpolator.borrow().clone();
        (self.0.target)(i.map(|i| i.interpolate(f).clamp(0.0, 1.0)).unwrap_or(f));
        if f >= 1.0 {
            self.stop();
        }
    }
}

/// An interpolator that uses a cubic bezier curve (like CSS `cubic-bezier()`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezierEasing {
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
}

impl CubicBezierEasing {
    pub const EASE: CubicBezierEasing = CubicBezierEasing { x1: 0.25, y1: 0.1, x2: 0.25, y2: 1.0 };
    pub const EASE_IN: CubicBezierEasing = CubicBezierEasing { x1: 0.42, y1: 0.0, x2: 1.0, y2: 1.0 };
    pub const EASE_IN_OUT: CubicBezierEasing = CubicBezierEasing { x1: 0.42, y1: 0.0, x2: 0.58, y2: 1.0 };
    pub const EASE_OUT: CubicBezierEasing = CubicBezierEasing { x1: 0.0, y1: 0.0, x2: 0.58, y2: 1.0 };
    /// Easing of Material Design (`AnimatedIcon`).
    pub const STANDARD_EASING: CubicBezierEasing = CubicBezierEasing { x1: 0.4, y1: 0.0, x2: 0.2, y2: 1.0 };

    /// Creates a curve with the control points `(x1, y1)` and `(x2, y2)`; all values
    /// must be between 0 and 1.
    pub fn new(x1: f32, y1: f32, x2: f32, y2: f32) -> CubicBezierEasing {
        assert!([x1, y1, x2, y2].iter().all(|v| (0.0..=1.0).contains(v)), "control points must be in range [0, 1]");
        CubicBezierEasing { x1, y1, x2, y2 }
    }
}

fn cubic_bezier(t: f32, xy1: f32, xy2: f32) -> f32 {
    let inv = 1.0 - t;
    3.0 * t * (inv * inv) * xy1 + 3.0 * (t * t) * inv * xy2 + t * t * t
}

impl Interpolator for CubicBezierEasing {
    fn interpolate(&self, fraction: f32) -> f32 {
        if fraction <= 0.0 || fraction >= 1.0 {
            return fraction;
        }
        // use binary search
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..32 {
            let mid = (low + high) / 2.0;
            let estimate = cubic_bezier(mid, self.x1, self.x2);
            if (fraction - estimate).abs() < 0.0005 {
                return cubic_bezier(mid, self.y1, self.y2);
            }
            if estimate < fraction {
                low = mid;
            } else {
                high = mid;
            }
        }
        cubic_bezier((low + high) / 2.0, self.y1, self.y2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bezier() {
        let e = CubicBezierEasing::new(0.5, 0.5, 0.5, 1.0);
        assert_eq!(e.interpolate(0.0), 0.0);
        assert_eq!(e.interpolate(1.0), 1.0);
        let v: Vec<f32> = (0..=20).map(|i| e.interpolate(i as f32 / 20.0)).collect();
        assert!(v.is_sorted());
        assert!((e.interpolate(0.5) - 0.6875).abs() < 0.001);
    }

    #[test]
    fn animates_until_end() {
        let v = Rc::new(RefCell::new(Vec::new()));
        let ended = Rc::new(Cell::new(0));
        let (v2, e2) = (v.clone(), ended.clone());
        let a = Animator::with_end(30, move |f| v2.borrow_mut().push(f), move || e2.set(e2.get() + 1));
        a.start();
        while a.is_running() {
            std::thread::sleep(std::time::Duration::from_millis(5));
            crate::ui::timer::run_due(Instant::now());
        }
        let v = v.borrow();
        assert!(v.len() >= 2 && v.is_sorted());
        assert_eq!(*v.last().unwrap(), 1.0);
        assert_eq!(ended.get(), 1);
    }
}
