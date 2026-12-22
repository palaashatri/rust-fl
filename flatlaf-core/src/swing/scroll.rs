//! Scroll panes and viewports (`JScrollPane`, `JViewport`, `Scrollable`,
//! `ScrollPaneLayout`, `ViewportLayout` and `BasicScrollPaneUI`).

use std::rc::Rc;

use super::constants::*;
use super::{list, table, text, tree};
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::style_fields;
use crate::ui::border::Border;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::MouseWheelEvent;
use crate::util::geom::{Dimension, Insets, Point, Rectangle};

/// Scroll bar policies (`ScrollPaneConstants`).
pub const AS_NEEDED: i32 = 0;
pub const NEVER: i32 = 1;
pub const ALWAYS: i32 = 2;

/// Layout constraints of the scroll pane children.
pub const VIEWPORT: &str = "VIEWPORT";
pub const VERTICAL_SCROLLBAR: &str = "VERTICAL_SCROLLBAR";
pub const HORIZONTAL_SCROLLBAR: &str = "HORIZONTAL_SCROLLBAR";
pub const ROW_HEADER: &str = "ROW_HEADER";
pub const COLUMN_HEADER: &str = "COLUMN_HEADER";
pub const LOWER_LEFT_CORNER: &str = "LOWER_LEFT_CORNER";
pub const LOWER_RIGHT_CORNER: &str = "LOWER_RIGHT_CORNER";
pub const UPPER_LEFT_CORNER: &str = "UPPER_LEFT_CORNER";
pub const UPPER_RIGHT_CORNER: &str = "UPPER_RIGHT_CORNER";

style_fields! {
    /// Properties of scroll panes.
    pub struct ScrollPaneProps {
        "viewportBorder" viewport_border: Option<Rc<dyn Border>> = None,
        "verticalScrollBarPolicy" vsb_policy: i32 = AS_NEEDED,
        "horizontalScrollBarPolicy" hsb_policy: i32 = AS_NEEDED,
        "wheelScrollingEnabled" wheel_scrolling: bool = true,
    }
}

//---- Scrollable ----

/// `Scrollable` implementation of a view.
pub trait Scrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension;
    fn unit_increment(&self, c: Component, visible: Rectangle, orientation: i32, direction: i32) -> i32;
    fn block_increment(&self, _c: Component, visible: Rectangle, orientation: i32, _direction: i32) -> i32 {
        if orientation == VERTICAL {
            visible.height
        } else {
            visible.width
        }
    }
    fn tracks_width(&self, _c: Component, _viewport: Dimension) -> bool {
        false
    }
    fn tracks_height(&self, _c: Component, _viewport: Dimension) -> bool {
        false
    }
}

const SCROLLABLE: &str = "__flatlaf.scrollable";

/// Sets a custom [`Scrollable`] implementation (e.g. for panels).
pub fn set_scrollable(c: Component, s: Option<Rc<dyn Scrollable>>) {
    c.put_client_property(SCROLLABLE, s.map(|s| Value::Object(Rc::new(s))).unwrap_or(Value::Null));
}

pub fn scrollable(c: Component) -> Option<Rc<dyn Scrollable>> {
    if let Some(s) = c.client_property(SCROLLABLE).as_object::<Rc<dyn Scrollable>>() {
        return Some(s.clone());
    }
    match c.kind() {
        Kind::List => Some(Rc::new(list::ListScrollable)),
        Kind::Table => Some(Rc::new(table::TableScrollable)),
        Kind::Tree => Some(Rc::new(tree::TreeScrollable)),
        k if k.is_text_component() && !k.is_text_field() => Some(Rc::new(text::TextScrollable)),
        _ => None,
    }
}

//---- visible rectangle ----

/// Visible part of a component (`JComponent.getVisibleRect()`).
pub fn visible_rect(c: Component) -> Rectangle {
    let mut r = c.local_bounds();
    let (mut dx, mut dy) = (0, 0);
    let mut x = c;
    while let Some(p) = x.parent() {
        let b = x.bounds();
        dx += b.x;
        dy += b.y;
        r = r.intersection(&Rectangle::new(-dx, -dy, p.width(), p.height()));
        x = p;
    }
    r
}

