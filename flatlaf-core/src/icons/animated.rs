//! Icons that animate changes of a component value (port of `AnimatedIcon` and `FlatAnimatedIcon`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use super::Icon;
use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::ui::component::Component;
use crate::util::animator::{use_animation, Animator, CubicBezierEasing, Interpolator};
use crate::util::color::Color;
use crate::util::geom::Rectangle;
use crate::util::ui_scale::scale;

/// An icon that is painted depending on an animated value.
///
/// If the value of the component changes, the icon is repainted several times
/// with intermediate values. Wrap it in [`Animated`] (or [`FlatAnimatedIcon`]) to get an [`Icon`].
///
/// ```
/// use flatlaf::icons::{Animated, AnimatedIcon};
/// use flatlaf::graphics::Graphics2D;
/// use flatlaf::{Color, Component};
///
/// struct SwitchIcon;
///
/// impl AnimatedIcon for SwitchIcon {
///     fn icon_width(&self) -> i32 { 28 }
///     fn icon_height(&self) -> i32 { 16 }
///     fn value(&self, c: Component) -> f32 {
///         if c.is_selected() { 1.0 } else { 0.0 }
///     }
///     fn paint_icon_animated(&self, _c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32, value: f32) {
///         g.set_color(Color::rgb(0x88, 0x88, 0x88));
///         g.fill_round_rect(x as f32, y as f32, 28.0, 16.0, 16.0, 16.0);
///         g.set_color(Color::WHITE);
///         g.fill_oval(x as f32 + 2.0 + 12.0 * value, y as f32 + 2.0, 12.0, 12.0);
///     }
/// }
///
/// let check_box = Component::check_box("Switch");
/// check_box.set_icon(Some(std::rc::Rc::new(Animated::new(SwitchIcon))));
/// ```
pub trait AnimatedIcon: 'static {
    fn icon_width(&self) -> i32;
    fn icon_height(&self) -> i32;
    /// Value of the component that is animated, usually between 0 and 1.
    fn value(&self, c: Component) -> f32;
    /// Paints the icon for the given animated value (at the given location).
    fn paint_icon_animated(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32, animated_value: f32);
    fn is_animation_enabled(&self) -> bool {
        true
    }
    /// Duration of the animation in milliseconds.
    fn animation_duration(&self) -> u64 {
        150
    }
    /// Time between two animation steps in milliseconds.
    fn animation_resolution(&self) -> u64 {
        10
    }
    fn animation_interpolator(&self) -> Option<Rc<dyn Interpolator>> {
        Some(Rc::new(CubicBezierEasing::STANDARD_EASING))
    }
    /// Key of the client property that stores the animation state.
    fn client_property_key(&self) -> String {
        std::any::type_name::<Self>().to_string()
    }
}

/// Animation state of an icon in a component (`AnimatedIcon.AnimationSupport`).
#[derive(Default)]
pub struct AnimationSupport {
    start_value: Cell<f32>,
    target_value: Cell<f32>,
    animated_value: Cell<f32>,
    fraction: Cell<f32>,
    animator: RefCell<Option<Animator>>,
    /// last location of the icon; needed to repaint while animating
    location: Cell<(i32, i32)>,
}

impl AnimationSupport {
    fn enabled(icon: &dyn AnimatedIcon) -> bool {
        use_animation() && icon.is_animation_enabled()
    }
    fn state(icon: &dyn AnimatedIcon, c: Component) -> Option<Rc<AnimationSupport>> {
        match c.client_property(&icon.client_property_key()) {
            Value::Object(o) => o.downcast().ok(),
            _ => None,
        }
    }

    /// Paints the icon and starts the animation if the value of the component has changed.
    pub fn paint_icon(icon: &Rc<dyn AnimatedIcon>, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let Some(c) = c else { return icon.paint_icon_animated(None, g, x, y, 0.0) };
        let value = icon.value(c);
        if !Self::enabled(&**icon) {
            return icon.paint_icon_animated(Some(c), g, x, y, value);
        }
        let s = match Self::state(&**icon, c) {
            Some(s) => {
                if value != s.target_value.get() {
                    s.start(icon, c, value);
                }
                s
            }
            None => {
                // painted first time --> do not animate, but remember current value
                let s = Rc::new(AnimationSupport::default());
                s.start_value.set(value);
                s.target_value.set(value);
                s.animated_value.set(value);
                c.put_client_property(&icon.client_property_key(), Value::Object(s.clone()));
                s
            }
        };
        s.location.set((x, y));
        icon.paint_icon_animated(Some(c), g, x, y, s.animated_value.get());
    }

