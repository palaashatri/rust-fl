//! File choosers (port of `FlatFileChooserUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use chrono::{DateTime, Local};

use super::option_pane::apply_component_orientation;
use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::icons::Icon;
use crate::laf::client_properties::{BUTTON_TYPE, BUTTON_TYPE_TOOLBAR_BUTTON, STYLE};
use crate::laf::input_maps;
use crate::swing::button::{set_default_button, ButtonGroup};
use crate::swing::constants::{BOTTOM, CENTER as CENTER_ALIGN, LEADING, TRAILING, VERTICAL};
use crate::swing::dnd::{TransferData, TransferHandler};
use crate::swing::file_chooser::{self as fc, model, text, FileDialogType, FileEntry, FileFilter, FileSelectionMode};
use crate::swing::layout::{BorderLayout, BoxLayout, FnLayout, CENTER, LINE_END, LINE_START, NORTH, SOUTH};
use crate::swing::list::{self, CellState, LAYOUT_VERTICAL_WRAP};
use crate::swing::scroll::{set_scrollable, Scrollable};
use crate::swing::selection::{SelectionMode, SelectionModel};
use crate::swing::table::{self, ColumnClass, RowSorter, TableCellState, TableModel, AUTO_RESIZE_OFF};
use crate::swing::{menu, option_pane, renderer, window};
use crate::ui::border::EmptyBorder;
use crate::ui::component::{Component, Kind, SizeKind};
use crate::ui::event::{Event, KeyEventKind, MouseEventKind};
use crate::ui::{add_event_handler, install_colors_and_font, with_ui, ComponentUI, LayoutManager};
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::ui_scale::{scale, scale_dimension};

const MINIMUM_SIZE: Dimension = Dimension::new(500, 326);
const LIST_SIZE: Dimension = Dimension::new(405, 135);
/// Width of the columns "Size" and "Modified".
const COLUMN_WIDTHS: [i32; 2] = [75, 130];
const FILE_NAME_COLUMNS: i32 = 35;

#[derive(Clone, Copy)]
struct Parts {
    look_in_label: Component,
    directories: Component,
    details_button: Component,
    list_button: Component,
    /// contains the list or the table
    files_panel: Component,
    list: Component,
    table: Component,
    file_name_label: Component,
    file_name: Component,
    filters: Component,
    approve: Component,
}

#[derive(Default)]
pub struct FlatFileChooserUI {
    parts: Cell<Option<Parts>>,
    /// all top-level components created by this delegate
    created: RefCell<Vec<Component>>,
    /// components that are currently not visible, but must be disposed
    detached: RefCell<Vec<Component>>,
    shortcuts: RefCell<Option<(ButtonGroup, Vec<(PathBuf, Component)>)>>,
    shortcuts_pane: Cell<Option<Component>>,
    /// text field for renaming a file
    editor: Cell<Option<(Component, usize)>>,
    /// prevents events while components are updated
    updating: Cell<bool>,
}

//---- helper classes ----

/// Labels have the width of the widest label (`MetalFileChooserUI.AlignedLabel`).
fn align_labels(labels: [Component; 2]) {
    for l in labels {
        l.set_size_filter(move |_, _, d| {
            let w = labels.iter().map(|l| natural_width(*l)).max().unwrap_or(0);
            Dimension::new(w.max(d.width), d.height)
        });
    }
}
fn natural_width(l: Component) -> i32 {
    l.ui().and_then(|ui| ui.preferred_size(l)).map_or(0, |d| d.width) + scale(11)
}

/// Layout of the buttons (`MetalFileChooserUI.ButtonAreaLayout`): all buttons have the same size.
struct ButtonAreaLayout;

const BUTTON_GAP: i32 = 5;
const BUTTON_AREA_TOP_MARGIN: i32 = 17;

impl ButtonAreaLayout {
    fn button_size(p: Component) -> Dimension {
        p.children().iter().map(|c| c.preferred_size()).fold(Dimension::default(), |m, d| Dimension::new(m.width.max(d.width), m.height.max(d.height)))
    }
}
impl LayoutManager for ButtonAreaLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        let n = p.child_count() as i32;
        if n == 0 {
            return Dimension::default();
        }
        let (d, i) = (Self::button_size(p), p.insets());
        Dimension::new(i.width() + n * d.width + (n - 1) * BUTTON_GAP, BUTTON_AREA_TOP_MARGIN + i.height() + d.height)
    }
    fn layout_container(&self, p: Component) {
        let (d, i) = (Self::button_size(p), p.insets());
        let ltr = p.is_left_to_right();
        let mut children = p.children();
        if ltr {
            children.reverse();
        }
        let step = d.width + BUTTON_GAP;
        for (n, c) in children.iter().enumerate() {
            let n = n as i32;
            let x = if ltr { p.width() - i.right - d.width - n * step } else { i.left + (children.len() as i32 - 1 - n) * step };
            c.set_bounds_xywh(x, i.top + BUTTON_AREA_TOP_MARGIN, d.width, d.height);
        }
    }
}

/// Indents the icons of parent directories (`MetalFileChooserUI.IndentIcon`).
#[derive(Debug)]
struct IndentIcon {
    icon: Option<Rc<dyn Icon>>,
    depth: i32,
}

const INDENT: i32 = 10;

