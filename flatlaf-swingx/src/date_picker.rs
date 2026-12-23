//! Date picker (port of `FlatDatePickerUI` and `FlatDatePickerBorder`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use chrono::NaiveDate;
use flatlaf::component_type;
use flatlaf::ui::set_ui_class;
use flatlaf::defaults::value::UIColor;
use flatlaf::graphics::Graphics2D;
use flatlaf::laf::input_maps::KeyStroke;
use flatlaf::style_fields;
use flatlaf::swing::layout::{FlowAlign, FlowLayout};
use flatlaf::swing::menu::PopupMenuEvent;
use flatlaf::swing::table::{self, ColumnClass, TableCellEditor, TableCellRenderer};
use flatlaf::swing::text::Formatter;
use flatlaf::ui::border::EmptyBorder;
use flatlaf::ui::component::{ListenerKind, SizeKind};
use flatlaf::ui::event::{Event, KeyEventKind};
use flatlaf::ui::flat::arrow_button::{with_arrow, ArrowStyle, FlatArrowButtonUI};
use flatlaf::ui::flat_border::FlatBorder;
use flatlaf::ui::flat_ui_utils::{self as fuu, SOUTH};
use flatlaf::ui::styling::{self, StyleFields, StyleResult};
use flatlaf::ui::{install_colors_and_font, install_opaque, with_ui, ComponentUI, Kind};
use flatlaf::util::ui_scale::{scale_f, scale_insets};
use flatlaf::{ui_manager, Color, Component, Dimension, Insets, Rectangle, Value};

use crate::calendar::{format_date, parse_date, today};
use crate::hyperlink::JXHyperlink;
use crate::month_view::JXMonthView;

const CELL_EDITOR_KEY: &str = "__flatlaf.swingx.cellEditorTable";

struct Data {
    editor: Component,
    month_view: JXMonthView,
    link_panel: Component,
    link: JXHyperlink,
    popup: Component,
    date: Cell<Option<NaiveDate>>,
    link_day: Cell<NaiveDate>,
    formats: RefCell<Vec<String>>,
    editable: Cell<bool>,
    /// whether the date is currently updated
    updating: Cell<bool>,
}

component_type! {
    /// A text field for dates with a button that opens a calendar (`JXDatePicker`).
    ///
    /// Fires [action listeners](Component::on_action) if the user has changed the date
    /// and [change listeners](Component::on_change) if the date has changed.
    JXDatePicker, Data
}

/// Formatter for dates that accepts several patterns (`DatePickerFormatter`).
struct DateFormatter(Vec<String>);

impl Formatter for DateFormatter {
    fn string_to_value(&self, s: &str) -> Option<Value> {
        if s.trim().is_empty() {
            return Some(Value::Null);
        }
        self.0.iter().find_map(|p| parse_date(p, s)).map(|d| Value::Object(Rc::new(d)))
    }
    fn value_to_string(&self, v: &Value) -> String {
        match (v.as_object::<NaiveDate>(), self.0.first()) {
            (Some(d), Some(p)) => format_date(p, *d),
            _ => String::new(),
        }
    }
}

fn date_value(d: Option<NaiveDate>) -> Value {
    d.map_or(Value::Null, |d| Value::Object(Rc::new(d)))
}

