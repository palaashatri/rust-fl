//! Tabbed panes (port of `FlatTabbedPaneUI` and the used parts of `BasicTabbedPaneUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::arrow_button::{with_arrow, ArrowStyle, FlatArrowButtonUI};
use crate::swing::html::HtmlView;
use crate::defaults::ui_manager;
use crate::defaults::value::{UIColor, Value};
use crate::graphics::{FontMetrics, Graphics2D, Path2D, Shape};
use crate::icons::{disabled_icon, Icon};
use crate::laf::client_properties::*;
use crate::laf::input_maps;
use crate::swing::button::{layout_compound_label, LabelLayout, LabelSpec};
use crate::swing::constants::*;
use crate::swing::layout::BorderLayout;
use crate::swing::menu::PopupMenuEvent;
use crate::swing::{scroll, tabbed_pane::*};
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::{Event, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind, MouseWheelEvent};
use crate::ui::flat_ui_utils::{self as fuu, EAST, NORTH, SOUTH, WEST};
use crate::ui::styles::FlatTabbedPaneUIStyle;
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::timer::{self, Timer};
use crate::ui::{focus, install_colors_and_font, install_opaque, with_ui, ComponentUI};
use crate::util::animator::{self, Animator, CubicBezierEasing};
use crate::util::color::Color;
use crate::util::color_functions::java_round;
use crate::util::geom::{Dimension, Insets, Point, Rectangle};
use crate::util::ui_scale::{scale, scale_f, scale_insets, unscale};

const NEXT: i32 = 12;
const PREVIOUS: i32 = 13;