impl Icon for IndentIcon {
    fn icon_width(&self) -> i32 {
        self.icon.as_ref().map_or(0, |i| i.icon_width()) + self.depth * INDENT
    }
    fn icon_height(&self) -> i32 {
        self.icon.as_ref().map_or(0, |i| i.icon_height())
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        if let Some(i) = &self.icon {
            let ltr = c.is_none_or(|c| c.is_left_to_right());
            i.paint_icon(c, g, if ltr { x + self.depth * INDENT } else { x }, y);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Scales an icon to the given (unscaled) size (`FlatShortcutsPanel.ShortcutIcon`).
#[derive(Debug)]
struct ShortcutIcon {
    icon: Rc<dyn Icon>,
    size: Dimension,
}

impl Icon for ShortcutIcon {
    fn icon_width(&self) -> i32 {
        scale(self.size.width)
    }
    fn icon_height(&self) -> i32 {
        scale(self.size.height)
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        let f = self.icon_width() as f32 / self.icon.icon_width().max(1) as f32;
        g.save();
        g.translate(x as f32, y as f32);
        g.scale(f, f);
        self.icon.paint_icon(c, g, 0, 0);
        g.restore();
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

struct ShortcutsScrollable;

impl Scrollable for ShortcutsScrollable {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        match c.child(0) {
            Some(b) => Dimension::new(c.preferred_size().width, b.preferred_size().height * 5 + c.insets().height()),
            None => c.preferred_size(),
        }
    }
    fn unit_increment(&self, c: Component, visible: Rectangle, orientation: i32, _direction: i32) -> i32 {
        match c.child(0) {
            Some(b) if orientation == VERTICAL => b.preferred_size().height,
            _ => visible.width / 10,
        }
    }
    fn tracks_width(&self, _c: Component, _viewport: Dimension) -> bool {
        true
    }
}

/// Files of the current directory.
struct FilesModel(Component);

impl TableModel for FilesModel {
    fn row_count(&self) -> usize {
        self.0.file_entries().len()
    }
    fn column_count(&self) -> usize {
        3
    }
    fn column_name(&self, column: usize) -> String {
        text(["FileChooser.fileNameHeaderText", "FileChooser.fileSizeHeaderText", "FileChooser.fileDateHeaderText"][column])
    }
    fn column_class(&self, _column: usize) -> ColumnClass {
        ColumnClass::Object
    }
    fn value_at(&self, row: usize, column: usize) -> Value {
        let entries = self.0.file_entries();
        let Some(e) = entries.get(row) else { return Value::Null };
        if column == 0 {
            Value::str(&e.name)
        } else {
            Value::Object(Rc::new(e.clone()))
        }
    }
}

/// File size as shown in the details view.
pub fn format_size(size: u64) -> String {
    const K: f64 = 1000.0;
    let kb = size as f64 / K;
    if size == 0 {
        "0.0 KB".to_string()
    } else if kb < K {
        // show at least 0.1 KB for small files
        format!("{:.1} KB", kb.max(0.1))
    } else if kb < K * K {
        format!("{:.1} MB", kb / K)
    } else {
        format!("{:.1} GB", kb / K / K)
    }
}

fn format_date(t: SystemTime) -> String {
    let d: DateTime<Local> = t.into();
    let f = match crate::laf::resources::locale_language().as_str() {
        "en" => "%-m/%-d/%y, %-I:%M\u{202f}%p",
        "de" => "%d.%m.%y, %H:%M",
        "fr" => "%d/%m/%Y %H:%M",
        "es" | "it" => "%-d/%-m/%y, %-H:%M",
        _ => "%Y-%m-%d %H:%M",
    };
    d.format(f).to_string()
}

fn mnemonic(c: Component, key: &str) {
    if let Some(m) = ui_manager::get_string(key).and_then(|s| s.parse::<u32>().ok()).and_then(char::from_u32) {
        c.set_mnemonic(m);
    }
}

fn row_panel(vertical: bool) -> Component {
    Component::panel(if vertical { BoxLayout::vertical() } else { BoxLayout::horizontal() })
}

//---- delegate ----

/// Drags the selected files.
struct FilesTransferHandler(Component);

impl TransferHandler for FilesTransferHandler {
    fn create_transferable(&self, _c: Component) -> Option<TransferData> {
        let files = self.0.is_alive().then(|| self.0.selected_files()).filter(|f| !f.is_empty())?;
        let text = files.iter().map(|f| f.to_string_lossy()).collect::<Vec<_>>().join("\n");
        Some(TransferData { text: Some(text), object: Some(Rc::new(files)) })
    }
}

impl FlatFileChooserUI {
    pub fn new() -> FlatFileChooserUI {
        FlatFileChooserUI::default()
    }

    fn tool_button(&self, c: Component, icon: &str, tooltip: &str, toggle: bool, action: impl Fn(Component) + 'static) -> Component {
        let b = if toggle { Component::toggle_button("") } else { Component::button("") };
        b.set_icon(ui_manager::get_icon(icon));
        b.set_tooltip_text(Some(&text(tooltip)));
        b.put_client_property(BUTTON_TYPE, BUTTON_TYPE_TOOLBAR_BUTTON);
        // not set by the application, so that margin of tool bar buttons is used
        b.install_prop("margin", ui_manager::get_insets("Button.margin"));
        b.set_focusable(false);
        b.on_action(move |_| action(c));
        b
    }

    fn install_components(&self, c: Component) {
        let m = model(c);
        c.set_layout(Some(BorderLayout::new(8, 11)));
        let content = Component::panel(BorderLayout::new(0, 11));

        //---- directories and buttons ----

        let top = Component::panel(BorderLayout::new(11, 0));
        let buttons = row_panel(false);
        buttons.add(self.tool_button(c, "FileChooser.upFolderIcon", "FileChooser.upFolderText", false, |c| c.change_to_parent_directory()));
        buttons.add(self.tool_button(c, "FileChooser.homeFolderIcon", "FileChooser.homeFolderText", false, |c| {
            if let Some(h) = fc::home_directory() {
                c.set_current_directory(&h);
            }
        }));
        if !ui_manager::get_bool("FileChooser.readOnly") {
            buttons.add(self.tool_button(c, "FileChooser.newFolderIcon", "FileChooser.newFolderText", false, new_folder));
        }
        let list_button = self.tool_button(c, "FileChooser.listViewIcon", "FileChooser.listViewText", true, |c| {
            c.set_details_view(false);
            view_type_changed(c);
        });
        let details_button = self.tool_button(c, "FileChooser.detailsViewIcon", "FileChooser.detailsViewText", true, |c| {
            c.set_details_view(true);
            view_type_changed(c);
        });
        buttons.add(list_button);
        buttons.add(details_button);
        top.add_with(buttons, LINE_END);

        let look_in_label = Component::label("");
        let directories = Component::combo_box(Vec::<Value>::new());
        let r = ui_manager::get_int("ComboBox.maximumRowCount");
        if r > 0 {
            directories.set_prop("maximumRowCount", r);
        }
        // preferred width does not depend on the names of directories
        directories.set_size_filter(|_, k, d| if k == SizeKind::Maximum { d } else { Dimension::new(150, d.height) });
        let cell = renderer::new_default_renderer();
        directories.set_combo_renderer(Some(Rc::new(move |list, value, st: CellState| {
            renderer::attach(cell, list);
            list::configure_default_renderer(cell, list, value, st);
            let path = PathBuf::from(value.as_str().unwrap_or(""));
            let depth = if st.index < 1000 { st.index as i32 } else { 0 };
            if c.is_alive() {
                cell.set_text(&fc::display_name(c, &path));
                cell.set_icon(Some(Rc::new(IndentIcon { icon: fc::file_icon(c, &path, true), depth })));
            }
            cell
        })));
        directories.on_action(move |d| {
            if with_ui::<FlatFileChooserUI, _>(c, |ui| ui.updating.get()) == Some(false) {
                if let Some(p) = d.selected_item().as_str() {
                    let p = PathBuf::from(p);
                    c.set_current_directory(&p);
                }
            }
        });
        look_in_label.set_label_for(Some(directories));
        top.add_with(look_in_label, LINE_START);
        top.add_with(directories, CENTER);
        content.add_with(top, NORTH);

        //---- files ----

        let (list, table) = (self.create_list(c), self.create_table(c));
        for files in [list, table] {
            files.set_prop("dragEnabled", m.drag.get());
            files.set_transfer_handler(Some(Rc::new(FilesTransferHandler(c))));
        }
        let files_panel = Component::panel(BorderLayout::new(0, 0));
        files_panel.set_preferred_size(Some(LIST_SIZE));
        let accessory_panel = Component::panel(BorderLayout::new(0, 0));
        if let Some(a) = m.accessory.get().filter(|a| a.is_alive()) {
            accessory_panel.add_with(a, CENTER);
        }
        content.add_with(accessory_panel, LINE_END);
        content.add_with(files_panel, CENTER);

        //---- file name, filters and buttons ----

        let bottom = row_panel(true);
        let name_panel = row_panel(false);
        let file_name_label = Component::label("");
        let file_name = Component::text_field("", FILE_NAME_COLUMNS);
        // field does not grow vertically
        file_name.set_maximum_size(None);
        file_name.on_action(move |_| approve(c));
        file_name_label.set_label_for(Some(file_name));
        name_panel.add(file_name_label);
        name_panel.add(file_name);
        bottom.add(name_panel);
        bottom.add(Component::rigid_area(1, 5));

        let filter_panel = row_panel(false);
        let filter_label = Component::label(&text("FileChooser.filesOfTypeLabelText"));
        mnemonic(filter_label, "FileChooser.filesOfTypeLabelMnemonic");
        let filters = Component::combo_box(Vec::<Value>::new());
        filters.on_action(move |f| {
            if with_ui::<FlatFileChooserUI, _>(c, |ui| ui.updating.get()) == Some(false) {
                if let Some(i) = crate::swing::combo::selected_index(f) {
                    c.set_file_filter(c.choosable_file_filters().get(i).cloned());
                }
            }
        });
        filter_label.set_label_for(Some(filters));
        filter_panel.add(filter_label);
        filter_panel.add(filters);
        bottom.add(filter_panel);
        align_labels([file_name_label, filter_label]);

        let button_panel = Component::panel(Rc::new(ButtonAreaLayout));
        let approve_button = Component::button("");
        approve_button.on_action(move |_| approve(c));
        let cancel = Component::button(&text("FileChooser.cancelButtonText"));
        cancel.set_tooltip_text(Some(&text("FileChooser.cancelButtonToolTipText")));
        cancel.on_action(move |_| c.cancel_file_selection());
        button_panel.add(approve_button);
        button_panel.add(cancel);
        if m.control_buttons.get() {
            bottom.add(button_panel);
        } else {
            self.detached.borrow_mut().push(button_panel);
        }
        content.add_with(bottom, SOUTH);

        c.add_with(content, CENTER);
        self.created.borrow_mut().push(content);
        if !ui_manager::get_bool("FileChooser.noPlacesBar") {
            self.install_shortcuts(c);
        }

        self.parts.set(Some(Parts {
            look_in_label,
            directories,
            details_button,
            list_button,
            files_panel,
            list,
            table,
            file_name_label,
            file_name,
            filters,
            approve: approve_button,
        }));
        self.update_view(c);
        self.update_texts(c);
        self.update_directory(c);
        self.update_filters(c);
        self.show_directory_name(c);
        self.update_selection(c);
        for x in self.created.borrow().iter() {
            apply_component_orientation(*x, c.is_left_to_right());
        }
    }

    fn uninstall_components(&self, c: Component) {
        self.editor.set(None);
        // the accessory belongs to the application
        if let Some(a) = model(c).accessory.get().filter(|a| a.is_alive()) {
            if let Some(p) = a.parent() {
                p.remove(a);
            }
        }
        self.parts.set(None);
        self.shortcuts.take();
        self.shortcuts_pane.set(None);
        for x in self.created.take().into_iter().chain(self.detached.take()) {
            if x.is_alive() {
                x.dispose();
            }
        }
    }

    fn create_popup_menu(&self, c: Component) -> Component {
        let p = Component::new_popup_menu();
        let view = Component::menu(&popup_text("FileChooser.viewMenuLabelText", "View"));
        let group = ButtonGroup::new();
        for (details, key, default) in [(false, "FileChooser.listViewActionLabelText", "List"), (true, "FileChooser.detailsViewActionLabelText", "Details")] {
            let i = Component::radio_button_menu_item(&popup_text(key, default), c.is_details_view() == details);
            i.on_action(move |_| c.set_details_view(details));
            group.add(i);
            view.add(i);
        }
        p.add(view);
        let refresh = Component::menu_item(&popup_text("FileChooser.refreshActionLabelText", "Refresh"));
        refresh.on_action(move |_| c.rescan_current_directory());
        p.add(refresh);
        let new = Component::menu_item(&popup_text("FileChooser.newFolderActionLabelText", "New Folder"));
        new.on_action(move |_| new_folder(c));
        p.add(new);
        p.add_popup_menu_listener(move |p, e| {
            if e == menu::PopupMenuEvent::WillBecomeVisible && c.is_alive() {
                if let Some(v) = p.child(0) {
                    for (i, x) in v.popup_menu().children().into_iter().enumerate() {
                        x.set_selected(c.is_details_view() == (i == 1));
                    }
                }
            }
        });
        self.detached.borrow_mut().push(p);
        p
    }

    fn selection_mode(c: Component) -> SelectionMode {
        if c.is_multi_file_selection() {
            SelectionMode::MultipleInterval
        } else {
            SelectionMode::Single
        }
    }

    fn create_list(&self, c: Component) -> Component {
        let list = Component::list(Vec::<Value>::new());
        list.set_prop("layoutOrientation", LAYOUT_VERTICAL_WRAP);
        list.set_prop("visibleRowCount", -1);
        list.set_selection_mode(Self::selection_mode(c));
        let cell = renderer::new_default_renderer();
        list.set_list_renderer(Some(Rc::new(move |l, value, st: CellState| {
            renderer::attach(cell, l);
            list::configure_default_renderer(cell, l, value, st);
            if let Some(e) = c.is_alive().then(|| c.file_entries()).and_then(|v| v.get(st.index).cloned()) {
                cell.set_icon(fc::file_icon(c, &e.path, e.is_dir));
            }
            cell
        })));
        list.on_selection(move |l| files_selected(c, &l.list_selection(), |i| i));
        list.set_component_popup_menu(Some(self.create_popup_menu(c)));
        add_event_handler(
            list,
            Rc::new(move |l, e| {
                if let Event::Mouse(e) = e {
                    if e.kind == MouseEventKind::Clicked && e.is_left() && e.click_count == 2 {
                        if let Some(i) = list::index_at(l, e.point()) {
                            open(c, i);
                            return true;
                        }
                    }
                }
                false
            }),
        );
        list
    }

    fn create_table(&self, c: Component) -> Component {
        let t = Component::table(Rc::new(FilesModel(c)));
        t.set_table_selection_mode(Self::selection_mode(c));
        t.set_prop("autoResizeMode", AUTO_RESIZE_OFF);
        t.set_prop("showHorizontalLines", false);
        t.set_prop("showVerticalLines", false);
        t.set_prop("intercellSpacing", Dimension::new(1, 0));
        let h = t.font().map_or(12, |f| f.size()).max(t.font_metrics().height());
        t.set_prop("rowHeight", h.max(scale(16)));

        let sorter = Rc::new(RowSorter::new());
        let entry = |v: &Value| v.as_object::<FileEntry>().map(|e| (e.size, e.modified));
        sorter.set_comparator(0, Rc::new(table::compare));
        sorter.set_comparator(1, Rc::new(move |a, b| entry(a).map(|e| e.0).cmp(&entry(b).map(|e| e.0))));
        sorter.set_comparator(2, Rc::new(move |a, b| entry(a).map(|e| e.1).cmp(&entry(b).map(|e| e.1))));
        // directories are always shown before files
        sorter.set_row_group(Some(Rc::new(move |row| if c.file_entries().get(row).is_some_and(|e| e.is_dir) { 0 } else { 1 })));
        t.set_row_sorter(Some(sorter));

        let cell = renderer::new_default_renderer();
        t.set_default_table_renderer(
            ColumnClass::Object,
            Some(Rc::new(move |t, value, st: TableCellState| {
                renderer::attach(cell, t);
                table::configure_default_renderer(cell, t, value, st, ColumnClass::Object);
                let column = t.convert_column_to_model(st.column);
                let entry = st.row.filter(|_| c.is_alive()).and_then(|r| c.file_entries().get(t.convert_row_to_model(r)).cloned());
                cell.set_prop("horizontalAlignment", if column == 1 { TRAILING } else { LEADING });
                if let Some(e) = entry {
                    match column {
                        0 => cell.set_icon(fc::file_icon(c, &e.path, e.is_dir)),
                        1 => cell.set_text(&if e.is_dir { String::new() } else { format_size(e.size) }),
                        _ => cell.set_text(&e.modified.map(format_date).unwrap_or_default()),
                    }
                }
                // gap between columns
                let b = cell.insets();
                let gap = 4;
                let ltr = t.is_left_to_right();
                let (l, r) = if (column == 1) == ltr { (0, gap) } else { (gap, 0) };
                cell.set_border(Some(Rc::new(EmptyBorder::new(Insets::new(b.top, b.left + l, b.bottom, b.right + r)))));
                cell
            })),
        );
        for (i, w) in COLUMN_WIDTHS.iter().enumerate() {
            if let Some(col) = t.table_column(i + 1) {
                col.set_width(*w);
                col.set_preferred_width(*w);
            }
        }
        for (i, a) in [LEADING, TRAILING, LEADING].into_iter().enumerate() {
            if let Some(col) = t.table_column(i) {
                col.header_alignment.set(Some(a));
            }
        }
        t.row_selection().add_listener(move || {
            if t.is_alive() && c.is_alive() {
                files_selected(c, &t.row_selection(), move |i| t.convert_row_to_model(i));
            }
        });
        t.set_component_popup_menu(Some(self.create_popup_menu(c)));
        add_event_handler(
            t,
            Rc::new(move |t, e| {
                if let Event::Mouse(e) = e {
                    if e.kind == MouseEventKind::Clicked && e.is_left() && e.click_count == 2 {
                        if let Some((row, _)) = table::cell_at(t, e.point()) {
                            open(c, t.convert_row_to_model(row));
                            return true;
                        }
                    }
                }
                false
            }),
        );
        t
    }

    /// `FlatShortcutsPanel`
    fn install_shortcuts(&self, c: Component) {
        let s = fc::shortcuts();
        let mut files = fc::default_shortcut_files();
        if let Some(f) = &s.files {
            files = f(files);
        }
        if files.is_empty() {
            return;
        }
        let size = |k: &str, w, h| ui_manager::get_dimension(k).unwrap_or(Dimension::new(w, h));
        let button_size = scale_dimension(size("FileChooser.shortcuts.buttonSize", 84, 64));
        let icon_size = size("FileChooser.shortcuts.iconSize", 32, 32);
        let panel = Component::tool_bar(VERTICAL);
        panel.set_floatable(false);
        panel.put_client_property(STYLE, "hoverButtonGroupBackground: null");
        let group = ButtonGroup::new();
        let mut buttons = Vec::new();
        for f in files {
            let name = s.display_name.as_ref().and_then(|d| d(&f)).unwrap_or_else(|| fc::display_name(c, &f));
            let icon = s.icon.as_ref().and_then(|i| i(&f)).or_else(|| fc::default_file_icon(&f, true));
            let b = Component::toggle_button(&name);
            b.set_icon(icon.map(|icon| Rc::new(ShortcutIcon { icon, size: icon_size }) as Rc<dyn Icon>));
            b.set_tooltip_text(Some(&f.to_string_lossy()));
            b.set_prop("verticalTextPosition", BOTTOM);
            b.set_prop("horizontalTextPosition", CENTER_ALIGN);
            b.put_client_property("alignmentX", Value::Float(0.5));
            b.set_prop("iconTextGap", 0);
            b.set_preferred_size(Some(button_size));
            b.set_maximum_size(Some(button_size));
            let dir = f.clone();
            b.on_action(move |_| c.set_current_directory(&dir));
            panel.add(b);
            group.add(b);
            buttons.push((f, b));
        }
        set_scrollable(panel, Some(Rc::new(ShortcutsScrollable)));
        let sp = Component::scroll_pane(panel);
        sp.set_prop("horizontalScrollBarPolicy", crate::swing::scroll::NEVER);
        sp.set_border(Some(Rc::new(EmptyBorder::new(Insets::default()))));
        c.add_with(sp, LINE_START);
        self.created.borrow_mut().push(sp);
        self.shortcuts_pane.set(Some(sp));
        *self.shortcuts.borrow_mut() = Some((group, buttons));
    }

    //---- updates ----

    /// Shows the list or the table.
    fn update_view(&self, c: Component) {
        let Some(p) = self.parts.get() else { return };
        self.stop_edit(false);
        let details = c.is_details_view();
        p.list_button.set_selected(!details);
        p.details_button.set_selected(details);
        for x in p.files_panel.children() {
            // do not dispose list and table
            for v in [p.list, p.table] {
                if let Some(sp) = v.ancestor_of_kind(Kind::ScrollPane) {
                    // also removes the table header
                    sp.set_viewport_view(None);
                }
            }
            x.dispose();
        }
        let v = if details { p.table } else { p.list };
        let other = if details { p.list } else { p.table };
        self.detached.borrow_mut().retain(|x| *x != v);
        self.detached.borrow_mut().push(other);
        let sp = Component::scroll_pane(v);
        if details {
            let t = p.table;
            // the column "Name" takes all remaining space
            let panel = Component::panel(Rc::new(FnLayout(
                move |_| sp.preferred_size(),
                move |panel: Component| {
                    let i = sp.insets();
                    let others: i32 = COLUMN_WIDTHS.iter().enumerate().filter_map(|(n, _)| t.table_columns().iter().find(|x| x.model_index == n + 1).map(|x| x.width.get())).sum();
                    if let Some(name) = t.table_columns().into_iter().find(|x| x.model_index == 0) {
                        let w = panel.width() - i.width() - others;
                        if w > name.min_width.get() && (name.width.get() != w || !panel.is_valid()) {
                            name.set_width(w);
                            name.set_preferred_width(w);
                            t.revalidate();
                        }
                    }
                    sp.set_bounds(panel.local_bounds());
                },
            )));
            panel.add(sp);
            p.files_panel.add_with(panel, CENTER);
        } else {
            p.files_panel.add_with(sp, CENTER);
        }
        apply_component_orientation(p.files_panel, c.is_left_to_right());
        self.update_files(c);
        self.update_selection(c);
        p.files_panel.revalidate();
        p.files_panel.repaint();
    }

    fn update_texts(&self, c: Component) {
        let Some(p) = self.parts.get() else { return };
        let m = model(c);
        let save = m.dialog_type.get() == FileDialogType::Save;
        let key = if save { "FileChooser.saveInLabel" } else { "FileChooser.lookInLabel" };
        p.look_in_label.set_text(&text(&format!("{key}Text")));
        mnemonic(p.look_in_label, "FileChooser.lookInLabelMnemonic");
        let key = if m.mode.get() == FileSelectionMode::DirectoriesOnly { "FileChooser.folderNameLabel" } else { "FileChooser.fileNameLabel" };
        p.file_name_label.set_text(&text(&format!("{key}Text")));
        mnemonic(p.file_name_label, &format!("{key}Mnemonic"));
        self.update_approve_button(c);
    }

    /// The button opens directories, if a directory is selected.
    fn update_approve_button(&self, c: Component) {
        let Some(p) = self.parts.get() else { return };
        let m = model(c);
        let dir_selected = self.selected_directory(c).is_some();
        let (t, tip) = match m.approve_text.borrow().clone() {
            _ if dir_selected => (text("FileChooser.directoryOpenButtonText"), popup_text("FileChooser.directoryOpenButtonToolTipText", "Open selected directory")),
            Some(t) => (t, String::new()),
            None if m.dialog_type.get() == FileDialogType::Save => (text("FileChooser.saveButtonText"), popup_text("FileChooser.saveButtonToolTipText", "Save selected file")),
            None => (text("FileChooser.openButtonText"), popup_text("FileChooser.openButtonToolTipText", "Open selected file")),
        };
        p.approve.set_text(&t);
        p.approve.set_mnemonic(m.approve_mnemonic.get().unwrap_or('\0'));
        p.approve.set_tooltip_text(Some(tip.as_str()).filter(|t| !t.is_empty()));
    }

    /// Directory that is selected in the list, but that can not be chosen by the user.
    fn selected_directory(&self, c: Component) -> Option<PathBuf> {
        if model(c).mode.get() != FileSelectionMode::FilesOnly {
            return None;
        }
        let i = self.selected_entries(c);
        if i.len() != 1 {
            return None;
        }
        c.file_entries().get(i[0]).filter(|e| e.is_dir).map(|e| e.path.clone())
    }
    /// Indices of the selected files.
    fn selected_entries(&self, c: Component) -> Vec<usize> {
        let Some(p) = self.parts.get() else { return Vec::new() };
        if c.is_details_view() {
            p.table.row_selection().indices().into_iter().map(|r| p.table.convert_row_to_model(r)).collect()
        } else {
            p.list.list_selection().indices()
        }
    }

    fn update_directory(&self, c: Component) {
        let Some(p) = self.parts.get() else { return };
        let dir = c.current_directory();
        let mut v: Vec<&Path> = dir.ancestors().collect();
        v.reverse();
        self.updating.set(true);
        p.directories.set_combo_items(v.iter().map(|d| Value::str(&d.to_string_lossy())).collect());
        p.directories.set_selected_item(Value::str(&dir.to_string_lossy()));
        self.updating.set(false);
        if let Some((group, buttons)) = self.shortcuts.borrow().as_ref() {
            match buttons.iter().find(|b| b.0 == dir) {
                Some(b) => b.1.set_selected(true),
                None => group.clear_selection(),
            }
        }
    }

    /// Shows the current directory in the file name field, if only directories can be chosen.
    fn show_directory_name(&self, c: Component) {
        if let Some(p) = self.parts.get().filter(|_| model(c).mode.get() == FileSelectionMode::DirectoriesOnly) {
            p.file_name.set_text(&c.current_directory().to_string_lossy());
        }
    }

    fn update_files(&self, c: Component) {
        let Some(p) = self.parts.get() else { return };
        self.stop_edit(false);
        self.updating.set(true);
        p.list.list_selection().clear();
        p.table.row_selection().clear();
        p.list.set_list_items(c.file_entries().iter().map(|e| Value::str(&e.name)).collect());
        p.table.table_data_changed();
        self.updating.set(false);
        self.update_approve_button(c);
    }

    fn update_filters(&self, c: Component) {
        let Some(p) = self.parts.get() else { return };
        let mut v = c.choosable_file_filters();
        let current = c.file_filter();
        let is_current = |f: &FileFilter| current.as_ref().is_some_and(|c| Rc::ptr_eq(&c.accept, &f.accept) || c.description == f.description);
        let mut index = v.iter().position(is_current);
        if let (None, Some(f)) = (index, &current) {
            // not in the list of choosable filters (e.g. typed by the user)
            index = Some(v.len());
            v.push(f.clone());
        }
        self.updating.set(true);
        p.filters.set_combo_items(v.iter().map(|f| Value::str(&f.description)).collect());
        if let Some(f) = v.get(index.unwrap_or(0)) {
            p.filters.set_selected_item(Value::str(&f.description));
        }
        self.updating.set(false);
    }

    /// Shows the selected files.
    fn update_selection(&self, c: Component) {
        let Some(p) = self.parts.get() else { return };
        let files = c.selected_files();
        let entries = c.file_entries();
        let index: Vec<usize> = files.iter().filter_map(|f| entries.iter().position(|e| e.path == *f)).collect();
        self.updating.set(true);
        let (ls, ts) = (p.list.list_selection(), p.table.row_selection());
        ls.clear();
        ts.clear();
        for i in index {
            if c.is_details_view() {
                if let Some(r) = p.table.convert_row_to_view(i) {
                    ts.add_interval(r, r);
                    crate::swing::scroll::scroll_rect_to_visible(p.table, table::cell_rect(p.table, r, 0, true));
                }
            } else {
                ls.add_interval(i, i);
                scroll_to(p.list, i);
            }
        }
        self.updating.set(false);
        if !files.is_empty() {
            self.update_file_name(c);
        }
        self.update_approve_button(c);
    }

    fn update_file_name(&self, c: Component) {
        let Some(p) = self.parts.get() else { return };
        let dir = c.current_directory();
        let name = |f: &PathBuf| {
            if c.file_selection_mode() != FileSelectionMode::FilesOnly && f.is_dir() {
                // full path of directories
                return f.to_string_lossy().into_owned();
            }
            f.strip_prefix(&dir).unwrap_or(f).to_string_lossy().into_owned()
        };
        let files = c.selected_files();
        let t = if files.len() > 1 { files.iter().map(|f| format!("\"{}\"", name(f))).collect::<Vec<_>>().join(" ") } else { files.first().map(name).unwrap_or_default() };
        p.file_name.set_text(&t);
    }

    //---- renaming files ----

    fn edit(&self, c: Component, index: usize) {
        let Some(p) = self.parts.get() else { return };
        self.stop_edit(false);
        let entries = c.file_entries();
        let Some(e) = entries.get(index) else { return };
        let (view, r) = if c.is_details_view() {
            let Some(row) = p.table.convert_row_to_view(index) else { return };
            let Some(column) = p.table.table_columns().iter().position(|x| x.model_index == 0) else { return };
            (p.table, table::cell_rect(p.table, row, column, false))
        } else {
            let Some(r) = list::cell_bounds(p.list, index) else { return };
            (p.list, r)
        };
        let gap = fc::file_icon(c, &e.path, e.is_dir).map_or(0, |i| i.icon_width()) + 4 + if c.is_details_view() { 7 } else { 6 };
        let f = Component::text_field(&e.name, 0);
        f.set_border(Some(Rc::new(crate::ui::border::LineBorder::new(view.foreground().unwrap_or(crate::Color::BLACK), 1))));
        let w = (f.preferred_size().width + 8).max(r.width - gap).min((view.width() - r.x - gap).max(50));
        let x = if view.is_left_to_right() { r.x + gap } else { r.x + r.width - gap - w };
        view.add(f);
        f.set_bounds_xywh(x, r.y, w, r.height);
        // select name without extension
        let len = if e.is_dir { e.name.len() } else { e.name.rfind('.').filter(|i| *i > 0).unwrap_or(e.name.len()) };
        f.select(0, len);
        f.request_focus();
        f.on_action(move |_| {
            with_ui::<FlatFileChooserUI, _>(c, |ui| ui.stop_edit(true));
        });
        add_event_handler(
            f,
            Rc::new(move |_, e| match e {
                Event::Key(k) if k.kind == KeyEventKind::Pressed && k.key == "ESCAPE" => {
                    with_ui::<FlatFileChooserUI, _>(c, |ui| ui.stop_edit(false));
                    true
                }
                Event::Focus(e) if !e.gained && !e.temporary => {
                    crate::ui::timer::invoke_later(move || {
                        if c.is_alive() {
                            with_ui::<FlatFileChooserUI, _>(c, |ui| ui.stop_edit(true));
                        }
                    });
                    false
                }
                _ => false,
            }),
        );
        self.editor.set(Some((f, index)));
    }

    /// Ends editing a file name and renames the file.
    fn stop_edit(&self, apply: bool) {
        let Some((f, index)) = self.editor.take() else { return };
        if !f.is_alive() {
            return;
        }
        let Some(view) = f.parent() else { return };
        let name = f.text().trim().to_string();
        let had_focus = f.has_focus();
        f.dispose();
        view.repaint();
        let Some(c) = view.ancestor_of_kind(Kind::FileChooser) else { return };
        if had_focus {
            view.request_focus();
        }
        let entries = c.file_entries();
        let Some(e) = entries.get(index).filter(|e| apply && !name.is_empty() && e.name != name) else { return };
        let target = e.path.with_file_name(&name);
        let error = if target.exists() {
            Some(popup_text("FileChooser.renameErrorFileExistsText", "Cannot rename {0}: A file with the name you specified already exists. Specify a different file name."))
        } else {
            std::fs::rename(&e.path, &target).err().map(|_| popup_text("FileChooser.renameErrorText", "Cannot rename {0}"))
        };
        match error {
            Some(m) => {
                option_pane::show_message_dialog(Some(c), m.replace("{0}", &e.name).as_str(), Some(&popup_text("FileChooser.renameErrorTitleText", "Error Renaming File or Folder")), option_pane::ERROR_MESSAGE);
            }
            None => {
                let (c, target) = (c, target.clone());
                crate::ui::timer::invoke_later(move || {
                    if c.is_alive() {
                        c.rescan_current_directory();
                        if !target.is_dir() || c.file_selection_mode() != FileSelectionMode::FilesOnly {
                            c.set_selected_file(Some(&target));
                        }
                    }
                });
            }
        }
    }
}

/// Makes a file visible as soon as the list has a size.
fn scroll_to(list: Component, i: usize) {
    if list.width() > 0 {
        list.ensure_index_is_visible(i);
    } else {
        crate::ui::timer::invoke_later(move || {
            if list.is_alive() && list.width() > 0 {
                list.ensure_index_is_visible(i);
            }
        });
    }
}

fn popup_text(key: &str, default: &str) -> String {
    ui_manager::get_string(key).unwrap_or_else(|| default.to_string())
}

/// The selection of the list or table was changed by the user.
fn files_selected(c: Component, s: &SelectionModel, to_model: impl Fn(usize) -> usize) {
    if !c.is_alive() || with_ui::<FlatFileChooserUI, _>(c, |ui| ui.updating.get()) != Some(false) {
        return;
    }
    let entries = c.file_entries();
    let mut v: Vec<FileEntry> = s.indices().into_iter().filter_map(|i| entries.get(to_model(i)).cloned()).collect();
    // directories can not be chosen together with files
    if c.file_selection_mode() == FileSelectionMode::FilesOnly {
        v.retain(|e| !e.is_dir);
    }
    c.set_selected_files_from_ui(v.into_iter().map(|e| e.path).collect());
    with_ui::<FlatFileChooserUI, _>(c, |ui| {
        if !c.selected_files().is_empty() {
            ui.update_file_name(c);
        }
        ui.update_approve_button(c);
    });
}

/// Double-click on a file or directory.
fn open(c: Component, index: usize) {
    let entries = c.file_entries();
    let Some(e) = entries.get(index) else { return };
    if e.is_dir {
        c.set_current_directory(&e.path);
    } else {
        c.set_selected_files_from_ui(vec![e.path.clone()]);
        c.approve_file_selection();
    }
}

/// Creates a folder and lets the user enter its name.
fn new_folder(c: Component) {
    let dir = c.current_directory();
    let base = popup_text(if cfg!(windows) { "FileChooser.win32.newFolder" } else { "FileChooser.other.newFolder" }, if cfg!(windows) { "New Folder" } else { "NewFolder" });
    let folder = (0..100).map(|i| if i == 0 { dir.join(&base) } else { dir.join(format!("{base}.{i}")) }).find(|p| !p.exists());
    let created = folder.filter(|f| std::fs::create_dir(f).is_ok());
    let Some(f) = created else {
        let m = popup_text("FileChooser.newFolderErrorText", "Error creating new folder");
        option_pane::show_message_dialog(Some(c), m.as_str(), Some(&m), option_pane::ERROR_MESSAGE);
        return;
    };
    c.rescan_current_directory();
    if let Some(i) = c.file_entries().iter().position(|e| e.path == f) {
        with_ui::<FlatFileChooserUI, _>(c, |ui| {
            if let Some(p) = ui.parts.get() {
                window::root_pane(c);
                p.files_panel.validate();
                if c.is_details_view() {
                    if let Some(r) = p.table.convert_row_to_view(i) {
                        table::change_selection(p.table, r, 0, false, false);
                    }
                } else {
                    p.list.set_selected_index(Some(i));
                    p.list.ensure_index_is_visible(i);
                }
            }
            ui.edit(c, i);
        });
    }
}

/// Splits a file name entered by the user; several names are enclosed in quotes.
fn parse_names(t: &str) -> Vec<String> {
    if !t.trim_start().starts_with('"') {
        return vec![t.to_string()];
    }
    t.split('"').enumerate().filter(|(i, s)| i % 2 == 1 && !s.is_empty()).map(|(_, s)| s.to_string()).collect()
}

/// The user has pressed Enter or the approve button (`BasicFileChooserUI.ApproveSelectionAction`).
fn approve(c: Component) {
    let Some((name, directory)) = with_ui::<FlatFileChooserUI, _>(c, |ui| {
        let p = ui.parts.get()?;
        let field_focused = p.file_name.has_focus();
        Some((p.file_name.text(), ui.selected_directory(c).filter(|_| !field_focused || p.file_name.text().is_empty())))
    })
    .flatten() else {
        return;
    };
    if let Some(d) = directory {
        c.set_current_directory(&d);
        return;
    }
    let dir = c.current_directory();
    let mode = c.file_selection_mode();
    if name.trim().is_empty() {
        if mode != FileSelectionMode::FilesOnly {
            // choose the current directory
            if c.selected_files().is_empty() {
                c.set_selected_files_from_ui(vec![dir]);
            }
            c.approve_file_selection();
        }
        return;
    }
    let names = if c.is_multi_file_selection() { parse_names(&name) } else { vec![name] };
    let files: Vec<PathBuf> = names
        .iter()
        .map(|n| match (n.strip_prefix("~/"), fc::home_directory()) {
            (Some(n), Some(h)) => h.join(n),
            _ => dir.join(n),
        })
        .collect();
    if let [f] = &files[..] {
        if f.is_dir() && mode == FileSelectionMode::FilesOnly {
            with_file_name(c, |n| n.set_text(""));
            c.set_current_directory(&normalize(f));
            return;
        }
        let pattern = names[0].contains(['*', '?']) || (names[0].contains('[') && names[0].contains(']'));
        if pattern && !f.exists() {
            let p = Path::new(&names[0]);
            if let Some(d) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
                c.set_current_directory(&dir.join(d));
            }
            if let Some(n) = p.file_name() {
                c.set_file_filter(Some(FileFilter::glob(&n.to_string_lossy())));
            }
            return;
        }
    }
    c.set_selected_files_from_ui(files.iter().map(|f| normalize(f)).collect());
    c.approve_file_selection();
}

/// Removes `.` and `..` from a path.
fn normalize(p: &Path) -> PathBuf {
    let mut r = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                r.pop();
            }
            std::path::Component::CurDir => {}
            c => r.push(c),
        }
    }
    r
}

