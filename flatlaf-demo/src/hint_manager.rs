//! Shows hints (balloons) beside of components.

use flatlaf::swing::html::HtmlView;
use std::cell::{Cell, RefCell};

use flatlaf::graphics::shape::{Path2D, Shape};
use flatlaf::graphics::{Graphics2D, Stroke};
use flatlaf::laf;
use flatlaf::ui::border::scale_insets;
use flatlaf::ui::flat_border::FlatDropShadowBorder;
use flatlaf::util::ui_scale::{scale, scale_f};
use flatlaf::Point;

use crate::demo_prefs;
use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub hint_label: Component,
    pub got_it_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let hint_label = Component::label("");
        let got_it_button = Component::button("");
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[::200,fill]",
            "[]para[]",
        )));
        hint_label.set_text("hint");
        this.add_to(hint_label, "cell 0 0");
        got_it_button.set_text("Got it!");
        got_it_button.set_focusable(false);
        this.add_to(got_it_button, "cell 0 1,alignx right,growx 0");
        Form {
            this,
            hint_label,
            got_it_button,
        }
    }
}

pub struct HintPanel {
    form: Form,
    hint: Hint,
    popup: Cell<Option<Component>>,
}

impl Deref for HintPanel {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl HintPanel {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [got_it_button] => got_it);
    }
}

thread_local! {
    static HINTS: RefCell<Vec<Rc<HintPanel>>> = const { RefCell::new(Vec::new()) };
}

/// Shows a hint or, if the user has already seen it, the next one.
pub fn show_hint(hint: Hint) {
    if demo_prefs::state().get_bool(hint.prefs_key, false) {
        if let Some(next) = hint.next {
            show_hint(*next);
        }
        return;
    }
    let p = HintPanel::new(hint);
    p.show_hint();
    HINTS.with(|h| h.borrow_mut().push(p));
}

pub fn hide_all_hints() {
    for h in HINTS.with(|h| h.borrow().clone()) {
        h.hide_hint();
    }
}

/// Message for a component.
#[derive(Clone)]
pub struct Hint {
    pub message: &'static str,
    pub owner: Component,
    /// Position relative to the owner (`TOP`, `LEFT`, `BOTTOM` or `RIGHT`).
    pub position: i32,
    /// Preference that is set after the user has seen the hint.
    pub prefs_key: &'static str,
    pub next: Option<Box<Hint>>,
}

impl HintPanel {
    fn new(hint: Hint) -> Rc<HintPanel> {
        let form = Form::new(Component::panel(FlowLayout::centered()));
        let p = Rc::new(HintPanel { form, hint, popup: Cell::new(None) });
        p.connect();
        p.this.set_opaque(false);
        p.hint_label.set_text(&format!("<html>{}</html>", p.hint.message));
        // grab all mouse events to avoid that components overlapped by the hint receive them
        flatlaf::ui::add_event_handler(p.this, Rc::new(|_, e| matches!(e, Event::Mouse(_))));
        p.update_colors();
        let weak = Rc::downgrade(&p);
        let id = ui_manager::add_property_change_listener(move |name, _, _| {
            let weak = weak.clone();
            if name == "lookAndFeel" {
                invoke_later(move || {
                    if let Some(p) = weak.upgrade().filter(|p| p.this.is_alive()) {
                        p.update_colors();
                        p.update_label_size();
                        if let Some(popup) = p.popup.get() {
                            popup.validate();
                            let d = popup.preferred_size();
                            popup.set_size(d.width, d.height);
                        }
                    }
                });
            }
        });
        p.this.on_dispose(move || ui_manager::remove_property_change_listener(id));
        p
    }

    /// Height of HTML text depends on its width.
    fn update_label_size(&self) {
        let l = self.hint_label;
        l.set_preferred_size(None);
        let width = scale(200);
        if l.preferred_size().width > width {
            if let Some(v) = HtmlView::for_component(l, &l.text()) {
                l.set_preferred_size(Some(Dimension::new(width, v.height_for_width(width))));
            }
        }
    }

    fn update_colors(&self) {
        let color = if laf::current_flatlaf().is_some() { "HintPanel.backgroundColor" } else { "info" };
        self.this.set_background(ui_manager::get_color(color));
        let direction = match self.hint.position {
            LEFT => RIGHT,
            TOP => BOTTOM,
            RIGHT => LEFT,
            _ => TOP,
        };
        let border = BalloonBorder::new(direction, ui_manager::get_color("PopupMenu.borderColor").unwrap_or(Color::GRAY));
        self.this.set_border(Some(Rc::new(border)));
    }

    fn show_hint(&self) {
        let owner = self.hint.owner;
        let Some(w) = owner.window() else { return };
        let layered_pane = window::layered_pane(w);

        self.update_label_size();

        // create a popup that is as large as the hint
        let popup = Component::panel(BorderLayout::new(0, 0));
        popup.set_opaque(false);
        popup.add_with(self.this, BORDER_CENTER);
        self.popup.set(Some(popup));

        // calculate location
        let p = owner.convert_point(Point::new(0, 0), layered_pane);
        let size = popup.preferred_size();
        let gap = scale(6);
        let (x, y) = match self.hint.position {
            LEFT => (p.x - size.width - gap, p.y),
            TOP => (p.x, p.y - size.height - gap),
            RIGHT => (p.x + owner.width() + gap, p.y),
            _ => (p.x, p.y + owner.height() + gap),
        };
        popup.set_bounds_xywh(x, y, size.width, size.height);
        window::add_to_layer(layered_pane, popup, window::layer::POPUP);
        popup.validate();
        popup.repaint();
    }