/// How the width of tabs is computed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WidthMode {
    Preferred,
    Equal,
    Compact,
    IconOnly,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rotation {
    None,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ScrollPolicy {
    Never,
    AsNeeded,
    AsNeededSingle,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Alignment {
    Leading,
    Trailing,
    Center,
    Fill,
}

fn parse_alignment(s: Option<&str>, default: Alignment) -> Alignment {
    match s {
        Some(TABBED_PANE_ALIGN_LEADING) => Alignment::Leading,
        Some(TABBED_PANE_ALIGN_TRAILING) => Alignment::Trailing,
        Some(TABBED_PANE_ALIGN_CENTER) => Alignment::Center,
        Some(TABBED_PANE_ALIGN_FILL) => Alignment::Fill,
        _ => default,
    }
}
/// Client property that is either a `SwingConstants` or a string.
fn alignment_value(v: &Value, default: Alignment) -> Option<Alignment> {
    Some(match v {
        Value::Int(LEADING) => Alignment::Leading,
        Value::Int(TRAILING) => Alignment::Trailing,
        Value::Int(CENTER) => Alignment::Center,
        Value::Int(FILL) => Alignment::Fill,
        _ => parse_alignment(Some(v.as_str()?), default),
    })
}
/// `FlatTabbedPaneUI.FILL`
const FILL: i32 = 100;

fn alignment_str(a: Alignment) -> &'static str {
    match a {
        Alignment::Leading => TABBED_PANE_ALIGN_LEADING,
        Alignment::Trailing => TABBED_PANE_ALIGN_TRAILING,
        Alignment::Center => TABBED_PANE_ALIGN_CENTER,
        Alignment::Fill => TABBED_PANE_ALIGN_FILL,
    }
}
fn parse_width_mode(s: Option<&str>) -> WidthMode {
    match s {
        Some(TABBED_PANE_TAB_WIDTH_MODE_EQUAL) => WidthMode::Equal,
        Some(TABBED_PANE_TAB_WIDTH_MODE_COMPACT) => WidthMode::Compact,
        Some(TABBED_PANE_TAB_WIDTH_MODE_ICON_ONLY) => WidthMode::IconOnly,
        _ => WidthMode::Preferred,
    }
}
fn parse_scroll_policy(s: Option<&str>) -> ScrollPolicy {
    match s {
        Some(TABBED_PANE_POLICY_NEVER) => ScrollPolicy::Never,
        Some(TABBED_PANE_POLICY_AS_NEEDED) => ScrollPolicy::AsNeeded,
        _ => ScrollPolicy::AsNeededSingle,
    }
}
fn parse_icon_placement(s: &str) -> i32 {
    match s {
        "trailing" => TRAILING,
        "top" => TOP,
        "bottom" => BOTTOM,
        _ => LEADING,
    }
}

/// `BasicTabbedPaneUI.rotateInsets()`
fn rotate_insets(i: Insets, placement: i32) -> Insets {
    match placement {
        LEFT => Insets::new(i.left, i.top, i.right, i.bottom),
        BOTTOM => Insets::new(i.bottom, i.left, i.top, i.right),
        RIGHT => Insets::new(i.left, i.bottom, i.right, i.top),
        _ => i,
    }
}
fn is_horizontal(placement: i32) -> bool {
    placement == TOP || placement == BOTTOM
}
fn contains_rect(a: &Rectangle, b: &Rectangle) -> bool {
    a.width > 0 && a.height > 0 && b.width > 0 && b.height > 0 && b.x >= a.x && b.y >= a.y && b.right() <= a.right() && b.bottom() <= a.bottom()
}

/// State of the mouse wheel scroller (`FlatWheelTabScroller`).
#[derive(Default)]
struct WheelState {
    last: Cell<Point>,
    in_viewport: Cell<bool>,
    scrolled: Cell<bool>,
    rollover_timer: Timer,
    exited_timer: Timer,
    animator: RefCell<Option<Animator>>,
    start: Cell<Option<Point>>,
    target: Cell<Option<Point>>,
}

/// Delegate for tabbed panes.
pub struct FlatTabbedPaneUI {
    pub s: FlatTabbedPaneUIStyle,
    tab_insets: Cell<Insets>,
    tab_area_insets: Cell<Insets>,
    /// unscaled
    text_icon_gap: Cell<i32>,
    foreground: Option<UIColor>,
    close_icon: RefCell<Option<Rc<dyn Icon>>>,
    close_icon_shared: Cell<bool>,

    rects: RefCell<Vec<Rectangle>>,
    runs: RefCell<Vec<usize>>,
    max_tab_width: Cell<i32>,
    max_tab_height: Cell<i32>,

    viewport: Cell<Option<Component>>,
    tab_panel: Cell<Option<Component>>,
    backward: Cell<Option<Component>>,
    forward: Cell<Option<Component>>,
    more: Cell<Option<Component>>,
    leading: Cell<Option<Component>>,
    trailing: Cell<Option<Component>>,
    close_button: Cell<Option<Component>>,

    leading_tab: Cell<usize>,
    backward_pref_size: Cell<Dimension>,
    block_rollover: Cell<bool>,
    /// tab with focus if `TabbedPane.selectionFollowsFocus` is `false` (and tab that was selected at that time)
    focus_tab: Cell<Option<(usize, usize)>>,
    rollover_tab: Cell<Option<usize>>,
    rollover_close: Cell<bool>,
    pressed_close: Cell<bool>,
    pressed_tab: Cell<Option<usize>>,
    more_popup_visible: Rc<Cell<bool>>,
    in_calculate_equal: Cell<bool>,
    in_layout: Cell<bool>,
    last_size: Cell<Dimension>,
    wheel: WheelState,
    auto_repeat: Rc<Timer>,
}

/// Paints the tabs in the viewport of a scroll layout (`ScrollableTabPanel`).
struct TabPanelUI(Component);

impl ComponentUI for TabPanelUI {
    fn paint(&self, g: &mut Graphics2D, _c: Component) {
        if self.0.is_alive() {
            with_ui::<FlatTabbedPaneUI, _>(self.0, |ui| ui.paint_tab_area(g, self.0));
        }
    }
    fn layout(&self, _c: Component) -> bool {
        if self.0.is_alive() {
            with_ui::<FlatTabbedPaneUI, _>(self.0, |ui| ui.layout_tab_components(self.0));
        }
        true
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Creates a container for a leading or trailing component (`ContainerUIResource`).
fn create_container(c: Component) -> Component {
    let p = Component::panel(BorderLayout::new(0, 0));
    p.add(c);
    p
}

/// Whether a location in the tab area is used to move the window (`TitleBarCaptionHitTest`);
/// `Some(false)` for locations on tabs.
pub fn is_title_bar_caption_at(c: Component, x: i32, y: i32) -> Option<bool> {
    c.tab_at(x, y).map(|_| false)
}
/// The button that shows hidden tabs, if tabs are scrollable.
pub fn more_tabs_button(c: Component) -> Option<Component> {
    with_ui::<FlatTabbedPaneUI, _>(c, |ui| ui.more.get()).flatten()
}

impl FlatTabbedPaneUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatTabbedPaneUI {
        let s = FlatTabbedPaneUIStyle::new();
        s.tabs_opaque.set(ui_manager::get_bool("TabbedPane.tabsOpaque"));
        s.rotate_tab_runs.set(fuu::ui_bool("TabbedPane.rotateTabRuns", true));
        FlatTabbedPaneUI {
            s,
            tab_insets: Cell::new(ui_manager::get_insets("TabbedPane.tabInsets").unwrap_or_default()),
            tab_area_insets: Cell::new(ui_manager::get_insets("TabbedPane.tabAreaInsets").unwrap_or_default()),
            text_icon_gap: Cell::new(ui_manager::get_int("TabbedPane.textIconGap")),
            foreground: ui_manager::get_ui_color("TabbedPane.foreground"),
            close_icon: RefCell::new(ui_manager::get_icon("TabbedPane.closeIcon")),
            close_icon_shared: Cell::new(true),
            rects: RefCell::default(),
            runs: RefCell::default(),
            max_tab_width: Cell::new(0),
            max_tab_height: Cell::new(0),
            viewport: Cell::new(None),
            tab_panel: Cell::new(None),
            backward: Cell::new(None),
            forward: Cell::new(None),
            more: Cell::new(None),
            leading: Cell::new(None),
            trailing: Cell::new(None),
            close_button: Cell::new(None),
            leading_tab: Cell::new(0),
            backward_pref_size: Cell::new(Dimension::default()),
            block_rollover: Cell::new(false),
            focus_tab: Cell::new(None),
            rollover_tab: Cell::new(None),
            rollover_close: Cell::new(false),
            pressed_close: Cell::new(false),
            pressed_tab: Cell::new(None),
            more_popup_visible: Rc::default(),
            in_calculate_equal: Cell::new(false),
            in_layout: Cell::new(false),
            last_size: Cell::new(Dimension::default()),
            wheel: WheelState::default(),
            auto_repeat: Rc::new(Timer::new()),
        }
    }

    //---- styles and client properties ----

    fn is_scroll(&self) -> bool {
        self.viewport.get().is_some()
    }
    fn bool_prop(c: Component, key: &str, default: bool) -> bool {
        fuu::client_property_boolean_strict(c, key).unwrap_or(default)
    }
    /// Client property of the content of a tab or of the tabbed pane.
    fn tab_property(c: Component, index: usize, key: &str) -> Value {
        if let Some(t) = c.tab_component(index) {
            let v = t.client_property(key);
            if !v.is_null() {
                return v;
            }
        }
        c.client_property(key)
    }
    fn tab_int(c: Component, index: usize, key: &str, default: i32) -> i32 {
        match Self::tab_property(c, index, key) {
            Value::Int(i) => i,
            _ => default,
        }
    }
    fn str_prop(c: Component, key: &str, default: &styling::Field<Option<String>>) -> Option<String> {
        c.client_property(key).as_str().map(str::to_string).or_else(|| default.get())
    }
    fn is_card(&self, c: Component) -> bool {
        Self::str_prop(c, TABBED_PANE_TAB_TYPE, &self.s.tab_type).as_deref() == Some(TABBED_PANE_TAB_TYPE_CARD)
    }
    fn tabs_popup_as_needed(&self, c: Component) -> bool {
        Self::str_prop(c, TABBED_PANE_TABS_POPUP_POLICY, &self.s.tabs_popup_policy).as_deref() != Some(TABBED_PANE_POLICY_NEVER)
    }
    fn scroll_buttons_policy(&self, c: Component) -> ScrollPolicy {
        parse_scroll_policy(Self::str_prop(c, TABBED_PANE_SCROLL_BUTTONS_POLICY, &self.s.scroll_buttons_policy).as_deref())
    }
    fn trailing_scroll_buttons(&self, c: Component) -> bool {
        Self::str_prop(c, TABBED_PANE_SCROLL_BUTTONS_PLACEMENT, &self.s.scroll_buttons_placement).as_deref() == Some(TABBED_PANE_PLACEMENT_TRAILING)
    }
    fn area_alignment(&self, c: Component) -> Alignment {
        alignment_value(&c.client_property(TABBED_PANE_TAB_AREA_ALIGNMENT), Alignment::Leading)
            .unwrap_or_else(|| parse_alignment(self.s.tab_area_alignment.get().as_deref(), Alignment::Leading))
    }
    fn tab_alignment(&self, c: Component, index: usize) -> Alignment {
        alignment_value(&Self::tab_property(c, index, TABBED_PANE_TAB_ALIGNMENT), Alignment::Center)
            .unwrap_or_else(|| parse_alignment(self.s.tab_alignment.get().as_deref(), Alignment::Center))
    }
    fn width_mode(&self, c: Component) -> WidthMode {
        parse_width_mode(Self::str_prop(c, TABBED_PANE_TAB_WIDTH_MODE, &self.s.tab_width_mode).as_deref())
    }
    /// `getRealTabRotation()`
    fn rotation(&self, c: Component) -> Rotation {
        let auto = |p: i32| match p {
            LEFT => Rotation::Left,
            RIGHT => Rotation::Right,
            _ => Rotation::None,
        };
        if let Value::Int(i) = c.client_property(TABBED_PANE_TAB_ROTATION) {
            return if i == -1 { auto(c.tab_placement()) } else { auto(i) };
        }
        match Self::str_prop(c, TABBED_PANE_TAB_ROTATION, &self.s.tab_rotation).as_deref() {
            Some(TABBED_PANE_TAB_ROTATION_AUTO) => auto(c.tab_placement()),
            Some(TABBED_PANE_TAB_ROTATION_LEFT) => Rotation::Left,
            Some(TABBED_PANE_TAB_ROTATION_RIGHT) => Rotation::Right,
            _ => Rotation::None,
        }
    }
    fn is_horizontal_or_rotated(&self, c: Component) -> bool {
        is_horizontal(c.tab_placement()) == (self.rotation(c) == Rotation::None)
    }
    fn icon_placement(&self, c: Component) -> i32 {
        match c.client_property(TABBED_PANE_TAB_ICON_PLACEMENT) {
            Value::Int(i) => i,
            _ => self.s.tab_icon_placement.get(),
        }
    }
    /// Whether the tab area is hidden, because there is only one tab.
    fn hide_tab_area(&self, c: Component) -> bool {
        c.tab_count() == 1
            && self.leading.get().is_none()
            && self.trailing.get().is_none()
            && Self::bool_prop(c, TABBED_PANE_HIDE_TAB_AREA_WITH_ONE_TAB, self.s.hide_tab_area_with_one_tab.get())
    }
    fn is_closable(&self, c: Component, index: usize) -> bool {
        Self::tab_property(c, index, TABBED_PANE_TAB_CLOSABLE).as_bool().unwrap_or(self.s.tab_closable.get())
    }
    fn close_icon_size(&self) -> Dimension {
        self.close_icon.borrow().as_ref().map(|i| Dimension::new(i.icon_width(), i.icon_height())).unwrap_or_default()
    }
    fn tab_icon(c: Component, index: usize) -> Option<Rc<dyn Icon>> {
        let t = c.tab(index)?;
        if !c.is_enabled() || !t.enabled {
            t.disabled_icon.or_else(|| t.icon.and_then(|i| disabled_icon(c, i)))
        } else {
            t.icon
        }
    }
    /// Size of the component rendering a tab.
    fn tab_component_size(c: Component, index: usize) -> Option<Dimension> {
        c.with_tab(index, |t| t.tab_component).flatten().map(|t| t.preferred_size())
    }

    //---- insets ----

    fn tab_insets(&self, c: Component, index: usize) -> Insets {
        scale_insets(Self::tab_property(c, index, TABBED_PANE_TAB_INSETS).as_insets().unwrap_or(self.tab_insets.get()))
    }
    fn tab_insets_rotated(&self, c: Component, index: usize, rotation: Rotation) -> Insets {
        let i = self.tab_insets(c, index);
        match rotation {
            Rotation::Left => Insets::new(i.right, i.top, i.left, i.bottom),
            Rotation::Right => Insets::new(i.left, i.bottom, i.right, i.top),
            Rotation::None => i,
        }
    }
    fn real_tab_area_insets(&self, c: Component) -> Insets {
        let i = c.client_property(TABBED_PANE_TAB_AREA_INSETS).as_insets().unwrap_or(self.tab_area_insets.get());
        scale_insets(rotate_insets(i, c.tab_placement()))
    }
    fn tab_area_insets(&self, c: Component) -> Insets {
        let mut i = self.real_tab_area_insets(c);
        // increase insets for wrap layout if using leading/trailing components
        if !self.is_scroll() {
            if is_horizontal(c.tab_placement()) {
                i.left += self.leading_size().width;
                i.right += self.trailing_size().width;
            } else {
                i.top += self.leading_size().height;
                i.bottom += self.trailing_size().height;
            }
        }
        i
    }
    fn content_border_insets(&self, c: Component) -> Insets {
        let sh = scale(self.s.content_separator_height.get());
        if sh == 0 || self.hide_tab_area(c) || !Self::bool_prop(c, TABBED_PANE_SHOW_CONTENT_SEPARATOR, self.s.show_content_separator.get()) {
            return Insets::default();
        }
        let full = Self::bool_prop(c, TABBED_PANE_HAS_FULL_BORDER, self.s.has_full_border.get());
        rotate_insets(if full { Insets::new(sh, sh, sh, sh) } else { Insets::new(sh, 0, 0, 0) }, c.tab_placement())
    }
    fn leading_size(&self) -> Dimension {
        self.leading.get().map(|c| c.preferred_size()).unwrap_or_default()
    }
    fn trailing_size(&self) -> Dimension {
        self.trailing.get().map(|c| c.preferred_size()).unwrap_or_default()
    }

    //---- size of tabs ----

    fn tab_width(&self, c: Component, index: usize, fm: &FontMetrics) -> i32 {
        if self.rotation(c) == Rotation::None {
            self.tab_width_impl(c, index, fm, false)
        } else {
            self.tab_height_impl(c, index, fm, true)
        }
    }
    fn tab_height(&self, c: Component, index: usize, fm: &FontMetrics) -> i32 {
        if self.rotation(c) == Rotation::None {
            self.tab_height_impl(c, index, fm, false)
        } else {
            self.tab_width_impl(c, index, fm, true)
        }
    }

    fn tab_width_impl(&self, c: Component, index: usize, fm: &FontMetrics, rotated: bool) -> i32 {
        let mode = self.width_mode(c);
        if mode == WidthMode::Equal && self.is_horizontal_or_rotated(c) && !self.in_calculate_equal.get() {
            self.in_calculate_equal.set(true);
            let w = if is_horizontal(c.tab_placement()) { self.calc_max_tab_width(c, fm) } else { self.calc_max_tab_height(c, fm) };
            self.in_calculate_equal.set(false);
            return w;
        }

        let insets = self.tab_insets(c, index);
        let comp = Self::tab_component_size(c, index);
        let icon = if comp.is_none() { Self::tab_icon(c, index) } else { None };
        let title_width = || title_size(c, index, fm).width;
        let icon_only = mode == WidthMode::IconOnly || (mode == WidthMode::Compact && Some(index) != c.selected_tab() && self.is_horizontal_or_rotated(c));
        let mut w = insets.left + insets.right;
        match (&icon, comp) {
            (Some(icon), _) if icon_only => w += icon.icon_width(),
            (Some(icon), _) => {
                w += match self.icon_placement(c) {
                    TOP | BOTTOM => title_width().max(icon.icon_width()),
                    _ => icon.icon_width() + scale(self.text_icon_gap.get()) + title_width(),
                }
            }
            (None, Some(s)) => w += if rotated { s.height } else { s.width },
            (None, None) => w += title_width(),
        }

        // make tab wider if closable
        if self.is_closable(c, index) {
            w += self.close_icon_size().width;
        }

        // apply minimum and maximum tab width
        let min = Self::tab_int(c, index, TABBED_PANE_MINIMUM_TAB_WIDTH, self.s.minimum_tab_width.get());
        let max = Self::tab_int(c, index, TABBED_PANE_MAXIMUM_TAB_WIDTH, self.s.maximum_tab_width.get());
        if min > 0 {
            w = w.max(scale(min));
        }
        if max > 0 && comp.is_none() {
            w = w.min(scale(max));
        }
        w
    }

    fn tab_height_impl(&self, c: Component, index: usize, fm: &FontMetrics, rotated: bool) -> i32 {
        let insets = self.tab_insets(c, index);
        let comp = Self::tab_component_size(c, index);
        let icon = if comp.is_none() { Self::tab_icon(c, index) } else { None };
        let mut h = insets.top + insets.bottom;
        match (&icon, comp) {
            (Some(icon), _) if matches!(self.icon_placement(c), TOP | BOTTOM) => {
                h += icon.icon_height();
                if c.with_tab(index, |t| t.title.is_some()) == Some(true) {
                    h += title_size(c, index, fm).height + scale(self.text_icon_gap.get());
                }
            }
            (None, Some(s)) => h += if rotated { s.width } else { s.height },
            (icon, _) => h += title_size(c, index, fm).height.max(icon.as_ref().map(|i| i.icon_height()).unwrap_or(0)),
        }
        h.max(scale(c.client_property_int(TABBED_PANE_TAB_HEIGHT, self.s.tab_height.get())))
    }

    fn calc_max_tab_width(&self, c: Component, fm: &FontMetrics) -> i32 {
        if self.hide_tab_area(c) {
            return 0;
        }
        (0..c.tab_count()).map(|i| self.tab_width(c, i, fm)).max().unwrap_or(0)
    }
    fn calc_max_tab_height(&self, c: Component, fm: &FontMetrics) -> i32 {
        if self.hide_tab_area(c) {
            return 0;
        }
        (0..c.tab_count()).map(|i| self.tab_height(c, i, fm)).max().unwrap_or(0)
    }
    fn calc_tab_area_height(&self, c: Component, runs: usize, max_tab_height: i32) -> i32 {
        if self.hide_tab_area(c) || runs == 0 {
            return 0;
        }
        let i = self.tab_area_insets(c);
        let overlay = ui_manager::get_int("TabbedPane.tabRunOverlay");
        runs as i32 * (max_tab_height - overlay) + overlay + i.top + i.bottom
    }
    fn calc_tab_area_width(&self, c: Component, runs: usize, max_tab_width: i32) -> i32 {
        if self.hide_tab_area(c) || runs == 0 {
            return 0;
        }
        let i = self.tab_area_insets(c);
        let overlay = ui_manager::get_int("TabbedPane.tabRunOverlay");
        runs as i32 * (max_tab_width - overlay) + overlay + i.left + i.right
    }

    //---- tab runs ----

    fn run_count(&self) -> usize {
        self.runs.borrow().len()
    }
    fn last_tab_in_run(&self, run: usize) -> usize {
        let runs = self.runs.borrow();
        let next = runs[(run + 1) % runs.len()];
        if next == 0 {
            self.rects.borrow().len() - 1
        } else {
            next - 1
        }
    }
    fn run_for_tab(&self, index: usize) -> usize {
        (0..self.run_count()).find(|r| (self.runs.borrow()[*r]..=self.last_tab_in_run(*r)).contains(&index)).unwrap_or(0)
    }
    fn next_run(&self, run: usize) -> usize {
        (run + 1) % self.run_count()
    }

    /// `TabbedPaneLayout.calculateTabRects()`
    fn calculate_rects_wrap(&self, c: Component, fm: &FontMetrics) {
        let (size, insets, area) = (c.size(), c.insets(), self.tab_area_insets(c));
        let placement = c.tab_placement();
        let vertical = !is_horizontal(placement);
        let count = c.tab_count();
        let overlay = ui_manager::get_int("TabbedPane.tabRunOverlay");
        // calculate bounds within which a tab run must fit
        if vertical {
            self.max_tab_width.set(self.calc_max_tab_width(c, fm));
        } else {
            self.max_tab_height.set(self.calc_max_tab_height(c, fm));
        }
        let mut x = insets.left + area.left;
        let mut y = insets.top + area.top;
        if placement == RIGHT {
            x = size.width - insets.right - area.right - self.max_tab_width.get();
        } else if placement == BOTTOM {
            y = size.height - insets.bottom - area.bottom - self.max_tab_height.get();
        }
        let return_at = if vertical { size.height - (insets.bottom + area.bottom) } else { size.width - (insets.right + area.right) };

        self.runs.borrow_mut().clear();
        *self.rects.borrow_mut() = vec![Rectangle::default(); count];
        if count == 0 {
            return;
        }

        // run through tabs and partition them into runs
        {
            let mut rects = self.rects.borrow_mut();
            let mut runs = self.runs.borrow_mut();
            runs.push(0);
            let (mut mw, mut mh) = (0, 0);
            for i in 0..count {
                let prev = i.checked_sub(1).map(|p| rects[p]);
                let mut r = Rectangle::new(x, y, 0, 0);
                if vertical {
                    r.width = self.max_tab_width.get();
                    r.height = self.tab_height(c, i, fm);
                    mh = mh.max(r.height);
                    r.y = prev.map(|p| p.bottom()).unwrap_or(y);
                    // never move a tab to the next run if it is the first one
                    if r.y != y && r.bottom() > return_at {
                        runs.push(i);
                        r.y = y;
                    }
                } else {
                    r.width = self.tab_width(c, i, fm);
                    r.height = self.max_tab_height.get();
                    mw = mw.max(r.width);
                    r.x = prev.map(|p| p.right()).unwrap_or(x);
                    if r.x != x && r.right() > return_at {
                        runs.push(i);
                        r.x = x;
                    }
                }
                rects[i] = r;
            }
            if vertical {
                self.max_tab_height.set(mh);
            } else {
                self.max_tab_width.set(mw);
            }
        }

        let run_count = self.run_count();
        if run_count > 1 {
            // re-distribute tabs in case last run has leftover space
            self.normalize_runs(if vertical { y } else { x }, return_at, vertical);
            // rotate run array so that selected run is first
            if self.s.rotate_tab_runs.get() {
                let sel = c.selected_tab().map(|s| self.run_for_tab(s)).unwrap_or(0);
                self.runs.borrow_mut().rotate_left(sel);
            }
        }

        // step through runs from back to front to calculate
        // tab locations and to pad runs
        for i in (0..run_count).rev() {
            let (start, end) = (self.runs.borrow()[i], self.last_tab_in_run(i));
            let mut rects = self.rects.borrow_mut();
            for r in &mut rects[start..=end] {
                if vertical {
                    r.x = x;
                } else {
                    r.y = y;
                }
            }
            if run_count > 1 {
                pad_run(&mut rects[start..=end], return_at, vertical);
            }
            let (dx, dy) = (self.max_tab_width.get() - overlay, self.max_tab_height.get() - overlay);
            match placement {
                LEFT => x += dx,
                RIGHT => x -= dx,
                BOTTOM => y -= dy,
                _ => y += dy,
            }
        }

        // if right to left and tab placement on the top or the bottom, flip x positions
        if !c.is_left_to_right() && !vertical {
            let m = size.width - (insets.right + area.right);
            for r in self.rects.borrow_mut().iter_mut() {
                r.x = m - r.x - r.width;
            }
        }
    }

    /// `TabbedPaneLayout.normalizeTabRuns()`: moves tabs to the last run if it has a lot of extra space.
    fn normalize_runs(&self, start: i32, max: i32, vertical: bool) {
        let count = self.run_count();
        let mut run = count - 1;
        let mut weight = 1.25;
        let mut adjust = true;
        while adjust {
            let last = self.last_tab_in_run(run);
            let prev_last = self.last_tab_in_run(run - 1);
            let mut rects = self.rects.borrow_mut();
            let (end, len) = if vertical {
                (rects[last].bottom(), (self.max_tab_height.get() as f64 * weight * 2.0) as i32)
            } else {
                (rects[last].right(), (self.max_tab_width.get() as f64 * weight) as i32)
            };
            // check if the run has enough extra space to fit the last tab from the previous row
            if max - end > len {
                // insert tab from previous row and shift rest over
                self.runs.borrow_mut()[run] = prev_last;
                if vertical {
                    rects[prev_last].y = start;
                } else {
                    rects[prev_last].x = start;
                }
                for i in prev_last + 1..=last {
                    if vertical {
                        rects[i].y = rects[i - 1].bottom();
                    } else {
                        rects[i].x = rects[i - 1].right();
                    }
                }
            } else if run == count - 1 {
                adjust = false;
            }
            if run > 1 {
                run -= 1;
            } else {
                // check last run again, but require a higher ratio
                run = count - 1;
                weight += 0.25;
            }
        }
    }

    /// `TabbedPaneScrollLayout.calculateTabRects()`
    fn calculate_rects_scroll(&self, c: Component, fm: &FontMetrics) {
        let (size, insets, area) = (c.size(), c.insets(), self.tab_area_insets(c));
        let vertical = !is_horizontal(c.tab_placement());
        let count = c.tab_count();
        if vertical {
            self.max_tab_width.set(self.calc_max_tab_width(c, fm));
        } else {
            self.max_tab_height.set(self.calc_max_tab_height(c, fm));
        }
        let mut rects = Vec::with_capacity(count);
        let (mut x, mut y) = (area.left, area.top);
        let mut max = 0;
        for i in 0..count {
            let r = if vertical {
                let r = Rectangle::new(x, y, self.max_tab_width.get(), self.tab_height(c, i, fm));
                y += r.height;
                max = max.max(r.height);
                r
            } else {
                let r = Rectangle::new(x, y, self.tab_width(c, i, fm), self.max_tab_height.get());
                x += r.width;
                max = max.max(r.width);
                r
            };
            rects.push(r);
        }
        let total = match rects.last() {
            None => Dimension::default(),
            Some(_) if vertical => Dimension::new(self.max_tab_width.get(), y),
            Some(_) => Dimension::new(x, self.max_tab_height.get()),
        };
        if count > 0 {
            if vertical {
                self.max_tab_height.set(max);
            } else {
                self.max_tab_width.set(max);
            }
        }
        if !c.is_left_to_right() && !vertical {
            let m = size.width - (insets.right + area.right);
            for r in &mut rects {
                r.x = m - r.x - r.width;
            }
        }
        *self.rects.borrow_mut() = rects;
        *self.runs.borrow_mut() = if count > 0 { vec![0] } else { vec![] };
        if let Some(p) = self.tab_panel.get() {
            // not requesting another layout because this is invoked while doing layout or painting
            p.with_mut(|d| {
                d.preferred_size = Some(total);
                d.valid = false;
            });
        }
    }

    fn shift_tabs(&self, dx: i32, dy: i32) {
        for r in self.rects.borrow_mut().iter_mut() {
            r.x += dx;
            r.y += dy;
        }
    }
    fn stretch_tabs_width(&self, sw: i32, ltr: bool) {
        let mut rects = self.rects.borrow_mut();
        let n = rects.len();
        let rsw = sw / n as i32;
        let mut x = rects[0].x - if ltr { 0 } else { rsw };
        for i in 0..n {
            rects[i].x = x;
            rects[i].width += rsw;
            if ltr {
                x += rects[i].width;
            } else if i + 1 < n {
                x = rects[i].x - rects[i + 1].width - rsw;
            }
        }
        // fix width of last tab
        let diff = sw - rsw * n as i32;
        rects[n - 1].width += diff;
        if !ltr {
            rects[n - 1].x -= diff;
        }
    }
    fn stretch_tabs_height(&self, sh: i32) {
        let mut rects = self.rects.borrow_mut();
        let n = rects.len();
        let rsh = sh / n as i32;
        let mut y = rects[0].y;
        for r in rects.iter_mut() {
            r.y = y;
            r.height += rsh;
            y += r.height;
        }
        rects[n - 1].height += sh - rsh * n as i32;
    }
    fn total_width(&self, ltr: bool) -> i32 {
        let r = self.rects.borrow();
        match (r.first(), r.last()) {
            (Some(f), Some(l)) if ltr => l.right() - f.x,
            (Some(f), Some(l)) => f.right() - l.x,
            _ => 0,
        }
    }
    fn total_height(&self) -> i32 {
        let r = self.rects.borrow();
        r.last().map(|l| l.bottom() - r[0].y).unwrap_or(0)
    }

    fn tab_bounds(&self, index: usize) -> Option<Rectangle> {
        let mut r = *self.rects.borrow().get(index)?;
        if let Some(vp) = self.viewport.get() {
            let p = vp.view_position();
            r.x += vp.x() - p.x;
            r.y += vp.y() - p.y;
        }
        Some(r)
    }
    fn tab_at(&self, mut x: i32, mut y: i32) -> Option<usize> {
        if let Some(vp) = self.viewport.get() {
            if !vp.bounds().contains(x, y) {
                return None;
            }
            let p = vp.view_position();
            x += p.x - vp.x();
            y += p.y - vp.y();
        }
        self.rects.borrow().iter().position(|r| r.contains(x, y))
    }

    //---- layout ----

    /// Size without content (`calculateTabAreaSize()`).
    fn tab_area_size(&self, c: Component) -> Dimension {
        let fm = c.font_metrics();
        let horizontal = is_horizontal(c.tab_placement());
        let (mut w, mut h) = (0, 0);
        for i in 0..c.tab_count() {
            let (tw, th) = (self.tab_width(c, i, &fm), self.tab_height(c, i, &fm));
            if horizontal {
                w += tw;
                h = h.max(th);
            } else {
                w = w.max(tw);
                h += th;
            }
        }
        if horizontal {
            h += scale(self.s.content_separator_height.get());
        } else {
            w += scale(self.s.content_separator_height.get());
        }
        let (i, a) = (c.insets(), self.tab_area_insets(c));
        let mut d = Dimension::new(w + i.left + i.right + a.left + a.right, h + i.top + i.bottom + a.top + a.bottom);
        // limit width in scroll layout to 100
        if self.is_scroll() {
            if horizontal {
                d.width = d.width.min(scale(100));
            } else {
                d.height = d.height.min(scale(100));
            }
        }
        d
    }

    fn calculate_size(&self, c: Component, minimum: bool) -> Dimension {
        let count = c.tab_count();
        let contents: Vec<Component> = (0..count).filter_map(|i| c.tab_component(i)).collect();
        if count > 0 && contents.iter().all(|c| c.preferred_size() == Dimension::default()) {
            return self.tab_area_size(c);
        }
        let (mut w, mut h) = (0, 0);
        for ch in &contents {
            let s = if minimum { ch.minimum_size() } else { ch.preferred_size() };
            w = w.max(s.width);
            h = h.max(s.height);
        }
        let fm = c.font_metrics();
        let a = self.tab_area_insets(c);
        let (mw, mh) = (self.calc_max_tab_width(c, &fm), self.calc_max_tab_height(c, &fm));
        // number of runs, based on the minimum size required to display largest child
        let runs = |avail: i32, size: &dyn Fn(usize) -> i32| {
            let (mut n, mut p) = (1, 0);
            for i in 0..count {
                let s = size(i);
                if p != 0 && p + s > avail {
                    n += 1;
                    p = 0;
                }
                p += s;
            }
            n
        };
        if is_horizontal(c.tab_placement()) {
            w = w.max(mw);
            if self.is_scroll() {
                h += mh;
            } else if count > 0 {
                h += self.calc_tab_area_height(c, runs(w - a.left - a.right, &|i| self.tab_width(c, i, &fm)), mh);
            }
        } else {
            h = h.max(mh);
            if self.is_scroll() {
                w += mw;
            } else if count > 0 {
                w += self.calc_tab_area_width(c, runs(h - a.top - a.bottom, &|i| self.tab_height(c, i, &fm)), mw);
            }
        }
        let (i, ci) = (c.insets(), self.content_border_insets(c));
        Dimension::new(w + i.left + i.right + ci.left + ci.right, h + i.top + i.bottom + ci.top + ci.bottom)
    }

    fn ensure_layout(&self, c: Component) {
        if !c.is_valid() || self.rects.borrow().len() != c.tab_count() {
            self.do_layout(c);
        }
    }

    fn do_layout(&self, c: Component) {
        if self.in_layout.replace(true) {
            return;
        }
        self.set_rollover_tab(c, None);
        let fm = c.font_metrics();
        if self.is_scroll() {
            self.calculate_rects_scroll(c, &fm);
        } else {
            self.calculate_rects_wrap(c, &fm);
        }
        let sel = c.selected_component();
        for i in 0..c.tab_count() {
            if let Some(ch) = c.tab_component(i) {
                ch.set_visible(Some(ch) == sel);
            }
        }
        if self.is_scroll() {
            self.layout_scroll(c);
        } else {
            self.layout_wrap(c);
        }
        self.in_layout.set(false);
        self.update_scroll_buttons(c);
    }

    fn layout_wrap(&self, c: Component) {
        let insets = self.real_tab_area_insets(c);
        let ltr = c.is_left_to_right();
        let tr = self.tab_area_bounds(c, insets);
        let align = (self.run_count() == 1).then(|| self.area_alignment(c));
        if is_horizontal(c.tab_placement()) {
            if !ltr {
                self.shift_tabs(c.insets().left + insets.right + self.trailing_size().width, 0);
            }
            self.layout_left_right(tr, insets, align, true, ltr);
        } else {
            self.layout_top_bottom(tr, insets, align, true);
        }
        self.layout_contents(c);
        self.layout_tab_components(c);
    }

    fn layout_contents(&self, c: Component) {
        let r = self.content_bounds(c);
        for i in 0..c.tab_count() {
            if let Some(ch) = c.tab_component(i) {
                ch.set_bounds(r);
            }
        }
    }

    fn layout_tab_components(&self, c: Component) {
        for i in 0..c.tab_count() {
            let Some(tc) = c.with_tab(i, |t| t.tab_component).flatten() else { continue };
            let Some(mut r) = self.rects.borrow().get(i).copied() else { continue };
            if !self.is_scroll() {
                r = self.tab_bounds(i).unwrap_or(r);
            }
            r = fuu::subtract_insets(r, self.tab_insets(c, i));
            let p = tc.preferred_size();
            let (dx, dy) = self.label_shift(c, i);
            tc.set_bounds_xywh(r.x + (r.width - p.width) / 2 + dx, r.y + (r.height - p.height) / 2 + dy, p.width, p.height);
        }
    }
    /// Shifts tab components to make space for the close button.
    fn label_shift(&self, c: Component, index: usize) -> (i32, i32) {
        if !self.is_closable(c, index) {
            return (0, 0);
        }
        let s = self.close_icon_size();
        let ltr = c.is_left_to_right();
        if self.rotation(c) == Rotation::None {
            (if ltr { -(s.width / 2) } else { s.width / 2 }, 0)
        } else {
            (0, if ltr { s.height / 2 } else { -(s.height / 2) })
        }
    }

    fn content_bounds(&self, c: Component) -> Rectangle {
        let placement = c.tab_placement();
        let (i, ci) = (c.insets(), self.content_border_insets(c));
        let (mut aw, mut ah) = (0, 0);
        if is_horizontal(placement) {
            ah = self.calc_tab_area_height(c, self.run_count(), self.max_tab_height.get());
        } else {
            aw = self.calc_tab_area_width(c, self.run_count(), self.max_tab_width.get());
        }
        Rectangle::new(
            i.left + ci.left + if placement == LEFT { aw } else { 0 },
            i.top + ci.top + if placement == TOP { ah } else { 0 },
            c.width() - i.left - i.right - ci.left - ci.right - aw,
            c.height() - i.top - i.bottom - ci.top - ci.bottom - ah,
        )
    }

    fn tab_area_bounds(&self, c: Component, area: Insets) -> Rectangle {
        let placement = c.tab_placement();
        let i = c.insets();
        if is_horizontal(placement) {
            let h = if self.max_tab_height.get() > 0 {
                self.max_tab_height.get()
            } else {
                self.leading_size()
                    .height
                    .max(self.trailing_size().height)
                    .max(scale(c.client_property_int(TABBED_PANE_TAB_HEIGHT, self.s.tab_height.get())))
            };
            let y = if placement == TOP { i.top + area.top } else { c.height() - i.bottom - area.bottom - h };
            Rectangle::new(i.left, y, c.width() - i.left - i.right, h)
        } else {
            let w = if self.max_tab_width.get() > 0 { self.max_tab_width.get() } else { self.leading_size().width.max(self.trailing_size().width) };
            let x = if placement == LEFT { i.left + area.left } else { c.width() - i.right - area.right - w };
            Rectangle::new(x, i.top, w, c.height() - i.top - i.bottom)
        }
    }

    fn layout_left_right(&self, tr: Rectangle, area: Insets, align: Option<Alignment>, shift: bool, ltr: bool) -> Rectangle {
        let mut leading = self.leading_size().width;
        let mut trailing = self.trailing_size().width;
        // apply tab area alignment
        if self.rects.borrow().is_empty() {
            trailing = tr.width - leading;
        } else if let Some(align) = align {
            let avail = tr.width - leading - trailing - area.left - area.right;
            let diff = avail - self.total_width(ltr);
            let dir = if ltr { 1 } else { -1 };
            match align {
                Alignment::Leading => trailing += diff,
                Alignment::Trailing => {
                    if shift {
                        self.shift_tabs(dir * diff, 0);
                    }
                    leading += diff;
                }
                Alignment::Center => {
                    if shift {
                        self.shift_tabs(dir * diff / 2, 0);
                    }
                    leading += diff / 2;
                    trailing += diff - diff / 2;
                }
                Alignment::Fill => self.stretch_tabs_width(diff, ltr),
            }
        }
        let ((lc, lw), (rc, rw)) = {
            let l = (self.leading.get(), leading);
            let t = (self.trailing.get(), trailing);
            if ltr {
                (l, t)
            } else {
                (t, l)
            }
        };
        if let Some(c) = lc {
            c.set_bounds_xywh(tr.x, tr.y, lw, tr.height);
        }
        if let Some(c) = rc {
            c.set_bounds_xywh(tr.x + tr.width - rw, tr.y, rw, tr.height);
        }
        Rectangle::new(tr.x + lw, tr.y, tr.width - lw - rw, tr.height)
    }

    fn layout_top_bottom(&self, tr: Rectangle, area: Insets, align: Option<Alignment>, shift: bool) -> Rectangle {
        let mut top = self.leading_size().height;
        let mut bot = self.trailing_size().height;
        if self.rects.borrow().is_empty() {
            bot = tr.height - top;
        } else if let Some(align) = align {
            let avail = tr.height - top - bot - area.top - area.bottom;
            let diff = avail - self.total_height();
            match align {
                Alignment::Leading => bot += diff,
                Alignment::Trailing => {
                    if shift {
                        self.shift_tabs(0, diff);
                    }
                    top += diff;
                }
                Alignment::Center => {
                    if shift {
                        self.shift_tabs(0, diff / 2);
                    }
                    top += diff / 2;
                    bot += diff - diff / 2;
                }
                Alignment::Fill => self.stretch_tabs_height(diff),
            }
        }
        if let Some(c) = self.leading.get() {
            c.set_bounds_xywh(tr.x, tr.y, tr.width, top);
        }
        if let Some(c) = self.trailing.get() {
            c.set_bounds_xywh(tr.x, tr.y + tr.height - bot, tr.width, bot);
        }
        Rectangle::new(tr.x, tr.y + top, tr.width, tr.height - top - bot)
    }

    /// `FlatTabbedPaneScrollLayout.layoutContainerImpl()`
    fn layout_scroll(&self, c: Component) {
        self.layout_contents(c);
        let (Some(vp), Some(panel), Some(more), Some(backward), Some(forward)) =
            (self.viewport.get(), self.tab_panel.get(), self.more.get(), self.backward.get(), self.forward.get())
        else {
            return;
        };
        let horizontal = is_horizontal(c.tab_placement());
        let policy = self.scroll_buttons_policy(c);
        let trailing_buttons = self.trailing_scroll_buttons(c);
        let mut use_more = self.tabs_popup_as_needed(c);
        let mut use_buttons = policy != ScrollPolicy::Never;
        let hide_disabled = policy == ScrollPolicy::AsNeededSingle && !trailing_buttons;
        let ltr = c.is_left_to_right();
        // for right-to-left always use "more tabs" button for horizontal scrolling
        // because methods scrollForward() and scrollBackward() do not work for right-to-left
        if !ltr && horizontal {
            use_more = true;
            use_buttons = false;
        }

        let area = self.real_tab_area_insets(c);
        // tab rectangles are relative to the view
        if area.left != 0 || area.top != 0 {
            self.shift_tabs(-area.left, -area.top);
            let s = panel.preferred_size();
            panel.set_preferred_size(Some(Dimension::new(
                s.width - if horizontal { area.left } else { 0 },
                s.height - if horizontal { 0 } else { area.top },
            )));
        }

        // view uses the location along the tabs
        let along = |d: Dimension| if horizontal { d.width } else { d.height };
        let pos = || if horizontal { vp.view_position().x } else { vp.view_position().y };
        // reset scroll position if it is smaller than the button, because the button is hidden at start
        if use_buttons && hide_disabled && pos() <= along(backward.preferred_size()) && pos() != 0 {
            vp.set_view_position(Point::new(0, 0));
        }
        let tr = self.tab_area_bounds(c, area);
        let total = if horizontal { self.total_width(ltr) } else { self.total_height() };
        let avail = along(Dimension::new(tr.width, tr.height))
            - along(self.leading_size())
            - along(self.trailing_size())
            - if horizontal { area.left + area.right } else { area.top + area.bottom };
        let align = (total < avail).then(|| self.area_alignment(c));
        let tr2 = if horizontal { self.layout_left_right(tr, area, align, false, ltr) } else { self.layout_top_bottom(tr, area, align, false) };

        let (mut more_visible, mut backward_visible, mut forward_visible) = (false, false, false);
        let has_tabs = !self.rects.borrow().is_empty();
        if has_tabs {
            // position and length along the tabs
            let (mut p, mut len) = if horizontal {
                (tr2.x + if ltr { area.left } else { area.right }, tr2.width - area.left - area.right)
            } else {
                (tr2.y + area.top, tr2.height - area.top - area.bottom)
            };
            let bounds = |p: i32, len: i32| if horizontal { Rectangle::new(p, tr2.y, len, tr2.height) } else { Rectangle::new(tr2.x, p, tr2.width, len) };
            if len < total {
                // need scrolling
                if use_more {
                    let s = along(more.preferred_size());
                    let at_end = ltr || !horizontal;
                    more.set_bounds(bounds(if at_end { p + len - s } else { p }, s));
                    p += if at_end { 0 } else { s };
                    len -= s;
                    more_visible = true;
                }
                if use_buttons {
                    let view = along(panel.preferred_size());
                    // the tabs area is scrolled, or there are hidden tabs
                    if !hide_disabled || view - pos() > len {
                        let s = along(forward.preferred_size());
                        forward.set_bounds(bounds(p + len - s, s));
                        len -= s;
                        forward_visible = true;
                    }
                    if !hide_disabled || pos() > 0 {
                        let s = along(backward.preferred_size());
                        if trailing_buttons {
                            // show whole backward button at trailing side
                            backward.set_bounds(bounds(p + len - s, s));
                        } else {
                            backward.set_bounds(bounds(p, s));
                            p += s;
                        }
                        len -= s;
                        backward_visible = true;
                    }
                }
            }
            vp.set_bounds(bounds(p, len));
            scroll::layout_viewport(vp);
            if horizontal && !ltr {
                // layout viewport so that we can get the updated width of the view
                let r = self.rects.borrow()[0].right();
                self.shift_tabs(panel.width() - r, 0);
            }
        }
        vp.set_visible(has_tabs);
        more.set_visible(more_visible);
        backward.set_visible(backward_visible);
        forward.set_visible(forward_visible);
        self.backward_pref_size.set(backward.preferred_size());
        panel.invalidate();
        self.layout_tab_components(c);
    }

    /// `ScrollableTabSupport.updateView()`
    fn update_scroll_buttons(&self, c: Component) {
        let (Some(vp), Some(panel), Some(b), Some(f)) = (self.viewport.get(), self.tab_panel.get(), self.backward.get(), self.forward.get()) else { return };
        let rects = self.rects.borrow();
        if rects.is_empty() {
            return;
        }
        let horizontal = is_horizontal(c.tab_placement());
        let p = vp.view_position();
        let start = |r: &Rectangle| if horizontal { r.x } else { r.y };
        let pos = if horizontal { p.x } else { p.y };
        // closest tab
        let mut lead = rects.iter().rposition(|r| start(r) <= pos).unwrap_or(0);
        // if the tab isn't aligned, adjust it
        if lead + 1 < rects.len() && start(&rects[lead]) < pos {
            lead += 1;
        }
        self.leading_tab.set(lead);
        b.set_enabled(pos > 0 && lead > 0);
        let (view, extent) = if horizontal { (panel.width(), vp.width()) } else { (panel.height(), vp.height()) };
        f.set_enabled(lead + 1 < rects.len() && view - pos > extent);
    }

    /// Scrolls to the next or previous tab (`ScrollableTabSupport.scrollForward/Backward()`).
    fn scroll_tabs(&self, c: Component, forward: bool) {
        let (Some(vp), Some(panel)) = (self.viewport.get(), self.tab_panel.get()) else { return };
        let horizontal = is_horizontal(c.tab_placement());
        let p = vp.view_position();
        let (pos, view, extent) = if horizontal { (p.x, panel.width(), vp.width()) } else { (p.y, panel.height(), vp.height()) };
        let lead = self.leading_tab.get();
        if forward {
            if extent >= view - pos {
                return; // no room left to scroll
            }
            self.leading_tab.set(lead + 1);
        } else {
            if lead == 0 {
                return;
            }
            self.leading_tab.set(lead - 1);
        }
        let i = self.leading_tab.get();
        let start = if i == 0 { 0 } else { self.rects.borrow().get(i).map(|r| if horizontal { r.x } else { r.y }).unwrap_or(0) };
        // do not scroll behind the last tab
        let n = start.min((view - extent).max(0));
        vp.set_view_position(if horizontal { Point::new(n, p.y) } else { Point::new(p.x, n) });
        c.repaint();
    }

    fn ensure_selected_visible(&self, c: Component) {
        if self.viewport.get().is_none() || c.window().is_none() {
            return;
        }
        self.ensure_layout(c);
        let Some(r) = c.selected_tab().and_then(|i| self.rects.borrow().get(i).copied()) else { return };
        if let Some(p) = self.tab_panel.get() {
            scroll::scroll_rect_to_visible(p, r);
        }
    }
    fn ensure_selected_visible_later(&self, c: Component) {
        if self.viewport.get().is_some() && c.window().is_some() {
            timer::invoke_later(move || {
                if c.is_alive() {
                    with_ui::<Self, _>(c, |ui| ui.ensure_selected_visible(c));
                }
            });
        }
    }

    //---- rollover ----

    fn set_rollover_tab(&self, c: Component, index: Option<usize>) {
        if self.block_rollover.get() {
            return;
        }
        let old = self.rollover_tab.replace(index);
        if old != index {
            self.repaint_tab(c, old);
            self.repaint_tab(c, index);
        }
    }
    fn set_rollover_at(&self, c: Component, p: Point) {
        self.set_rollover_tab(c, self.tab_at(p.x, p.y));
    }
    fn set_close_state(&self, c: Component, rollover: bool, pressed: bool) {
        let changed = self.rollover_close.replace(rollover) != rollover;
        if self.pressed_close.replace(pressed) != pressed || changed {
            self.repaint_tab(c, self.rollover_tab.get());
        }
    }
    fn repaint_tab(&self, c: Component, index: Option<usize>) {
        let Some(mut r) = index.and_then(|i| self.tab_bounds(i)) else { return };
        // increase size of repaint region to include part of content border
        let sh = scale(self.s.content_separator_height.get());
        match c.tab_placement() {
            LEFT => r.width += sh,
            RIGHT => {
                r.width += sh;
                r.x -= sh;
            }
            BOTTOM => {
                r.height += sh;
                r.y -= sh;
            }
            _ => r.height += sh,
        }
        c.repaint_rect(r);
    }

    fn update_rollover(&self, c: Component, e: &MouseEvent) {
        let index = if e.kind == MouseEventKind::Exited { None } else { self.tab_at(e.x, e.y) };
        self.set_rollover_tab(c, index);
        // check whether mouse hit tab close area
        let hit = index.filter(|i| self.is_closable(c, *i) && self.close_hit_area(c, *i).is_some_and(|r| r.contains(e.x, e.y)));
        if e.kind == MouseEventKind::Pressed && e.is_left() {
            self.pressed_tab.set(hit);
        }
        self.set_close_state(c, hit.is_some(), hit.is_some() && hit == self.pressed_tab.get());
    }

    //---- close button ----

    fn close_bounds(&self, c: Component, index: usize, r: Rectangle) -> Rectangle {
        let s = self.close_icon_size();
        let rotation = self.rotation(c);
        let i = self.tab_insets_rotated(c, index, rotation);
        let ltr = c.is_left_to_right();
        // use one-third of right/left tab insets as gap between tab text and close button
        let (x, y) = if rotation == Rotation::None {
            (if ltr { r.right() - i.right / 3 * 2 - s.width } else { r.x + i.left / 3 * 2 }, r.y + (r.height - s.height) / 2)
        } else {
            (
                r.x + (r.width - s.width) / 2,
                if (rotation == Rotation::Right) == ltr { r.bottom() - i.bottom / 3 * 2 - s.height } else { r.y + i.top / 3 * 2 },
            )
        };
        Rectangle::new(x, y, s.width, s.height)
    }
    fn close_hit_area(&self, c: Component, index: usize) -> Option<Rectangle> {
        let r = self.tab_bounds(index)?;
        let cr = self.close_bounds(c, index, r);
        Some(if self.rotation(c) == Rotation::None {
            Rectangle::new(cr.x, r.y, cr.width, r.height)
        } else {
            Rectangle::new(r.x, cr.y, r.width, cr.height)
        })
    }
    fn close_tab(&self, c: Component, index: usize) {
        let v = Self::tab_property(c, index, TABBED_PANE_TAB_CLOSE_CALLBACK);
        match v.as_object::<TabCloseCallback>() {
            Some(f) => (f.clone())(c, index),
            None => crate::util::logging::severe(
                "Missing tab close callback. Set client property 'JTabbedPane.tabCloseCallback' to a 'TabCloseCallback'",
            ),
        }
    }

    //---- painting ----

    /// Path of a card tab, reduced by `bw` at all sides except the one adjacent to the content.
    fn card_path(&self, placement: i32, r: Rectangle, inner: bool) -> Shape {
        let bw = if inner { scale_f(self.s.content_separator_height.get() as f32) } else { 0.0 };
        let arc = scale_f(self.s.card_tab_arc.get() as f32) / 2.0 - bw;
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.width as f32, r.height as f32);
        let p = fuu::create_round_rectangle_path;
        match placement {
            BOTTOM => p(x + bw, y, w - bw * 2.0, h - bw, 0.0, 0.0, arc, arc),
            LEFT => p(x + bw, y + bw, w - bw, h - bw * 2.0, arc, 0.0, arc, 0.0),
            RIGHT => p(x, y + bw, w - bw, h - bw * 2.0, 0.0, arc, 0.0, arc),
            _ => p(x + bw, y + bw, w - bw * 2.0, h - bw, arc, arc, 0.0, 0.0),
        }
    }

    pub(super) fn paint_tab_area(&self, g: &mut Graphics2D, c: Component) {
        let old = fuu::set_rendering_hints(g);
        let sel = c.selected_tab();
        let hit = |g: &Graphics2D, i: usize| self.rects.borrow().get(i).is_some_and(|r| g.hit_clip(r.x, r.y, r.width, r.height));
        for run in (0..self.run_count()).rev() {
            let start = self.runs.borrow()[run];
            for i in start..=self.last_tab_in_run(run) {
                if Some(i) != sel && hit(g, i) {
                    self.paint_tab(g, c, i, false);
                }
            }
        }
        if let Some(i) = sel.filter(|i| hit(g, *i)) {
            self.paint_tab(g, c, i, true);
        }
        fuu::reset_rendering_hints(g, old);
    }

    fn paint_tab(&self, g: &mut Graphics2D, c: Component, index: usize, selected: bool) {
        let r = self.rects.borrow()[index];
        let placement = c.tab_placement();
        // paint background
        if self.s.tabs_opaque.get() || c.is_opaque() {
            self.paint_tab_background(g, c, index, r, selected);
        }
        // paint border
        self.paint_tab_border(g, c, index, r, selected);
        // paint tab close button
        if self.is_closable(c, index) {
            self.paint_close_button(g, c, index, r);
        }
        // paint selection indicator
        if selected {
            self.paint_tab_selection(g, c, index, r);
        }
        let Some(t) = c.tab(index) else { return };
        if t.tab_component.is_some() {
            return;
        }

        // layout title and icon
        let mode = self.width_mode(c);
        let icon = Self::tab_icon(c, index);
        let compact = icon.is_some() && !selected && mode == WidthMode::Compact && self.is_horizontal_or_rotated(c);
        let icon_only = icon.is_some() && mode == WidthMode::IconOnly;
        let title = t.title.as_deref().filter(|_| !compact && !icon_only);
        let fm = c.font_metrics();
        let l = self.layout_label(c, index, &fm, title, icon.as_ref(), r);
        let mut text = l.text;

        // special title clipping for scroll layout where title of last visible tab on right side may be truncated
        if let (Some(vp), true) = (self.viewport.get(), is_horizontal(placement)) {
            let p = vp.view_position();
            // subtract width of cropped edge
            let view = Rectangle::new(p.x, p.y, vp.width() - 4, vp.height());
            if !contains_rect(&view, &l.text_rect) {
                let x1 = view.x.max(l.text_rect.x);
                let w = view.right().min(l.text_rect.right()) - x1;
                if x1 > view.x && !crate::swing::is_html(&text) {
                    text = fuu::clip_string_if_necessary(&fm, title.unwrap_or(""), w);
                }
            }
        }

        // paint title and icon
        if !compact && !icon_only {
            if let Some(col) = self.tab_foreground(c, index, selected) {
                let show = crate::laf::is_show_mnemonics();
                let mnemonic = if show { t.mnemonic_index } else { -1 };
                let saved = g.transform();
                self.rotate_graphics(g, c, l.text_rect);
                g.set_font(&c.font_or_default());
                g.set_color(col);
                if !HtmlView::paint_text(g, c, &text, fm.font(), l.text_rect) {
                    fuu::draw_string_underline_char_at(Some(c), g, &text, mnemonic, l.text_rect.x, l.text_rect.y + fm.ascent());
                }
                g.set_transform(saved);
            }
        }
        if let Some(icon) = icon {
            let r = l.icon_rect;
            g.with_saved(|g| {
                // clip because icon painting may otherwise paint outside of the tab
                g.clip_rect_i(r.x, r.y, r.width, r.height);
                self.rotate_graphics(g, c, r);
                icon.paint_icon(Some(c), g, r.x, r.y);
            });
        }
    }

    fn rotate_graphics(&self, g: &mut Graphics2D, c: Component, r: Rectangle) {
        use std::f32::consts::FRAC_PI_2;
        match self.rotation(c) {
            Rotation::Left => {
                g.translate_i(0, r.height);
                g.rotate_around(-FRAC_PI_2, r.x as f32, r.y as f32);
            }
            Rotation::Right => {
                g.translate_i(r.width, 0);
                g.rotate_around(FRAC_PI_2, r.x as f32, r.y as f32);
            }
            Rotation::None => {}
        }
    }

    fn layout_label(&self, c: Component, index: usize, fm: &FontMetrics, title: Option<&str>, icon: Option<&Rc<dyn Icon>>, tab: Rectangle) -> LabelLayout {
        let rotation = self.rotation(c);
        let ltr = c.is_left_to_right();
        // tab insets
        let mut r = fuu::subtract_insets(tab, self.tab_insets_rotated(c, index, rotation));
        // tab close button
        if self.is_closable(c, index) {
            let s = self.close_icon_size();
            if rotation == Rotation::None {
                r.width -= s.width;
                if !ltr {
                    r.x += s.width;
                }
            } else {
                r.height -= s.height;
                if (rotation == Rotation::Left) == ltr {
                    r.y += s.height;
                }
            }
        }
        // icon placement
        let (vertical_text_position, horizontal_text_position) = match self.icon_placement(c) {
            TRAILING => (CENTER, LEADING),
            TOP => (BOTTOM, CENTER),
            BOTTOM => (TOP, CENTER),
            _ => (CENTER, TRAILING),
        };
        let view = if rotation == Rotation::None { r } else { Rectangle::new(0, 0, r.height, r.width) };
        let mut l = layout_compound_label(
            fm,
            &LabelSpec {
                ltr,
                text: title,
                icon_size: icon.map(|i| Dimension::new(i.icon_width(), i.icon_height())),
                vertical_alignment: CENTER,
                horizontal_alignment: match self.tab_alignment(c, index) {
                    Alignment::Leading => LEADING,
                    Alignment::Trailing => TRAILING,
                    _ => CENTER,
                },
                vertical_text_position,
                horizontal_text_position,
                icon_text_gap: scale(self.text_icon_gap.get()),
            },
            view,
        );
        let rotate = |q: Rectangle| match rotation {
            Rotation::None => q,
            Rotation::Left => Rectangle::new(r.x + q.y, r.y + r.height - q.right(), q.height, q.width),
            Rotation::Right => Rectangle::new(r.x + r.width - q.bottom(), r.y + q.x, q.height, q.width),
        };
        l.icon_rect = rotate(l.icon_rect);
        l.text_rect = rotate(l.text_rect);
        l
    }

    fn tab_foreground(&self, c: Component, index: usize, selected: bool) -> Option<Color> {
        let t = c.tab(index)?;
        // tabbed pane or tab is disabled
        if !c.is_enabled() || !t.enabled {
            return self.s.disabled_foreground.color();
        }
        // hover
        if self.s.hover_foreground.is_some() && self.rollover_tab.get() == Some(index) {
            return self.s.hover_foreground.color();
        }
        // tab foreground (if set)
        if t.foreground.is_some() {
            return t.foreground;
        }
        // focused and selected
        if selected && self.s.focus_foreground.is_some() && fuu::is_permanent_focus_owner(c) {
            return self.s.focus_foreground.color();
        }
        if selected && self.s.selected_foreground.is_some() {
            return self.s.selected_foreground.color();
        }
        c.foreground()
    }

    /// Background of a tab; `None` if it is the background of the tabbed pane.
    fn tab_background(&self, c: Component, index: usize, selected: bool) -> Option<Color> {
        let base = c.background();
        let tab_bg = c.with_tab(index, |t| t.background).flatten();
        if !c.is_enabled() || !c.is_tab_enabled_at(index) {
            return tab_bg;
        }
        if self.s.hover_color.is_some() && self.rollover_tab.get() == Some(index) {
            return self.s.hover_color.derive(base);
        }
        if tab_bg.is_some() {
            return tab_bg;
        }
        if selected && self.s.focus_color.is_some() && fuu::is_permanent_focus_owner(c) {
            return self.s.focus_color.derive(base);
        }
        if selected && self.s.selected_background.is_some() {
            return self.s.selected_background.derive(base);
        }
        None
    }

    fn paint_tab_background(&self, g: &mut Graphics2D, c: Component, index: usize, mut r: Rectangle, selected: bool) {
        let card = self.is_card(c);
        if !card {
            if let Some(i) = self.s.selected_insets.get() {
                r = fuu::subtract_insets(r, scale_insets(rotate_insets(i, c.tab_placement())));
            }
        }
        let Some(col) = self.tab_background(c, index, selected) else { return };
        g.set_color(col);
        if !card && self.s.tab_arc.get() > 0 {
            let arc = scale_f(self.s.tab_arc.get() as f32) / 2.0;
            fuu::paint_selection(g, r.x, r.y, r.width, r.height, None, arc, arc, arc, arc, 0);
        } else if card && self.s.card_tab_arc.get() > 0 {
            g.fill(&self.card_path(c.tab_placement(), r, false));
        } else {
            g.fill_rect(r.x, r.y, r.width, r.height);
        }
    }

    fn separator_color(&self) -> Option<Color> {
        self.s.tab_separator_color.color().or_else(|| self.s.content_area_color.color())
    }

    fn paint_tab_border(&self, g: &mut Graphics2D, c: Component, index: usize, r: Rectangle, selected: bool) {
        let card = self.is_card(c);
        // paint tab separators
        let last = self.last_tab_in_run(self.run_for_tab(index)) == index;
        if !last && Self::bool_prop(c, TABBED_PANE_SHOW_TAB_SEPARATORS, self.s.show_tab_separators.get()) {
            // some separators need to be omitted if selected tab is painted as card
            let sel = c.selected_tab();
            if !card || (Some(index) != sel && Some(index + 1) != sel) {
                self.paint_tab_separator(g, c, r);
            }
        }
        // paint "card" border
        if selected && card {
            if let Some(col) = self.separator_color() {
                let p = c.tab_placement();
                let mut path = Path2D::even_odd();
                path.append(&self.card_path(p, r, false));
                path.append(&self.card_path(p, r, true));
                g.set_color(col);
                g.fill(&path.into());
            }
        }
    }

    fn paint_tab_separator(&self, g: &mut Graphics2D, c: Component, r: Rectangle) {
        let Some(col) = self.separator_color() else { return };
        g.set_color(col);
        let sw = scale_f(1.0);
        let offset = if self.s.tab_separators_full_height.get() { 0.0 } else { scale_f(5.0) };
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.width as f32, r.height as f32);
        if !is_horizontal(c.tab_placement()) {
            // paint tab separator at bottom side
            g.fill_rect_f(x + offset, y + h - sw, w - offset * 2.0, sw);
        } else {
            // paint tab separator at right (or left) side
            let x = if c.is_left_to_right() { x + w - sw } else { x };
            g.fill_rect_f(x, y + offset, sw, h - offset * 2.0);
        }
    }

    fn paint_close_button(&self, g: &mut Graphics2D, c: Component, index: usize, r: Rectangle) {
        let Some(icon) = self.close_icon.borrow().clone() else { return };
        let b = self.close_button.get().unwrap_or_else(|| {
            let b = Component::new(Kind::Button);
            self.close_button.set(Some(b));
            b
        });
        // update state
        let rollover = self.rollover_tab.get() == Some(index);
        b.set_rollover(rollover && self.rollover_close.get());
        b.set_pressed(rollover && self.pressed_close.get());
        // copy colors from tabbed pane because close icon uses derives colors
        b.set_background(c.background());
        b.set_foreground(c.foreground());
        let r = self.close_bounds(c, index, r);
        icon.paint_icon(Some(b), g, r.x, r.y);
    }

    fn paint_tab_selection(&self, g: &mut Graphics2D, c: Component, index: usize, r: Rectangle) {
        let col = if !c.is_enabled() {
            self.s.disabled_underline_color.color()
        } else if self.is_focused(c) {
            self.s.underline_color.color()
        } else {
            self.s.inactive_underline_color.color()
        };
        let Some(col) = col else { return };
        g.set_color(col);
        // paint underline selection
        let card = self.is_card(c);
        let placement = c.tab_placement();
        let ci = if card || (!self.s.rotate_tab_runs.get() && self.run_count() > 1 && !self.is_scroll() && self.run_for_tab(index) > 0) {
            Insets::default()
        } else {
            self.content_border_insets(c)
        };
        let th = scale(if card { self.s.card_tab_selection_height.get() } else { self.s.tab_selection_height.get() });
        let arc = scale_f((if card { self.s.card_tab_arc.get() } else { self.s.tab_selection_arc.get() }) as f32) / 2.0;
        let mut s = r;
        match placement {
            LEFT => {
                s.x = if card { r.x } else { r.right() + ci.left - th };
                s.width = th;
            }
            RIGHT => {
                s.x = if card { r.right() - th } else { r.x - ci.right };
                s.width = th;
            }
            BOTTOM => {
                s.y = if card { r.bottom() - th } else { r.y - ci.bottom };
                s.height = th;
            }
            _ => {
                s.y = if card { r.y } else { r.bottom() + ci.top - th };
                s.height = th;
            }
        }
        // apply insets
        if !card {
            if let Some(i) = self.s.tab_selection_insets.get() {
                s = fuu::subtract_insets(s, scale_insets(rotate_insets(i, placement)));
            }
        }
        // paint
        if arc <= 0.0 {
            g.fill_rect(s.x, s.y, s.width, s.height);
        } else if card {
            // selection may be part of the corner arc
            g.with_saved(|g| {
                g.clip_rect_i(s.x, s.y, s.width, s.height);
                g.set_color(col);
                g.fill(&self.card_path(placement, r, false));
            });
        } else {
            fuu::paint_selection(g, s.x, s.y, s.width, s.height, None, arc, arc, arc, arc, 0);
        }
    }

    /// Whether the tabbed pane or one of its descendants has focus.
    fn is_focused(&self, c: Component) -> bool {
        if !c.client_property(COMPONENT_FOCUS_OWNER).is_null() {
            return fuu::is_permanent_focus_owner(c);
        }
        focus::permanent_focus_owner().is_some_and(|f| (f == c || c.is_ancestor_of(f)) && fuu::is_in_active_window(f))
            || c.has_focus()
    }

    fn paint_content_border(&self, g: &mut Graphics2D, c: Component) {
        if c.tab_count() == 0
            || self.s.content_separator_height.get() == 0
            || !Self::bool_prop(c, TABBED_PANE_SHOW_CONTENT_SEPARATOR, self.s.show_content_separator.get())
        {
            return;
        }
        let placement = c.tab_placement();
        let (i, area) = (c.insets(), self.tab_area_insets(c));
        let mut r = fuu::subtract_insets(c.local_bounds(), i);
        // remove tabs from bounds
        match placement {
            BOTTOM => r.height -= self.calc_tab_area_height(c, self.run_count(), self.max_tab_height.get()) - area.top,
            LEFT => {
                let w = self.calc_tab_area_width(c, self.run_count(), self.max_tab_width.get()) - area.right;
                r.x += w;
                r.width -= w;
            }
            RIGHT => r.width -= self.calc_tab_area_width(c, self.run_count(), self.max_tab_width.get()) - area.left,
            _ => {
                let h = self.calc_tab_area_height(c, self.run_count(), self.max_tab_height.get()) - area.bottom;
                r.y += h;
                r.height -= h;
            }
        }

        // compute insets for separator or full border
        let full = Self::bool_prop(c, TABBED_PANE_HAS_FULL_BORDER, self.s.has_full_border.get());
        let sh = scale(self.s.content_separator_height.get() * 100); // multiply by 100 because rotate_insets() does not use floats
        let ci = rotate_insets(if full { Insets::new(sh, sh, sh, sh) } else { Insets::new(sh, 0, 0, 0) }, placement);
        let f = |v: i32| v as f32 / 100.0;
        let (x, y, w, h) = (r.x as f32, r.y as f32, r.width as f32, r.height as f32);

        // create path for content separator or full border
        let mut path = Path2D::even_odd();
        path.append_rect(x, y, w, h);
        path.append_rect(x + f(ci.left), y + f(ci.top), w - f(ci.left) - f(ci.right), h - f(ci.top) - f(ci.bottom));

        // add gap for selected tab to path
        let sel = c.selected_tab();
        if let Some(index) = sel.filter(|_| self.is_card(c)) {
            let csh = scale_f(self.s.content_separator_height.get() as f32);
            if let Some(t) = self.tab_bounds(index) {
                let (mut x1, mut y1) = (t.x as f32 + csh, t.y as f32 + csh);
                let (mut x2, mut y2) = (t.right() as f32 - csh, t.bottom() as f32 - csh);
                // Ensure that the separator outside the tabViewport is present
                // (doesn't get cutoff by the active tab)
                if let Some(v) = self.viewport.get().map(|v| v.bounds()) {
                    x1 = x1.max(v.x as f32);
                    y1 = y1.max(v.y as f32);
                    x2 = x2.min(v.right() as f32);
                    y2 = y2.min(v.bottom() as f32);
                }
                let gap = if is_horizontal(placement) {
                    (x2 > x1).then_some((x1, if placement == TOP { y } else { y + h - csh }, x2 - x1, csh))
                } else {
                    (y2 > y1).then_some((if placement == LEFT { x } else { x + w - csh }, y1, csh, y2 - y1))
                };
                if let Some((gx, gy, gw, gh)) = gap {
                    path.append_rect(gx, gy, gw, gh);
                    // fill gap in case that the tab is colored (e.g. focused or hover)
                    if let Some(bg) = self.tab_background(c, index, true).or_else(|| c.background()) {
                        g.set_color(bg);
                        g.fill_rect_f(gx, gy, gw, gh);
                    }
                }
            }
        }

        // paint content separator or full border
        if let Some(col) = self.s.content_area_color.color() {
            g.set_color(col);
            g.fill(&path.into());
        }

        // repaint selection in scroll-tab-layout because it may be painted before
        // the content border was painted (from the viewport)
        if let (Some(index), Some(v)) = (sel, self.viewport.get().map(|v| v.bounds())) {
            if let Some(t) = self.tab_bounds(index) {
                g.with_saved(|g| {
                    // clip to "scrolling sides" of viewport
                    // (left and right if horizontal, top and bottom if vertical)
                    if is_horizontal(placement) {
                        g.clip_rect_i(v.x, 0, v.width, c.height());
                    } else {
                        g.clip_rect_i(0, v.y, c.width(), v.height);
                    }
                    self.paint_tab_selection(g, c, index, t);
                });
            }
        }
    }

    //---- installation ----

    fn arrow_style(&self) -> ArrowStyle {
        ArrowStyle {
            arrow_type: self.s.arrow_type.get(),
            foreground: self.foreground.clone(),
            disabled_foreground: self.s.disabled_foreground.get(),
            hover_foreground: None,
            hover_background: self.s.button_hover_background.get(),
            pressed_foreground: None,
            pressed_background: self.s.button_pressed_background.get(),
        }
    }
    fn create_area_button(&self, direction: i32, customize: impl FnOnce(&FlatArrowButtonUI)) -> Component {
        let b = FlatArrowButtonUI::new(direction, self.arrow_style());
        b.arrow_width.set(11);
        *b.background_painter.borrow_mut() = Some(Rc::new(|b, g| {
            let Some(c) = b.parent() else { return };
            // rotate button insets
            let s = with_ui::<FlatTabbedPaneUI, _>(c, |ui| (ui.s.button_insets.get().unwrap_or_default(), ui.s.button_arc.get()));
            let Some((i, arc)) = s else { return };
            // use UIScale.scale2() here to round down
            let i = rotate_insets(i, c.tab_placement());
            let sc = |v: i32| (v as f32 * crate::util::ui_scale::user_scale_factor()) as i32;
            let (t, l, bo, r) = (sc(i.top), sc(i.left), sc(i.bottom), sc(i.right));
            fuu::paint_component_background(g, l, t, b.width() - l - r, b.height() - t - bo, 0.0, scale_f(arc as f32));
        }));
        customize(&b);
        b.into_component()
    }

    fn create_scroll_button(&self, c: Component, forward: bool) -> Component {
        let timer = self.auto_repeat.clone();
        let b = self.create_area_button(EAST, |b| {
            *b.on_press.borrow_mut() = Some(Rc::new(move |b, pressed| {
                timer.stop();
                if pressed {
                    timer.start(300, Some(60), move || {
                        if b.is_alive() && b.is_enabled() && with_arrow(b, |u| u.hover.get()).unwrap_or(false) {
                            b.fire(ListenerKind::Action);
                        }
                    });
                }
            }));
        });
        b.on_action(move |_| {
            with_ui::<Self, _>(c, |ui| ui.scroll_tabs(c, forward));
        })
    }

    fn create_more_button(&self, c: Component) -> Component {
        let visible = self.more_popup_visible.clone();
        let b = self.create_area_button(SOUTH, |b| {
            *b.extra_state.borrow_mut() = Some(Rc::new(move |_| (visible.get(), false)));
            *b.size.borrow_mut() = Some(Rc::new(move || {
                let m = scale(8);
                if is_horizontal(c.tab_placement()) {
                    Dimension::new(scale(16) + m, scale(16))
                } else {
                    Dimension::new(scale(16), scale(16) + m)
                }
            }));
        });
        b.set_tooltip_text(self.s.more_tabs_button_tool_tip_text.get().as_deref());
        b.on_action(move |b| {
            with_ui::<Self, _>(c, |ui| c.run_in_inherited_scope(|| ui.show_more_tabs_popup(c, b)));
        })
    }

    fn update_button_directions(&self, c: Component) {
        let p = c.tab_placement();
        let set = |b: Option<Component>, dir: i32| {
            if let Some(b) = b {
                with_arrow(b, |u| u.direction.set(dir));
            }
        };
        let h = is_horizontal(p);
        set(self.backward.get(), if h { WEST } else { NORTH });
        set(self.forward.get(), if h { EAST } else { SOUTH });
        set(
            self.more.get(),
            match p {
                BOTTOM => NORTH,
                LEFT => EAST,
                RIGHT => WEST,
                _ => SOUTH,
            },
        );
    }
    /// In left or right placement, the arrow of the "more tabs" button is painted near to the content.
    fn update_more_button_offset(&self, c: Component) {
        let Some(b) = self.more.get() else { return };
        let x = if is_horizontal(c.tab_placement()) {
            0
        } else {
            let o = (unscale((b.width() - b.height()) / 2) - 4).max(0);
            if c.tab_placement() == LEFT {
                o
            } else {
                -o
            }
        };
        with_arrow(b, |u| u.x_offset.set(x as f32));
    }

    fn install_edge_components(&self, c: Component) {
        for (cell, key) in [(&self.leading, TABBED_PANE_LEADING_COMPONENT), (&self.trailing, TABBED_PANE_TRAILING_COMPONENT)] {
            if let Some(o) = c.client_property(key).as_object::<Component>().copied().filter(|c| c.is_alive()) {
                let p = create_container(o);
                c.add(p);
                cell.set(Some(p));
            }
        }
    }
    fn uninstall_edge_components(&self) {
        for cell in [&self.leading, &self.trailing] {
            if let Some(p) = cell.take().filter(|p| p.is_alive()) {
                // keep the component of the application
                p.remove_all();
                p.dispose();
            }
        }
    }

    /// Moves components that render tabs into the container used by the layout.
    fn install_tab_components(&self, c: Component) {
        let parent = self.tab_panel.get().unwrap_or(c);
        for i in 0..c.tab_count() {
            if let Some(t) = c.with_tab(i, |t| t.tab_component).flatten() {
                if t.parent() != Some(parent) {
                    if let Some(p) = t.parent() {
                        p.remove(t);
                    }
                    parent.insert(t, 0, Some(Value::str(TAB_COMPONENT)));
                }
            }
        }
    }

    fn show_more_tabs_popup(&self, c: Component, button: Component) {
        let Some(vp) = self.viewport.get() else { return };
        self.ensure_layout(c);
        // detect hidden tabs
        let p = vp.view_position();
        let view = Rectangle::new(p.x, p.y, vp.width(), vp.height());
        let popup = Component::new(Kind::PopupMenu);
        let mut last = None;
        for i in 0..c.tab_count() {
            if !contains_rect(&view, &self.rects.borrow()[i]) {
                // add separator between leading and trailing tabs
                if last.is_some_and(|l| l + 1 != i) {
                    popup.add_separator();
                }
                last = Some(i);
                popup.add(self.create_tab_menu_item(c, i));
            }
        }
        let visible = self.more_popup_visible.clone();
        popup.add_popup_menu_listener(move |p, e| {
            visible.set(e == PopupMenuEvent::WillBecomeVisible);
            if button.is_alive() {
                button.repaint();
            }
            if e == PopupMenuEvent::WillBecomeInvisible {
                timer::invoke_later(move || p.dispose());
            }
        });
        // compute popup menu location
        let (bw, bh, s) = (button.width(), button.height(), popup.preferred_size());
        let mut x = if c.is_left_to_right() { bw - s.width } else { 0 };
        let mut y = bh - s.height;
        match c.tab_placement() {
            BOTTOM => y = -s.height,
            LEFT => x = bw,
            RIGHT => x = -s.width,
            _ => y = bh,
        }
        popup.show_popup(button, x, y);
    }

    fn create_tab_menu_item(&self, c: Component, index: usize) -> Component {
        // search for tab name in this places
        //  1. tab title
        //  2. text of label or text component in custom tab component (including children)
        //  3. "n. Tab"
        let t = c.tab(index);
        let t = t.as_ref();
        let non_empty = |s: Option<String>| s.filter(|s| !s.is_empty());
        let title = non_empty(t.and_then(|t| t.title.clone()))
            .or_else(|| non_empty(t.and_then(|t| t.tab_component).and_then(find_tab_title)))
            .or_else(|| t.is_none_or(|t| t.icon.is_none()).then(|| format!("{}. Tab", index + 1)))
            .unwrap_or_default();
        let item = Component::menu_item(&title);
        if let Some(t) = t {
            item.set_icon(t.icon.clone());
            item.set_tooltip_text(t.tooltip.as_deref());
            if t.foreground.is_some() {
                item.set_foreground(t.foreground);
            }
            if t.background.is_some() {
                item.set_background(t.background);
                item.set_opaque(true);
            }
            if !c.is_enabled() || !t.enabled {
                item.set_enabled(false);
            }
        }
        if title.is_empty() {
            // avoid space for text if there is only an icon
            item.put_client_property(STYLE, Value::str("minimumWidth: 0; textNoAcceleratorGap: 0; acceleratorArrowGap: 0"));
        }
        item.on_action(move |_| {
            if c.is_alive() {
                c.set_selected_tab(Some(index));
                with_ui::<Self, _>(c, |ui| ui.ensure_selected_visible(c));
            }
        })
    }

    //---- mouse and keyboard ----

    fn handle_mouse(&self, c: Component, e: &MouseEvent) -> bool {
        self.ensure_layout(c);
        let p = e.point();
        match e.kind {
            MouseEventKind::Pressed => {
                self.set_rollover_at(c, p);
                self.update_rollover(c, e);
                if !self.pressed_close.get() && e.is_left() && c.is_enabled() {
                    if let Some(i) = self.tab_at(e.x, e.y).filter(|i| c.is_tab_enabled_at(*i)) {
                        if c.selected_tab() != Some(i) {
                            c.set_selected_tab(Some(i));
                        } else {
                            c.request_focus();
                        }
                    }
                }
                self.tab_at(e.x, e.y).is_some()
            }
            MouseEventKind::Released => {
                if self.pressed_close.get() {
                    self.update_rollover(c, e);
                    let i = self.pressed_tab.take();
                    if let Some(i) = i.filter(|i| Some(*i) == self.rollover_tab.get()) {
                        self.close_tab(c, i);
                        if !c.is_alive() {
                            return true;
                        }
                    }
                }
                self.pressed_tab.set(None);
                self.ensure_layout(c);
                self.update_rollover(c, e);
                true
            }
            MouseEventKind::Moved | MouseEventKind::Exited => {
                self.check_viewport_exited(c, p);
                self.update_rollover(c, e);
                false
            }
            MouseEventKind::Clicked => false,
            _ => {
                self.update_rollover(c, e);
                e.kind == MouseEventKind::Dragged
            }
        }
    }

    fn is_in_viewport(&self, p: Point) -> bool {
        self.viewport.get().is_some_and(|v| v.is_visible() && v.bounds().contains(p.x, p.y))
    }
    fn check_viewport_exited(&self, c: Component, p: Point) {
        let w = &self.wheel;
        w.last.set(p);
        let now = self.is_in_viewport(p);
        if w.in_viewport.replace(now) != now {
            if now {
                w.exited_timer.stop();
            } else if w.scrolled.get() {
                w.exited_timer.start(500, None, move || {
                    if c.is_alive() {
                        with_ui::<Self, _>(c, |ui| {
                            // scroll selected tab into visible area
                            if ui.wheel.scrolled.replace(false) {
                                ui.ensure_selected_visible(c);
                            }
                        });
                    }
                });
            }
        }
    }

    /// Scrolls tabs; port of `FlatWheelTabScroller.mouseWheelMoved()`.
    fn handle_wheel(&self, c: Component, e: &MouseWheelEvent) -> bool {
        let Some(vp) = self.viewport.get() else { return false };
        let p = Point::new(e.x, e.y);
        // because this handler receives mouse wheel events for the whole tabbed pane,
        // let the parent handle events outside of the tab viewport
        if !self.is_in_viewport(p) {
            return false;
        }
        let w = &self.wheel;
        w.last.set(p);
        let delta = if e.delta_y != 0.0 { e.delta_y } else { e.delta_x };
        let precise = e.precise || delta != delta.trunc();
        let mut amount = (self.max_tab_height.get() as f64 * delta) as i32;
        if amount == 0 {
            // if amount is zero, move by one pixel
            amount = if delta > 0.0 { 1 } else if delta < 0.0 { -1 } else { 0 };
        }

        // compute new view position
        let pos = w.target.get().unwrap_or_else(|| vp.view_position());
        let view = self.tab_panel.get().map(|p| p.size()).unwrap_or_default();
        let horizontal = is_horizontal(c.tab_placement());
        let ltr = c.is_left_to_right();
        let (mut v, old, max, button) = if horizontal {
            (pos.x + if ltr { amount } else { -amount }, pos.x, view.width - vp.width(), self.backward_pref_size.get().width)
        } else {
            (pos.y + amount, pos.y, view.height - vp.height(), self.backward_pref_size.get().height)
        };
        // In case of having scroll buttons on both sides and hiding disabled buttons,
        // the viewport is moved when the scroll backward button becomes visible
        // or is hidden. For non-precise wheel scrolling (e.g. mouse wheel on Windows),
        // this is no problem because the scroll amount is at least a tab-height.
        // For precise wheel scrolling (e.g. touchpad on Mac), this is a problem
        // because it is possible to scroll by a fraction of a tab-height.
        if precise && !self.trailing_scroll_buttons(c) && self.scroll_buttons_policy(c) == ScrollPolicy::AsNeededSingle && (ltr || !horizontal) {
            if old == 0 && v > 0 {
                v += button;
            } else if amount < 0 && v <= button {
                v = 0;
            }
        }
        v = v.max(0).min(max.max(0));
        if v == old {
            return true;
        }
        let new = if horizontal { Point::new(v, pos.y) } else { Point::new(pos.x, v) };
        w.scrolled.set(true);
        if precise {
            // do not use animation for precise scrolling (e.g. with trackpad)
            let a = w.animator.borrow().clone();
            if let Some(a) = a {
                a.stop();
            }
            vp.set_view_position(new);
            self.update_rollover_delayed(c);
        } else {
            self.set_view_position_animated(c, vp, new);
        }
        true
    }

    fn set_view_position_animated(&self, c: Component, vp: Component, p: Point) {
        if p == vp.view_position() {
            return;
        }
        // do not use animation if disabled
        if !animator::use_animation() || !ui_manager::get_bool("ScrollPane.smoothScrolling") {
            vp.set_view_position(p);
            self.update_rollover_delayed(c);
            return;
        }
        let w = &self.wheel;
        w.start.set(Some(vp.view_position()));
        w.target.set(Some(p));
        let a = w.animator.borrow().clone();
        let a = a.unwrap_or_else(|| {
            let a = Animator::with_end(
                200,
                move |f| {
                    if !vp.is_alive() || !c.is_alive() {
                        return;
                    }
                    let r = with_ui::<Self, _>(c, |ui| (ui.wheel.start.get(), ui.wheel.target.get()));
                    if let Some((Some(s), Some(t))) = r {
                        // update view position
                        let i = |a: i32, b: i32| a + java_round((b - a) as f32 * f);
                        vp.set_view_position(Point::new(i(s.x, t.x), i(s.y, t.y)));
                    }
                },
                move || {
                    if c.is_alive() {
                        with_ui::<Self, _>(c, |ui| {
                            ui.wheel.start.set(None);
                            ui.wheel.target.set(None);
                            ui.set_rollover_at(c, ui.wheel.last.get());
                        });
                    }
                },
            );
            a.set_resolution(10);
            a.set_interpolator(Some(Rc::new(CubicBezierEasing::new(0.5, 0.5, 0.5, 1.0))));
            *w.animator.borrow_mut() = Some(a.clone());
            a
        });
        // restart animator
        a.restart();
    }

    fn update_rollover_delayed(&self, c: Component) {
        self.block_rollover.set(true);
        // keep rollover on last tab until it would move to another tab, then clear it
        if let Some(old) = self.rollover_tab.get() {
            let p = self.wheel.last.get();
            if self.tab_at(p.x, p.y).is_some_and(|i| i != old) {
                self.block_rollover.set(false);
                self.set_rollover_tab(c, None);
                self.block_rollover.set(true);
            }
        }
        // set rollover to tab when wheel scrolling has stopped
        self.wheel.rollover_timer.start(150, None, move || {
            if c.is_alive() {
                with_ui::<Self, _>(c, |ui| {
                    ui.block_rollover.set(false);
                    ui.set_rollover_at(c, ui.wheel.last.get());
                });
            }
        });
    }

    fn handle_key(&self, c: Component, e: &KeyEvent) -> bool {
        if e.kind != KeyEventKind::Pressed || !c.is_enabled() {
            return false;
        }
        let ks = e.key_stroke();
        let a = c
            .has_focus()
            .then(|| input_maps::lookup_action("TabbedPane.focusInputMap", &ks))
            .flatten()
            .or_else(|| input_maps::lookup_action("TabbedPane.ancestorInputMap", &ks));
        a.is_some_and(|a| self.perform_action(c, &a))
    }

    fn perform_action(&self, c: Component, action: &str) -> bool {
        let horizontal = is_horizontal(c.tab_placement());
        let dir = match action {
            "navigateNext" => NEXT,
            "navigatePrevious" => PREVIOUS,
            "navigateRight" => EAST,
            "navigateLeft" => WEST,
            "navigateUp" => NORTH,
            "navigateDown" => SOUTH,
            "navigatePageUp" => if horizontal { WEST } else { NORTH },
            "navigatePageDown" => if horizontal { EAST } else { SOUTH },
            "requestFocus" => {
                c.request_focus();
                return true;
            }
            "requestFocusForVisibleComponent" => {
                if let Some(s) = c.selected_component() {
                    focus_component(s);
                }
                return true;
            }
            "scrollTabsForwardAction" | "scrollTabsBackwardAction" => {
                self.scroll_tabs(c, action == "scrollTabsForwardAction");
                return true;
            }
            "selectTabWithFocus" => {
                c.set_selected_tab(self.focus_tab(c));
                return true;
            }
            // needs an action command; see Component::perform_action_with_command()
            "setSelectedIndex" => return true,
            _ => return false,
        };
        self.navigate(c, dir);
        true
    }

    /// Tab that is selected by the action `selectTabWithFocus`.
    fn focus_tab(&self, c: Component) -> Option<usize> {
        let selected = c.selected_tab();
        self.focus_tab.get().filter(|f| Some(f.0) == selected && f.1 < c.tab_count()).map(|f| f.1).or(selected)
    }

    /// `BasicTabbedPaneUI.navigateSelectedTab()`
    fn navigate(&self, c: Component, dir: i32) {
        self.ensure_layout(c);
        let count = c.tab_count();
        let (Some(selected), Some(cur)) = (c.selected_tab(), self.focus_tab(c)) else { return };
        let ltr = c.is_left_to_right();
        let horizontal = is_horizontal(c.tab_placement());
        let next = |i: usize| (i + 1) % count;
        let prev = |i: usize| (i + count - 1) % count;
        let next_in_run = |i: usize| {
            let run = self.run_for_tab(i);
            let n = next(i);
            if self.run_count() > 1 && n == self.runs.borrow()[self.next_run(run)] {
                self.runs.borrow()[run]
            } else {
                n
            }
        };
        let prev_in_run = |i: usize| {
            let run = self.run_for_tab(i);
            if self.run_count() > 1 && i == self.runs.borrow()[run] {
                self.last_tab_in_run(run)
            } else {
                prev(i)
            }
        };
        let adjacent = |forward: bool| {
            if self.run_count() < 2 {
                return None;
            }
            let r = self.rects.borrow()[cur];
            let o = self.run_offset(c, cur, forward);
            let (x, y) = (r.x + r.width / 2, r.y + r.height / 2);
            if horizontal {
                self.tab_at(x, y + o)
            } else {
                self.tab_at(x + o, y)
            }
        };
        let find = |f: &dyn Fn(usize) -> usize| {
            let mut i = f(cur);
            while i != cur && !c.is_tab_enabled_at(i) {
                i = f(i);
            }
            i
        };
        let target = match (dir, horizontal) {
            (NEXT, _) => find(&next),
            (PREVIOUS, _) => find(&prev),
            (NORTH, false) => find(&prev_in_run),
            (SOUTH, false) => find(&next_in_run),
            (EAST, true) => if ltr { find(&next_in_run) } else { find(&prev_in_run) },
            (WEST, true) => if ltr { find(&prev_in_run) } else { find(&next_in_run) },
            _ => {
                let Some(mut i) = adjacent(matches!(dir, SOUTH | EAST)) else { return };
                while i != cur && !c.is_tab_enabled_at(i) {
                    i = next(i);
                }
                i
            }
        };
        if ui_manager::get("TabbedPane.selectionFollowsFocus").as_bool() == Some(false) {
            self.focus_tab.set(Some((selected, target)));
        } else {
            c.set_selected_tab(Some(target));
        }
    }

    /// `BasicTabbedPaneUI.getTabRunOffset()`
    fn run_offset(&self, c: Component, index: usize, forward: bool) -> i32 {
        let run = self.run_for_tab(index);
        let placement = c.tab_placement();
        let (max, area) = if is_horizontal(placement) {
            let m = self.max_tab_height.get();
            (m, self.calc_tab_area_height(c, self.run_count(), m) - m)
        } else {
            let m = self.max_tab_width.get();
            (m, self.calc_tab_area_width(c, self.run_count(), m) - m)
        };
        let (first, last) = (run == 0, run == self.run_count() - 1);
        match (placement, forward) {
            (TOP | LEFT, true) if first => -area,
            (TOP | LEFT, false) if last => area,
            (BOTTOM | RIGHT, false) if first => area,
            (BOTTOM | RIGHT, true) if last => -area,
            (_, true) => max,
            (_, false) => -max,
        }
    }
}