/// Scrolls the enclosing viewport (`JComponent.scrollRectToVisible()`).
pub fn scroll_rect_to_visible(c: Component, mut r: Rectangle) {
    let mut x = c;
    while let Some(p) = x.parent() {
        if p.kind() == Kind::Viewport {
            // JViewport.scrollRectToVisible()
            if !p.is_valid() {
                p.root().validate();
            }
            let pos = p.view_position();
            let b = x.bounds();
            let r = r.translated(b.x, b.y);
            let dx = position_adjustment(p.width(), r.width, r.x);
            let dy = position_adjustment(p.height(), r.height, r.y);
            if dx != 0 || dy != 0 {
                let (vw, vh) = (x.width(), x.height());
                let nx = (pos.x - dx).min(vw - p.width()).max(0);
                let ny = (pos.y - dy).min(vh - p.height()).max(0);
                p.set_view_position(Point::new(nx, ny));
            }
            return;
        }
        let b = x.bounds();
        r = r.translated(b.x, b.y);
        x = p;
    }
}

/// `JViewport.positionAdjustment()`
fn position_adjustment(parent: i32, child: i32, at: i32) -> i32 {
    if at >= 0 && child + at <= parent || at <= 0 && child + at >= parent {
        0
    } else if at > 0 && child <= parent {
        -at + parent - child
    } else if at >= 0 && child >= parent || at <= 0 && child <= parent {
        -at
    } else if at < 0 && child >= parent {
        -at + parent - child
    } else {
        0
    }
}

impl Component {
    /// Creates a scroll pane with a view.
    pub fn scroll_pane(view: Component) -> Component {
        let c = Component::new(Kind::ScrollPane);
        c.set_viewport_view(Some(view));
        c
    }

    /// Child of a scroll pane with the given constraint (e.g. [`VIEWPORT`]).
    pub fn scroll_part(self, key: &str) -> Option<Component> {
        self.children().into_iter().find(|c| c.layout_constraints().is_some_and(|k| k.as_str() == Some(key)))
    }
    pub fn viewport(self) -> Option<Component> {
        self.scroll_part(VIEWPORT)
    }
    pub fn vertical_scroll_bar(self) -> Option<Component> {
        self.scroll_part(VERTICAL_SCROLLBAR)
    }
    pub fn horizontal_scroll_bar(self) -> Option<Component> {
        self.scroll_part(HORIZONTAL_SCROLLBAR)
    }
    /// View of a scroll pane or viewport.
    pub fn view(self) -> Option<Component> {
        match self.kind() {
            Kind::ScrollPane => self.viewport().and_then(|v| v.child(0)),
            _ => self.child(0),
        }
    }
    /// Sets the view of a scroll pane or viewport.
    pub fn set_viewport_view(self, view: Option<Component>) {
        let vp = if self.kind() == Kind::ScrollPane { self.viewport() } else { Some(self) };
        let Some(vp) = vp else { return };
        for c in vp.children() {
            vp.remove(c);
            if self.kind() == Kind::ScrollPane {
                table::unconfigure_enclosing_scroll_pane(self, c);
            }
        }
        if let Some(v) = view {
            vp.add(v);
        }
        if self.kind() == Kind::ScrollPane {
            table::configure_enclosing_scroll_pane(self, view);
        }
        self.revalidate();
        self.repaint();
    }
    /// Sets or removes a corner component.
    pub fn set_corner(self, key: &str, c: Option<Component>) {
        if let Some(old) = self.scroll_part(key) {
            self.remove(old);
        }
        if let Some(c) = c {
            self.add_with(c, Value::str(key));
        }
        self.fire_property_change(key, &Value::Null, &c.map(|c| Value::Object(Rc::new(c))).unwrap_or(Value::Null));
        self.revalidate();
    }
    /// Sets the view of the row or column header ([`ROW_HEADER`] or [`COLUMN_HEADER`]).
    pub fn set_header_view(self, key: &str, view: Option<Component>) {
        if let Some(old) = self.scroll_part(key) {
            if view.is_some() {
                return old.set_viewport_view(view);
            }
            self.remove(old);
            for c in old.children() {
                old.remove(c);
            }
            old.dispose();
        }
        if let Some(v) = view {
            let vp = Component::new(Kind::Viewport);
            vp.set_viewport_view(Some(v));
            self.add_with(vp, Value::str(key));
        }
        self.revalidate();
    }

