//! Collects the styling properties of all components, borders and icons (port of `FlatStyleableInfosDump`).

use std::rc::Rc;

use flatlaf::defaults::value::{InstanceParams, Value};
use flatlaf::icons::Icon;
use flatlaf::registry;
use flatlaf::ui::border::Border;
use flatlaf::ui::component::Kind;
use flatlaf::ui::flat_border::FlatDropShadowBorder;
use flatlaf::ui::styling;
use flatlaf::util::geom::Insets;
use flatlaf::Component;
use flatlaf_swingx::{JXBusyLabel, JXDatePicker, JXHyperlink, JXMonthView, JXTaskPane, JXTipOfTheDay, JXTitledPanel};

/// Style keys and Java types of the values.
pub type Infos = Vec<(String, &'static str)>;

fn create(class_name: &str) -> Value {
    registry::create_instance(&InstanceParams { class_name: class_name.to_string(), params: Vec::new(), resolved: Vec::new() })
}

/// Something that has styling properties.
pub enum Styleable {
    Component(Component),
    Border(Rc<dyn Border>),
    Icon(Rc<dyn Icon>),
}

impl Styleable {
    pub fn infos(&self) -> Infos {
        match self {
            Styleable::Component(c) => styling::styleable_infos(*c),
            Styleable::Border(b) => b.styleable_infos(),
            Styleable::Icon(i) => i.styleable_infos(),
        }
    }
    pub fn value(&self, key: &str) -> Option<Value> {
        match self {
            Styleable::Component(c) => styling::styleable_value(*c, key),
            Styleable::Border(b) => b.styleable_value(key),
            Styleable::Icon(i) => i.styleable_value(key),
        }
    }
}

/// Styling properties of all components, borders and icons.
pub fn collect() -> Vec<(&'static str, Infos)> {
    styleables().into_iter().map(|(name, s)| (name, s.infos())).collect()
}

/// New instances of all components, borders and icons.
/// Requires that a FlatLaf theme and the SwingX add-on are installed.
pub fn styleables() -> Vec<(&'static str, Styleable)> {
    let mut v = Vec::new();

    // components
    let components = [
        ("JButton", Kind::Button),
        ("JCheckBox", Kind::CheckBox),
        ("JCheckBoxMenuItem", Kind::CheckBoxMenuItem),
        ("JComboBox", Kind::ComboBox),
        ("JEditorPane", Kind::EditorPane),
        ("JFormattedTextField", Kind::FormattedTextField),
        ("JInternalFrame", Kind::InternalFrame),
        ("JLabel", Kind::Label),
        ("JList", Kind::List),
        ("JMenu", Kind::Menu),
        ("JMenuBar", Kind::MenuBar),
        ("JMenuItem", Kind::MenuItem),
        ("JPanel", Kind::Panel),
        ("JPasswordField", Kind::PasswordField),
        ("JPopupMenu", Kind::PopupMenu),
        ("JPopupMenu.Separator", Kind::PopupMenuSeparator),
        ("JProgressBar", Kind::ProgressBar),
        ("JRadioButton", Kind::RadioButton),
        ("JRadioButtonMenuItem", Kind::RadioButtonMenuItem),
        ("JScrollBar", Kind::ScrollBar),
        ("JScrollPane", Kind::ScrollPane),
        ("JSeparator", Kind::Separator),
        ("JSlider", Kind::Slider),
        ("JSpinner", Kind::Spinner),
        ("JSplitPane", Kind::SplitPane),
        ("JTabbedPane", Kind::TabbedPane),
        ("JTable", Kind::Table),
        ("JTableHeader", Kind::TableHeader),
        ("JTextArea", Kind::TextArea),
        ("JTextField", Kind::TextField),
        ("JTextPane", Kind::TextPane),
        ("JToggleButton", Kind::ToggleButton),
        ("JToolBar", Kind::ToolBar),
        ("JToolBar.Separator", Kind::ToolBarSeparator),
        ("JTree", Kind::Tree),
    ];
    v.extend(components.map(|(n, k)| (n, Styleable::Component(Component::new(k)))));

    // borders
    for n in ["FlatBorder", "FlatButtonBorder", "FlatDropShadowBorder", "FlatMenuBarBorder", "FlatPopupMenuBorder", "FlatRoundBorder", "FlatScrollPaneBorder", "FlatTextBorder", "FlatInternalFrameBorder"] {
        let border = match n {
            "FlatDropShadowBorder" => Some(Rc::new(FlatDropShadowBorder::new(None, Insets::default(), 0.5)) as Rc<dyn Border>),
            "FlatInternalFrameBorder" => create("com.formdev.flatlaf.ui.FlatInternalFrameUI$FlatInternalFrameBorder").as_border(),
            _ => create(&format!("com.formdev.flatlaf.ui.{n}")).as_border(),
        };
        v.push((n, Styleable::Border(border.unwrap_or_else(|| panic!("{n}")))));
    }

    // icons
    for n in [
        "FlatCapsLockIcon",
        "FlatCheckBoxIcon",
        "FlatCheckBoxMenuItemIcon",
        "FlatClearIcon",
        "FlatHelpButtonIcon",
        "FlatMenuArrowIcon",
        "FlatRadioButtonIcon",
        "FlatRadioButtonMenuItemIcon",
        "FlatSearchIcon",
        "FlatSearchWithHistoryIcon",
        "FlatTabbedPaneCloseIcon",
    ] {
        v.push((n, Styleable::Icon(create(&format!("com.formdev.flatlaf.icons.{n}")).as_icon().unwrap_or_else(|| panic!("{n}")))));
    }

    // SwingX components
    v.push(("JXBusyLabel", Styleable::Component(JXBusyLabel::new("").component())));
    v.push(("JXDatePicker", Styleable::Component(JXDatePicker::new(None).component())));
    v.push(("JXHyperlink", Styleable::Component(JXHyperlink::new("").component())));
    v.push(("JXMonthView", Styleable::Component(JXMonthView::new().component())));
    v.push(("JXTaskPane", Styleable::Component(JXTaskPane::new("").component())));
    v.push(("JXTipOfTheDay", Styleable::Component(JXTipOfTheDay::new(Vec::new()).component())));
    v.push(("JXTitledPanel", Styleable::Component(JXTitledPanel::new("").component())));
    v
}

/// Text in the format of the Java version.
pub fn dump(infos: Vec<(&'static str, Infos)>) -> String {
    let mut s = String::new();
    for (name, mut infos) in infos {
        s += &format!("#---- {name} ----\n\n");
        infos.sort_by_cached_key(|i| i.0.to_lowercase());
        for (key, java_type) in infos {
            s += &format!("{key:<50} {java_type}\n");
        }
        s += "\n\n";
    }
    s
}