/// `TabbedPaneLayout.padTabRun()`
fn pad_run(rects: &mut [Rectangle], max: i32, vertical: bool) {
    let n = rects.len() - 1;
    if vertical {
        let h = rects[n].bottom() - rects[0].y;
        let factor = (max - rects[n].bottom()) as f32 / h as f32;
        for i in 0..=n {
            if i > 0 {
                rects[i].y = rects[i - 1].bottom();
            }
            rects[i].height += java_round(rects[i].height as f32 * factor);
        }
        rects[n].height = max - rects[n].y;
    } else {
        let w = rects[n].right() - rects[0].x;
        let factor = (max - rects[n].right()) as f32 / w as f32;
        for i in 0..=n {
            if i > 0 {
                rects[i].x = rects[i - 1].right();
            }
            rects[i].width += java_round(rects[i].width as f32 * factor);
        }
        rects[n].width = max - rects[n].x;
    }
}

/// Size of the title of a tab (without icon).
fn title_size(c: Component, index: usize, fm: &FontMetrics) -> Dimension {
    let title = c.with_tab(index, |t| t.title.clone()).flatten().unwrap_or_default();
    match HtmlView::get(&title, fm.font()) {
        Some(v) => Dimension::new(v.width, v.height),
        None => Dimension::new(fm.string_width(&title), fm.height()),
    }
}

