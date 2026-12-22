//! Combo boxes (port of `FlatComboBoxUI`).

use std::any::Any;
use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use super::arrow_button::{with_arrow, ArrowStyle, FlatArrowButtonUI, DEFAULT_ARROW_WIDTH};
use super::list::FlatListUI;
use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::icons::{Icon, MacCheckedItemIcon};
use crate::laf::client_properties::*;
use crate::style_fields;
use crate::swing::combo::{self, renderer_component, ComboPopup, INDEX_NONE};
use crate::swing::list::{self, CellState};
use crate::swing::{renderer, scroll};
use crate::ui::border::{Border, EmptyBorder, FlatEmptyBorder};
use crate::ui::component::{Component, Kind};
use crate::ui::event::{Event, MouseEventKind};
use crate::ui::flat_ui_utils::{self as fuu, SOUTH};
use crate::ui::styles::FlatComboBoxUIStyle;
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{install_border, install_colors_and_font, popup, with_ui, ComponentUI};
use crate::ui_manager;
use crate::util::color::Color;
use crate::util::color_functions::java_round;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::system_info;
use crate::util::ui_scale::{scale, scale_f, scale_insets, unscale};

/// Client property of cell renderers: `true` if the check mark is painted, `false` if only
/// space for it is reserved.
const KEY_MAC_STYLE_HINT: &str = "FlatLaf.internal.FlatComboBoxUI.macStyleHint";
const MAC_STYLE_GAP: i32 = 4;

style_fields! {
    /// Fields inherited from `BasicComboBoxUI`.
    pub struct BasicComboBoxUIStyle {
        "padding" padding: Insets = ui_manager::get_insets("ComboBox.padding").unwrap_or_default(),
    }
}

/// Delegate for combo boxes.
pub struct FlatComboBoxUI {
    pub s: FlatComboBoxUIStyle,
    pub base: BasicComboBoxUIStyle,
    arrow_button: Cell<Option<Component>>,
    hover: Cell<bool>,
    pressed: Cell<bool>,
    display_size: Cell<Option<Dimension>>,
}

/// Cell padding border used in the combo box and in its popup (port of `CellPaddingBorder`).
///
/// It uses the maximum of the padding and the insets of the original border of the renderer.
struct CellPaddingBorder {
    padding: Insets,
    renderer_border: Option<Rc<dyn Border>>,
    focus_width: i32,
}

impl fmt::Debug for CellPaddingBorder {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("CellPaddingBorder").field("padding", &self.padding).finish()
    }
}

impl CellPaddingBorder {
    fn install(c: Component, padding: Insets, focus_width: i32) {
        let old = c.border();
        let renderer_border = match old.as_ref().and_then(|b| b.as_any().downcast_ref::<CellPaddingBorder>()) {
            Some(b) => b.renderer_border.clone(),
            None => old,
        };
        c.set_border(Some(Rc::new(CellPaddingBorder { padding, renderer_border, focus_width })));
    }
    /// Restores the border of the renderer.
    fn uninstall(c: Component) {
        if let Some(b) = c.border().as_ref().and_then(|b| b.as_any().downcast_ref::<CellPaddingBorder>()) {
            c.set_border(b.renderer_border.clone());
        }
    }
}

