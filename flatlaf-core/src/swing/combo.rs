//! Combo boxes (`JComboBox`, `BasicComboBoxEditor` and the behavior of `BasicComboBoxUI`
//! and `BasicComboPopup`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::list::{self, configure_default_renderer, CellState, ListCellRenderer};
use super::menu::PopupMenuEvent;
use super::renderer::{self, value_text};
use super::scroll;
use super::selection::SelectionMode;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::laf::input_maps;
use crate::style_fields;
use crate::ui::component::{Component, Kind, ListenerKind};
use crate::ui::event::{Event, KeyEvent, KeyEventKind, MouseEvent, MouseEventKind};
use crate::ui::timer;
use crate::util::geom::{Point, Rectangle};

/// Index passed to renderers for the value shown in the combo box itself (`-1` in Swing).
pub const INDEX_NONE: usize = usize::MAX;

style_fields! {
    /// Properties of combo boxes.
    pub struct ComboBoxProps {
        "editable" editable: bool = false,
        "maximumRowCount" maximum_row_count: i32 = 8,
        "lightWeightPopupEnabled" light_weight_popup_enabled: bool = true,
    }
}

/// Parts of the popup of a combo box.
#[derive(Clone, Copy)]
pub struct ComboPopup {
    pub menu: Component,
    pub scroll_pane: Component,
    pub list: Component,
}

/// Data model and state of a combo box.
pub struct ComboModel {
    items: RefCell<Vec<Value>>,
    selected: RefCell<Value>,
    prototype: RefCell<Option<Value>>,
    renderer: RefCell<Option<ListCellRenderer>>,
    default_renderer: Cell<Option<Component>>,
    pub(crate) popup: Cell<Option<ComboPopup>>,
    editor_value: RefCell<Value>,
    typed: RefCell<(String, Option<Instant>)>,
    last_key: Cell<Option<Instant>>,
    has_entered: Cell<bool>,
    auto_scroll: Cell<Option<u64>>,
}

pub(crate) fn init(c: Component) {
    c.set_model(Rc::new(ComboModel {
        items: RefCell::default(),
        selected: RefCell::new(Value::Null),
        prototype: RefCell::new(None),
        renderer: RefCell::new(None),
        default_renderer: Cell::new(None),
        popup: Cell::new(None),
        editor_value: RefCell::new(Value::Null),
        typed: RefCell::default(),
        last_key: Cell::new(None),
        has_entered: Cell::new(false),
        auto_scroll: Cell::new(None),
    }));
}

pub(crate) fn dispose(c: Component) {
    if let Some(m) = c.model::<ComboModel>() {
        dispose_popup(c);
        if let Some(r) = m.default_renderer.take() {
            r.dispose();
        }
    }
}

pub(crate) fn dispose_popup(c: Component) {
    let m = model(c);
    stop_auto_scroll(&m);
    if let Some(p) = m.popup.take().filter(|p| p.menu.is_alive()) {
        p.menu.hide_popup();
        p.menu.dispose();
    }
}

fn model(c: Component) -> Rc<ComboModel> {
    c.model::<ComboModel>().expect("combo box model")
}

