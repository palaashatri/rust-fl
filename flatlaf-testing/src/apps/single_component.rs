//! Frame that shows a single component (port of `FlatSingleComponentTest`) and
//! a table for checking the size of cells at various scale factors (port of `FlatTableHiDPIRenderingTest`).

use super::frame::create_laf;
use super::prelude::*;
use crate::test_laf::FlatTestLaf;
use flatlaf::laf::system_properties::{self, UI_SCALE};
use flatlaf::laf::themes::*;
use flatlaf::swing::table::{self, ColumnClass, TableModel};
use flatlaf::graphics::Transform;
use flatlaf::util::hidpi::scale_to_1x;
use flatlaf_demo::demo_prefs;

const PREFS_ROOT_PATH: &str = "flatlaf-test-single";
const KEY_SCALE_FACTOR: &str = "scaleFactor";

/// Shows a button.
pub fn show(args: &[String]) -> Component {
    launch("FlatSingleComponentTest", || Component::button("hello"), args)
}

/// Shows a table.
pub fn show_table(args: &[String]) -> Component {
    launch("FlatTableHiDPIRenderingTest", create_table, args)
}

fn launch(title: &str, create: impl FnOnce() -> Component, args: &[String]) -> Component {
    super::frame::init_with(PREFS_ROOT_PATH, KEY_SCALE_FACTOR, args);
    let frame = window::frame(title);
    window::set_close_operation(frame, window::CloseOperation::Dispose);

    let c = create();
    let content_pane = window::content_pane(frame);
    content_pane.set_layout(Some(MigLayout::new("", "", if c.kind() == Kind::ScrollPane { "[grow,fill][]" } else { "[][grow]" })));
    content_pane.add(c);

    let info_label = Component::label("");
    info_label.set_enabled(false);
    content_pane.add_to(info_label, "newline, aligny bottom,growy 0");

    // register F1, F2, ... keys to switch to Light, Dark or other LaFs
    for (key, class_name) in [
        ("F1", FlatLightLaf::CLASS_NAME),
        ("F2", FlatDarkLaf::CLASS_NAME),
        ("F3", FlatIntelliJLaf::CLASS_NAME),
        ("F4", FlatDarculaLaf::CLASS_NAME),
        ("F5", FlatMacLightLaf::CLASS_NAME),
        ("F6", FlatMacDarkLaf::CLASS_NAME),
        ("F8", FlatTestLaf::CLASS_NAME),
    ] {
        register_key(content_pane, key, move || apply_look_and_feel(class_name));
    }

    // register Alt+F1, F2, ... keys to change user scale factor
    let factors = [None, Some("1"), Some("1.25"), Some("1.5"), Some("1.75"), Some("2"), Some("2.5"), Some("3"), Some("3.5"), Some("4"), Some("5"), Some("6")];
    for (i, factor) in factors.into_iter().enumerate() {
        register_key(content_pane, &format!("alt F{}", i + 1), move || apply_scale_factor(frame, factor));
    }

    // register Alt+Shift+F1, F2, ... keys to change system scale factor
    demo_prefs::register_system_scale_factors(frame);

    // register Alt+Shift+S to enable/disable interprocess Laf sync
    demo_prefs::init_laf_sync(frame);

    // register Alt+R key to toggle component orientation
    register_key(content_pane, "alt R", move || {
        let ltr = frame.is_left_to_right();
        frame.set_left_to_right_tree(!ltr);
        frame.revalidate();
        frame.repaint();
    });

    // register ESC key to close frame
    register_key(content_pane, "ESCAPE", move || window::request_close(frame));

    // update info when opened or moved to another screen
    frame.add_property_listener(Rc::new(move |_, name, _, _| {
        if name == "bounds" || name == "visible" {
            update_info(frame, info_label);
        }
    }));
    let listener = ui_manager::add_property_change_listener(move |name, _, _| {
        if name == "lookAndFeel" {
            // update info because user scale factor may change
            invoke_later(move || update_info(frame, info_label));
        }
    });
    window::on_closed(frame, move |_| ui_manager::remove_property_change_listener(listener));
    // update info because user scale factor may change
    on_scale_change(frame, move |_, _, _| update_info(frame, info_label));

    update_info(frame, info_label);
    frame.set_minimum_size(Some(Dimension::new(scale(300), scale(150))));
    window::pack(frame);
    window::set_location_relative_to(frame, None);
    window::show(frame);
    frame
}

