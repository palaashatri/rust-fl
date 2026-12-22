//! The parts of Swing that FlatLaf relies on: component properties, models,
//! layout managers and default (Basic) behavior.

pub mod button;
pub mod clipboard;
pub mod color_chooser;
pub mod combo;
pub mod document;
pub mod file_chooser;
pub mod input;
pub mod internal_frame;
pub mod layout;
pub mod list;
pub mod menu;
pub mod option_pane;
pub mod range;
pub mod renderer;
pub mod scroll;
pub mod selection;
pub mod spinner;
pub mod split_pane;
pub mod tabbed_pane;
pub mod table;
pub mod table_header;
pub mod text;
pub mod tool_bar;
pub mod tooltip;
pub mod tree;
pub mod window;

use std::rc::Rc;

use crate::ui::component::{Component, Kind};
use crate::ui::styling::StyleFields;

/// `javax.swing.SwingConstants`
pub mod constants {
    pub const CENTER: i32 = 0;
    pub const TOP: i32 = 1;
    pub const LEFT: i32 = 2;
    pub const BOTTOM: i32 = 3;
    pub const RIGHT: i32 = 4;
    pub const LEADING: i32 = 10;
    pub const TRAILING: i32 = 11;
    pub const HORIZONTAL: i32 = 0;
    pub const VERTICAL: i32 = 1;
}

fn set<T: StyleFields>(c: Component, p: T) {
    c.with_mut(|d| d.props = Some(Rc::new(p)));
}

/// Creates the component properties for a component kind.
pub(crate) fn init_component(c: Component) {
    let kind = c.kind();
    match kind {
        k if k.is_button() || k == Kind::Label => {
            let p = button::LabeledProps::new();
            p.horizontal_alignment.set(match k {
                Kind::Label | Kind::CheckBox | Kind::RadioButton | Kind::Menu | Kind::MenuItem | Kind::CheckBoxMenuItem | Kind::RadioButtonMenuItem => constants::LEADING,
                _ => constants::CENTER,
            });
            if k == Kind::CheckBox || k == Kind::RadioButton {
                p.border_painted.set(false);
            }
            if k.is_menu_item() {
                p.focus_painted.set(false);
            }
            set(c, p);
            c.with_mut(|d| {
                d.focusable = k != Kind::Label && !k.is_menu_item();
                d.opaque = false;
            });
            if k == Kind::Menu {
                menu::init_menu(c);
            }
        }
        k if k.is_window() => {
            set(c, window::WindowProps::new());
            window::init_window(c);
            c.with_mut(|d| d.opaque = true);
        }
        k if k.is_text_component() => {
            set(c, text::TextProps::new());
            c.with_mut(|d| {
                d.focusable = true;
                d.opaque = true;
            });
            text::init(c);
        }
        Kind::ScrollBar => set(c, range::ScrollBarProps::new()),
        Kind::Slider => {
            set(c, range::SliderProps::new());
            c.with_mut(|d| d.focusable = true);
        }
        Kind::ProgressBar => set(c, range::ProgressBarProps::new()),
        // orientation of tool bar separators is set when added to a tool bar
        Kind::Separator | Kind::PopupMenuSeparator | Kind::ToolBarSeparator => set(c, range::SeparatorProps::new()),
        Kind::ScrollPane => {
            set(c, scroll::ScrollPaneProps::new());
            c.with_mut(|d| d.opaque = true);
            scroll::init(c);
        }
        Kind::Viewport => c.with_mut(|d| d.opaque = true),
        Kind::List => {
            set(c, list::ListProps::new());
            c.with_mut(|d| {
                d.focusable = true;
                d.opaque = true;
            });
            list::init(c);
        }
        Kind::ComboBox => {
            set(c, combo::ComboBoxProps::new());
            c.with_mut(|d| {
                d.focusable = true;
                d.opaque = true;
            });
            combo::init(c);
        }
        Kind::Spinner => {
            set(c, spinner::SpinnerProps::new());
            c.with_mut(|d| d.opaque = true);
            spinner::init(c);
        }
        Kind::MenuBar => {
            set(c, menu::MenuBarProps::new());
            c.with_mut(|d| d.opaque = true);
        }
        Kind::PopupMenu => {
            set(c, menu::PopupMenuProps::new());
            c.with_mut(|d| d.opaque = true);
            menu::init_popup_menu(c);
        }
        Kind::ToolTip => {
            set(c, tooltip::ToolTipProps::new());
            c.with_mut(|d| d.opaque = true);
        }
        Kind::SplitPane => {
            set(c, split_pane::SplitPaneProps::new());
            c.with_mut(|d| {
                d.focusable = true;
                d.opaque = true;
            });
            split_pane::init(c);
        }
        Kind::ColorChooser => {
            c.with_mut(|d| d.opaque = true);
            color_chooser::init(c);
        }
        Kind::FileChooser => {
            c.with_mut(|d| d.opaque = true);
            file_chooser::init(c);
        }
        Kind::OptionPane => {
            set(c, option_pane::OptionPaneProps::new());
            c.with_mut(|d| d.opaque = true);
            option_pane::init(c);
        }
        Kind::ToolBar => {
            set(c, tool_bar::ToolBarProps::new());
            c.with_mut(|d| d.opaque = true);
            tool_bar::init(c);
        }
        Kind::TabbedPane => {
            set(c, tabbed_pane::TabbedPaneProps::new());
            c.with_mut(|d| d.focusable = true);
            tabbed_pane::init(c);
        }
        Kind::Tree => {
            set(c, tree::TreeProps::new());
            c.with_mut(|d| {
                d.focusable = true;
                d.opaque = true;
            });
            tree::init(c);
        }
        Kind::Table => {
            set(c, table::TableProps::new());
            c.with_mut(|d| {
                d.focusable = true;
                d.opaque = true;
            });
            table::init(c);
        }
        Kind::TableHeader => c.with_mut(|d| {
            d.focusable = true;
            d.opaque = true;
        }),
        Kind::InternalFrame => {
            set(c, internal_frame::InternalFrameProps::new());
            internal_frame::init_frame(c);
        }
        Kind::DesktopPane => internal_frame::init_desktop(c),
        Kind::RootPane => {
            set(c, window::RootPaneProps::new());
            window::init_root_pane(c);
        }
        _ => {}
    }
}