impl Border for CellPaddingBorder {
    fn border_insets(&self, c: Component) -> Insets {
        let mut i = scale_insets(self.padding);
        if let Some(b) = &self.renderer_border {
            let r = b.border_insets(c);
            i = Insets::new(i.top.max(r.top), i.left.max(r.left), i.bottom.max(r.bottom), i.right.max(r.right));
        }
        i.left += self.focus_width;
        i.right += self.focus_width;
        // if used in mac popup, reserve space for check mark
        if c.client_property(KEY_MAC_STYLE_HINT).as_bool().is_some() {
            let indent = MacCheckedItemIcon.icon_width() + scale(MAC_STYLE_GAP);
            if c.is_left_to_right() {
                i.left += indent;
            } else {
                i.right += indent;
            }
        }
        i
    }
    fn paint_border(&self, c: Component, g: &mut Graphics2D, x: i32, y: i32, width: i32, height: i32) {
        if let Some(b) = &self.renderer_border {
            b.paint_border(c, g, x, y, width, height);
        }
        if c.client_property_bool(KEY_MAC_STYLE_HINT, false) {
            let ix = if c.is_left_to_right() { x + scale(self.padding.left) } else { x + width - scale(self.padding.right) - MacCheckedItemIcon.icon_width() };
            MacCheckedItemIcon.paint_icon(Some(c), g, ix, y + (height - MacCheckedItemIcon.icon_height()) / 2);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `FlatComboBoxUI.isPermanentFocusOwner()`
pub fn is_permanent_focus_owner(c: Component) -> bool {
    fuu::is_permanent_focus_owner(c) || c.combo_editor().is_some_and(fuu::is_permanent_focus_owner)
}

impl FlatComboBoxUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatComboBoxUI {
        FlatComboBoxUI {
            s: FlatComboBoxUIStyle::new(),
            base: BasicComboBoxUIStyle::new(),
            arrow_button: Cell::new(None),
            hover: Cell::new(false),
            pressed: Cell::new(false),
            display_size: Cell::new(None),
        }
    }
    fn is_mac_style(&self) -> bool {
        self.s.button_style.get().as_deref() == Some("mac")
    }
    fn is_cell_renderer(c: Component) -> bool {
        c.with(|d| d.cell_renderer)
    }
    /// Whether the renderer has another background than the table that uses it.
    fn is_cell_renderer_background_changed(c: Component) -> bool {
        c.parent().is_some_and(|p| c.background() != p.background())
    }

    fn create_arrow_button(&self, c: Component) {
        let ui = FlatArrowButtonUI::new(SOUTH, ArrowStyle::default());
        // hover and pressed state of not editable combo boxes is the same as the state of the combo box
        *ui.extra_state.borrow_mut() = Some(Rc::new(move |_| {
            if !c.is_alive() || c.prop_bool("editable") {
                return (false, false);
            }
            with_ui::<FlatComboBoxUI, _>(c, |ui| (ui.hover.get(), ui.pressed.get())).unwrap_or_default()
        }));
        *ui.color_override.borrow_mut() = Some(Rc::new(move |_| (Self::is_cell_renderer(c) && Self::is_cell_renderer_background_changed(c)).then(|| c.foreground()).flatten()));
        let b = ui.into_component();
        b.set_name(Some("ComboBox.arrowButton"));
        b.set_enabled(c.is_enabled());
        b.set_focusable(false);
        b.put_client_property("doNotCancelPopup", Value::str("HidePopupKey"));
        crate::ui::add_event_handler(
            b,
            Rc::new(move |b, e| {
                if let Event::Mouse(m) = e {
                    if matches!(m.kind, MouseEventKind::Pressed | MouseEventKind::Dragged | MouseEventKind::Released) {
                        combo::handle_mouse(c, &m.translated(b.x(), b.y()));
                    }
                }
                false
            }),
        );
        c.add(b);
        self.arrow_button.set(Some(b));
    }

    fn update_arrow_button_style(&self, c: Component) {
        let Some(b) = self.arrow_button.get() else { return };
        let mac = self.is_mac_style();
        let editable = c.prop_bool("editable");
        with_arrow(b, |a| {
            *a.style.borrow_mut() = ArrowStyle {
                arrow_type: self.s.arrow_type.get(),
                foreground: self.s.button_arrow_color.get(),
                disabled_foreground: self.s.button_disabled_arrow_color.get(),
                hover_foreground: self.s.button_hover_arrow_color.get(),
                pressed_foreground: self.s.button_pressed_arrow_color.get(),
                ..ArrowStyle::default()
            };
            a.arrow_width.set(if !mac {
                DEFAULT_ARROW_WIDTH
            } else if b.width() % 2 == 0 {
                6
            } else {
                7
            });
            a.arrow_thickness.set(if mac { 1.5 } else { 1.0 });
            a.round_border_auto_x_offset.set(!mac);
            a.double_arrow.set(mac && !editable);
        });
    }

    //---- editor ----

    fn configure_editor(&self, c: Component) {
        let Some(e) = c.combo_editor() else { return };
        if e.kind().is_text_field() {
            e.set_prop("columns", self.s.editor_columns.get());
            // remove default text field border from editor
            // (use non-UIResource border to avoid that it is replaced when updating UI of editor)
            if e.border_prop().is_replaceable() {
                e.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
            }
        }
        // explicitly make non-opaque
        e.set_opaque(false);
        e.set_left_to_right(c.is_left_to_right());
        self.update_editor_padding(c);
        self.update_editor_colors(c);
        if system_info::is_macos() && e.kind().is_text_component() {
            // delegate actions from editor text field to combo box, which is necessary
            // because text field on macOS already handle those keys
            crate::ui::add_event_handler(
                e,
                Rc::new(move |_, ev| match ev {
                    Event::Key(k) if k.modifiers == 0 && matches!(k.key.as_str(), "UP" | "KP_UP" | "DOWN" | "KP_DOWN" | "HOME" | "END") => c.is_alive() && combo::handle_key(c, k),
                    _ => false,
                }),
            );
        }
    }
    fn update_editor_padding(&self, c: Component) {
        let Some(e) = c.combo_editor().filter(|e| e.kind().is_text_field()) else { return };
        let i = e.insets();
        let mut p = self.base.padding.get();
        if i != Insets::default() {
            // if text field has custom border, subtract text field insets from padding
            let f = |p: i32, i: i32| unscale((scale(p) - i).max(0));
            p = Insets::new(f(p.top, i.top), f(p.left, i.left), f(p.bottom, i.bottom), f(p.right, i.right));
        }
        e.put_client_property(TEXT_FIELD_PADDING, Value::Insets(p));
    }
    fn update_editor_colors(&self, c: Component) {
        // use non-UIResource colors because when SwingUtilities.updateComponentTreeUI()
        // is used, then the editor is updated after the combobox and the
        // colors are again replaced with default colors
        let Some(e) = c.combo_editor() else { return };
        let text = e.kind().is_text_component();
        e.set_foreground(self.foreground(c, text || e.is_enabled()));
        if text {
            e.set_prop("disabledTextColor", self.foreground(c, false).map(Value::color).unwrap_or(Value::Null));
        }
    }

    //---- colors ----

    fn background(&self, c: Component, enabled: bool) -> Option<Color> {
        if !enabled {
            return self.s.disabled_background.color();
        }
        // always use background color explicitly set by application
        let bg = c.background_prop();
        if bg.value.is_some() && !bg.ui_resource && !bg.styled {
            return bg.value;
        }
        // focused
        if self.s.focused_background.is_some() && is_permanent_focus_owner(c) {
            return self.s.focused_background.color();
        }
        if self.s.editable_background.is_some() && c.prop_bool("editable") {
            return self.s.editable_background.color();
        }
        c.background()
    }
    fn foreground(&self, c: Component, enabled: bool) -> Option<Color> {
        if enabled {
            c.foreground()
        } else {
            self.s.disabled_foreground.color()
        }
    }

    //---- sizes ----

    fn list(&self, c: Component) -> Component {
        c.combo_popup().map(|p| p.list).unwrap_or(c)
    }

    fn renderer_size(&self, c: Component, v: &Value) -> Dimension {
        let l = self.list(c);
        let r = renderer_component(c, l, v, CellState { index: INDEX_NONE, selected: false, focused: false });
        r.put_client_property(KEY_MAC_STYLE_HINT, Value::Null);
        CellPaddingBorder::install(r, self.base.padding.get(), 0);
        r.set_font(c.font());
        renderer::renderer_size(r, l)
    }

    /// Size of the largest item.
    fn display_size(&self, c: Component) -> Dimension {
        if let Some(d) = self.display_size.get() {
            return d;
        }
        let editable = c.prop_bool("editable");
        let editor = c.combo_editor().filter(|_| editable).map(|e| e.preferred_size()).unwrap_or_default();
        let items = c.combo_items();
        let d = if let Some(p) = c.prototype_display_value() {
            self.renderer_size(c, &p).union(editor)
        } else if items.is_empty() {
            let d = self.renderer_size(c, &Value::str(" ")).union(editor);
            if editable && editor.width > 100 {
                Dimension::new(editor.width, d.height)
            } else {
                d
            }
        } else {
            items.iter().fold(editor, |d, v| d.union(self.renderer_size(c, v)))
        };
        self.display_size.set(Some(d));
        d
    }

    /// Bounds of the value (`BasicComboBoxUI.rectangleForCurrentValue()`).
    fn value_rect(&self, c: Component) -> Rectangle {
        let i = c.insets();
        let (w, h) = (c.width(), c.height());
        let bw = self.arrow_button.get().map(|b| b.width()).unwrap_or(h - i.height());
        Rectangle::new(if c.is_left_to_right() { i.left } else { i.left + bw }, i.top, w - i.width() - bw, h - i.height())
    }

    fn paint_current_value(&self, g: &mut Graphics2D, c: Component) {
        let r = self.value_rect(c);
        let l = self.list(c);
        let v = c.selected_item();
        let rc = renderer_component(c, l, &v, CellState { index: INDEX_NONE, selected: false, focused: false });
        rc.set_font(c.font());
        rc.set_left_to_right(c.is_left_to_right());
        let enabled = c.is_enabled();
        rc.set_background(self.background(c, enabled));
        rc.set_foreground(self.foreground(c, enabled));
        // make renderer component temporary non-opaque to avoid that renderer paints
        // background outside of border if combobox uses larger arc for edges
        rc.set_opaque(false);
        rc.put_client_property(KEY_MAC_STYLE_HINT, Value::Null);
        CellPaddingBorder::install(rc, self.base.padding.get(), 0);
        renderer::paint_renderer(g, rc, c, r);
        rc.set_opaque(true);
    }

    //---- popup ----

    fn is_popup_over_combo_box(&self, c: Component) -> bool {
        self.is_mac_style() && !c.prop_bool("editable") && c.combo_len() > 0 && c.combo_len() as i32 <= c.prop_int("maximumRowCount") && !c.client_property_bool("JComboBox.isPopDown", false)
    }

    fn create_popup(&self, c: Component) {
        combo::dispose_popup(c);
        let p = combo::create_popup(c);
        // make opaque to avoid that background shines thru border (e.g. at 150% scaling)
        p.menu.set_opaque(true);
        // set popup border; use non-UIResource to avoid that it is overwritten when making the popup visible
        if let Some(b) = ui_manager::get_border("PopupMenu.border") {
            p.menu.set_border(Some(b));
        }
        p.list.set_list_renderer(Some(Rc::new(move |l, v, st| {
            let r = renderer_component(c, l, v, st);
            r.set_left_to_right(c.is_left_to_right());
            with_ui::<FlatComboBoxUI, _>(c, |ui| {
                let hint = if ui.is_popup_over_combo_box(c) { c.selected_index().map(|s| st.index == s) } else { None };
                r.put_client_property(KEY_MAC_STYLE_HINT, hint.map(Value::Bool).unwrap_or(Value::Null));
                CellPaddingBorder::install(r, ui.base.padding.get(), java_round(fuu::border_focus_width(c)));
            });
            r
        })));
        self.update_popup(c);
    }

    fn update_popup(&self, c: Component) {
        let Some(ComboPopup { menu, scroll_pane, list }) = c.combo_popup() else { return };
        let ltr = c.is_left_to_right();
        for x in [menu, scroll_pane, list] {
            x.set_left_to_right(ltr);
        }
        list.set_font(c.font());
        list.set_foreground(c.foreground());
        list.set_background(self.s.popup_background.color().or(c.background()));
        for k in ["selectionBackground", "selectionForeground"] {
            if let Some(col) = ui_manager::get_color(&format!("ComboBox.{k}")) {
                list.set_prop(k, Value::color(col));
            }
        }
        // set popup background because it may shine thru when scaled (e.g. at 150%)
        menu.set_background(list.background());
        if let Some(v) = scroll_pane.viewport() {
            v.set_background(list.background());
        }
        scroll_pane.set_prop("viewportBorder", self.s.popup_insets.get().map(|i| Value::Border(Rc::new(FlatEmptyBorder::new(i)))).unwrap_or(Value::Null));
        scroll_pane.set_opaque(false);
        with_ui::<FlatListUI, _>(list, |ui| {
            ui.s.selection_insets.set(self.s.selection_insets.get());
            ui.s.selection_arc.set(self.s.selection_arc.get());
        });
        list::update_layout_state(list);
    }
}

impl ComponentUI for FlatComboBoxUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "ComboBox.");
        install_border(c, "ComboBox.");
        crate::ui::install_opaque(c, false);
        c.put_client_property("doNotCancelPopup", Value::str("HidePopupKey"));
        // set maximumRowCount
        let n = ui_manager::get_int("ComboBox.maximumRowCount");
        if n > 0 && !c.is_prop_set("maximumRowCount") {
            c.install_prop("maximumRowCount", n);
        }
        self.create_popup(c);
        combo::update_editor(c);
        self.create_arrow_button(c);
        self.configure_editor(c);
        self.update_arrow_button_style(c);
    }
    fn uninstall_ui(&self, c: Component) {
        if let Some(b) = self.arrow_button.take() {
            b.dispose();
        }
        combo::dispose_popup(c);
    }

    fn update(&self, g: &mut Graphics2D, c: Component) {
        let mut focus_width = fuu::border_focus_width(c);
        let mut arc = fuu::border_arc(c);
        let mut paint_background = true;
        // check whether used as cell renderer
        let cell_renderer = Self::is_cell_renderer(c);
        if cell_renderer {
            focus_width = 0.0;
            arc = 0.0;
            paint_background = Self::is_cell_renderer_background_changed(c);
        }
        // fill background if opaque to avoid garbage if user sets opaque to true
        if c.is_opaque() && (focus_width > 0.0 || arc > 0.0) {
            fuu::paint_parent_background(g, c);
        }
        let old = fuu::set_rendering_hints(g);
        let (width, height) = (c.width(), c.height());
        let button = self.arrow_button.get();
        let (arrow_x, arrow_width) = button.map(|b| (b.x(), b.width())).unwrap_or_default();
        let button_visible = button.is_some_and(|b| b.is_visible());
        let style = self.s.button_style.get();
        let mac = self.is_mac_style();
        let paint_button = (c.prop_bool("editable") || style.as_deref() == Some("button")) && style.as_deref() != Some("none") && !mac;
        let enabled = c.is_enabled();
        let ltr = c.is_left_to_right();
        // paint background
        if paint_background || c.is_opaque() {
            if let Some(bg) = self.background(c, enabled) {
                g.set_color(bg);
                fuu::paint_component_background(g, 0, 0, width, height, focus_width, arc);
            }
            // paint arrow button background
            if enabled && !cell_renderer && button_visible {
                let focused = is_permanent_focus_owner(c);
                let color = if paint_button {
                    self.s.button_focused_editable_background.color().filter(|_| focused).or_else(|| self.s.button_editable_background.color())
                } else if focused && (self.s.button_focused_background.is_some() || self.s.focused_background.is_some()) {
                    self.s.button_focused_background.color().or_else(|| self.s.focused_background.color())
                } else {
                    self.s.button_background.color()
                };
                if let Some(color) = color {
                    g.set_color(color);
                    if mac {
                        let i = c.insets();
                        let gap = scale(2);
                        fuu::paint_component_background(g, arrow_x + gap, i.top + gap, arrow_width - gap * 2, height - i.height() - gap * 2, 0.0, arc - focus_width);
                    } else {
                        g.save();
                        if ltr {
                            g.clip_rect_i(arrow_x, 0, width - arrow_x, height);
                        } else {
                            g.clip_rect_i(0, 0, arrow_x + arrow_width, height);
                        }
                        fuu::paint_component_background(g, 0, 0, width, height, focus_width, arc);
                        g.restore();
                    }
                }
            }
            // paint vertical line between value and arrow button
            if paint_button && button_visible {
                let sep = if enabled { self.s.button_separator_color.color() } else { self.s.button_disabled_separator_color.color() };
                let lw = self.s.button_separator_width.get();
                if let Some(sep) = sep.filter(|_| lw > 0.0) {
                    g.set_color(sep);
                    let lw = scale_f(lw);
                    let lx = if ltr { arrow_x as f32 } else { (arrow_x + arrow_width) as f32 - lw };
                    g.fill_rect_f(lx, focus_width, lw, height as f32 - 1.0 - focus_width * 2.0);
                }
            }
        }
        fuu::reset_rendering_hints(g, old);
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        if !c.prop_bool("editable") {
            self.paint_current_value(g, c);
        }
    }

    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        self.minimum_size(c)
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        let d = self.display_size(c);
        let i = c.insets();
        let fw = java_round(fuu::border_focus_width(c) * 2.0);
        let w = d.width + d.height + i.width();
        Some(Dimension::new(w.max(scale(fuu::minimum_width(c, self.s.minimum_width.get())) + fw), d.height + i.height()))
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        Some(Dimension::new(i16::MAX as i32, i16::MAX as i32))
    }
    fn baseline(&self, c: Component, w: i32, h: i32) -> i32 {
        let i = c.insets();
        let h = h - i.height();
        let b = if c.prop_bool("editable") {
            c.combo_editor().map(|e| e.baseline(w, h)).unwrap_or(-1)
        } else {
            let v = c.prototype_display_value().or_else(|| c.combo_item(0)).unwrap_or(Value::Null);
            let r = renderer_component(c, self.list(c), &v, CellState { index: INDEX_NONE, selected: false, focused: false });
            if r.kind() == Kind::Label && r.text().is_empty() {
                r.set_text(" ");
            }
            r.set_font(c.font());
            CellPaddingBorder::uninstall(r);
            r.baseline(w, h)
        };
        if b > 0 {
            b + i.top
        } else {
            b
        }
    }
    fn layout(&self, c: Component) -> bool {
        let i = c.insets();
        let (w, h) = (c.width(), c.height());
        if let Some(b) = self.arrow_button.get() {
            // limit button width to height of a raw combobox (without insets)
            let p = self.base.padding.get();
            let max = c.font_metrics().height() + scale(p.top) + scale(p.bottom);
            let min = max * 3 / 4;
            let bh = h - i.height();
            let bw = bh.max(min).min(max);
            b.set_bounds(Rectangle::new(if c.is_left_to_right() { w - i.right - bw } else { i.left }, i.top, bw, bh));
            self.update_arrow_button_style(c);
        }
        if let Some(e) = c.combo_editor() {
            e.set_bounds(self.value_rect(c));
        }
        true
    }

    fn combo_popup_bounds(&self, c: Component) -> Option<Rectangle> {
        let p = c.combo_popup()?;
        let pi = p.menu.insets();
        // reduce the width of the scroll pane by the insets so that the popup is the same width as the combo box
        let mut pw = c.width() - pi.width();
        let ph = combo::popup_height_for_row_count(c, p, c.prop_int("maximumRowCount"));
        let (mut px, mut py) = (0, c.height());
        // get maximum display size of all items and add border insets
        let mut dw = self.display_size(c).width + p.scroll_pane.insets().width() + scroll::viewport_border_insets(p.scroll_pane).width();
        let over = self.is_popup_over_combo_box(c).then(|| c.selected_index()).flatten();
        if over.is_some() {
            dw += MacCheckedItemIcon.icon_width() + scale(MAC_STYLE_GAP);
        }
        // add width of vertical scroll bar
        if let Some(sb) = p.scroll_pane.vertical_scroll_bar() {
            dw += sb.preferred_size().width;
        }
        // make popup wider if necessary
        let pw0 = pw;
        if dw > pw {
            dw = dw.min(popup::screen_bounds(c).width);
            let diff = dw - pw;
            pw = dw;
            if !c.is_left_to_right() {
                px -= diff;
            }
        }
        if let (Some(sel), Some(cell)) = (over, list::cell_bounds(p.list, 0)) {
            // place popup over combobox: put selected item over the combobox
            let (ci, li) = (c.insets(), p.list.insets());
            py -= cell.height * (sel as i32 + 1) + ci.top + li.top + pi.top;
            // position popup slightly to the left so that the item text is aligned
            let offset = (pw - pw0).min(MacCheckedItemIcon.icon_width()) + scale(4);
            if c.is_left_to_right() {
                px -= offset + ci.right + li.right;
            } else {
                px += offset + ci.left + li.left;
            }
            return Some(Rectangle::new(px, py, pw, ph));
        }
        Some(combo::fit_popup_bounds(c, Rectangle::new(px, py, pw, ph), pi.height()))
    }

    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        self.display_size.set(None);
        if let Some(p) = c.combo_popup() {
            list::update_layout_state(p.list);
        }
        match name {
            "editable" => {
                combo::update_editor(c);
                self.update_arrow_button_style(c);
                c.revalidate();
                c.repaint();
            }
            "editor" => self.configure_editor(c),
            "enabled" => {
                for x in c.children() {
                    x.set_enabled(c.is_enabled());
                }
                self.update_editor_colors(c);
            }
            "foreground" => {
                self.update_editor_colors(c);
                self.update_popup(c);
            }
            "background" => self.update_popup(c),
            "font" => {
                if let Some(e) = c.combo_editor() {
                    e.set_font_ex(c.font(), true);
                }
                self.update_popup(c);
                c.revalidate();
            }
            "componentOrientation" => {
                if let Some(e) = c.combo_editor() {
                    e.set_left_to_right(c.is_left_to_right());
                }
                self.update_popup(c);
            }
            PLACEHOLDER_TEXT | COMPONENT_ROUND_RECT | OUTLINE => c.repaint(),
            MINIMUM_WIDTH => c.revalidate(),
            _ => {}
        }
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        combo::perform_action(c, action)
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        if let Event::Mouse(m) = e {
            match m.kind {
                MouseEventKind::Entered => self.hover.set(true),
                MouseEventKind::Exited => self.hover.set(false),
                MouseEventKind::Pressed => self.pressed.set(true),
                MouseEventKind::Released => self.pressed.set(false),
                _ => {}
            }
            if !matches!(m.kind, MouseEventKind::Moved | MouseEventKind::Dragged) && !c.prop_bool("editable") {
                if let Some(b) = self.arrow_button.get() {
                    b.repaint();
                }
            }
        }
        combo::handle_event(c, e)
    }

    fn style_type(&self, _c: Component) -> Option<String> {
        Some("ComboBox".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s, &self.base]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        styling::apply_to_fields_or_border(&self.style_fields(), c, key, value)
    }
    fn style_applied(&self, c: Component) {
        self.display_size.set(None);
        self.update_editor_padding(c);
        if let Some(e) = c.combo_editor().filter(|e| e.kind().is_text_field()) {
            e.set_prop("columns", self.s.editor_columns.get());
        }
        self.update_arrow_button_style(c);
        self.update_popup(c);
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut v = styling::infos_chain(&self.style_fields());
        styling::add_border_infos(&mut v, c);
        v
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        styling::value_chain(&self.style_fields(), key).or_else(|| c.border().and_then(|b| b.styleable_value(key)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