impl JXDatePicker {
    /// Creates a date picker; the date may be missing.
    pub fn new(date: Option<NaiveDate>) -> JXDatePicker {
        let c = Component::new_raw(Kind::Custom("DatePickerUI"));
        let formats: Vec<String> = ["EEE MM/dd/yyyy", "MM/dd/yy", "MM/dd"].map(String::from).to_vec();

        let editor = Component::formatted_text_field(Rc::new(DateFormatter(formats.clone())), date_value(date));
        editor.set_name(Some("dateField"));
        editor.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
        editor.set_opaque(false);
        // disable Component.minimumWidth
        editor.set_prop("columns", 1);

        let month_view = JXMonthView::new();
        month_view.set_traversable(true);
        let link_panel = Component::panel(FlowLayout::new(FlowAlign::Center, 5, 5));
        link_panel.set_ui_factory(|_| Rc::new(TodayPanelUI));
        let link = JXHyperlink::new("");
        link_panel.add(link.component());
        let popup = Component::new_popup_menu();
        popup.set_layout(Some(crate::layout::VerticalLayout::new(0)));
        popup.add(month_view.component());
        popup.add(link_panel);

        let p = JXDatePicker::attach(
            c,
            Data {
                editor,
                month_view,
                link_panel,
                link,
                popup,
                date: Cell::new(date),
                link_day: Cell::new(today()),
                formats: RefCell::new(formats),
                editable: Cell::new(true),
                updating: Cell::new(false),
            },
        );
        c.add(editor);
        editor.set_size_filter(move |e, kind, d| {
            // use a fixed date for the minimum width
            let Some(p) = JXDatePicker::of(c).filter(|_| kind != SizeKind::Maximum) else { return d };
            let sample = NaiveDate::from_ymd_opt(2000, 12, 30).map(|d| format_date(&p.formats()[0], d)).unwrap_or_default();
            let fm = e.font_metrics();
            let min = fm.string_width(&sample).max(fm.string_width(&e.text())) + e.insets().width() + 2;
            Dimension::new(e.unfiltered_preferred_size().width.max(min), e.unfiltered_preferred_size().height)
        });
        editor.on_change(move |e| {
            if let Some(p) = JXDatePicker::of(c).filter(|p| !p.data.updating.get()) {
                let d = e.field_value().as_object::<NaiveDate>().copied();
                if d.is_some_and(|d| p.data.month_view.is_unselectable_date(d)) {
                    // reset to previous date
                    e.set_field_value(date_value(p.date()));
                } else if d != p.date() {
                    p.set_date(d);
                    c.fire(ListenerKind::Action);
                }
            }
        });
        p.data.month_view.on_commit(move |m, commit| {
            if let Some(p) = JXDatePicker::of(c) {
                p.hide_popup();
                if commit {
                    p.set_date(m.selection_date());
                    c.fire(ListenerKind::Action);
                    if let Some(t) = c.client_property(CELL_EDITOR_KEY).as_object::<Component>() {
                        t.stop_cell_editing();
                    }
                }
            }
        });
        p.data.link.on_action(move |_| {
            // shows the link day; the second click selects it
            if let Some(p) = JXDatePicker::of(c) {
                let m = &p.data.month_view;
                let d = p.link_day();
                if m.selection_date() == Some(d) {
                    m.commit_selection();
                } else {
                    m.ensure_date_visible(d);
                    m.set_selection_date(Some(d));
                }
            }
        });
        popup.add_popup_menu_listener(move |_, e| {
            if e == PopupMenuEvent::WillBecomeInvisible {
                if let Some(p) = JXDatePicker::of(c) {
                    if p.data.popup.has_focus_within() {
                        p.data.editor.request_focus();
                    }
                }
            }
        });
        c.add_property_listener(Rc::new(move |_, name, _, _| {
            if name == "enabled" {
                if let Some(p) = JXDatePicker::of(c) {
                    p.update_enabled();
                }
            }
        }));
        c.on_dispose(move || {
            if popup.is_alive() {
                popup.dispose();
            }
        });
        p.update_link();
        set_ui_class(c, "DatePickerUI", |_| Rc::new(FlatDatePickerUI::new()));
        p
    }

