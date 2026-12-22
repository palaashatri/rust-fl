//! Style classes (port of `TestFlatStyleClasses`).

mod common;

use common::rgb;
use flatlaf::defaults::ui_manager;
use flatlaf::laf::client_properties::STYLE_CLASS;
use flatlaf::ui::styling::{concat_styles, style_for_classes};
use flatlaf::ui::{Component, Kind};
use flatlaf::util::geom::Dimension;
use flatlaf::{Color, Value};

const BUTTON_PRIMARY: &str = "borderColor: #08f; background: #08f; foreground: #fff";
const SECONDARY: &str = "borderColor: #0f8; background: #0f8";
const TOGGLE_BUTTON_SECONDARY: &str = "selectedBackground: #f00";
const BACKGROUND: &str = "background: #f0f";

fn setup() -> std::sync::MutexGuard<'static, ()> {
    let lock = common::setup(false);
    let styles = [
        ("[style]Button.primary", BUTTON_PRIMARY),
        ("[style].secondary", SECONDARY),
        ("[style]ToggleButton.secondary", TOGGLE_BUTTON_SECONDARY),
        ("[style].test", BACKGROUND),
        ("[style]Button.test", "foreground: #000001"),
        ("[style]CheckBox.test", "foreground: #000002"),
        ("[style]ComboBox.test", "foreground: #000003"),
        ("[style]EditorPane.test", "foreground: #000004"),
        ("[style]FormattedTextField.test", "foreground: #000005"),
        ("[style]InternalFrame.test", "foreground: #000006"),
        ("[style]Label.test", "foreground: #000007"),
        ("[style]List.test", "foreground: #000008"),
        ("[style]MenuBar.test", "foreground: #000009"),
        ("[style]Menu.test", "foreground: #000010"),
        ("[style]MenuItem.test", "foreground: #000011"),
        ("[style]CheckBoxMenuItem.test", "foreground: #000012"),
        ("[style]RadioButtonMenuItem.test", "foreground: #000013"),
        ("[style]Panel.test", "foreground: #000034"),
        ("[style]PasswordField.test", "foreground: #000014"),
        ("[style]PopupMenu.test", "foreground: #000015"),
        ("[style]PopupMenuSeparator.test", "foreground: #000016"),
        ("[style]ProgressBar.test", "foreground: #000017"),
        ("[style]RadioButton.test", "foreground: #000018"),
        ("[style]ScrollBar.test", "foreground: #000019"),
        ("[style]ScrollPane.test", "foreground: #000020"),
        ("[style]Separator.test", "foreground: #000021"),
        ("[style]Slider.test", "foreground: #000022"),
        ("[style]Spinner.test", "foreground: #000023"),
        ("[style]SplitPane.test", "foreground: #000024"),
        ("[style]TabbedPane.test", "foreground: #000025"),
        ("[style]Table.test", "foreground: #000026"),
        ("[style]TableHeader.test", "foreground: #000027"),
        ("[style]TextArea.test", "foreground: #000028"),
        ("[style]TextField.test", "foreground: #000029"),
        ("[style]TextPane.test", "foreground: #000030"),
        ("[style]ToggleButton.test", "foreground: #000031"),
        ("[style]ToolBar.test", "foreground: #000032"),
        ("[style]Tree.test", "foreground: #000033"),
        ("[style]Button.test2", "foreground: #000100"),
        ("[style]CheckBox.test2", "foreground: #000200"),
        ("[style]Label.test2", "foreground: #000700"),
        ("[style]PopupMenuSeparator.test2", "foreground: #001600"),
        ("[style]RadioButton.test2", "foreground: #001800"),
        ("[style]Separator.test2", "foreground: #002100"),
        ("[style]ToggleButton.test2", "foreground: #003100"),
        ("[style]ToolBarSeparator.toolbar-separator-test", "separatorWidth: 21"),
        ("[style]ToolBarSeparator.toolbar-separator-test2", "separatorWidth: 31"),
    ];
    for (key, style) in styles {
        ui_manager::put(key, style);
    }
    lock
}