    /// `JViewport.getViewPosition()` of a viewport or the viewport of a scroll pane.
    pub fn view_position(self) -> Point {
        if self.kind() == Kind::ScrollPane {
            return self.viewport().map(|v| v.view_position()).unwrap_or_default();
        }
        self.child(0).map(|v| Point::new(-v.x(), -v.y())).unwrap_or_default()
    }
    /// `JViewport.setViewPosition()`; also updates scroll bars and headers.
    pub fn set_view_position(self, p: Point) {
        if self.kind() == Kind::ScrollPane {
            if let Some(v) = self.viewport() {
                v.set_view_position(p);
            }
            return;
        }
        let Some(v) = self.child(0) else { return };
        if v.x() == -p.x && v.y() == -p.y {
            return;
        }
        v.set_location(-p.x, -p.y);
        self.repaint();
        if let Some(sp) = self.parent().filter(|p| p.kind() == Kind::ScrollPane && p.viewport() == Some(self)) {
            sync_scroll_pane(sp);
        }
        self.fire(ListenerKind::Change);
    }
}

/// Creates the children of a scroll pane.
pub(crate) fn init(c: Component) {
    let v = Component::new(Kind::Viewport);
    c.add_with(v, Value::str(VIEWPORT));
    for (o, k) in [(VERTICAL, VERTICAL_SCROLLBAR), (HORIZONTAL, HORIZONTAL_SCROLLBAR)] {
        let sb = Component::scroll_bar(o, 0, 10, 0, 100);
        sb.on_change(move |sb| {
            // scroll bar moved
            let Some(vp) = c.viewport() else { return };
            let mut p = vp.view_position();
            if sb.is_horizontal() {
                p.x = if c.is_left_to_right() {
                    sb.value()
                } else {
                    let r = sb.range();
                    (r.max - r.extent - sb.value()).max(0)
                };
            } else {
                p.y = sb.value();
            }
            vp.set_view_position(p);
        });
        c.add_with(sb, Value::str(k));
    }
}

/// Keeps the distance to the leading edge in right-to-left scroll panes when the size
/// of the viewport or view changed.
pub fn keep_leading_position(sp: Component) {
    if sp.is_left_to_right() || sp.prop_int("horizontalScrollBarPolicy") == NEVER {
        return;
    }
    let (Some(vp), Some(sb)) = (sp.viewport(), sp.horizontal_scroll_bar()) else { return };
    let Some(v) = vp.child(0) else { return };
    let x = (v.width() - vp.width() - sb.value()).clamp(0, (v.width() - vp.width()).max(0));
    v.set_location(-x, v.y());
}

/// `BasicScrollPaneUI.syncScrollPaneWithViewport()`
pub fn sync_scroll_pane(sp: Component) {
    let Some(vp) = sp.viewport() else { return };
    let extent = vp.size();
    let view = vp.child(0).map(|v| v.size()).unwrap_or_default();
    let pos = vp.view_position();
    let set = |sb: Component, value: i32, extent: i32, max: i32| {
        let mut r = sb.range();
        r.extent = extent;
        r.max = max;
        r.min = 0;
        r.value = value.min(max - extent).max(0);
        if r != sb.range() {
            sb.set_range(r);
        }
    };
    if let Some(sb) = sp.vertical_scroll_bar() {
        set(sb, pos.y, extent.height, view.height);
    }
    if let Some(sb) = sp.horizontal_scroll_bar() {
        let v = if sp.is_left_to_right() { pos.x } else { (view.width - extent.width - pos.x).max(0) };
        set(sb, v, extent.width, view.width);
    }
    for (k, h) in [(ROW_HEADER, false), (COLUMN_HEADER, true)] {
        if let Some(hv) = sp.scroll_part(k) {
            let mut p = hv.view_position();
            if h {
                p.x = pos.x;
            } else {
                p.y = pos.y;
            }
            hv.set_view_position(p);
        }
    }
}

/// `ViewportLayout`: preferred size.
pub fn viewport_preferred_size(vp: Component) -> Dimension {
    match vp.child(0) {
        Some(v) if !v.is_preferred_size_set() || scrollable(v).is_some() => match scrollable(v) {
            Some(s) => s.preferred_viewport_size(v),
            None => v.preferred_size(),
        },
        Some(v) => v.preferred_size(),
        None => Dimension::default(),
    }
}