    pub fn date(&self) -> Option<NaiveDate> {
        self.data.date.get()
    }
    pub fn set_date(&self, d: Option<NaiveDate>) {
        let old = self.data.date.replace(d);
        self.data.updating.set(true);
        self.data.editor.set_field_value(date_value(d));
        self.data.month_view.set_selection_date(d);
        self.data.updating.set(false);
        if old != d {
            self.component.fire(ListenerKind::Change);
        }
    }
    /// Takes over the text of the editor. Returns `false` if it is not a valid date.
    pub fn commit_edit(&self) -> bool {
        self.data.editor.commit_edit()
    }
    /// Restores the text of the current date.
    pub fn cancel_edit(&self) {
        self.set_date(self.date());
    }
    pub fn formats(&self) -> Vec<String> {
        self.data.formats.borrow().clone()
    }
    /// Sets the patterns (like in `java.text.SimpleDateFormat`) used to parse text.
    /// The first one is also used to format dates.
    pub fn set_formats(&self, formats: &[&str]) {
        assert!(!formats.is_empty(), "at least one format is necessary");
        *self.data.formats.borrow_mut() = formats.iter().map(|s| s.to_string()).collect();
        self.data.updating.set(true);
        self.data.editor.set_formatter(Some(Rc::new(DateFormatter(self.formats()))));
        self.data.editor.set_field_value(date_value(self.date()));
        self.data.updating.set(false);
        self.component.revalidate();
    }
    pub fn is_editable(&self) -> bool {
        self.data.editable.get()
    }
    pub fn set_editable(&self, v: bool) {
        self.data.editable.set(v);
        self.data.editor.set_editable(v);
        self.update_enabled();
        // repaint to update background
        self.component.repaint();
    }
    /// The text field.
    pub fn editor(&self) -> Component {
        self.data.editor
    }
    /// The calendar shown in the popup.
    pub fn month_view(&self) -> JXMonthView {
        self.data.month_view.clone()
    }
    /// The panel below the calendar, which contains a link to the current day.
    pub fn link_panel(&self) -> Component {
        self.data.link_panel
    }
    /// The day shown in the link panel; by default today.
    pub fn link_day(&self) -> NaiveDate {
        self.data.link_day.get()
    }
    pub fn set_link_day(&self, d: NaiveDate) {
        self.data.link_day.set(d);
        self.update_link();
    }
    fn update_link(&self) {
        self.data.link.set_text(&format!("Today is  {}", format_date("dd MMMM yyyy", self.link_day())));
    }
    fn update_enabled(&self) {
        let enabled = self.component.is_enabled();
        self.data.editor.set_enabled(enabled);
        with_ui::<FlatDatePickerUI, _>(self.component, |ui| ui.update_button_enabled(enabled));
    }

    /// The popup menu that contains the calendar.
    pub fn popup_menu(&self) -> Component {
        self.data.popup
    }
    pub fn is_popup_visible(&self) -> bool {
        self.data.popup.is_popup_visible()
    }
    pub fn show_popup(&self) {
        let c = self.component;
        if self.is_popup_visible() || !c.is_enabled() || !self.is_editable() {
            return;
        }
        // take over the typed text
        self.data.editor.commit_edit();
        let m = &self.data.month_view;
        m.set_selection_date(self.date());
        m.set_first_displayed_day(self.date().unwrap_or(self.link_day()));
        let popup = self.data.popup;
        popup.set_left_to_right_tree(c.is_left_to_right());
        let x = if c.is_left_to_right() { 0 } else { c.width() - popup.preferred_size().width };
        popup.show_popup(c, x, c.height());
        m.request_focus();
    }
    pub fn hide_popup(&self) {
        self.data.popup.hide_popup();
    }
    pub fn toggle_popup(&self) {
        if self.is_popup_visible() {
            self.hide_popup();
        } else {
            self.show_popup();
        }
    }
}

/// Paints the panel below the calendar.
struct TodayPanelUI;