fn with_file_name(c: Component, f: impl FnOnce(Component)) {
    if let Some(p) = with_ui::<FlatFileChooserUI, _>(c, |ui| ui.parts.get()).flatten() {
        f(p.file_name);
    }
}

//---- notifications of the file chooser ----

pub(crate) fn directory_changed(c: Component) {
    with_ui::<FlatFileChooserUI, _>(c, |ui| {
        ui.update_directory(c);
        ui.update_files(c);
        ui.show_directory_name(c);
    });
}
pub(crate) fn files_changed(c: Component) {
    with_ui::<FlatFileChooserUI, _>(c, |ui| {
        ui.update_files(c);
        ui.update_selection(c);
    });
}
pub(crate) fn selection_changed(c: Component) {
    with_ui::<FlatFileChooserUI, _>(c, |ui| {
        if c.selected_files().is_empty() {
            ui.update_file_name(c);
        }
        ui.update_selection(c);
    });
}
pub(crate) fn texts_changed(c: Component) {
    with_ui::<FlatFileChooserUI, _>(c, |ui| ui.update_texts(c));
}
pub(crate) fn filter_changed(c: Component) {
    with_ui::<FlatFileChooserUI, _>(c, |ui| ui.update_filters(c));
}
pub(crate) fn view_type_changed(c: Component) {
    with_ui::<FlatFileChooserUI, _>(c, |ui| ui.update_view(c));
}
/// Creates all components again.
pub(crate) fn rebuild(c: Component) {
    with_ui::<FlatFileChooserUI, _>(c, |ui| {
        ui.uninstall_components(c);
        ui.install_components(c);
    });
    c.revalidate();
    c.repaint();
}
/// Sets the default button and the focus after the dialog was shown.
pub(crate) fn dialog_shown(c: Component) {
    if let Some(p) = with_ui::<FlatFileChooserUI, _>(c, |ui| ui.parts.get()).flatten() {
        if let Some(rp) = window::root_pane(c) {
            set_default_button(rp, Some(p.approve));
        }
        p.file_name.request_focus();
    }
}