/// `ViewportLayout.layoutContainer()`
pub fn layout_viewport(vp: Component) {
    let Some(v) = vp.child(0) else { return };
    let vs = vp.size();
    let s = scrollable(v);
    let tracks_w = s.as_ref().is_some_and(|s| s.tracks_width(v, vs));
    if tracks_w && v.width() != vs.width {
        // preferred height of wrapped text depends on width
        v.set_size(vs.width, if v.height() > 0 { v.height() } else { i16::MAX as i32 });
    }
    let mut size = v.preferred_size();
    let mut pos = vp.view_position();
    if tracks_w {
        size.width = vs.width;
    }
    if s.as_ref().is_some_and(|s| s.tracks_height(v, vs)) {
        size.height = vs.height;
    }
    let ltr = vp.parent().is_none_or(|p| p.is_left_to_right());
    if ltr {
        if pos.x + vs.width > size.width {
            pos.x = (size.width - vs.width).max(0);
        }
    } else if vs.width > size.width {
        // right justify the view
        pos.x = size.width - vs.width;
    } else {
        pos.x = pos.x.min(size.width - vs.width).max(0);
    }
    if pos.y + vs.height > size.height {
        pos.y = (size.height - vs.height).max(0);
    }
    if s.is_none() {
        if pos.x == 0 && vs.width > size.width {
            size.width = vs.width;
        }
        if pos.y == 0 && vs.height > size.height {
            size.height = vs.height;
        }
    }
    v.set_bounds_xywh(-pos.x, -pos.y, size.width, size.height);
}

pub(crate) fn viewport_border_insets(sp: Component) -> Insets {
    sp.prop("viewportBorder").as_border().map(|b| b.border_insets(sp)).unwrap_or_default()
}

/// `ScrollPaneLayout.preferredLayoutSize()`
pub fn preferred_size(sp: Component) -> Dimension {
    let i = sp.insets();
    let mut d = Dimension::new(i.width(), i.height());
    let mut extent = Dimension::default();
    let mut view_size = Dimension::default();
    let view = sp.view();
    if let Some(vp) = sp.viewport() {
        extent = vp.preferred_size();
        view_size = view.map(|v| v.preferred_size()).unwrap_or_default();
        d.width += extent.width;
        d.height += extent.height;
    }
    let vb = viewport_border_insets(sp);
    d.width += vb.width();
    d.height += vb.height();
    if let Some(h) = sp.scroll_part(ROW_HEADER).filter(|h| h.is_visible()) {
        d.width += h.preferred_size().width;
    }
    if let Some(h) = sp.scroll_part(COLUMN_HEADER).filter(|h| h.is_visible()) {
        d.height += h.preferred_size().height;
    }
    let s = view.and_then(scrollable).zip(view);
    if let Some(sb) = sp.vertical_scroll_bar() {
        let need = match sp.prop_int("verticalScrollBarPolicy") {
            ALWAYS => true,
            NEVER => false,
            _ => view.is_some() && !s.as_ref().is_some_and(|(s, v)| s.tracks_height(*v, sp.viewport().unwrap().size())) && view_size.height > extent.height,
        };
        if need {
            d.width += sb.preferred_size().width;
        }
    }
    if let Some(sb) = sp.horizontal_scroll_bar() {
        let need = match sp.prop_int("horizontalScrollBarPolicy") {
            ALWAYS => true,
            NEVER => false,
            _ => view.is_some() && !s.as_ref().is_some_and(|(s, v)| s.tracks_width(*v, sp.viewport().unwrap().size())) && view_size.width > extent.width,
        };
        if need {
            d.height += sb.preferred_size().height;
        }
    }
    d
}

/// `ScrollPaneLayout.minimumLayoutSize()`
pub fn minimum_size(sp: Component) -> Dimension {
    let i = sp.insets();
    let mut d = Dimension::new(i.width(), i.height());
    if sp.viewport().is_some() {
        d.width += 4;
        d.height += 4;
    }
    let vb = viewport_border_insets(sp);
    d.width += vb.width();
    d.height += vb.height();
    if let Some(h) = sp.scroll_part(ROW_HEADER).filter(|h| h.is_visible()) {
        let s = h.minimum_size();
        d.width += s.width;
        d.height = d.height.max(s.height);
    }
    if let Some(h) = sp.scroll_part(COLUMN_HEADER).filter(|h| h.is_visible()) {
        let s = h.minimum_size();
        d.width = d.width.max(s.width);
        d.height += s.height;
    }
    if let Some(sb) = sp.vertical_scroll_bar() {
        if sp.prop_int("verticalScrollBarPolicy") != NEVER {
            let s = sb.minimum_size();
            d.width += s.width;
            d.height = d.height.max(s.height);
        }
    }
    if let Some(sb) = sp.horizontal_scroll_bar() {
        if sp.prop_int("horizontalScrollBarPolicy") != NEVER {
            let s = sb.minimum_size();
            d.width = d.width.max(s.width);
            d.height += s.height;
        }
    }
    d
}