impl Component {
    /// Creates a combo box; the first item is selected.
    pub fn combo_box<T: Into<Value>>(items: impl IntoIterator<Item = T>) -> Component {
        let c = Component::new(Kind::ComboBox);
        c.set_combo_items(items.into_iter().map(Into::into).collect());
        c
    }
    pub fn combo_items(self) -> Vec<Value> {
        model(self).items.borrow().clone()
    }
    pub fn combo_item(self, i: usize) -> Option<Value> {
        model(self).items.borrow().get(i).cloned()
    }
    pub fn combo_len(self) -> usize {
        model(self).items.borrow().len()
    }
    /// Sets the items and selects the first one.
    pub fn set_combo_items(self, items: Vec<Value>) {
        let first = items.first().cloned().unwrap_or(Value::Null);
        *model(self).items.borrow_mut() = items;
        items_changed(self);
        self.fire_property_change("model", &Value::Null, &Value::Null);
        select_value(self, first);
    }
    pub fn insert_combo_item(self, i: usize, v: impl Into<Value>) {
        let m = model(self);
        let v = v.into();
        let first = {
            let mut it = m.items.borrow_mut();
            it.insert(i, v.clone());
            it.len() == 1
        };
        items_changed(self);
        self.fire_property_change("model", &Value::Null, &Value::Null);
        // DefaultComboBoxModel.addElement() selects first item
        if first && m.selected.borrow().is_null() {
            select_value(self, v);
        }
    }
    pub fn add_combo_item(self, v: impl Into<Value>) {
        self.insert_combo_item(self.combo_len(), v);
    }
    pub fn remove_combo_item(self, i: usize) {
        let m = model(self);
        let sel = self.selected_index();
        m.items.borrow_mut().remove(i);
        items_changed(self);
        self.fire_property_change("model", &Value::Null, &Value::Null);
        if sel == Some(i) {
            // DefaultComboBoxModel.removeElementAt()
            let v = self.combo_item(if i == 0 { 0 } else { i - 1 }).unwrap_or(Value::Null);
            select_value(self, v);
        }
    }
    /// Selected value (or the edited value of an editable combo box).
    pub fn selected_item(self) -> Value {
        model(self).selected.borrow().clone()
    }
    /// Selects a value (`JComboBox.setSelectedItem()`).
    pub fn set_selected_item(self, v: impl Into<Value>) {
        let v = v.into();
        // must be in the list if not editable
        if !v.is_null() && !self.prop_bool("editable") && !model(self).items.borrow().contains(&v) {
            return;
        }
        select_value(self, v);
        self.fire(ListenerKind::Action);
    }
    /// Sets the renderer; `None` uses the default renderer. The index passed to the
    /// renderer is [`INDEX_NONE`] when painting the combo box itself.
    pub fn set_combo_renderer(self, r: Option<ListCellRenderer>) {
        *model(self).renderer.borrow_mut() = r;
        self.fire_property_change("renderer", &Value::Null, &Value::Null);
        items_changed(self);
    }
    /// Value used to calculate the size of the combo box (`JComboBox.setPrototypeDisplayValue()`).
    pub fn set_prototype_display_value(self, v: Option<Value>) {
        *model(self).prototype.borrow_mut() = v;
        self.fire_property_change("prototypeDisplayValue", &Value::Null, &Value::Null);
        self.revalidate();
    }
    pub fn prototype_display_value(self) -> Option<Value> {
        model(self).prototype.borrow().clone()
    }
    /// Editor component of an editable combo box.
    pub fn combo_editor(self) -> Option<Component> {
        self.children().into_iter().find(|c| c.layout_constraints().is_some_and(|k| k.as_str() == Some(EDITOR)))
    }
    /// Value in the editor (`ComboBoxEditor.getItem()`).
    pub fn combo_editor_item(self) -> Value {
        let Some(e) = self.combo_editor().filter(|e| e.kind().is_text_component()) else { return self.selected_item() };
        let t = e.text();
        let old = model(self).editor_value.borrow().clone();
        if value_text(&old) == t {
            old
        } else {
            Value::str(&t)
        }
    }
    fn set_combo_editor_item(self, v: &Value) {
        if let Some(e) = self.combo_editor().filter(|e| e.kind().is_text_component()) {
            *model(self).editor_value.borrow_mut() = v.clone();
            let t = value_text(v);
            if e.text() != t {
                e.set_text(&t);
            }
        }
    }
    pub fn is_combo_popup_visible(self) -> bool {
        popup(self).is_some_and(|p| p.menu.is_popup_visible())
    }
    /// Shows or hides the popup (`JComboBox.setPopupVisible()`).
    pub fn set_combo_popup_visible(self, v: bool) {
        if v == self.is_combo_popup_visible() {
            return;
        }
        let Some(p) = popup(self) else { return };
        if v {
            if self.is_enabled() && self.window().is_some() {
                show_popup(self, p);
            }
        } else {
            p.menu.hide_popup();
        }
    }
    /// Popup menu that contains the list.
    pub fn combo_popup(self) -> Option<ComboPopup> {
        popup(self)
    }
}

/// Layout constraint of the editor.
pub const EDITOR: &str = "Editor";

pub fn selected_index(c: Component) -> Option<usize> {
    let m = model(c);
    let s = m.selected.borrow();
    let i = m.items.borrow().iter().position(|v| *v == *s);
    i
}
pub fn set_selected_index(c: Component, i: Option<usize>) {
    match i {
        None => {
            select_value(c, Value::Null);
            c.fire(ListenerKind::Action);
        }
        Some(i) => {
            if let Some(v) = c.combo_item(i) {
                select_value(c, v);
                c.fire(ListenerKind::Action);
            }
        }
    }
}