#[test]
fn style_for_class() {
    let _lock = setup();
    let get = |classes: Value, ty: &str| style_for_classes(&classes, ty).unwrap();
    let concat = |a, b| Value::from(concat_styles(Some(a), Some(b)).unwrap());

    assert_eq!(get("foo".into(), "Button"), Value::Null);
    assert_eq!(get("primary".into(), "Button"), BUTTON_PRIMARY.into());
    assert_eq!(get("secondary".into(), "Button"), SECONDARY.into());
    assert_eq!(get("secondary".into(), "ToggleButton"), concat(SECONDARY, TOGGLE_BUTTON_SECONDARY));
    assert_eq!(get("primary secondary".into(), "Button"), concat(BUTTON_PRIMARY, SECONDARY));
    assert_eq!(get("secondary primary".into(), "Button"), concat(SECONDARY, BUTTON_PRIMARY));
    assert_eq!(get("  secondary    primary  bla blu  ".into(), "Button"), concat(SECONDARY, BUTTON_PRIMARY));
    let list = Value::List(std::rc::Rc::new(vec!["secondary".into(), "primary".into()]));
    assert_eq!(get(list, "Button"), concat(SECONDARY, BUTTON_PRIMARY));
}

#[test]
fn apply() {
    let _lock = setup();
    for (classes, background) in [("primary", 0x0088ff), ("primary secondary", 0x00ff88), ("secondary primary", 0x0088ff)] {
        let c = Component::new(Kind::Button);
        c.put_client_property(STYLE_CLASS, classes);
        assert_eq!(c.background(), Some(rgb(background)));
        assert_eq!(c.foreground(), Some(Color::WHITE));
    }
}

#[test]
fn components() {
    let _lock = setup();
    let kinds = [
        (Kind::Button, 0x000001, 0x000100),
        (Kind::CheckBox, 0x000002, 0x000200),
        (Kind::ComboBox, 0x000003, 0),
        (Kind::EditorPane, 0x000004, 0),
        (Kind::FormattedTextField, 0x000005, 0),
        (Kind::InternalFrame, 0x000006, 0),
        (Kind::Label, 0x000007, 0x000700),
        (Kind::List, 0x000008, 0),
        (Kind::MenuBar, 0x000009, 0),
        (Kind::Menu, 0x000010, 0),
        (Kind::MenuItem, 0x000011, 0),
        (Kind::CheckBoxMenuItem, 0x000012, 0),
        (Kind::RadioButtonMenuItem, 0x000013, 0),
        (Kind::Panel, 0x000034, 0),
        (Kind::PasswordField, 0x000014, 0),
        (Kind::PopupMenu, 0x000015, 0),
        (Kind::PopupMenuSeparator, 0x000016, 0x001600),
        (Kind::ProgressBar, 0x000017, 0),
        (Kind::RadioButton, 0x000018, 0x001800),
        (Kind::ScrollBar, 0x000019, 0),
        (Kind::ScrollPane, 0x000020, 0),
        (Kind::Separator, 0x000021, 0x002100),
        (Kind::Slider, 0x000022, 0),
        (Kind::Spinner, 0x000023, 0),
        (Kind::SplitPane, 0x000024, 0),
        (Kind::TabbedPane, 0x000025, 0),
        (Kind::Table, 0x000026, 0),
        (Kind::TableHeader, 0x000027, 0),
        (Kind::TextArea, 0x000028, 0),
        (Kind::TextField, 0x000029, 0),
        (Kind::TextPane, 0x000030, 0),
        (Kind::ToggleButton, 0x000031, 0x003100),
        (Kind::ToolBar, 0x000032, 0),
        (Kind::Tree, 0x000033, 0),
    ];
    for (kind, foreground, foreground2) in kinds {
        let c = Component::new(kind);
        c.put_client_property(STYLE_CLASS, "test");
        assert_eq!(c.background(), Some(Color::MAGENTA), "{kind:?}");
        assert_eq!(c.foreground(), Some(rgb(foreground)), "{kind:?}");
        if foreground2 != 0 {
            c.put_client_property(STYLE_CLASS, "test2");
            assert_eq!(c.foreground(), Some(rgb(foreground2)), "{kind:?}");
        }
    }
}

#[test]
fn tool_bar_separator() {
    let _lock = setup();
    let c = Component::new(Kind::ToolBarSeparator);
    assert_eq!(c.preferred_size(), Dimension::new(0, 7));
    c.put_client_property(STYLE_CLASS, "toolbar-separator-test");
    assert_eq!(c.preferred_size(), Dimension::new(0, 21));
    c.put_client_property(STYLE_CLASS, "toolbar-separator-test2");
    assert_eq!(c.preferred_size(), Dimension::new(0, 31));
}