/// `ScrollPaneLayout.layoutContainer()`
pub fn layout(sp: Component) {
    let ltr = sp.is_left_to_right();
    let mut avail = sp.local_bounds().inset(sp.insets());
    let col_head = sp.scroll_part(COLUMN_HEADER).filter(|h| h.is_visible());
    let row_head = sp.scroll_part(ROW_HEADER).filter(|h| h.is_visible());
    let mut col_r = Rectangle::new(0, avail.y, 0, 0);
    if let Some(h) = col_head {
        col_r.height = avail.height.min(h.preferred_size().height).max(0);
        avail.y += col_r.height;
        avail.height -= col_r.height;
    }
    let mut row_r = Rectangle::default();
    if let Some(h) = row_head {
        row_r.width = avail.width.min(h.preferred_size().width).max(0);
        avail.width -= row_r.width;
        row_r.x = avail.x;
        if ltr {
            avail.x += row_r.width;
        } else {
            row_r.x += avail.width;
        }
    }
    let vbi = viewport_border_insets(sp);
    avail = avail.inset(vbi);

    let vsb = sp.vertical_scroll_bar();
    let hsb = sp.horizontal_scroll_bar();
    let (vpol, hpol) = (sp.prop_int("verticalScrollBarPolicy"), sp.prop_int("horizontalScrollBarPolicy"));
    let view = sp.view();
    let s = view.and_then(scrollable);
    let empty = avail.width < 0 || avail.height < 0;

    let mut vsb_r = Rectangle::new(0, avail.y - vbi.top, 0, 0);
    let mut hsb_r = Rectangle::new(avail.x - vbi.left, 0, 0, 0);
    // needed scroll bars for the available size
    let needs = |a: &Rectangle| -> (bool, bool) {
        let Some(v) = view else { return (false, false) };
        let size = a.size();
        let tw = s.as_ref().is_some_and(|s| s.tracks_width(v, size));
        if tw && v.width() != size.width && size.width > 0 {
            v.set_size(size.width, if v.height() > 0 { v.height() } else { i16::MAX as i32 });
        }
        let th = s.as_ref().is_some_and(|s| s.tracks_height(v, size));
        let p = v.preferred_size();
        (!th && p.height > size.height, !tw && p.width > size.width)
    };
    let adjust_v = |wants: bool, a: &mut Rectangle, r: &mut Rectangle| {
        if wants {
            let w = vsb.map(|b| b.preferred_size().width).unwrap_or(0).min(a.width).max(0);
            a.width -= w;
            r.width = w;
            if ltr {
                r.x = a.x + a.width + vbi.right;
            } else {
                r.x = a.x - vbi.left;
                a.x += w;
            }
        } else {
            a.width += r.width;
            if !ltr {
                a.x -= r.width;
            }
            r.width = 0;
        }
    };
    let adjust_h = |wants: bool, a: &mut Rectangle, r: &mut Rectangle| {
        if wants {
            let h = hsb.map(|b| b.preferred_size().height).unwrap_or(0).min(a.height).max(0);
            a.height -= h;
            r.y = a.y + a.height + vbi.bottom;
            r.height = h;
        } else {
            a.height += r.height;
            r.height = 0;
        }
    };
    let policy = |p: i32, need: bool| !empty && match p {
        ALWAYS => true,
        NEVER => false,
        _ => need,
    };
    let mut v_needed = vpol == ALWAYS || policy(vpol, needs(&avail).0);
    if vsb.is_some() && v_needed {
        adjust_v(true, &mut avail, &mut vsb_r);
    }
    let mut h_needed = hpol == ALWAYS || policy(hpol, needs(&avail).1);
    if hsb.is_some() && h_needed {
        adjust_h(true, &mut avail, &mut hsb_r);
        // horizontal scroll bar may require vertical scroll bar
        if vsb.is_some() && !v_needed && vpol != NEVER {
            v_needed = needs(&avail).0;
            if v_needed {
                adjust_v(true, &mut avail, &mut vsb_r);
            }
        }
    }
    if let Some(vp) = sp.viewport() {
        vp.set_bounds(avail);
        if s.is_some() && !empty {
            // Scrollable.getScrollableTracksViewportWidth/Height() may depend on viewport size
            if vsb.is_some() && vpol == AS_NEEDED {
                let n = needs(&avail).0;
                if n != v_needed {
                    adjust_v(n, &mut avail, &mut vsb_r);
                    v_needed = n;
                }
            }
            if hsb.is_some() && hpol == AS_NEEDED {
                let n = needs(&avail).1;
                if n != h_needed {
                    adjust_h(n, &mut avail, &mut hsb_r);
                    h_needed = n;
                    if vsb.is_some() && !v_needed && vpol != NEVER && needs(&avail).0 {
                        adjust_v(true, &mut avail, &mut vsb_r);
                        v_needed = true;
                    }
                }
            }
            vp.set_bounds(avail);
        }
    }

    vsb_r.height = avail.height + vbi.height();
    hsb_r.x = avail.x - vbi.left;
    hsb_r.width = avail.width + vbi.width();
    row_r.height = avail.height + vbi.height();
    row_r.y = avail.y - vbi.top;
    col_r.width = avail.width + vbi.width();
    col_r.x = avail.x - vbi.left;
    if let Some(h) = row_head {
        h.set_bounds(row_r);
    }
    if let Some(h) = col_head {
        h.set_bounds(col_r);
    }
    let corner = |k: &str| sp.scroll_part(k);
    if let Some(sb) = vsb {
        if v_needed {
            // fill upper corner
            if col_head.is_some() && ui_manager::get_bool("ScrollPane.fillUpperCorner") && corner(if ltr { UPPER_RIGHT_CORNER } else { UPPER_LEFT_CORNER }).is_none() {
                vsb_r.y = col_r.y;
                vsb_r.height += col_r.height;
            }
            sb.with_mut(|d| d.visible = true);
            sb.set_bounds(vsb_r);
        } else {
            sb.with_mut(|d| d.visible = false);
        }
    }
    if let Some(sb) = hsb {
        if h_needed {
            if row_head.is_some() && ui_manager::get_bool("ScrollPane.fillLowerCorner") && corner(if ltr { LOWER_LEFT_CORNER } else { LOWER_RIGHT_CORNER }).is_none() {
                if ltr {
                    hsb_r.x = row_r.x;
                }
                hsb_r.width += row_r.width;
            }
            sb.with_mut(|d| d.visible = true);
            sb.set_bounds(hsb_r);
        } else {
            sb.with_mut(|d| d.visible = false);
        }
    }
    let (l, r) = if ltr { (row_r, vsb_r) } else { (vsb_r, row_r) };
    for (k, x, y) in [(LOWER_LEFT_CORNER, l, hsb_r), (LOWER_RIGHT_CORNER, r, hsb_r), (UPPER_LEFT_CORNER, l, col_r), (UPPER_RIGHT_CORNER, r, col_r)] {
        if let Some(c) = corner(k) {
            c.set_bounds_xywh(x.x, y.y, x.width, y.height);
        }
    }
}