impl ComponentUI for TodayPanelUI {
    fn install_ui(&self, c: Component) {
        c.set_background_ex(ui_manager::get_color("JXMonthView.background"), true);
        install_opaque(c, true);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if let Some(bg) = c.background() {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
        for (y, col) in [(0, 187), (1, 221)] {
            g.set_color(Color::rgb(col, col, col));
            g.fill_rect(0, y, c.width(), 1);
        }
    }
    fn paint(&self, _g: &mut Graphics2D, _c: Component) {}
    fn as_any(&self) -> &dyn Any {
        self
    }
}

style_fields! {
    pub struct FlatDatePickerUIStyle {
        "padding" padding: Insets = ui_manager::get_insets("ComboBox.padding").unwrap_or_default(),
        "arrowType" arrow_type: Option<String> = ui_manager::get_string("Component.arrowType"),
        "disabledBackground" disabled_background: Option<UIColor> = ui_manager::get_ui_color("ComboBox.disabledBackground"),
        "inactiveBackground" inactive_background: Option<UIColor> = ui_manager::get_ui_color("TextField.inactiveBackground"),
        "buttonBackground" button_background: Option<UIColor> = ui_manager::get_ui_color("ComboBox.buttonBackground"),
        "buttonArrowColor" button_arrow_color: Option<UIColor> = ui_manager::get_ui_color("ComboBox.buttonArrowColor"),
        "buttonDisabledArrowColor" button_disabled_arrow_color: Option<UIColor> = ui_manager::get_ui_color("ComboBox.buttonDisabledArrowColor"),
        "buttonHoverArrowColor" button_hover_arrow_color: Option<UIColor> = ui_manager::get_ui_color("ComboBox.buttonHoverArrowColor"),
        "buttonPressedArrowColor" button_pressed_arrow_color: Option<UIColor> = ui_manager::get_ui_color("ComboBox.buttonPressedArrowColor"),
    }
}

/// Delegate for date pickers.
pub struct FlatDatePickerUI {
    pub s: FlatDatePickerUIStyle,
    border_color: Cell<Option<Color>>,
    disabled_border_color: Cell<Option<Color>>,
    popup_button: Cell<Option<Component>>,
}

impl FlatDatePickerUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatDatePickerUI {
        FlatDatePickerUI {
            s: FlatDatePickerUIStyle::new(),
            border_color: Cell::new(ui_manager::get_color("Component.borderColor")),
            disabled_border_color: Cell::new(ui_manager::get_color("Component.disabledBorderColor")),
            popup_button: Cell::new(None),
        }
    }
    fn update_button_enabled(&self, enabled: bool) {
        if let Some(b) = self.popup_button.get() {
            b.set_enabled(enabled);
        }
    }
    fn update_arrow_button_style(&self) {
        if let Some(b) = self.popup_button.get() {
            with_arrow(b, |a| {
                *a.style.borrow_mut() = ArrowStyle {
                    arrow_type: self.s.arrow_type.get(),
                    foreground: self.s.button_arrow_color.get(),
                    disabled_foreground: self.s.button_disabled_arrow_color.get(),
                    hover_foreground: self.s.button_hover_arrow_color.get(),
                    pressed_foreground: self.s.button_pressed_arrow_color.get(),
                    ..ArrowStyle::default()
                };
            });
        }
    }
    fn background(&self, c: Component, editable: bool) -> Option<Color> {
        if !c.is_enabled() {
            return self.s.disabled_background.color();
        }
        // always use explicitly set color
        if !c.background_prop().ui_resource {
            return c.background();
        }
        // use inactive background if not editable (same as in text fields)
        if !editable && self.s.inactive_background.is_some() {
            return self.s.inactive_background.color();
        }
        c.background()
    }
}