    fn hide_hint(&self) {
        if let Some(popup) = self.popup.take().filter(|p| p.is_alive()) {
            if let Some(parent) = popup.parent() {
                parent.repaint_rect(popup.bounds());
            }
            popup.dispose();
        }
        HINTS.with(|h| h.borrow_mut().retain(|x| !std::ptr::eq(&**x, self)));
    }

    /// Hides this hint, remembers that the user has seen it and shows the next one.
    fn got_it(&self) {
        let hint = self.hint.clone();
        demo_prefs::state().put_bool(hint.prefs_key, true);
        // the button that was clicked must not be destroyed while it handles the event
        for h in HINTS.with(|h| h.borrow().clone()).into_iter().filter(|h| std::ptr::eq(&**h, self)) {
            invoke_later(move || {
                h.hide_hint();
                if let Some(next) = h.hint.next.clone().filter(|n| n.owner.is_alive()) {
                    show_hint(*next);
                }
            });
        }
    }
}

const ARC: i32 = 8;
const ARROW_XY: i32 = 16;
const ARROW_SIZE: i32 = 8;
const SHADOW_SIZE: i32 = 6;
const SHADOW_TOP_SIZE: i32 = 3;
const SHADOW_SIZE2: i32 = SHADOW_SIZE + 2;

/// Border with an arrow and a drop shadow.
#[derive(Debug)]
struct BalloonBorder {
    insets: Insets,
    direction: i32,
    border_color: Color,
    shadow: Option<FlatDropShadowBorder>,
}

impl BalloonBorder {
    fn new(direction: i32, border_color: Color) -> BalloonBorder {
        let mut insets = Insets::new(1 + SHADOW_TOP_SIZE, 1 + SHADOW_SIZE, 1 + SHADOW_SIZE, 1 + SHADOW_SIZE);
        match direction {
            LEFT => insets.left += ARROW_SIZE,
            TOP => insets.top += ARROW_SIZE,
            RIGHT => insets.right += ARROW_SIZE,
            _ => insets.bottom += ARROW_SIZE,
        }
        let shadow = laf::current_flatlaf().map(|_| {
            FlatDropShadowBorder::new(
                ui_manager::get_ui_color("Popup.dropShadowColor"),
                Insets::new(SHADOW_SIZE2, SHADOW_SIZE2, SHADOW_SIZE2, SHADOW_SIZE2),
                ui_manager::get_float_or("Popup.dropShadowOpacity", 0.5),
            )
        });
        BalloonBorder { insets, direction, border_color, shadow }
    }

    fn shape(&self, width: i32, height: i32) -> Shape {
        let (xy, a, arc) = (scale(ARROW_XY) as f32, scale(ARROW_SIZE) as f32, scale(ARC) as f32);
        // bounds of the balloon without arrow
        let (mut x1, mut y1, mut x2, mut y2) = (0.0, 0.0, (width - 1) as f32, (height - 1) as f32);
        match self.direction {
            LEFT => x1 += a,
            TOP => y1 += a,
            RIGHT => x2 -= a,
            _ => y2 -= a,
        }
        let r = arc / 2.0;
        // distance of the control points for circular arcs
        let k = r * 0.447_715_3;
        let mut p = Path2D::new();
        p.move_to(x1 + r, y1);
        if self.direction == TOP {
            p.line_to(xy, y1);
            p.line_to(xy + a, y1 - a);
            p.line_to(xy + a + a, y1);
        }
        p.line_to(x2 - r, y1);
        p.curve_to(x2 - k, y1, x2, y1 + k, x2, y1 + r);
        if self.direction == RIGHT {
            p.line_to(x2, xy);
            p.line_to(x2 + a, xy + a);
            p.line_to(x2, xy + a + a);
        }
        p.line_to(x2, y2 - r);
        p.curve_to(x2, y2 - k, x2 - k, y2, x2 - r, y2);
        if self.direction == BOTTOM {
            p.line_to(xy + a + a, y2);
            p.line_to(xy + a, y2 + a);
            p.line_to(xy, y2);
        }
        p.line_to(x1 + r, y2);
        p.curve_to(x1 + k, y2, x1, y2 - k, x1, y2 - r);
        if self.direction == LEFT {
            p.line_to(x1, xy + a + a);
            p.line_to(x1 - a, xy + a);
            p.line_to(x1, xy);
        }
        p.line_to(x1, y1 + r);
        p.curve_to(x1, y1 + k, x1 + k, y1, x1 + r, y1);
        p.close();
        Shape::Path(p)
    }
}

impl Border for BalloonBorder {
    fn border_insets(&self, c: Component) -> Insets {
        scale_insets(Some(c), self.insets)
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        // shadow
        let (mut sx, mut sy, mut sw, mut sh) = (x, y, width, height);
        let arrow = scale(ARROW_SIZE);
        match self.direction {
            LEFT => {
                sx += arrow;
                sw -= arrow;
            }
            TOP => {
                sy += arrow;
                sh -= arrow;
            }
            RIGHT => sw -= arrow,
            _ => sh -= arrow,
        }
        if let Some(s) = &self.shadow {
            s.paint_border(c, g, sx, sy, sw, sh);
        }

        // balloon
        g.save();
        flatlaf::ui::flat_ui_utils::set_rendering_hints(g);
        g.translate((x + scale(SHADOW_SIZE)) as f32, (y + scale(SHADOW_TOP_SIZE)) as f32);
        let shape = self.shape(width - scale(SHADOW_SIZE + SHADOW_SIZE), height - scale(SHADOW_TOP_SIZE + SHADOW_SIZE));
        g.set_color(c.background().unwrap_or(Color::WHITE));
        g.fill(&shape);
        g.set_color(self.border_color);
        g.set_stroke(Stroke::new(scale_f(1.0)));
        g.draw(&shape);
        g.restore();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
