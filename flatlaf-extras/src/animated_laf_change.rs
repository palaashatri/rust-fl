//! Animated change of the look and feel (port of `FlatAnimatedLafChange`).
//!
//! The old and the new user interface are blended:
//!
//! ```no_run
//! use flatlaf::laf::themes::FlatDarkLaf;
//! use flatlaf_extras::animated_laf_change;
//!
//! animated_laf_change::show_snapshot();
//! FlatDarkLaf::setup();
//! flatlaf::laf::update_ui();
//! animated_laf_change::hide_snapshot_with_animation();
//! ```
//!
//! The animation can be disabled with the system property `flatlaf.animatedLafChange`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::laf::system_properties;
use flatlaf::swing::window::{self, layer};
use flatlaf::ui::{ComponentUI, Kind};
use flatlaf::util::animator::Animator;
use flatlaf::{Component, Value};

/// Boolean client property of root panes that is `true` while the animation is running.
pub const ANIMATED_LAF_CHANGE: &str = "FlatLaf.internal.animatedLafChange";

struct Snapshot {
    layered_pane: Component,
    layer: Component,
    state: Rc<SnapshotLayer>,
}

struct SnapshotLayer {
    old: Image,
    new: RefCell<Option<Image>>,
}

thread_local! {
    static DURATION: Cell<u64> = const { Cell::new(160) };
    static RESOLUTION: Cell<u64> = const { Cell::new(16) };
    static ANIMATOR: RefCell<Option<Animator>> = const { RefCell::new(None) };
    static SNAPSHOTS: RefCell<Vec<Snapshot>> = const { RefCell::new(Vec::new()) };
    static ALPHA: Cell<f32> = const { Cell::new(1.0) };
}

/// Sets the duration of the animation in milliseconds. Default is 160 ms.
pub fn set_duration(millis: u64) {
    DURATION.set(millis);
}
/// Sets the resolution of the animation in milliseconds. Default is 16 ms.
pub fn set_resolution(millis: u64) {
    RESOLUTION.set(millis);
}

fn is_enabled() -> bool {
    system_properties::get_boolean("flatlaf.animatedLafChange", true)
}

impl ComponentUI for SnapshotLayer {
    fn update(&self, g: &mut Graphics2D, c: Component) {
        let Some(new) = self.new.borrow().clone() else { return };
        let (w, h) = (c.width() as f32, c.height() as f32);
        // paint new UI snapshot
        g.draw_image_scaled(&new, 0.0, 0.0, w, h);
        // paint old UI snapshot
        g.with_saved(|g| {
            g.set_alpha(ALPHA.get());
            g.draw_image_scaled(&self.old, 0.0, 0.0, w, h);
        });
    }
    fn contains(&self, _c: Component, _x: i32, _y: i32) -> Option<bool> {
        // do not receive mouse events
        Some(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Layered panes of all shown windows.
fn layered_panes() -> Vec<Component> {
    window::windows().into_iter().filter(|w| w.is_alive() && w.is_showing()).map(window::layered_pane).collect()
}

fn paint(layered_pane: Component) -> Option<Image> {
    let scale = layered_pane.window().map_or(1.0, window::scale_factor);
    let size = |v: i32| (v.max(1) as f32 * scale).ceil() as u32;
    Image::paint(size(layered_pane.width()), size(layered_pane.height()), |g| {
        g.scale(scale, scale);
        layered_pane.paint(g);
    })
}

/// Creates a snapshot of the old user interface for all shown windows.
/// Invoke this before setting the new look and feel.
pub fn show_snapshot() {
    if !is_enabled() {
        return;
    }
    // stop already running animation
    stop();
    ALPHA.set(1.0);
    let snapshots = layered_panes()
        .into_iter()
        .filter_map(|p| {
            p.validate();
            let state = Rc::new(SnapshotLayer { old: paint(p)?, new: RefCell::new(None) });
            let layer = Component::new_raw(Kind::Custom(""));
            let ui = state.clone();
            layer.set_ui_factory(move |_| ui.clone());
            layer.set_opaque(true);
            layer.set_size(p.width(), p.height());
            Some(Snapshot { layered_pane: p, layer, state })
        })
        .collect();
    SNAPSHOTS.with(|s| *s.borrow_mut() = snapshots);
}

/// Starts an animation that blends the old user interface into the new user interface.
/// Invoke this after setting the new look and feel and updating the user interface.
pub fn hide_snapshot_with_animation() {
    if !is_enabled() || SNAPSHOTS.with(|s| s.borrow().is_empty()) {
        return;
    }
    // show snapshots of new UI
    let snapshots: Vec<_> = SNAPSHOTS.with(|s| s.borrow().iter().map(|s| (s.layered_pane, s.layer, s.state.clone())).collect());
    for (pane, layer, state) in snapshots {
        if !pane.is_alive() || !pane.is_showing() {
            continue;
        }
        pane.root().validate();
        *state.new.borrow_mut() = paint(pane);
        window::add_to_layer(pane, layer, layer::DRAG + 1);
        layer.set_bounds_xywh(0, 0, pane.width(), pane.height());
        if let Some(r) = pane.parent() {
            r.put_client_property(ANIMATED_LAF_CHANGE, true);
        }
    }

    let animator = Animator::with_end(
        DURATION.get(),
        |fraction| {
            ALPHA.set(1.0 - fraction);
            for layer in SNAPSHOTS.with(|s| s.borrow().iter().map(|s| s.layer).collect::<Vec<_>>()) {
                if layer.is_alive() && layer.is_showing() {
                    layer.repaint();
                }
            }
        },
        || {
            hide_snapshot();
            ANIMATOR.with(|a| a.borrow_mut().take());
        },
    );
    animator.set_resolution(RESOLUTION.get());
    ANIMATOR.with(|a| *a.borrow_mut() = Some(animator.clone()));
    animator.start();
}

fn hide_snapshot() {
    for s in SNAPSHOTS.with(|s| s.take()) {
        if s.layered_pane.is_alive() {
            if s.layer.is_alive() && s.layer.parent() == Some(s.layered_pane) {
                s.layered_pane.remove(s.layer);
            }
            s.layered_pane.repaint();
            if let Some(r) = s.layered_pane.parent() {
                r.put_client_property(ANIMATED_LAF_CHANGE, Value::Null);
            }
        }
        if s.layer.is_alive() {
            s.layer.dispose();
        }
    }
}

/// Stops a running animation (if any) and hides the snapshots.
pub fn stop() {
    match ANIMATOR.with(|a| a.borrow().clone()) {
        Some(a) => a.stop(),
        None => hide_snapshot(),
    }
}