impl ComponentUI for FlatDatePickerUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "ComboBox.");
        if c.border_prop().is_replaceable() {
            c.set_border_ex(ui_manager::get_border("JXDatePicker.border").or_else(|| Some(Rc::new(FlatBorder::round()))), true);
        }
        install_opaque(c, false);

        // create popup button
        let ui = FlatArrowButtonUI::new(SOUTH, ArrowStyle::default());
        *ui.on_press.borrow_mut() = Some(Rc::new(move |_, pressed| {
            if let Some(p) = JXDatePicker::of(c).filter(|_| pressed) {
                p.data.editor.request_focus();
                p.toggle_popup();
            }
        }));
        let b = ui.into_component();
        b.set_name(Some("popupButton"));
        b.put_client_property("doNotCancelPopup", Value::str("HidePopupKey"));
        c.add(b);
        self.popup_button.set(Some(b));
        self.update_arrow_button_style();

        if let Some(p) = JXDatePicker::of(c) {
            p.update_enabled();
            // the popup is not a child of the date picker
            p.data.popup.update_component_tree_ui();
        }
    }
    fn uninstall_ui(&self, c: Component) {
        if let Some(b) = self.popup_button.take() {
            c.remove(b);
            b.dispose();
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        // fill background if opaque to avoid garbage if user sets opaque to true
        if c.is_opaque() {
            fuu::paint_parent_background(g, c);
        }
        let old = fuu::set_rendering_hints(g);
        let (width, height) = (c.width(), c.height());
        let focus_width = fuu::border_focus_width(c);
        let arc = fuu::border_arc(c);
        let (arrow_x, arrow_width) = self.popup_button.get().map_or((width, 0), |b| (b.x(), b.width()));
        let enabled = c.is_enabled();
        let editable = JXDatePicker::of(c).is_none_or(|p| p.is_editable());
        let ltr = c.is_left_to_right();

        // paint background
        if let Some(bg) = self.background(c, editable) {
            g.set_color(bg);
            fuu::paint_component_background(g, 0, 0, width, height, focus_width, arc);
        }

        // paint arrow button background
        if let Some(bg) = self.s.button_background.color().filter(|_| enabled && editable) {
            g.set_color(bg);
            g.save();
            if ltr {
                g.clip_rect_i(arrow_x, 0, width - arrow_x, height);
            } else {
                g.clip_rect_i(0, 0, arrow_x + arrow_width, height);
            }
            fuu::paint_component_background(g, 0, 0, width, height, focus_width, arc);
            g.restore();
        }

        // paint vertical line between value and arrow button
        if let Some(col) = if enabled { &self.border_color } else { &self.disabled_border_color }.get() {
            g.set_color(col);
            let lw = scale_f(1.0);
            let lx = if ltr { arrow_x as f32 } else { (arrow_x + arrow_width) as f32 - lw };
            g.fill_rect_f(lx, focus_width, lw, height as f32 - 1.0 - focus_width * 2.0);
        }
        fuu::reset_rendering_hints(g, old);
        self.paint(g, c);
    }
    fn paint(&self, _g: &mut Graphics2D, _c: Component) {}
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let p = JXDatePicker::of(c)?;
        let mut d = fuu::add_insets_dim(p.data.editor.preferred_size(), scale_insets(self.s.padding.get()));
        if self.popup_button.get().is_some() {
            d.width += d.height;
        }
        Some(fuu::add_insets_dim(d, c.insets()))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        self.preferred_size(c)
    }
    fn baseline(&self, c: Component, _w: i32, _h: i32) -> i32 {
        JXDatePicker::of(c).map_or(-1, |p| {
            let d = p.data.editor.preferred_size();
            c.insets().top + scale_insets(self.s.padding.get()).top + p.data.editor.baseline(d.width, d.height)
        })
    }
    fn layout(&self, c: Component) -> bool {
        let Some(p) = JXDatePicker::of(c) else { return false };
        let i = c.insets();
        let (width, height) = (c.width() - i.width(), c.height() - i.height());
        let button_width = if self.popup_button.get().is_some() { height } else { 0 };
        let ltr = c.is_left_to_right();
        let r = Rectangle::new(i.left + if ltr { 0 } else { button_width }, i.top, width - button_width, height);
        p.data.editor.set_bounds(fuu::subtract_insets(r, scale_insets(self.s.padding.get())));
        if let Some(b) = self.popup_button.get() {
            b.set_bounds_xywh(i.left + if ltr { width - button_width } else { 0 }, i.top, button_width, height);
        }
        true
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let (Event::Key(k), Some(p)) = (e, JXDatePicker::of(c)) else { return false };
        if k.kind != KeyEventKind::Pressed || !c.is_enabled() {
            return false;
        }
        let ks = k.key_stroke();
        match (ks.key.as_str(), ks.modifiers) {
            ("DOWN", KeyStroke::ALT) => p.toggle_popup(),
            ("F5", m) if p.is_editable() && (m == 0 || m == KeyStroke::SHIFT) => {
                let d = p.link_day();
                p.data.month_view.ensure_date_visible(d);
                if m == 0 {
                    p.set_date(Some(d));
                    c.fire(ListenerKind::Action);
                }
            }
            ("ESCAPE", 0) if p.is_popup_visible() => p.hide_popup(),
            _ => return false,
        }
        true
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("JXDatePicker".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        let old = styling::apply_to_fields_or_border(&self.style_fields(), c, key, value);
        // the vertical line between value and arrow button uses the border colors
        match key {
            "borderColor" => self.border_color.set(value.as_color()),
            "disabledBorderColor" => self.disabled_border_color.set(value.as_color()),
            _ => {}
        }
        old
    }
    fn style_applied(&self, _c: Component) {
        self.update_arrow_button_style();
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut infos = styling::infos_chain(&self.style_fields());
        styling::add_border_infos(&mut infos, c);
        infos
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        styling::value_chain(&self.style_fields(), key).or_else(|| c.border().and_then(|b| b.styleable_value(key)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub(crate) fn register_classes() {
    flatlaf::registry::register("com.formdev.flatlaf.swingx.ui.FlatDatePickerBorder", |_| Some(Value::Border(Rc::new(FlatBorder::round()))));
}

/// Uses a [`JXDatePicker`] to edit dates in tables (`DatePickerCellEditor`).
///
/// The values of the cells must be created with [`date_cell`].
pub struct DatePickerCellEditor {
    picker: JXDatePicker,
}

impl DatePickerCellEditor {
    pub fn new() -> DatePickerCellEditor {
        let picker = JXDatePicker::new(None);
        // use border that is not wider than the cell
        picker.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
        picker.set_formats(&["MMM d, yyyy", "MM/dd/yy"]);
        DatePickerCellEditor { picker }
    }
    pub fn picker(&self) -> &JXDatePicker {
        &self.picker
    }
}

impl Default for DatePickerCellEditor {
    fn default() -> Self {
        DatePickerCellEditor::new()
    }
}

impl TableCellEditor for DatePickerCellEditor {
    fn component(&self, table: Component, value: &Value, _row: usize, _column: usize) -> Component {
        self.picker.set_date(value.as_object::<DateCell>().map(|d| d.0));
        let c = self.picker.component();
        // stop editing if a date was chosen
        c.put_client_property(CELL_EDITOR_KEY, Value::Object(Rc::new(table)));
        c
    }
    fn value(&self) -> Option<Value> {
        self.picker.editor().commit_edit().then(|| date_cell(self.picker.date()))
    }
    fn dispose(&self) {
        self.picker.component().dispose();
    }
}

pub(crate) struct DateCell(pub NaiveDate);

/// Value of a table cell that contains a date.
pub fn date_cell(d: Option<NaiveDate>) -> Value {
    d.map_or(Value::Null, |d| Value::Object(Rc::new(DateCell(d))))
}

/// Renderer for cells created with [`date_cell`].
pub fn date_cell_renderer(pattern: &str) -> TableCellRenderer {
    let r = Component::label("");
    let pattern = pattern.to_string();
    Rc::new(move |table, value, state| {
        table::configure_default_renderer(r, table, value, state, ColumnClass::Object);
        r.set_text(&value.as_object::<DateCell>().map_or(String::new(), |d| format_date(&pattern, d.0)));
        r
    })
}