fn select_value(c: Component, v: Value) {
    let m = model(c);
    let changed = *m.selected.borrow() != v;
    if changed {
        *m.selected.borrow_mut() = v.clone();
    }
    c.set_combo_editor_item(&v);
    if changed {
        if let Some(p) = m.popup.get() {
            sync_list_selection(c, p);
        }
        c.repaint();
        c.fire(ListenerKind::Selection);
    }
}

fn items_changed(c: Component) {
    let m = model(c);
    if let Some(p) = m.popup.get() {
        p.list.set_list_items(c.combo_items());
        sync_list_selection(c, p);
    }
    c.fire_property_change("model", &Value::Null, &Value::Null);
    c.revalidate();
    c.repaint();
}

fn sync_list_selection(c: Component, p: ComboPopup) {
    match selected_index(c) {
        Some(i) => {
            p.list.set_selected_index(Some(i));
            p.list.ensure_index_is_visible(i);
        }
        None => p.list.list_selection().clear(),
    }
}

/// Configures the renderer for a value; `list` provides colors and font.
pub fn renderer_component(c: Component, list: Component, value: &Value, st: CellState) -> Component {
    let m = model(c);
    let custom = m.renderer.borrow().clone();
    match custom {
        Some(f) => f(list, value, st),
        None => {
            let r = m.default_renderer.get().unwrap_or_else(|| {
                let r = renderer::new_default_renderer();
                m.default_renderer.set(Some(r));
                r
            });
            renderer::attach(r, list);
            configure_default_renderer(r, list, value, st);
            r
        }
    }
}

//---- editor ----

/// Creates or removes the editor (`BasicComboBoxUI.addEditor()/removeEditor()`).
pub(crate) fn update_editor(c: Component) {
    match (c.prop_bool("editable"), c.combo_editor()) {
        (true, None) => {
            let e = Component::new(Kind::TextField);
            e.set_name(Some("ComboBox.textField"));
            // UIResource border is replaced by delegate
            e.on_action(move |e| {
                if let Some(c) = e.parent().filter(|p| p.kind() == Kind::ComboBox) {
                    editor_action(c);
                }
            });
            set_editor(c, e);
        }
        (false, Some(e)) => e.dispose(),
        _ => {}
    }
}

/// Replaces the editor component of an editable combo box.
pub fn set_editor(c: Component, e: Component) {
    if let Some(o) = c.combo_editor() {
        o.dispose();
    }
    c.add_with(e, Value::str(EDITOR));
    e.set_enabled(c.is_enabled());
    c.set_combo_editor_item(&c.selected_item());
    crate::ui::add_event_handler(
        e,
        Rc::new(move |_, ev| {
            if let Event::Focus(f) = ev {
                if !f.gained && !f.temporary && c.is_alive() {
                    focus_lost(c);
                }
                c.repaint();
            }
            false
        }),
    );
    c.fire_property_change("editor", &Value::Null, &Value::Null);
    c.revalidate();
    c.repaint();
}

/// `JComboBox.actionPerformed()`: commits the value of the editor.
fn editor_action(c: Component) {
    c.set_combo_popup_visible(false);
    select_value(c, c.combo_editor_item());
    c.fire(ListenerKind::Action);
}

fn focus_lost(c: Component) {
    if c.combo_editor().is_some() {
        let item = c.combo_editor_item();
        if value_text(&item) != value_text(&c.selected_item()) {
            editor_action(c);
        }
    }
    c.set_combo_popup_visible(false);
}

//---- popup ----

fn popup(c: Component) -> Option<ComboPopup> {
    model(c).popup.get()
}

