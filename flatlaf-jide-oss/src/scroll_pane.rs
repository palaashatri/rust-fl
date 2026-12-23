//! Scroll panes with additional headers and footers (`JideScrollPane`), and with buttons instead of
//! scroll bars (`SimpleScrollPane`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::icons::FlatIcon;
use flatlaf::swing::scroll::*;
use flatlaf::ui::component::Kind;
use flatlaf::ui::event::{Event, MouseEventKind};
use flatlaf::ui::flat_ui_utils::{self as fuu, EAST, NORTH, SOUTH, WEST};
use flatlaf::ui::timer::Timer;
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Component, Dimension, Point, Rectangle, Value};

use crate::JideButton;

/// Footer on the right side, for [`Component::set_header_view`].
pub const ROW_FOOTER: &str = "ROW_FOOTER";
/// Footer below the view.
pub const COLUMN_FOOTER: &str = "COLUMN_FOOTER";
/// Second header above the view.
pub const SUB_COLUMN_HEADER: &str = "SUB_COLUMN_HEADER";
/// Corners beside the second header, for [`Component::set_corner`].
pub const SUB_UPPER_LEFT: &str = "SUB_UPPER_LEFT";
pub const SUB_UPPER_RIGHT: &str = "SUB_UPPER_RIGHT";
/// Components beside the scroll bars, for [`Component::set_corner`].
pub const HORIZONTAL_LEFT: &str = "HORIZONTAL_LEFT";
pub const HORIZONTAL_RIGHT: &str = "HORIZONTAL_RIGHT";
pub const VERTICAL_TOP: &str = "VERTICAL_TOP";
pub const VERTICAL_BOTTOM: &str = "VERTICAL_BOTTOM";

#[derive(Default)]
pub(crate) struct Data {
    horizontal_covers: Cell<bool>,
    vertical_covers: Cell<bool>,
    headers_unified: Cell<bool>,
    footers_unified: Cell<bool>,
    keep_corners: Cell<bool>,
    flat: Cell<bool>,
}

component_type! {
    /// A scroll pane that can also have a [footer on the right side](ROW_FOOTER), a [footer at the
    /// bottom](COLUMN_FOOTER), a [second header](SUB_COLUMN_HEADER), and components beside the
    /// scroll bars, e.g. [`HORIZONTAL_LEFT`] (`JideScrollPane`).
    JideScrollPane, Data
}