//---- scrolling ----

/// Increment of a scroll bar in a scroll pane, computed by the view (`JScrollPane.ScrollBar`).
pub fn scroll_pane_increment(sb: Component, direction: i32, block: bool) -> Option<i32> {
    let sp = sb.parent().filter(|p| p.kind() == Kind::ScrollPane)?;
    let vp = sp.viewport()?;
    let v = vp.child(0)?;
    let p = vp.view_position();
    let vr = Rectangle::new(p.x, p.y, vp.width(), vp.height());
    match scrollable(v) {
        Some(s) if block => Some(s.block_increment(v, vr, sb.orientation(), direction)),
        Some(s) => Some(s.unit_increment(v, vr, sb.orientation(), direction)),
        None if block && !sb.is_prop_set("blockIncrement") => Some(if sb.is_horizontal() { vr.width } else { vr.height }),
        None => None,
    }
}

/// Number of units scrolled for one wheel rotation.
const SCROLL_AMOUNT: i32 = 3;

/// Handles mouse wheel events (`BasicScrollPaneUI` and `FlatScrollPaneUI.mouseWheelMovedSmooth()`).
pub fn handle_wheel(sp: Component, e: &MouseWheelEvent, smooth: bool) -> bool {
    if !sp.prop_bool("wheelScrollingEnabled") {
        return false;
    }
    let Some(vp) = sp.viewport() else { return false };
    let shift = e.modifiers & crate::ui::event::modifiers::SHIFT != 0;
    let mut done = false;
    for (delta, horizontal) in [(e.delta_y, shift), (e.delta_x, true)] {
        if delta == 0.0 {
            continue;
        }
        let vis = |b: Option<Component>| b.filter(|b| b.is_visible());
        let sb = if horizontal { None } else { vis(sp.vertical_scroll_bar()) }.or_else(|| vis(sp.horizontal_scroll_bar()));
        let Some(sb) = sb else { continue };
        done = true;
        let dir = if delta < 0.0 { -1 } else { 1 };
        if smooth && delta != delta.trunc() {
            let mut unit = super::range::scroll_increment(sb, dir, false).abs();
            if let Some((v, s)) = vp.child(0).and_then(|v| scrollable(v).map(|s| (v, s))) {
                // use the smaller increment of the first two units, because the first
                // unit may be partly visible
                let mut vr = Rectangle::new(0, 0, vp.width(), vp.height());
                unit = s.unit_increment(v, vr, sb.orientation(), 1);
                if unit > 0 {
                    if sb.is_horizontal() {
                        vr.x += unit;
                        vr.width -= unit;
                    } else {
                        vr.y += unit;
                        vr.height -= unit;
                    }
                    let u2 = s.unit_increment(v, vr, sb.orientation(), 1);
                    if u2 > 0 {
                        unit = unit.min(u2);
                    }
                }
            }
            let wh = if sb.is_horizontal() { vp.width() } else { vp.height() };
            let inc = (unit * SCROLL_AMOUNT).min(wh);
            let mut d = (delta * inc as f64).round() as i32;
            if d == 0 {
                d = dir;
            }
            let r = sb.range();
            sb.set_value((r.value + d).min(r.max - r.extent).max(r.min));
        } else {
            let units = (delta.abs() * SCROLL_AMOUNT as f64).round().max(1.0) as i32;
            // do not scroll more than one block
            let limit = (delta.abs() <= 1.0).then(|| sb.value() + dir * super::range::scroll_increment(sb, dir, true).abs());
            for _ in 0..units {
                let old = sb.value();
                let r = sb.range();
                let mut n = old + dir * super::range::scroll_increment(sb, dir, false).abs();
                n = n.min(r.max - r.extent).max(r.min);
                if let Some(l) = limit {
                    n = if dir < 0 { n.max(l) } else { n.min(l) };
                }
                if n == old {
                    break;
                }
                sb.set_value(n);
            }
        }
    }
    done
}