/// Creates the popup (`BasicComboPopup`). Colors, borders and renderer are set by the delegate.
pub(crate) fn create_popup(c: Component) -> ComboPopup {
    let list = Component::new(Kind::List);
    list.set_name(Some("ComboBox.list"));
    list.set_list_items(c.combo_items());
    list.set_selection_mode(SelectionMode::Single);
    list.set_focusable(false);
    list.set_border(None);
    let scroll_pane = Component::scroll_pane(list);
    scroll_pane.set_name(Some("ComboBox.scrollPane"));
    if let Some(p) = scroll_pane.props::<scroll::ScrollPaneProps>() {
        p.hsb_policy.set(scroll::NEVER);
    }
    scroll_pane.set_focusable(false);
    scroll_pane.set_border(None);
    let menu = Component::new(Kind::PopupMenu);
    menu.set_name(Some("ComboPopup.popup"));
    menu.put_client_property(crate::ui::popup::KEY_COMBO_POPUP, Value::Bool(true));
    menu.set_invoker(Some(c));
    menu.add(scroll_pane);
    menu.add_popup_menu_listener(move |_, e| {
        if e == PopupMenuEvent::WillBecomeInvisible && c.is_alive() {
            stop_auto_scroll(&model(c));
        }
        if c.is_alive() {
            c.repaint();
        }
    });
    crate::ui::add_event_handler(list, Rc::new(move |_, e| c.is_alive() && list_event(c, e)));
    let p = ComboPopup { menu, scroll_pane, list };
    model(c).popup.set(Some(p));
    sync_list_selection(c, p);
    p
}

fn show_popup(c: Component, p: ComboPopup) {
    let first_show = p.list.height() == 0;
    sync_list_selection(c, p);
    let Some(bounds) = c.ui().and_then(|ui| ui.combo_popup_bounds(c)) else { return };
    p.scroll_pane.set_preferred_size(Some(bounds.size()));
    p.scroll_pane.set_maximum_size(Some(bounds.size()));
    p.scroll_pane.set_minimum_size(Some(bounds.size()));
    p.list.revalidate();
    p.menu.show_popup(c, bounds.x, bounds.y);
    match selected_index(c) {
        Some(i) if first_show => {
            // when the popup is shown the first time, scroll the selected item to the center
            let max = c.prop_int("maximumRowCount").max(0) as usize;
            let y = if i < max { 0 } else { list::cell_bounds(p.list, i.saturating_sub(max / 2)).map(|r| r.y).unwrap_or(0) };
            let y = y.min(p.list.height() - scroll::visible_rect(p.list).height).max(0);
            p.scroll_pane.set_view_position(Point::new(0, y));
        }
        Some(i) => p.list.ensure_index_is_visible(i),
        None => {}
    }
    c.repaint();
}

/// `BasicComboPopup.computePopupBounds()`: moves the popup above the combo box if there is
/// not enough space below it.
pub fn fit_popup_bounds(c: Component, r: Rectangle, popup_insets_height: i32) -> Rectangle {
    let s = crate::ui::popup::screen_bounds(c);
    let o = crate::ui::popup::to_window(c, Point::new(0, 0));
    let h = r.height + popup_insets_height;
    let (top, bottom) = (s.y - o.y, s.y + s.height - o.y);
    if r.y + h > bottom {
        if h <= -top {
            // popup goes above
            return Rectangle::new(r.x, -h, r.width, r.height);
        }
        // a full screen height popup
        return Rectangle::new(r.x, top + ((s.height - h) / 2).max(0), r.width, r.height.min(s.height - popup_insets_height));
    }
    r
}

/// Height of the first rows of the list.
pub fn popup_height_for_row_count(c: Component, p: ComboPopup, max_row_count: i32) -> i32 {
    let n = (max_row_count.max(0) as usize).min(c.combo_len());
    let h: i32 = (0..n).filter_map(|i| list::cell_bounds(p.list, i)).map(|r| r.height).sum();
    let h = if h == 0 { c.height() } else { h };
    h + p.scroll_pane.insets().height() + scroll::viewport_border_insets(p.scroll_pane).height()
}

/// Selects the list item at a location without changing the selection of the combo box.
fn select_at(p: ComboPopup, pt: Point) {
    if let Some(i) = list::location_to_index(p.list, pt) {
        if p.list.selected_index() != Some(i) {
            p.list.set_selected_index(Some(i));
        }
    }
}

fn commit_list_selection(c: Component, p: ComboPopup) {
    // JList clears nothing here: no selection is set if list is empty
    let i = p.list.selected_index();
    set_selected_index(c, i);
    c.set_combo_popup_visible(false);
    // workaround for cancelling an edited item (JVM bug 4530953)
    c.set_combo_editor_item(&c.selected_item());
}