macro_rules! flags {
    ($($(#[$m:meta])* $get:ident, $set:ident, $field:ident;)*) => {
        $($(#[$m])*
        pub fn $get(&self) -> bool {
            self.data.$field.get()
        }
        pub fn $set(&self, v: bool) {
            self.data.$field.set(v);
            self.component.revalidate();
            self.component.repaint();
        })*
    };
}

impl JideScrollPane {
    pub fn new(view: impl Into<Component>) -> JideScrollPane {
        let c = Component::scroll_pane(view.into());
        let sp = JideScrollPane::attach(c, Data::default());
        c.set_layout(Some(Rc::new(JideScrollPaneLayout)));
        if let Some(vp) = c.viewport() {
            vp.on_change(move |vp| {
                let p = vp.view_position();
                for (k, columns) in [(ROW_FOOTER, false), (COLUMN_FOOTER, true), (SUB_COLUMN_HEADER, true)] {
                    if let Some(v) = c.scroll_part(k) {
                        v.set_view_position(if columns { Point::new(p.x, 0) } else { Point::new(0, p.y) });
                    }
                }
            });
        }
        sp
    }
    pub fn set_row_footer_view(&self, c: Option<Component>) {
        self.component.set_header_view(ROW_FOOTER, c);
    }
    pub fn set_column_footer_view(&self, c: Option<Component>) {
        self.component.set_header_view(COLUMN_FOOTER, c);
    }
    pub fn set_sub_column_header_view(&self, c: Option<Component>) {
        self.component.set_header_view(SUB_COLUMN_HEADER, c);
    }
    /// Sets the component before or after a scroll bar, e.g. [`HORIZONTAL_LEFT`].
    pub fn set_scroll_bar_corner(&self, key: &str, c: Option<Component>) {
        self.component.set_corner(key, c);
    }

    flags! {
        /// Whether the horizontal scroll bar is also below the row header and footer.
        is_horizontal_scroll_bar_covers_whole_width, set_horizontal_scroll_bar_covers_whole_width, horizontal_covers;
        /// Whether the vertical scroll bar is also beside the column headers and footer.
        is_vertical_scroll_bar_covers_whole_height, set_vertical_scroll_bar_covers_whole_height, vertical_covers;
        /// Whether the upper corners are as high as the column header. Otherwise they have their preferred height.
        is_column_headers_height_unified, set_column_headers_height_unified, headers_unified;
        /// Whether the lower corners are as high as the column footer.
        is_column_footers_height_unified, set_column_footers_height_unified, footers_unified;
        /// Whether the components beside the scroll bars are visible if the scroll bars are not.
        is_keep_corner_visible, set_keep_corner_visible, keep_corners;
        /// Whether to show the whole view without scroll bars.
        is_flat_layout, set_flat_layout, flat;
    }
}

/// Layout manager of [`JideScrollPane`].
struct JideScrollPaneLayout;

impl JideScrollPaneLayout {
    fn part(sp: Component, key: &str) -> Option<Component> {
        sp.scroll_part(key).filter(|c| c.is_visible())
    }
    /// Sizes of the row header, row footer, column header, second header and column footer.
    fn borders(sp: Component, f: fn(Component) -> Dimension) -> [i32; 5] {
        let part = |k: &str| JideScrollPaneLayout::part(sp, k);
        let width = |k, corners: &[&str]| part(k).map_or(0, |c| corners.iter().filter_map(|k| part(k)).chain([c]).map(|c| f(c).width).max().unwrap_or(0));
        let height = |k, corners: &[&str]| part(k).map_or(0, |c| corners.iter().filter_map(|k| part(k)).chain([c]).map(|c| f(c).height).max().unwrap_or(0));
        [
            width(ROW_HEADER, &[]),
            width(ROW_FOOTER, &[]),
            height(COLUMN_HEADER, &[UPPER_LEFT_CORNER, UPPER_RIGHT_CORNER]),
            height(SUB_COLUMN_HEADER, &[SUB_UPPER_LEFT, SUB_UPPER_RIGHT]),
            height(COLUMN_FOOTER, &[LOWER_LEFT_CORNER, LOWER_RIGHT_CORNER]),
        ]
    }
    fn viewport_border(sp: Component) -> flatlaf::Insets {
        sp.prop("viewportBorder").as_border().map(|b| b.border_insets(sp)).unwrap_or_default()
    }
}

impl LayoutManager for JideScrollPaneLayout {
    fn preferred_layout_size(&self, sp: Component) -> Dimension {
        let Some(vp) = sp.viewport() else { return Dimension::default() };
        let mut d = vp.preferred_size();
        let view = sp.view().map(|v| v.preferred_size()).unwrap_or_default();
        let flat = JideScrollPane::of(sp).is_some_and(|p| p.is_flat_layout());
        if flat {
            d = view;
        }
        // scroll bars
        let need = |policy: &str, more: bool| !flat && (sp.prop_int(policy) == ALWAYS || sp.prop_int(policy) == AS_NEEDED && more);
        let more = (view.height > d.height, view.width > d.width);
        if let Some(sb) = sp.vertical_scroll_bar().filter(|_| need("verticalScrollBarPolicy", more.0)) {
            d.width += sb.preferred_size().width;
        }
        if let Some(sb) = sp.horizontal_scroll_bar().filter(|_| need("horizontalScrollBarPolicy", more.1)) {
            d.height += sb.preferred_size().height;
        }
        let [left, right, top, sub, bottom] = JideScrollPaneLayout::borders(sp, Component::preferred_size);
        let (i, v) = (sp.insets(), JideScrollPaneLayout::viewport_border(sp));
        Dimension::new(d.width + left + right + i.width() + v.width(), d.height + top + sub + bottom + i.height() + v.height())
    }
    fn minimum_layout_size(&self, sp: Component) -> Dimension {
        if JideScrollPane::of(sp).is_some_and(|p| p.is_flat_layout()) {
            return self.preferred_layout_size(sp);
        }
        let [left, right, top, sub, bottom] = JideScrollPaneLayout::borders(sp, Component::minimum_size);
        let (i, v) = (sp.insets(), JideScrollPaneLayout::viewport_border(sp));
        let shown = |b: Option<Component>, policy| b.filter(|_| sp.prop_int(policy) != NEVER).map(|b| b.minimum_size()).unwrap_or_default();
        let (vsb, hsb) = (shown(sp.vertical_scroll_bar(), "verticalScrollBarPolicy"), shown(sp.horizontal_scroll_bar(), "horizontalScrollBarPolicy"));
        Dimension::new(4 + left + right + vsb.width + i.width() + v.width(), 4 + top + sub + bottom + hsb.height + i.height() + v.height())
    }
    fn layout_container(&self, sp: Component) {
        let Some((vp, p)) = sp.viewport().zip(JideScrollPane::of(sp)) else { return };
        let part = |k: &str| JideScrollPaneLayout::part(sp, k);
        let inner = sp.local_bounds().inset(sp.insets());
        let [mut left, mut right, top, sub, bottom] = JideScrollPaneLayout::borders(sp, Component::preferred_size);
        let vb = JideScrollPaneLayout::viewport_border(sp);
        let ltr = sp.is_left_to_right();
        if !ltr {
            std::mem::swap(&mut left, &mut right);
        }
        let avail = Dimension::new(inner.width - left - right - vb.width(), inner.height - top - sub - bottom - vb.height());

        // scroll bars
        let view = sp.view();
        let s = view.and_then(scrollable);
        let (vsb, hsb) = (sp.vertical_scroll_bar(), sp.horizontal_scroll_bar());
        let flat = p.is_flat_layout();
        let sb_size = (vsb.map_or(0, |b| b.preferred_size().width), hsb.map_or(0, |b| b.preferred_size().height));
        let policy = (sp.prop_int("verticalScrollBarPolicy"), sp.prop_int("horizontalScrollBarPolicy"));
        let (mut v, mut h) = (policy.0 == ALWAYS && !flat, policy.1 == ALWAYS && !flat);
        let keep = |keys: [&str; 2]| !flat && p.is_keep_corner_visible() && keys.iter().any(|k| part(k).is_some());
        let (keep_v, keep_h) = (keep([VERTICAL_TOP, VERTICAL_BOTTOM]), keep([HORIZONTAL_LEFT, HORIZONTAL_RIGHT]));
        let extent = |v: bool, h: bool| Dimension::new((avail.width - if v || keep_v { sb_size.0 } else { 0 }).max(0), (avail.height - if h || keep_h { sb_size.1 } else { 0 }).max(0));
        if let Some(view) = view.filter(|_| !flat) {
            for _ in 0..3 {
                let e = extent(v, h);
                if s.as_ref().is_some_and(|s| s.tracks_width(view, e)) {
                    // height may depend on width
                    if view.width() != e.width {
                        view.set_size(e.width, view.height().max(1));
                    }
                } else if policy.1 == AS_NEEDED && view.preferred_size().width > e.width {
                    h = true;
                }
                if policy.0 == AS_NEEDED && !s.as_ref().is_some_and(|s| s.tracks_height(view, e)) && view.preferred_size().height > extent(v, h).height {
                    v = true;
                }
            }
        }
        let e = extent(v, h);
        // width of the column at the side and height of the row at the bottom for the scroll bars
        let bars = (avail.width - e.width, avail.height - e.height);
        let x0 = inner.x + if ltr { 0 } else { bars.0 };
        let x = x0 + left;
        let y = inner.y + top + sub;
        let (w, hh) = (e.width + vb.width(), e.height + vb.height());
        vp.set_bounds_xywh(x + vb.left, y + vb.top, e.width, e.height);
        let set = |k: &str, x, y, w, h| part(k).into_iter().for_each(|c| c.set_bounds_xywh(x, y, w, h));
        let (row_left, row_right) = if ltr { (ROW_HEADER, ROW_FOOTER) } else { (ROW_FOOTER, ROW_HEADER) };
        set(row_left, x0, y, left, hh);
        set(row_right, x + w, y, right, hh);
        set(COLUMN_HEADER, x, inner.y, w, top);
        set(SUB_COLUMN_HEADER, x, inner.y + top, w, sub);
        set(COLUMN_FOOTER, x, y + hh, w, bottom);
        // corners
        let corner = |k: &str, x, y, w, h: i32, unified: bool, align_bottom: bool| {
            if let Some(c) = part(k) {
                let ph = if unified { h } else { c.preferred_size().height.min(h) };
                c.set_bounds_xywh(x, if align_bottom { y + h - ph } else { y }, w, ph);
            }
        };
        let unified = (p.is_column_headers_height_unified(), p.is_column_footers_height_unified());
        for (keys, x, w) in [([UPPER_LEFT_CORNER, SUB_UPPER_LEFT, LOWER_LEFT_CORNER], x0, left), ([UPPER_RIGHT_CORNER, SUB_UPPER_RIGHT, LOWER_RIGHT_CORNER], x + w, right)] {
            corner(keys[0], x, inner.y, w, top, unified.0, true);
            corner(keys[1], x, inner.y + top, w, sub, true, true);
            corner(keys[2], x, y + hh, w, bottom, unified.1, false);
        }

        // scroll bars and the components beside them
        let show = |c: Option<Component>, visible: bool, r: Rectangle| {
            if let Some(c) = c {
                c.with_mut(|d| d.visible = visible);
                if visible {
                    c.set_bounds(r);
                }
            }
        };
        let bar_x = if ltr { x + w + right } else { inner.x };
        let bar_y = y + hh + bottom;
        let end = |k: &str, width: bool| sp.scroll_part(k).map(|c| c.preferred_size()).map_or(0, |d| if width { d.width } else { d.height });
        let (mut from, mut to) = if p.is_horizontal_scroll_bar_covers_whole_width() { (x0, x + w + right) } else { (x, x + w) };
        let (l, r) = (end(HORIZONTAL_LEFT, true), end(HORIZONTAL_RIGHT, true));
        show(sp.scroll_part(HORIZONTAL_LEFT), h || keep_h, Rectangle::new(from, bar_y, l, bars.1));
        show(sp.scroll_part(HORIZONTAL_RIGHT), h || keep_h, Rectangle::new(to - r, bar_y, r, bars.1));
        from += l;
        to -= r;
        show(hsb, h, Rectangle::new(from, bar_y, (to - from).max(0), bars.1));
        let whole = p.is_vertical_scroll_bar_covers_whole_height();
        let last = inner.y + inner.height;
        let (t, b) = (end(VERTICAL_TOP, false), end(VERTICAL_BOTTOM, false));
        show(sp.scroll_part(VERTICAL_TOP), v || keep_v, Rectangle::new(bar_x, inner.y, bars.0, t));
        show(sp.scroll_part(VERTICAL_BOTTOM), v || keep_v, Rectangle::new(bar_x, last - b, bars.0, b));
        let (from, to) = if whole { (inner.y, last) } else { (y, y + hh) };
        let (from, to) = (from.max(inner.y + t), to.min(last - b));
        show(vsb, v, Rectangle::new(bar_x, from, bars.0, (to - from).max(0)));

        for k in [ROW_FOOTER, COLUMN_FOOTER, SUB_COLUMN_HEADER] {
            if let Some(v) = part(k) {
                layout_viewport(v);
            }
        }
    }
}

//---- SimpleScrollPane ----

const UP: &str = "SCROLL_UP_BUTTON";
const DOWN: &str = "SCROLL_DOWN_BUTTON";
const LEFT: &str = "SCROLL_LEFT_BUTTON";
const RIGHT: &str = "SCROLL_RIGHT_BUTTON";
const BUTTONS: [(&str, i32); 4] = [(UP, NORTH), (DOWN, SOUTH), (LEFT, WEST), (RIGHT, EAST)];

pub(crate) struct SimpleData {
    increments: Cell<(i32, i32)>,
    rollover: Cell<bool>,
    delay: Cell<u64>,
    timer: Timer,
    /// direction in which the view is scrolled at the moment
    active: RefCell<Option<i32>>,
}

component_type! {
    /// A scroll pane with buttons at the edges instead of scroll bars (`SimpleScrollPane`).
    /// The buttons are only visible if the view can be scrolled in their direction.
    SimpleScrollPane, SimpleData
}

impl SimpleScrollPane {
    pub fn new(view: impl Into<Component>) -> SimpleScrollPane {
        let c = Component::scroll_pane(view.into());
        c.set_prop("verticalScrollBarPolicy", NEVER);
        c.set_prop("horizontalScrollBarPolicy", NEVER);
        let sp = SimpleScrollPane::attach(c, SimpleData { increments: Cell::new((10, 10)), rollover: Cell::new(true), delay: Cell::new(50), timer: Timer::new(), active: RefCell::default() });
        for (key, direction) in BUTTONS {
            let icon = FlatIcon::new("SimpleScrollPaneArrow", 7, 7, None, move |c, g| {
                let color = match c {
                    Some(c) if !c.is_enabled() => ui_manager::get_color("ComboBox.buttonDisabledArrowColor"),
                    _ => ui_manager::get_color("ComboBox.buttonArrowColor"),
                };
                if let Some(c) = color {
                    g.set_color(c);
                }
                fuu::paint_arrow(g, 0, 0, 7, 7, direction, false, 7, 1.0, 0.0, 0.0);
            });
            let b = JideButton::with_icon("", Some(Rc::new(icon)));
            c.add_with(b.component(), Value::str(key));
            sp.install_button(b.component(), direction);
        }
        c.set_layout(Some(Rc::new(SimpleScrollPaneLayout)));
        let timer = sp.clone();
        c.on_dispose(move || timer.stop());
        sp
    }
    fn install_button(&self, b: Component, direction: i32) {
        let c = self.component;
        flatlaf::ui::add_event_handler(
            b,
            Rc::new(move |b, e| {
                let (Some(sp), Event::Mouse(m)) = (SimpleScrollPane::of(c), e) else { return false };
                match m.kind {
                    MouseEventKind::Entered if sp.is_scroll_on_rollover() => sp.start(direction),
                    MouseEventKind::Pressed if m.is_left() && b.is_enabled() => {
                        sp.scroll(direction);
                        sp.start(direction);
                    }
                    MouseEventKind::Released if !sp.is_scroll_on_rollover() => sp.stop(),
                    MouseEventKind::Exited => sp.stop(),
                    _ => {}
                }
                false
            }),
        );
    }
    fn button(&self, direction: i32) -> Option<Component> {
        self.component.scroll_part(BUTTONS.iter().find(|b| b.1 == direction)?.0)
    }
    /// The button for the direction `NORTH`, `SOUTH`, `WEST` or `EAST`.
    pub fn scroll_button(&self, direction: i32) -> Option<Component> {
        self.button(direction)
    }
    pub fn set_scroll_button(&self, direction: i32, b: impl Into<Component>) {
        let Some((key, _)) = BUTTONS.iter().find(|b| b.1 == direction) else { return };
        let b = b.into();
        self.component.set_corner(key, Some(b));
        self.install_button(b, direction);
    }
    /// Pixels to scroll horizontally and vertically.
    pub fn unit_increments(&self) -> (i32, i32) {
        self.data.increments.get()
    }
    pub fn set_unit_increments(&self, horizontal: i32, vertical: i32) {
        self.data.increments.set((horizontal, vertical));
    }
    /// Whether to scroll while the mouse is over a button (default), or only while it is pressed.
    pub fn is_scroll_on_rollover(&self) -> bool {
        self.data.rollover.get()
    }
    pub fn set_scroll_on_rollover(&self, v: bool) {
        self.data.rollover.set(v);
    }
    /// Milliseconds between two steps.
    pub fn repeat_delay(&self) -> u64 {
        self.data.delay.get()
    }
    pub fn set_repeat_delay(&self, ms: u64) {
        self.data.delay.set(ms);
    }
    fn start(&self, direction: i32) {
        *self.data.active.borrow_mut() = Some(direction);
        let c = self.component;
        self.data.timer.start(if self.is_scroll_on_rollover() { 500 } else { 300 }, Some(self.repeat_delay()), move || {
            if let Some(sp) = SimpleScrollPane::of(c) {
                if !sp.scroll(direction) {
                    sp.stop();
                }
            }
        });
    }
    fn stop(&self) {
        self.data.timer.stop();
        self.data.active.take();
    }
    fn limit(sp: Component) -> Point {
        let (Some(vp), Some(v)) = (sp.viewport(), sp.view()) else { return Point::default() };
        Point::new((v.width() - vp.width()).max(0), (v.height() - vp.height()).max(0))
    }
    /// Scrolls by one unit. Returns whether the view was moved.
    pub fn scroll(&self, direction: i32) -> bool {
        let c = self.component;
        c.validate();
        let old = c.view_position();
        let (h, v) = self.data.increments.get();
        let (dx, dy) = match direction {
            NORTH => (0, -v),
            SOUTH => (0, v),
            WEST => (-h, 0),
            _ => (h, 0),
        };
        // more space when the button in the direction disappears
        let max = SimpleScrollPane::limit(c);
        c.set_view_position(Point::new((old.x + dx).clamp(0, max.x), (old.y + dy).clamp(0, max.y)));
        c.revalidate();
        c.validate();
        c.view_position() != old
    }
}

struct SimpleScrollPaneLayout;

impl LayoutManager for SimpleScrollPaneLayout {
    fn preferred_layout_size(&self, sp: Component) -> Dimension {
        fuu::add_insets_dim(sp.viewport().map(|v| v.preferred_size()).unwrap_or_default(), sp.insets())
    }
    fn minimum_layout_size(&self, sp: Component) -> Dimension {
        let size = |k| sp.scroll_part(k).map(|b| b.preferred_size()).unwrap_or_default();
        let d = Dimension::new(size(LEFT).width + size(RIGHT).width + scale(4), size(UP).height + size(DOWN).height + scale(4));
        fuu::add_insets_dim(d, sp.insets())
    }
    fn layout_container(&self, sp: Component) {
        let (Some(vp), Some(view)) = (sp.viewport(), sp.view()) else { return };
        let r = sp.local_bounds().inset(sp.insets());
        let d = view.preferred_size();
        let s = scrollable(view);
        let tracks = |size| s.as_ref().map_or((false, false), |s| (s.tracks_width(view, size), s.tracks_height(view, size)));
        let t = tracks(r.size());
        let (h, v) = (!t.0 && d.width > r.width, !t.1 && d.height > r.height);
        let pos = sp.view_position();
        let size = |k, horizontal: bool| sp.scroll_part(k).map(|b| b.preferred_size()).map_or(0, |d| if horizontal { d.width } else { d.height });
        // the view stays where it is if a button appears before it, except at the start
        let up = if v && pos.y > 0 { size(UP, false) } else { 0 };
        let left = if h && pos.x > 0 { size(LEFT, true) } else { 0 };
        let down = if v && pos.y + r.height - up < d.height { size(DOWN, false) } else { 0 };
        let right = if h && pos.x + r.width - left < d.width { size(RIGHT, true) } else { 0 };
        let inner = Rectangle::new(r.x + left, r.y + up, (r.width - left - right).max(0), (r.height - up - down).max(0));
        for (k, b, shown) in [
            (UP, Rectangle::new(r.x, r.y, r.width, up), up > 0),
            (DOWN, Rectangle::new(r.x, r.y + r.height - down, r.width, down), down > 0),
            (LEFT, Rectangle::new(r.x, inner.y, left, inner.height), left > 0),
            (RIGHT, Rectangle::new(r.x + r.width - right, inner.y, right, inner.height), right > 0),
        ] {
            if let Some(c) = sp.scroll_part(k) {
                c.with_mut(|d| d.visible = shown);
                c.set_bounds(b);
            }
        }
        for sb in [sp.vertical_scroll_bar(), sp.horizontal_scroll_bar()].into_iter().flatten() {
            sb.with_mut(|d| d.visible = false);
        }
        debug_assert!(vp.kind() == Kind::Viewport);
        vp.set_bounds(inner);
        // do not leave empty space at the end
        let max = Point::new((d.width - inner.width).max(0), (d.height - inner.height).max(0));
        if pos.x > max.x || pos.y > max.y {
            vp.set_view_position(Point::new(pos.x.min(max.x), pos.y.min(max.y)));
        }
    }
}