fn update_info(frame: Component, info_label: Component) {
    if !frame.is_alive() {
        return;
    }
    let (system, user) = (window::scale_factor(frame), ui_scale::user_scale_factor());
    let mut s = format!(" (FlatLaf for Rust {}", env!("CARGO_PKG_VERSION"));
    if system != 1.0 {
        s += &format!(";  system scale factor {system:?}");
    }
    if user != 1.0 {
        s += &format!(";  user scale factor {user:?}");
    }
    if system == 1.0 && user == 1.0 {
        s += "; no scaling";
    }
    s += ")";
    if info_label.text() != s {
        info_label.set_text(&s);
    }
}

fn apply_look_and_feel(class_name: &str) {
    if let Some(laf) = create_laf(class_name) {
        laf.setup();
        laf::update_ui();
    }
}

fn apply_scale_factor(frame: Component, factor: Option<&str>) {
    match factor {
        Some(f) => {
            system_properties::set(UI_SCALE, f);
            demo_prefs::state().put(KEY_SCALE_FACTOR, f);
        }
        None => {
            system_properties::clear(UI_SCALE);
            demo_prefs::state().remove(KEY_SCALE_FACTOR);
        }
    }
    if let Some(laf) = ui_manager::look_and_feel() {
        apply_look_and_feel(&laf.class_name());
    }
    window::pack(frame);
}

//---- table ----

struct CellsModel;

impl TableModel for CellsModel {
    fn row_count(&self) -> usize {
        50
    }
    fn column_count(&self) -> usize {
        3
    }
    fn column_name(&self, column: usize) -> String {
        ["cell (logical px)", "cell (device px)", "gap (device px)"][column].to_string()
    }
    fn value_at(&self, row: usize, column: usize) -> Value {
        Value::str(&format!("Cell {row} / {column}"))
    }
}

fn create_table() -> Component {
    ui_manager::put("Table.showVerticalLines", true);
    ui_manager::put("Table.showHorizontalLines", true);
    ui_manager::put("Table.intercellSpacing", Dimension::new(1, 1));
    ui_manager::put("Table.gridColor", Color::rgb(0xd9, 0xd9, 0xd9));
    ui_manager::put("Table.rowHeight", 21);
    ui_manager::put("Table.cellMargins", Insets::new(1, 3, 1, 3));

    let t = Component::table(Rc::new(CellsModel));
    let default_renderer = Component::label("");
    t.set_default_table_renderer(
        ColumnClass::Object,
        Some(Rc::new(move |t, value, st| {
            let c = default_renderer;
            table::configure_default_renderer(c, t, value, st, ColumnClass::Object);
            c.set_opaque(true);
            if !st.selected {
                c.set_background(Some(Color::rgb(221, 238, 255)));
            }
            let Some(row) = st.row else { return c };
            let r = table::cell_rect(t, row, 0, false);
            let factor = t.window().map_or(1.0, window::scale_factor);
            let transform = Transform::from_scale(factor, factor);
            c.set_text(&match st.column {
                0 => format!("{row}:   y {}   h {}", r.y, r.height),
                1 => {
                    let d = scale_to_1x(transform, r.x, r.y, r.width, r.height);
                    format!("y {}   h {}", d.y, d.height)
                }
                _ => {
                    let gap = scale_to_1x(transform, r.x + r.width, r.y + r.height, 1, 1);
                    format!("w {}   h {}", gap.width, gap.height)
                }
            });
            c
        })),
    );
    let sp = Component::new(Kind::ScrollPane);
    sp.set_viewport_view(Some(t));
    sp
}