fn list_event(c: Component, e: &Event) -> bool {
    let (Some(p), Event::Mouse(m)) = (popup(c), e) else { return false };
    match m.kind {
        MouseEventKind::Moved | MouseEventKind::Dragged => select_at(p, m.point()),
        MouseEventKind::Released if m.is_left() => {
            if scroll::visible_rect(p.list).contains_point(m.point()) {
                commit_list_selection(c, p);
            } else {
                c.set_combo_popup_visible(false);
            }
        }
        MouseEventKind::Entered | MouseEventKind::Exited => return false,
        _ => {}
    }
    true
}

fn stop_auto_scroll(m: &ComboModel) {
    if let Some(t) = m.auto_scroll.take() {
        timer::stop(t);
    }
}

/// Mouse events of the combo box and its arrow button (in combo box coordinates).
pub fn handle_mouse(c: Component, m: &MouseEvent) -> bool {
    let md = model(c);
    match m.kind {
        MouseEventKind::Pressed if m.is_left() => {
            if !c.is_enabled() {
                return true;
            }
            c.request_focus();
            let v = c.is_combo_popup_visible();
            c.set_combo_popup_visible(!v);
            true
        }
        MouseEventKind::Dragged => {
            let Some(p) = popup(c).filter(|p| p.menu.is_popup_visible()) else { return true };
            let pt = c.convert_point(m.point(), p.list);
            let r = scroll::visible_rect(p.list);
            if r.contains_point(pt) {
                md.has_entered.set(true);
                stop_auto_scroll(&md);
                select_at(p, pt);
            } else if md.has_entered.get() {
                // auto-scroll
                let down = pt.y >= r.y;
                if md.auto_scroll.get().is_none() {
                    md.auto_scroll.set(Some(timer::start(0, Some(100), move || {
                        if !c.is_alive() {
                            return;
                        }
                        let i = p.list.selected_index().unwrap_or(0);
                        let i = if down { (i + 1).min(p.list.list_len().saturating_sub(1)) } else { i.saturating_sub(1) };
                        p.list.set_selected_index(Some(i));
                        p.list.ensure_index_is_visible(i);
                    })));
                }
            }
            true
        }
        MouseEventKind::Released => {
            stop_auto_scroll(&md);
            if let Some(p) = popup(c).filter(|p| p.menu.is_popup_visible()) {
                if !Rectangle::new(0, 0, c.width() - 1, c.height() - 1).contains_point(m.point()) {
                    if scroll::visible_rect(p.list).contains_point(c.convert_point(m.point(), p.list)) {
                        commit_list_selection(c, p);
                    }
                    c.set_combo_popup_visible(false);
                }
            }
            md.has_entered.set(false);
            true
        }
        _ => false,
    }
}

//---- keyboard ----

fn is_table_cell_editor(c: Component) -> bool {
    c.client_property_bool("JComboBox.isTableCellEditor", false)
}

/// `BasicComboBoxUI.selectNextPossibleValue()` and `selectPreviousPossibleValue()`
fn select_step(c: Component, d: i32) {
    let visible = c.is_combo_popup_visible();
    let list = popup(c).map(|p| p.list);
    let cur = if visible { list.and_then(|l| l.selected_index()) } else { selected_index(c) };
    let next = cur.map(|i| i as i32).unwrap_or(-1) + d;
    if next < 0 || next >= c.combo_len() as i32 {
        return;
    }
    navigate_to(c, next as usize, !is_table_cell_editor(c));
}

fn navigate_to(c: Component, i: usize, select: bool) {
    let visible = c.is_combo_popup_visible();
    if let Some(l) = popup(c).map(|p| p.list) {
        l.set_selected_index(Some(i));
        l.ensure_index_is_visible(i);
    }
    if select && !(visible && ui_manager::get_bool("ComboBox.noActionOnKeyNavigation")) {
        set_selected_index(c, Some(i));
    }
    c.repaint();
}