fn find_tab_title(c: Component) -> Option<String> {
    if c.kind() == Kind::Label || c.kind().is_text_component() {
        let t = c.text();
        if !t.is_empty() {
            return Some(t);
        }
    }
    c.children().into_iter().find_map(find_tab_title)
}

impl ComponentUI for FlatTabbedPaneUI {
    fn is_title_bar_caption_at(&self, c: Component, x: i32, y: i32) -> Option<Option<bool>> {
        Some(c.tab_at(x, y).map(|_| false))
    }
    fn tab_bounds(&self, c: Component, index: usize) -> Option<Rectangle> {
        self.ensure_layout(c);
        FlatTabbedPaneUI::tab_bounds(self, index)
    }
    fn tab_at(&self, c: Component, x: i32, y: i32) -> Option<usize> {
        self.ensure_layout(c);
        FlatTabbedPaneUI::tab_at(self, x, y)
    }
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "TabbedPane.");
        install_opaque(c, ui_manager::get_bool("TabbedPane.opaque"));
        if c.prop_int("tabLayoutPolicy") == SCROLL_TAB_LAYOUT {
            let vp = Component::new(Kind::Viewport);
            vp.set_name(Some("TabbedPane.scrollableViewport"));
            let panel = Component::new_raw(Kind::Custom(""));
            panel.set_ui(Some(Rc::new(TabPanelUI(c))));
            let bg = ui_manager::get_color("TabbedPane.tabAreaBackground").or_else(|| c.background());
            for p in [vp, panel] {
                p.set_opaque(c.is_opaque());
                p.set_background(bg);
            }
            vp.set_viewport_view(Some(panel));
            c.add(vp);
            self.viewport.set(Some(vp));
            self.tab_panel.set(Some(panel));
            vp.on_change(move |_| {
                if !c.is_alive() {
                    return;
                }
                with_ui::<FlatTabbedPaneUI, _>(c, |ui| {
                    if !ui.in_layout.get() {
                        ui.update_scroll_buttons(c);
                        c.revalidate();
                        c.repaint();
                    }
                });
            });
            for (cell, forward) in [(&self.forward, true), (&self.backward, false)] {
                let b = self.create_scroll_button(c, forward);
                c.add(b);
                cell.set(Some(b));
            }
            let m = self.create_more_button(c);
            c.add(m);
            self.more.set(Some(m));
            self.update_button_directions(c);
        }
        self.install_edge_components(c);
        self.install_tab_components(c);
    }
    fn uninstall_ui(&self, c: Component) {
        self.auto_repeat.stop();
        if let Some(a) = self.wheel.animator.take() {
            a.cancel();
        }
        self.uninstall_edge_components();
        // keep components of the application
        for i in 0..c.tab_count() {
            if let Some(t) = c.with_tab(i, |t| t.tab_component).flatten().filter(|t| t.is_alive()) {
                if let Some(p) = t.parent().filter(|p| p.is_alive()) {
                    p.remove(t);
                }
            }
        }
        self.tab_panel.set(None);
        for cell in [&self.viewport, &self.backward, &self.forward, &self.more, &self.close_button] {
            if let Some(p) = cell.take() {
                p.dispose();
            }
        }
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        if self.hide_tab_area(c) {
            return;
        }
        self.ensure_layout(c);
        self.update_more_button_offset(c);
        let old = fuu::set_rendering_hints(g);
        self.paint_content_border(g, c);

        // fill background of non-opaque tabbed pane, because tabs are painted transparent
        if self.s.tabs_opaque.get() && !c.is_opaque() && c.tab_count() > 0 {
            let tr = if let Some(vp) = self.viewport.get() {
                [self.backward.get(), self.forward.get(), self.more.get()]
                    .into_iter()
                    .flatten()
                    .filter(|b| b.is_visible())
                    .fold(vp.bounds(), |r, b| r.union(&b.bounds()))
            } else {
                self.rects.borrow().iter().copied().reduce(|a, b| a.union(&b)).unwrap_or_default()
            };
            if let Some(bg) = c.background() {
                g.set_color(bg);
                if self.is_card(c) && self.s.card_tab_arc.get() > 0 {
                    g.fill(&self.card_path(c.tab_placement(), tr, false));
                } else {
                    g.fill_rect(tr.x, tr.y, tr.width, tr.height);
                }
            }
        }
        if !self.is_scroll() {
            self.paint_tab_area(g, c);
        }
        fuu::reset_rendering_hints(g, old);
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        Some(self.calculate_size(c, false))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        Some(self.calculate_size(c, true))
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i16::MAX as i32, i16::MAX as i32))
    }
    fn layout(&self, c: Component) -> bool {
        self.do_layout(c);
        if self.last_size.replace(c.size()) != c.size() {
            self.ensure_selected_visible_later(c);
        }
        true
    }

    /// `BasicTabbedPaneUI.getBaseline()`
    fn baseline(&self, c: Component, _w: i32, h: i32) -> i32 {
        let count = c.tab_count();
        if count == 0 {
            return -1;
        }
        let fm = c.font_metrics();
        let max = self.calc_max_tab_height(c, &fm);
        let placement = c.tab_placement();
        let offset = match placement {
            TOP => if count > 1 { 1 } else { -1 },
            BOTTOM => if count > 1 { -1 } else { 1 },
            _ => max % 2,
        };
        let baseline = |i: usize| {
            if let Some(t) = c.with_tab(i, |t| t.tab_component).flatten() {
                if offset != 0 {
                    // the offset is not applied to the tab component, and in that case the offset must be zero
                    return -1;
                }
                let (p, ti) = (t.preferred_size(), self.tab_insets(c, i));
                return t.baseline(p.width, p.height) + (max - ti.top - ti.bottom - p.height) / 2 + ti.top;
            }
            max / 2 - fm.height() / 2 + fm.ascent() + offset
        };
        let b = baseline(0);
        let varies = if is_horizontal(placement) {
            (1..count).any(|i| baseline(i) != b)
        } else {
            // left/right, tabs may be different sizes
            let h = self.tab_height(c, 0, &fm);
            (1..count).any(|i| self.tab_height(c, i, &fm) != h)
        };
        if b == -1 || varies {
            return -1;
        }
        let (i, a) = (c.insets(), self.tab_area_insets(c));
        if placement == BOTTOM {
            h - i.bottom - a.bottom - max + b
        } else {
            b + i.top + a.top
        }
    }

    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        match name {
            "tabPlacement" => {
                self.update_button_directions(c);
                c.revalidate();
                c.repaint();
            }
            "tabLayoutPolicy" => c.update_ui(),
            "selectedIndex" => {
                if self.more.get().is_some() {
                    self.ensure_selected_visible(c);
                }
            }
            "opaque" | "background" => {
                for p in [self.viewport.get(), self.tab_panel.get()].into_iter().flatten() {
                    p.set_opaque(c.is_opaque());
                    p.set_background(c.background());
                }
            }
            "componentOrientation" => {
                c.revalidate();
                self.ensure_selected_visible_later(c);
            }
            PROP_TAB_COMPONENT => {
                self.install_tab_components(c);
                c.revalidate();
                c.repaint();
            }
            TABBED_PANE_LEADING_COMPONENT | TABBED_PANE_TRAILING_COMPONENT => {
                self.uninstall_edge_components();
                self.install_edge_components(c);
                c.revalidate();
                c.repaint();
                self.ensure_selected_visible_later(c);
            }
            _ if name.starts_with("JTabbedPane.") => {
                c.revalidate();
                c.repaint();
            }
            _ => {}
        }
    }

    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        self.perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Mouse(m) => self.handle_mouse(c, m),
            Event::Wheel(w) => self.handle_wheel(c, w),
            Event::Key(k) => self.handle_key(c, k),
            Event::Focus(_) => {
                c.repaint();
                false
            }
            _ => false,
        }
    }

    fn tooltip_text(&self, c: Component, x: i32, y: i32) -> Option<String> {
        let i = self.tab_at(x, y)?;
        if self.is_closable(c, i) && self.close_hit_area(c, i).is_some_and(|r| r.contains(x, y)) {
            let v = Self::tab_property(c, i, TABBED_PANE_TAB_CLOSE_TOOLTIPTEXT);
            if let Some(t) = v.as_str().map(str::to_string).or_else(|| self.s.tab_close_tool_tip_text.get()) {
                return Some(t);
            }
        }
        c.with_tab(i, |t| t.tooltip.clone()).flatten()
    }

    //---- styling ----

    fn style_type(&self, _c: Component) -> Option<String> {
        Some("TabbedPane".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        if key.starts_with("close") {
            return styling::apply_to_icon(&self.close_icon, &self.close_icon_shared, key, key, value);
        }
        let illegal = |t: &str| Err(styling::StyleError::Illegal(format!("cannot assign {} to {}", value.type_name(), t)));
        match key {
            "tabInsets" | "tabAreaInsets" => {
                let f = if key == "tabInsets" { &self.tab_insets } else { &self.tab_area_insets };
                match value.as_insets() {
                    Some(i) => return Ok(Value::Insets(f.replace(i))),
                    None => return illegal("java.awt.Insets"),
                }
            }
            "textIconGap" => match value {
                Value::Int(i) => return Ok(Value::Int(self.text_icon_gap.replace(*i))),
                _ => return illegal("int"),
            },
            "tabIconPlacement" => {
                if let Some(s) = value.as_str() {
                    return Ok(Value::Int(self.s.tab_icon_placement.replace(parse_icon_placement(s))));
                }
            }
            _ => {}
        }
        styling::apply_to_fields_or_component(&self.style_fields(), c, key, value)
    }
    fn style_applied(&self, c: Component) {
        for b in [self.backward.get(), self.forward.get(), self.more.get()].into_iter().flatten() {
            with_arrow(b, |u| *u.style.borrow_mut() = self.arrow_style());
        }
        c.revalidate();
        c.repaint();
    }
    fn styleable_infos(&self, _c: Component) -> Vec<(String, &'static str)> {
        let mut v: Vec<(String, &'static str)> =
            vec![("tabInsets".into(), "java.awt.Insets"), ("tabAreaInsets".into(), "java.awt.Insets"), ("textIconGap".into(), "int")];
        v.extend(styling::infos_chain(&self.style_fields()));
        if let Some(i) = self.close_icon.borrow().as_ref() {
            v.extend(i.styleable_infos());
        }
        v
    }
    fn styleable_value(&self, _c: Component, key: &str) -> Option<Value> {
        if key.starts_with("close") {
            return self.close_icon.borrow().as_ref().and_then(|i| i.styleable_value(key));
        }
        let or = |v: Option<String>, valid: &[&str]| Some(Value::str(valid.iter().find(|s| v.as_deref() == Some(**s)).unwrap_or(&valid[0])));
        match key {
            "tabInsets" => Some(Value::Insets(self.tab_insets.get())),
            "tabAreaInsets" => Some(Value::Insets(self.tab_area_insets.get())),
            "textIconGap" => Some(Value::Int(self.text_icon_gap.get())),
            "tabType" => or(self.s.tab_type.get(), &[TABBED_PANE_TAB_TYPE_UNDERLINED, TABBED_PANE_TAB_TYPE_CARD]),
            "tabsPopupPolicy" => or(self.s.tabs_popup_policy.get(), &[TABBED_PANE_POLICY_AS_NEEDED, TABBED_PANE_POLICY_NEVER]),
            "scrollButtonsPolicy" => {
                or(self.s.scroll_buttons_policy.get(), &[TABBED_PANE_POLICY_AS_NEEDED_SINGLE, TABBED_PANE_POLICY_AS_NEEDED, TABBED_PANE_POLICY_NEVER])
            }
            "scrollButtonsPlacement" => or(self.s.scroll_buttons_placement.get(), &[TABBED_PANE_PLACEMENT_BOTH, TABBED_PANE_PLACEMENT_TRAILING]),
            "tabAreaAlignment" => Some(Value::str(alignment_str(parse_alignment(self.s.tab_area_alignment.get().as_deref(), Alignment::Leading)))),
            "tabAlignment" => Some(Value::str(alignment_str(parse_alignment(self.s.tab_alignment.get().as_deref(), Alignment::Center)))),
            "tabWidthMode" => or(
                self.s.tab_width_mode.get(),
                &[TABBED_PANE_TAB_WIDTH_MODE_PREFERRED, TABBED_PANE_TAB_WIDTH_MODE_EQUAL, TABBED_PANE_TAB_WIDTH_MODE_COMPACT, TABBED_PANE_TAB_WIDTH_MODE_ICON_ONLY],
            ),
            "tabRotation" => or(
                self.s.tab_rotation.get(),
                &[TABBED_PANE_TAB_ROTATION_NONE, TABBED_PANE_TAB_ROTATION_AUTO, TABBED_PANE_TAB_ROTATION_LEFT, TABBED_PANE_TAB_ROTATION_RIGHT],
            ),
            "tabIconPlacement" => Some(Value::str(match self.s.tab_icon_placement.get() {
                TRAILING => "trailing",
                TOP => "top",
                BOTTOM => "bottom",
                _ => "leading",
            })),
            _ => styling::value_chain(&self.style_fields(), key),
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