    /// Value changed: (re)starts the animation.
    fn start(self: &Rc<Self>, icon: &Rc<dyn AnimatedIcon>, c: Component, value: f32) {
        let animator = self.animator.borrow().clone();
        let animator = animator.unwrap_or_else(|| {
            let (s, s2, i) = (Rc::downgrade(self), Rc::downgrade(self), icon.clone());
            let step = move |fraction: f32| {
                let Some(s) = s.upgrade() else { return };
                // check whether component was removed while animation is running
                if !c.is_alive() || !c.is_showing() {
                    if let Some(a) = s.animator.borrow().clone() {
                        a.stop();
                    }
                    return;
                }
                let start = s.start_value.get();
                s.animated_value.set(start + (s.target_value.get() - start) * fraction);
                s.fraction.set(fraction);
                let (x, y) = s.location.get();
                c.repaint_rect(Rectangle::new(x, y, i.icon_width(), i.icon_height()));
            };
            let end = move || {
                if let Some(s) = s2.upgrade() {
                    s.start_value.set(s.target_value.get());
                    s.animated_value.set(s.target_value.get());
                    s.animator.replace(None);
                }
            };
            let a = Animator::with_end(icon.animation_duration(), step, end);
            self.animator.replace(Some(a.clone()));
            a
        });
        if animator.is_running() {
            // restart from the current animated value with reduced duration
            animator.cancel();
            let duration = (icon.animation_duration() as f32 * self.fraction.get()) as u64;
            if duration > 0 {
                animator.set_duration(duration);
            }
            self.start_value.set(self.animated_value.get());
        } else {
            animator.set_duration(icon.animation_duration());
            animator.set_resolution(icon.animation_resolution());
            animator.set_interpolator(icon.animation_interpolator());
            self.animated_value.set(self.start_value.get());
        }
        self.target_value.set(value);
        animator.start();
    }

    /// Remembers the location of the icon if it is painted with a translated graphics context.
    pub fn save_icon_location(icon: &dyn AnimatedIcon, c: Component, x: i32, y: i32) {
        if let Some(s) = Self::enabled(icon).then(|| Self::state(icon, c)).flatten() {
            s.location.set((x, y));
        }
    }
}

/// Makes an [`Icon`] from an [`AnimatedIcon`].
#[derive(Clone)]
pub struct Animated(Rc<dyn AnimatedIcon>);

impl Animated {
    pub fn new(icon: impl AnimatedIcon) -> Animated {
        Animated(Rc::new(icon))
    }
}

impl fmt::Debug for Animated {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Animated({})", self.0.client_property_key())
    }
}

impl Icon for Animated {
    fn icon_width(&self) -> i32 {
        self.0.icon_width()
    }
    fn icon_height(&self) -> i32 {
        self.0.icon_height()
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        AnimationSupport::paint_icon(&self.0, c, g, x, y);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Animated icon that is painted in unscaled coordinates and scaled with the user
/// scale factor. The size of the [`AnimatedIcon`] is the unscaled size.
#[derive(Clone)]
pub struct FlatAnimatedIcon {
    icon: Rc<dyn AnimatedIcon>,
    color: Option<Color>,
}

/// Returns the scaled size; used for the repaint region.
struct Scaled(Rc<dyn AnimatedIcon>);

impl AnimatedIcon for Scaled {
    fn icon_width(&self) -> i32 {
        scale(self.0.icon_width())
    }
    fn icon_height(&self) -> i32 {
        scale(self.0.icon_height())
    }
    fn value(&self, c: Component) -> f32 {
        self.0.value(c)
    }
    fn paint_icon_animated(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32, value: f32) {
        self.0.paint_icon_animated(c, g, x, y, value);
    }
    fn is_animation_enabled(&self) -> bool {
        self.0.is_animation_enabled()
    }
    fn animation_duration(&self) -> u64 {
        self.0.animation_duration()
    }
    fn animation_resolution(&self) -> u64 {
        self.0.animation_resolution()
    }
    fn animation_interpolator(&self) -> Option<Rc<dyn Interpolator>> {
        self.0.animation_interpolator()
    }
    fn client_property_key(&self) -> String {
        self.0.client_property_key()
    }
}

impl FlatAnimatedIcon {
    pub fn new(icon: impl AnimatedIcon, color: Option<Color>) -> FlatAnimatedIcon {
        FlatAnimatedIcon { icon: Rc::new(Scaled(Rc::new(icon))), color }
    }
}

impl fmt::Debug for FlatAnimatedIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FlatAnimatedIcon({})", self.icon.client_property_key())
    }
}

impl Icon for FlatAnimatedIcon {
    fn icon_width(&self) -> i32 {
        self.icon.icon_width()
    }
    fn icon_height(&self) -> i32 {
        self.icon.icon_height()
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        super::flat::paint_flat(g, x, y, 1.0, (0.0, 0.0), self.color, |_| {}, |g| AnimationSupport::paint_icon(&self.icon, c, g, 0, 0));
        if let Some(c) = c {
            AnimationSupport::save_icon_location(&*self.icon, c, x, y);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