/// Performs an action of `ComboBox.ancestorInputMap`.
pub fn perform_action(c: Component, action: &str) -> bool {
    if !c.is_enabled() {
        return false;
    }
    let visible = c.is_combo_popup_visible();
    match action {
        "hidePopup" => {
            if !visible {
                return false;
            }
            c.set_combo_popup_visible(false);
        }
        "togglePopup" | "spacePopup" => {
            if action == "togglePopup" || !c.prop_bool("editable") {
                c.set_combo_popup_visible(!visible);
            }
        }
        "selectNext" => {
            if visible {
                select_step(c, 1);
            } else {
                c.set_combo_popup_visible(true);
            }
        }
        "selectNext2" | "selectPrevious2" => {
            if (c.prop_bool("editable") || is_table_cell_editor(c)) && !visible {
                c.set_combo_popup_visible(true);
            } else {
                select_step(c, if action == "selectNext2" { 1 } else { -1 });
            }
        }
        "selectPrevious" => {
            if visible {
                select_step(c, -1);
            } else if ui_manager::get_bool("ComboBox.showPopupOnNavigation") {
                c.set_combo_popup_visible(true);
            }
        }
        "homePassThrough" | "endPassThrough" | "pageUpPassThrough" | "pageDownPassThrough" => {
            let n = c.combo_len();
            if n > 0 {
                let page = c.prop_int("maximumRowCount").max(1) as usize;
                let cur = if visible { popup(c).and_then(|p| p.list.selected_index()) } else { selected_index(c) };
                let i = match action {
                    "homePassThrough" => 0,
                    "endPassThrough" => n - 1,
                    "pageUpPassThrough" => cur.unwrap_or(0).saturating_sub(page),
                    _ => (cur.map(|i| i + page).unwrap_or(page - 1)).min(n - 1),
                };
                navigate_to(c, i, true);
            }
        }
        "enterPressed" => {
            if !visible {
                // hide combo box if it is a table cell editor
                if is_table_cell_editor(c) && !c.prop_bool("editable") {
                    set_selected_index(c, selected_index(c));
                    return true;
                }
                // let the default button handle the key
                return false;
            }
            if !c.prop_bool("editable") || ui_manager::get_bool("ComboBox.isEnterSelectablePopup") || is_table_cell_editor(c) {
                if let Some(i) = popup(c).and_then(|p| p.list.selected_index()) {
                    set_selected_index(c, Some(i));
                }
            }
            c.set_combo_popup_visible(false);
        }
        _ => return false,
    }
    true
}

/// `FlatKeySelectionManager` and `BasicComboBoxUI.DefaultKeySelectionManager`
fn key_typed(c: Component, ch: char) -> bool {
    let m = model(c);
    let texts: Vec<String> = m.items.borrow().iter().map(value_text).collect();
    if texts.is_empty() {
        return false;
    }
    let factor = ui_manager::get("ComboBox.timeFactor").as_int().unwrap_or(1000).max(0) as u64;
    let now = Instant::now();
    let paused = m.last_key.replace(Some(now)).is_none_or(|t| now.duration_since(t) >= Duration::from_millis(factor));
    if ch == ' ' && paused && !c.is_combo_popup_visible() {
        c.set_combo_popup_visible(true);
        return true;
    }
    let (prefix, start) = list::type_ahead(&m.typed, ch, selected_index(c));
    match list::next_match(&texts, &prefix, start) {
        Some(i) => {
            set_selected_index(c, Some(i));
            true
        }
        None => false,
    }
}

pub fn handle_key(c: Component, k: &KeyEvent) -> bool {
    match k.kind {
        KeyEventKind::Pressed => {
            let action = if c.is_left_to_right() { None } else { input_maps::lookup_action("ComboBox.ancestorInputMap.RightToLeft", &k.key_stroke()) }
                .or_else(|| input_maps::lookup_action("ComboBox.ancestorInputMap", &k.key_stroke()));
            action.is_some_and(|a| {
                model(c).last_key.set(None);
                perform_action(c, &a)
            })
        }
        KeyEventKind::Typed => {
            use crate::ui::event::modifiers::*;
            match k.ch {
                Some(ch) if !ch.is_control() && k.modifiers & (CTRL | META | ALT) == 0 && c.is_enabled() && !c.prop_bool("editable") => key_typed(c, ch),
                _ => false,
            }
        }
        KeyEventKind::Released => false,
    }
}

pub fn handle_event(c: Component, e: &Event) -> bool {
    match e {
        Event::Mouse(m) => handle_mouse(c, m),
        Event::Key(k) => handle_key(c, k),
        Event::Focus(f) => {
            if f.gained {
                if let Some(e) = c.combo_editor() {
                    e.request_focus();
                }
            } else if !f.temporary && !c.has_focus_within() {
                focus_lost(c);
            }
            c.repaint();
            false
        }
        _ => false,
    }
}