impl ComponentUI for FlatFileChooserUI {
    fn install_ui(&self, c: Component) {
        install_colors_and_font(c, "FileChooser.");
        c.set_opaque(false);
        if c.border_prop().is_replaceable() {
            c.set_border_ex(Some(Rc::new(EmptyBorder::new(Insets::new(12, 12, 11, 11)))), true);
        }
        self.install_components(c);
    }
    fn uninstall_ui(&self, c: Component) {
        self.uninstall_components(c);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        let d = c.layout().map(|l| l.preferred_layout_size(c)).unwrap_or_default();
        let min = self.minimum_size(c).unwrap_or_default();
        let w = self.shortcuts_pane.get().map_or(0, |s| s.preferred_size().width);
        Some(Dimension::new(d.width.max(min.width + w), d.height.max(min.height)))
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        Some(scale_dimension(MINIMUM_SIZE))
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        let Event::Key(k) = e else { return false };
        if k.kind != KeyEventKind::Pressed {
            return false;
        }
        input_maps::lookup_action("FileChooser.ancestorInputMap", &k.key_stroke()).is_some_and(|a| self.perform_named_action(c, &a))
    }
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        match action {
            "approveSelection" => approve(c),
            "cancelSelection" => c.cancel_file_selection(),
            "refresh" => c.rescan_current_directory(),
            "Go Up" => c.change_to_parent_directory(),
            "New Folder" => new_folder(c),
            "viewTypeList" | "viewTypeDetails" => {
                c.set_details_view(action == "viewTypeDetails");
                view_type_changed(c);
            }
            "editFileName" => {
                if ui_manager::get_bool("FileChooser.readOnly") {
                    return false;
                }
                match self.selected_entries(c)[..] {
                    [i] => self.edit(c, i),
                    _ => return false,
                }
            }
            _ => return false,
        }
        true
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, new: &Value) {
        match name {
            "componentOrientation" => {
                for x in self.created.borrow().iter() {
                    apply_component_orientation(*x, c.is_left_to_right());
                }
            }
            "ancestor" if !new.is_null() => {
                if let (Some(rp), Some(p)) = (window::root_pane(c), self.parts.get()) {
                    set_default_button(rp, Some(p.approve));
                }
            }
            _ => {}
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_sizes() {
        assert_eq!(parse_names("a b.txt"), ["a b.txt"]);
        assert_eq!(parse_names("\"a.txt\" \"b c.txt\""), ["a.txt", "b c.txt"]);
        assert_eq!(format_size(0), "0.0 KB");
        assert_eq!(format_size(6), "0.1 KB");
        assert_eq!(format_size(5000), "5.0 KB");
        assert_eq!(format_size(2_500_000), "2.5 MB");
        assert_eq!(normalize(Path::new("/a/b/../c/.")), PathBuf::from("/a/c"));
    }
}
