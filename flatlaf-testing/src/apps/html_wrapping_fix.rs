//! Checks that HTML text is not wrapped if the component has its preferred width (port of `FlatHtmlWrappingFixTest`).

use super::prelude::*;
use flatlaf_jide_oss::{JideButton, JideLabel};
use flatlaf_swingx::{JXBusyLabel, JXHyperlink};

const TEXT: &str = "الحياة جميلة";

pub fn show(frame: &Rc<FlatTestFrame>) {
    frame.set_content(create);
}

fn add_test(panel: Component, label: &str, create: impl Fn(&str) -> Component) {
    panel.add_to(Component::label(label), "newline");
    for html in [
        TEXT.to_string(),
        format!("{TEXT}<br>{TEXT}"),
        format!("text<br>{TEXT}"),
        // wrapped on purpose
        format!("<body width=50>{TEXT}</body>"),
    ] {
        panel.add(create(&format!("<html>{html}</html>")));
    }
}

fn create() -> Component {
    let panel1 = Component::panel(MigLayout::new("insets 0", "", "[top]0"));
    let panel2 = Component::panel(MigLayout::new("insets 0", "", "[top]0"));

    add_test(panel1, "JLabel", Component::label);
    add_test(panel1, "JButton", Component::button);
    add_test(panel1, "JToggleButton", Component::toggle_button);
    add_test(panel1, "JCheckBox", Component::check_box);
    add_test(panel1, "JRadioButton", Component::radio_button);
    add_test(panel1, "JMenu", Component::menu);
    add_test(panel1, "JMenuItem", Component::menu_item);
    add_test(panel1, "JCheckBoxMenuItem", |html| Component::check_box_menu_item(html, false));
    add_test(panel1, "JRadioButtonMenuItem", |html| Component::radio_button_menu_item(html, false));

    add_test(panel2, "JToolTip", Component::tooltip);
    add_test(panel2, "JComboBox", |html| Component::combo_box([html]));
    add_test(panel2, "JList", |html| Component::list(strings(&[html])));
    add_test(panel2, "JTree", |html| {
        let model = DefaultTreeModel::new("root");
        model.add(0, html);
        let tree = Component::tree(Rc::new(model));
        tree.set_prop("rootVisible", false);
        tree
    });
    add_test(panel2, "JTable", |html| Component::table(Rc::new(DefaultTableModel::new(&["Column 1"], vec![strings(&[html])]))));
    add_test(panel2, "JXBusyLabel", |html| JXBusyLabel::new(html).component());
    add_test(panel2, "JXHyperlink", |html| JXHyperlink::new(html).component());
    add_test(panel2, "JideLabel", |html| JideLabel::new(html).component());
    add_test(panel2, "JideButton", |html| JideButton::new(html).component());
    add_test(panel2, "JideToggleButton", |html| JideButton::toggle(html).component());

    let panel = Component::panel(BorderLayout::new(0, 0));
    panel.add_to(panel1, WEST);
    panel.add_to(panel2, EAST);
    panel
}