/// Performs an action of `ScrollPane.ancestorInputMap`.
pub fn perform_action(sp: Component, action: &str) -> bool {
    let (v, h) = (sp.vertical_scroll_bar().filter(|b| b.is_visible()), sp.horizontal_scroll_bar().filter(|b| b.is_visible()));
    // Swing scrolls 10 pixels if the view does not implement `Scrollable`
    let scrollable = sp.view().is_some_and(|v| scrollable(v).is_some());
    let scroll = |sb: Option<Component>, dir: i32, block: bool| {
        if let Some(sb) = sb {
            if block || scrollable {
                super::range::scroll(sb, dir, block);
            } else {
                sb.set_value(sb.range().value + dir * 10);
            }
        }
    };
    let ltr = if sp.is_left_to_right() { 1 } else { -1 };
    match action {
        "scrollUp" => scroll(v, -1, true),
        "scrollDown" => scroll(v, 1, true),
        "scrollLeft" => scroll(h, -ltr, true),
        "scrollRight" => scroll(h, ltr, true),
        "unitScrollUp" => scroll(v, -1, false),
        "unitScrollDown" => scroll(v, 1, false),
        "unitScrollLeft" => scroll(h, -ltr, false),
        "unitScrollRight" => scroll(h, ltr, false),
        "scrollHome" | "scrollEnd" => {
            for sb in [v, h].into_iter().flatten() {
                let r = sb.range();
                sb.set_value(if action == "scrollHome" { r.min } else { r.max - r.extent });
            }
        }
        _ => return false,
    }
    true
}