/// Whether the text is HTML (`BasicHTML.isHTMLString()`).
pub fn is_html(s: &str) -> bool {
    s.get(..6).is_some_and(|p| p.eq_ignore_ascii_case("<html>"))
}

/// Releases resources of a component that is going to be destroyed.
pub(crate) fn dispose_component(c: Component) {
    match c.kind() {
        Kind::InternalFrame => internal_frame::dispose_frame(c),
        Kind::List => list::dispose(c),
        Kind::ComboBox => combo::dispose(c),
        Kind::Table => table::dispose(c),
        Kind::Tree => tree::dispose(c),
        Kind::TableHeader => table_header::dispose(c),
        Kind::Menu | Kind::PopupMenu => menu::dispose(c),
        _ => {}
    }
}

/// Components that belong to a component, but are not its children (e.g. popup menus).
pub(crate) fn detached_children(c: Component) -> Vec<Component> {
    let mut v = Vec::new();
    if c.kind() == Kind::Menu {
        v.push(c.popup_menu());
    }
    if c.kind() == Kind::InternalFrame {
        // the icon is a child of the desktop pane if shown
        v.extend(Some(internal_frame::desktop_icon(c)).filter(|i| i.is_alive() && i.parent().is_none()));
    }
    if c.kind() == Kind::DesktopIcon {
        v.extend(internal_frame::frame_of_icon(c).filter(|_| c.parent().is_some()));
    }
    v.extend(c.component_popup_menu());
    if c.kind() == Kind::Table {
        // table header is usually a child of a scroll pane
        v.extend(c.table_header().filter(|h| h.parent().is_none()));
    }
    v
}
