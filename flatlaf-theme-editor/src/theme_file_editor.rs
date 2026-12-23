//! Main window of the theme editor (port of `FlatThemeFileEditor`).

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::{fs, io};

use flatlaf::icons::FlatClearIcon;
use flatlaf::laf::{self, themes::*};
use flatlaf::swing::list::configure_default_renderer;
use flatlaf::swing::system_file_chooser::{ApproveContext, FileSelectionMode, SystemFileChooser};
use flatlaf::ui::component::Cursor;
use flatlaf::util::ui_scale::{scale, unscale};
use flatlaf::util::{logging, system_info};
use flatlaf_extras::{desktop, svg_utils};

use crate::prefs;
use crate::prelude::*;
use crate::properties_base_manager::PropertiesBaseManager;
use crate::text_area_actions::{INSERT_COLOR, PICK_COLOR};
use crate::theme_editor_overlay::{SHOW_HSL, SHOW_LUMA, SHOW_RGB};
use crate::theme_editor_pane::FlatThemeEditorPane;

const KEY_DIRECTORIES: &str = "directories";
const KEY_RECENT_DIRECTORY: &str = "recentDirectory";
const KEY_RECENT_FILE: &str = "recentFile";
const KEY_WINDOW_BOUNDS: &str = "windowBounds";
const KEY_PREVIEW: &str = "preview";
const KEY_PREVIEW_COLOR_FUNCTION: &str = "previewColorFunction";
pub(crate) const KEY_LAF: &str = "laf";
const KEY_FONT_SIZE_INCR: &str = "fontSizeIncr";
const KEY_SHOW_HSL_COLORS: &str = "showHslColors";
const KEY_SHOW_RGB_COLORS: &str = "showRgbColors";
const KEY_SHOW_COLOR_LUMA: &str = "showColorLuma";

const TITLE: &str = "FlatLaf Theme Editor";
const PROPERTIES: &str = ".properties";
/// Width of the area of a directory in the combo box popup that removes the directory.
const CLEAR_WIDTH: i32 = 24;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub menu_bar: Component,
    pub file_menu: Component,
    pub open_directory_menu_item: Component,
    pub new_properties_file_menu_item: Component,
    pub save_all_menu_item: Component,
    pub exit_menu_item: Component,
    pub edit_menu: Component,
    pub find_menu_item: Component,
    pub insert_color_menu_item: Component,
    pub pick_color_menu_item: Component,
    pub view_menu: Component,
    pub preview_menu_item: Component,
    pub preview_color_function_menu_item: Component,
    pub light_laf_menu_item: Component,
    pub dark_laf_menu_item: Component,
    pub incr_font_size_menu_item: Component,
    pub decr_font_size_menu_item: Component,
    pub reset_font_size_menu_item: Component,
    pub show_hslcolors_menu_item: Component,
    pub show_rgbcolors_menu_item: Component,
    pub show_color_luma_menu_item: Component,
    pub window_menu: Component,
    pub activate_editor_menu_item: Component,
    pub next_editor_menu_item: Component,
    pub previous_editor_menu_item: Component,
    pub help_menu: Component,
    pub about_menu_item: Component,
    pub control_panel: Component,
    pub directory_label: Component,
    pub directory_field: Component,
    pub open_directory_button: Component,
    pub tabbed_pane: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let menu_bar = Component::menu_bar();
        let file_menu = Component::menu("");
        let open_directory_menu_item = Component::menu_item("");
        let new_properties_file_menu_item = Component::menu_item("");
        let save_all_menu_item = Component::menu_item("");
        let exit_menu_item = Component::menu_item("");
        let edit_menu = Component::menu("");
        let find_menu_item = Component::menu_item("");
        let insert_color_menu_item = Component::menu_item("");
        let pick_color_menu_item = Component::menu_item("");
        let view_menu = Component::menu("");
        let preview_menu_item = Component::check_box_menu_item("", false);
        let preview_color_function_menu_item = Component::check_box_menu_item("", false);
        let light_laf_menu_item = Component::radio_button_menu_item("", false);
        let dark_laf_menu_item = Component::radio_button_menu_item("", false);
        let incr_font_size_menu_item = Component::menu_item("");
        let decr_font_size_menu_item = Component::menu_item("");
        let reset_font_size_menu_item = Component::menu_item("");
        let show_hslcolors_menu_item = Component::check_box_menu_item("", false);
        let show_rgbcolors_menu_item = Component::check_box_menu_item("", false);
        let show_color_luma_menu_item = Component::check_box_menu_item("", false);
        let window_menu = Component::menu("");
        let activate_editor_menu_item = Component::menu_item("");
        let next_editor_menu_item = Component::menu_item("");
        let previous_editor_menu_item = Component::menu_item("");
        let help_menu = Component::menu("");
        let about_menu_item = Component::menu_item("");
        let control_panel = Component::panel(BorderLayout::new(0, 0));
        let mac_full_window_content_buttons_placeholder = Component::panel(BorderLayout::new(0, 0));
        let directory_label = Component::label("");
        let directory_field = Component::combo_box([] as [&str; 0]);
        let open_directory_button = Component::button("");
        let tabbed_pane = *FlatTabbedPane::new();
        this.set_prop("title", TITLE);
        let content_pane = window::content_pane(this);
        content_pane.set_layout(Some(BorderLayout::new(0, 0)));
        file_menu.set_text("File");
        open_directory_menu_item.set_text("Open Directory...");
        open_directory_menu_item.set_mnemonic('O');
        open_directory_menu_item.set_accelerator(&menu_key("O"));
        open_directory_menu_item.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/menu-open.svg"));
        file_menu.add(open_directory_menu_item);
        new_properties_file_menu_item.set_text("New Properties File...");
        new_properties_file_menu_item.set_accelerator(&menu_key("N"));
        new_properties_file_menu_item.set_mnemonic('N');
        new_properties_file_menu_item.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/add.svg"));
        file_menu.add(new_properties_file_menu_item);
        save_all_menu_item.set_text("Save All");
        save_all_menu_item.set_mnemonic('S');
        save_all_menu_item.set_accelerator(&menu_key("S"));
        save_all_menu_item.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/menu-saveall.svg"));
        file_menu.add(save_all_menu_item);
        file_menu.add_separator();
        exit_menu_item.set_text("Exit");
        exit_menu_item.set_mnemonic('X');
        exit_menu_item.set_accelerator(&menu_key("Q"));
        file_menu.add(exit_menu_item);
        menu_bar.add(file_menu);
        edit_menu.set_text("Edit");
        edit_menu.set_mnemonic('E');
        find_menu_item.set_text("Find/Replace");
        find_menu_item.set_accelerator(&menu_key("F"));
        find_menu_item.set_mnemonic('F');
        edit_menu.add(find_menu_item);
        edit_menu.add_separator();
        insert_color_menu_item.set_text("Insert Color");
        insert_color_menu_item.set_accelerator(&menu_key("G"));
        edit_menu.add(insert_color_menu_item);
        pick_color_menu_item.set_text("Pick Color from Screen");
        pick_color_menu_item.set_accelerator(&menu_key("shift G"));
        edit_menu.add(pick_color_menu_item);
        menu_bar.add(edit_menu);
        view_menu.set_text("View");
        view_menu.set_mnemonic('V');
        preview_menu_item.set_text("Preview");
        preview_menu_item.set_accelerator(&menu_key("P"));
        view_menu.add(preview_menu_item);
        preview_color_function_menu_item.set_text("Color Function Preview");
        view_menu.add(preview_color_function_menu_item);
        view_menu.add_separator();
        light_laf_menu_item.set_text("Light Laf");
        light_laf_menu_item.set_mnemonic('L');
        light_laf_menu_item.set_selected(true);
        light_laf_menu_item.set_accelerator("alt F1");
        view_menu.add(light_laf_menu_item);
        dark_laf_menu_item.set_text("Dark Laf");
        dark_laf_menu_item.set_mnemonic('D');
        dark_laf_menu_item.set_accelerator("alt F2");
        view_menu.add(dark_laf_menu_item);
        view_menu.add_separator();
        incr_font_size_menu_item.set_text("Increase Font Size");
        incr_font_size_menu_item.set_accelerator(&menu_key("PLUS"));
        view_menu.add(incr_font_size_menu_item);
        decr_font_size_menu_item.set_text("Decrease Font Size");
        decr_font_size_menu_item.set_accelerator(&menu_key("MINUS"));
        view_menu.add(decr_font_size_menu_item);
        reset_font_size_menu_item.set_text("Reset Font Size");
        reset_font_size_menu_item.set_accelerator(&menu_key("0"));
        view_menu.add(reset_font_size_menu_item);
        view_menu.add_separator();
        show_hslcolors_menu_item.set_text("Show HSL colors");
        view_menu.add(show_hslcolors_menu_item);
        show_rgbcolors_menu_item.set_text("Show RGB colors (hex)");
        view_menu.add(show_rgbcolors_menu_item);
        show_color_luma_menu_item.set_text("Show color luma");
        view_menu.add(show_color_luma_menu_item);
        menu_bar.add(view_menu);
        window_menu.set_text("Window");
        window_menu.set_mnemonic('W');
        activate_editor_menu_item.set_text("Activate Editor");
        activate_editor_menu_item.set_mnemonic('A');
        activate_editor_menu_item.set_accelerator("F12");
        window_menu.add(activate_editor_menu_item);
        next_editor_menu_item.set_text("Next Editor");
        next_editor_menu_item.set_accelerator(&menu_key("PAGE_DOWN"));
        next_editor_menu_item.set_mnemonic('N');
        window_menu.add(next_editor_menu_item);
        previous_editor_menu_item.set_text("Previous Editor");
        previous_editor_menu_item.set_mnemonic('P');
        previous_editor_menu_item.set_accelerator(&menu_key("PAGE_UP"));
        window_menu.add(previous_editor_menu_item);
        menu_bar.add(window_menu);
        help_menu.set_text("Help");
        help_menu.set_mnemonic('H');
        about_menu_item.set_text("About");
        about_menu_item.set_mnemonic('A');
        help_menu.add(about_menu_item);
        menu_bar.add(help_menu);
        window::set_menu_bar(this, Some(menu_bar));
        control_panel.set_layout(Some(MigLayout::new(
            "insets panel,hidemode 3",
            "[fill][grow,fill][fill]",
            "[]",
        )));
        control_panel.add_to(mac_full_window_content_buttons_placeholder, "west");
        directory_label.set_text("Directory:");
        control_panel.add_to(directory_label, "cell 0 0");
        directory_field.set_editable(false);
        directory_field.set_focusable(false);
        directory_field.set_prop("maximumRowCount", 30);
        control_panel.add_to(directory_field, "cell 1 0");
        open_directory_button.set_focusable(false);
        open_directory_button.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/menu-open.svg"));
        control_panel.add_to(open_directory_button, "cell 2 0");
        content_pane.add_to(control_panel, NORTH);
        tabbed_pane.set_tab_layout_policy(SCROLL_TAB_LAYOUT);
        tabbed_pane.set_focusable(false);
        content_pane.add_to(tabbed_pane, BORDER_CENTER);
        let laf_button_group = ButtonGroup::new();
        laf_button_group.add(light_laf_menu_item);
        laf_button_group.add(dark_laf_menu_item);
        Form {
            this,
            menu_bar,
            file_menu,
            open_directory_menu_item,
            new_properties_file_menu_item,
            save_all_menu_item,
            exit_menu_item,
            edit_menu,
            find_menu_item,
            insert_color_menu_item,
            pick_color_menu_item,
            view_menu,
            preview_menu_item,
            preview_color_function_menu_item,
            light_laf_menu_item,
            dark_laf_menu_item,
            incr_font_size_menu_item,
            decr_font_size_menu_item,
            reset_font_size_menu_item,
            show_hslcolors_menu_item,
            show_rgbcolors_menu_item,
            show_color_luma_menu_item,
            window_menu,
            activate_editor_menu_item,
            next_editor_menu_item,
            previous_editor_menu_item,
            help_menu,
            about_menu_item,
            control_panel,
            directory_label,
            directory_field,
            open_directory_button,
            tabbed_pane,
        }
    }
}

pub struct FlatThemeFileEditor {
    form: Form,
    dir: RefCell<Option<PathBuf>>,
    editors: RefCell<Vec<Rc<FlatThemeEditorPane>>>,
    in_load_directory: Cell<bool>,
    properties_base_manager: PropertiesBaseManager,
    new_button: Component,
}

impl Deref for FlatThemeFileEditor {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatThemeFileEditor {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [open_directory_menu_item, open_directory_button] => open_directory);
        connect!(self, on_action, [new_properties_file_menu_item] => new_properties_file);
        connect!(self, on_action, [save_all_menu_item] => save_all_files);
        connect!(self, on_action, [exit_menu_item] => exit);
        connect!(self, on_action, [find_menu_item] => find);
        connect!(self, on_action, [insert_color_menu_item] => insert_color);
        connect!(self, on_action, [pick_color_menu_item] => pick_color);
        connect!(self, on_action, [preview_menu_item] => show_hide_preview);
        connect!(self, on_action, [preview_color_function_menu_item] => show_hide_color_function_preview);
        connect!(self, on_action, [light_laf_menu_item] => light_laf);
        connect!(self, on_action, [dark_laf_menu_item] => dark_laf);
        connect!(self, on_action, [incr_font_size_menu_item] => incr_font_size);
        connect!(self, on_action, [decr_font_size_menu_item] => decr_font_size);
        connect!(self, on_action, [reset_font_size_menu_item] => reset_font_size);
        connect!(self, on_action, [show_hslcolors_menu_item, show_rgbcolors_menu_item, show_color_luma_menu_item] => color_model_changed);
        connect!(self, on_action, [activate_editor_menu_item] => activate_editor);
        connect!(self, on_action, [next_editor_menu_item] => next_editor);
        connect!(self, on_action, [previous_editor_menu_item] => previous_editor);
        connect!(self, on_action, [about_menu_item] => about);
        connect!(self, on_action, [directory_field] => directory_changed);
        connect!(self, on_change, [tabbed_pane] => selected_tab_changed);
    }
}

/// What to do with a directory selected by the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DirectoryCheck {
    Approve,
    NewPropertiesFile,
    Cancel,
}

impl FlatThemeFileEditor {
    pub fn new(dir: Option<PathBuf>) -> Rc<FlatThemeFileEditor> {
        let form = Form::new(window::frame(TITLE));
        window::set_icon_images(form.this, svg_utils::create_window_icon_images("com/formdev/flatlaf/themeeditor/FlatLaf.svg"));

        install_directory_renderer(form.directory_field);

        if laf::is_laf_dark() {
            form.dark_laf_menu_item.set_selected(true);
        }

        // highlight selected tab
        form.tabbed_pane.put_client_property(
            STYLE,
            "[light]selectedBackground: lighten($TabbedPane.background,5%); [dark]selectedBackground: darken($TabbedPane.background,5%)",
        );

        // add "+" button to tabbed pane
        let new_button = Component::button("");
        new_button.set_icon(svg_icon("com/formdev/flatlaf/themeeditor/icons/add.svg"));
        new_button.set_tooltip_text(Some("New Properties File"));
        let trailing_tool_bar = Component::tool_bar(HORIZONTAL);
        trailing_tool_bar.set_prop("floatable", false);
        trailing_tool_bar.add(new_button);
        form.tabbed_pane.put_client_property(TABBED_PANE_TRAILING_COMPONENT, Value::Object(Rc::new(trailing_tool_bar)));

        let t = Rc::new(FlatThemeFileEditor {
            form,
            dir: RefCell::default(),
            editors: RefCell::default(),
            in_load_directory: Cell::new(false),
            properties_base_manager: PropertiesBaseManager::default(),
            new_button,
        });
        t.restore_state();
        t.restore_window_bounds();
        t.connect();
        connect!(t, on_action, [new_button] => new_properties_file);
        t.install_window_listeners();
        let t2 = Rc::downgrade(&t);
        install_clear_area(form.directory_field, move || {
            if let Some(t) = t2.upgrade() {
                t.save_directories();
            }
        });

        // load directory
        let recent = || prefs::state().get(KEY_RECENT_DIRECTORY).map(PathBuf::from);
        let dir = dir.or_else(recent).filter(|d| d.is_dir()).or_else(|| t.selected_directory());
        if let Some(dir) = dir {
            t.load_directory(&dir);
        }
        t.enable_disable_actions();

        // macOS  (see https://www.formdev.com/flatlaf/macos/)
        if system_info::is_macos() {
            // hide menu items that are in macOS application menu
            t.exit_menu_item.set_visible(false);
            t.about_menu_item.set_visible(false);
        }

        // integrate into macOS screen menu
        let t2 = t.clone();
        desktop::set_about_handler(move || t2.about());
        let t2 = t.clone();
        desktop::set_quit_handler(move |response| {
            if !t2.save_all() {
                response.cancel_quit();
                return;
            }
            t2.save_window_bounds();
            response.perform_quit();
        });
        t
    }

    fn install_window_listeners(self: &Rc<Self>) {
        window::set_close_operation(self.this, window::CloseOperation::Exit);
        let t = self.clone();
        window::on_closing(self.this, move |_| {
            if !t.save_all() {
                return false;
            }
            t.save_window_bounds();
            true
        });
        let t = self.clone();
        self.this.add_property_listener(Rc::new(move |_, name, _, active| {
            if name != "active" {
                return;
            }
            let t = t.clone();
            if active.as_bool() == Some(true) {
                invoke_later(move || {
                    for e in t.theme_editor_panes() {
                        e.window_activated();
                    }
                    t.update_directory();
                });
            } else {
                t.save_all();
            }
        }));
    }

    //---- directories ----

    fn selected_directory(&self) -> Option<PathBuf> {
        self.directory_field.selected_item().as_str().map(PathBuf::from)
    }

    fn open_directory(self: &Rc<Self>) {
        // save all currently open editors before showing directory chooser
        if !self.save_all() {
            return;
        }

        // choose directory
        let chooser = match &*self.dir.borrow() {
            Some(d) => SystemFileChooser::with_directory(d),
            None => SystemFileChooser::new(),
        };
        chooser.set_file_selection_mode(FileSelectionMode::DirectoriesOnly);
        let result = Rc::new(Cell::new(DirectoryCheck::Approve));
        let (t, r) = (self.clone(), result.clone());
        chooser.set_approve_callback(Some(Rc::new(move |files: &[PathBuf], context: &ApproveContext| {
            let Some(dir) = files.first() else { return false };
            let returned = Rc::new(Cell::new(false));
            let approved = Rc::new(Cell::new(false));
            let (r, c, returned2, approved2) = (r.clone(), context.clone(), returned.clone(), approved.clone());
            t.check_directory(dir, Some(context), move |check| {
                r.set(check);
                if check == DirectoryCheck::Cancel {
                    return;
                }
                if returned2.get() {
                    // user has chosen an option in a message dialog
                    c.approve();
                } else {
                    approved2.set(true);
                }
            });
            returned.set(true);
            approved.get()
        })));
        let t = self.clone();
        chooser.show_open_dialog(Some(self.this), move |chooser, approved| {
            let Some(dir) = chooser.selected_file().filter(|d| approved && t.dir.borrow().as_ref() != Some(d)) else { return };
            t.open_checked_directory(dir, result.get());
        });
    }

    fn open_checked_directory(self: &Rc<Self>, dir: PathBuf, check: DirectoryCheck) {
        match check {
            DirectoryCheck::Approve => self.load_directory(&dir),
            DirectoryCheck::NewPropertiesFile => {
                let t = self.clone();
                self.new_properties_file_in(dir.clone(), move || t.load_directory(&dir));
            }
            DirectoryCheck::Cancel => {}
        }
    }

    /// Checks whether a directory contains properties files and otherwise asks the user what to do.
    fn check_directory(self: &Rc<Self>, dir: &Path, context: Option<&ApproveContext>, f: impl FnOnce(DirectoryCheck) + 'static) {
        if !dir.is_dir() {
            self.show_message(context, &format!("Directory '{}' does not exist.", dir.display()), None, &[], |_| {});
            return f(DirectoryCheck::Cancel);
        }
        if !properties_files(dir).is_empty() {
            return f(DirectoryCheck::Approve);
        }

        let (t, context2, dir2) = (self.clone(), context.cloned(), dir.to_path_buf());
        ui_manager::put("OptionPane.sameSizeButtons", false);
        self.show_message(
            context,
            &format!("Directory '{}' does not contain properties files.", dir.display()),
            Some(
                "Do you want create a new theme in this directory?\n\n\
                 Or do you want modify/extend core themes and create empty 'FlatLightLaf.properties' and 'FlatDarkLaf.properties' files in this directory?",
            ),
            &["_New Theme", "_Modify Core Themes", "_Cancel"],
            move |v| match v {
                0 => f(DirectoryCheck::NewPropertiesFile),
                1 => match create_core_themes(&dir2) {
                    Ok(()) => f(DirectoryCheck::Approve),
                    Err(e) => {
                        logging::severe(&e.to_string());
                        t.show_message(context2.as_ref(), "Failed to create 'FlatLightLaf.properties' or 'FlatDarkLaf.properties'.", None, &[], |_| {});
                        f(DirectoryCheck::Cancel);
                    }
                },
                _ => f(DirectoryCheck::Cancel),
            },
        );
        ui_manager::put("OptionPane.sameSizeButtons", Value::Null);
    }

    fn show_message(&self, context: Option<&ApproveContext>, primary_text: &str, secondary_text: Option<&str>, buttons: &[&str], on_close: impl FnOnce(i32) + 'static) {
        if let Some(c) = context {
            // invoked from file chooser
            return c.show_message_dialog(INFORMATION_MESSAGE, primary_text, secondary_text, 0, buttons, on_close);
        }

        // invoked from directory_changed()
        let message = secondary_text.map_or_else(|| primary_text.to_string(), |s| format!("{primary_text}\n\n{s}"));
        let pane = Component::option_pane(message, INFORMATION_MESSAGE, DEFAULT_OPTION);
        if !buttons.is_empty() {
            pane.set_options(Some(buttons.iter().map(|b| Message::Text(b.replace('_', ""))).collect()), None);
        }
        option_pane::show_dialog(pane, Some(self.this), TITLE, move |_, v| on_close(v));
    }

    fn directory_changed(self: &Rc<Self>) {
        if self.in_load_directory.get() {
            return;
        }
        let Some(dir) = self.selected_directory().filter(|d| self.dir.borrow().as_ref() != Some(d)) else { return };
        self.directory_field.set_combo_popup_visible(false);

        let (t, d) = (self.clone(), dir.clone());
        self.check_directory(&dir, None, move |check| {
            if check != DirectoryCheck::Cancel {
                return t.open_checked_directory(d, check);
            }

            // remove from directories history
            t.in_load_directory.set(true);
            if let Some(i) = index_of(t.directory_field, &d) {
                t.directory_field.remove_combo_item(i);
            }
            let current = t.dir.borrow().as_ref().map_or(Value::Null, |d| path_value(d));
            t.directory_field.set_selected_item(current);
            t.in_load_directory.set(false);
            t.save_state();
        });
    }

    fn load_directory(self: &Rc<Self>, dir: &Path) {
        let dir = canonical_file(dir);
        if self.dir.borrow().as_ref() == Some(&dir) || !dir.is_dir() {
            return;
        }

        // save all currently open editors
        if !self.save_all() {
            return;
        }

        *self.dir.borrow_mut() = Some(dir.clone());
        self.properties_base_manager.clear();
        self.in_load_directory.set(true);

        // close all open editors
        for e in self.theme_editor_panes().iter().rev() {
            self.close_editor(e);
        }

        // update directory field
        if index_of(self.directory_field, &dir).is_none() {
            add_directory(self.directory_field, &dir);
        }
        self.directory_field.set_selected_item(path_value(&dir));

        // open all properties files in directory
        let recent_file = prefs::state().get(KEY_RECENT_FILE);
        for file in properties_files(&dir) {
            let select = recent_file.as_deref() == Some(&*file_name(&file));
            self.open_file(&file, select);
        }

        let t = Rc::downgrade(self);
        invoke_later(move || {
            if let Some(t) = t.upgrade() {
                t.activate_editor();
                t.notify_editor_selected();
            }
        });
        self.save_state();
        self.enable_disable_actions();
        self.in_load_directory.set(false);
    }

    /// Updates open editors if files were changed, removed or created by other applications.
    fn update_directory(self: &Rc<Self>) {
        let Some(dir) = self.dir.borrow().clone() else { return };

        // update open tabs and remove tabs if file was removed
        for e in self.theme_editor_panes().into_iter().rev() {
            let (t, e2) = (self.clone(), e.clone());
            e.reload_if_necessary(move || t.close_editor(&e2));
        }

        // open newly created files
        let open_files: Vec<PathBuf> = self.theme_editor_panes().iter().map(|e| e.file()).collect();
        for file in properties_files(&dir).iter().filter(|f| !open_files.contains(f)) {
            self.open_file(file, false);
        }
    }

    //---- editors ----

    fn open_file(self: &Rc<Self>, file: &Path, select: bool) {
        let editor = FlatThemeEditorPane::new();
        editor.update_font_size(font_size_incr());
        if let Err(e) = editor.load(file) {
            logging::severe(&format!("Failed to load '{}': {e}", file.display()));
        }
        editor.init_base_property_provider(&self.properties_base_manager);

        let title = |e: &FlatThemeEditorPane| {
            let name = file_name(&e.file());
            format!("{}{}", if e.is_dirty() { "* " } else { "" }, name.strip_suffix(PROPERTIES).unwrap_or(&name))
        };
        let (e, tabbed_pane) = (Rc::downgrade(&editor), self.tabbed_pane);
        editor.on_dirty_changed(move || {
            if let Some(e) = e.upgrade() {
                if let Some(i) = tabbed_pane.index_of_tab(e.component) {
                    tabbed_pane.set_tab_title_at(i, Some(&title(&e)));
                }
            }
        });

        if prefs::state().get_bool(KEY_PREVIEW, true) {
            editor.show_preview(true);
            if prefs::state().get_bool(KEY_PREVIEW_COLOR_FUNCTION, true) {
                editor.show_color_function_preview(true);
            }
        }

        self.editors.borrow_mut().push(editor.clone());
        let tab = Tab::new(&title(&editor), editor.component).tooltip(&file.display().to_string());
        self.tabbed_pane.insert_tab(self.tabbed_pane.tab_count(), tab);
        if select {
            self.tabbed_pane.set_selected_component(editor.component);
        }
    }

    fn close_editor(&self, editor: &Rc<FlatThemeEditorPane>) {
        self.editors.borrow_mut().retain(|e| !Rc::ptr_eq(e, editor));
        if let Some(i) = self.tabbed_pane.index_of_tab(editor.component) {
            self.tabbed_pane.remove_tab(i);
        }
        editor.dispose();
    }

    /// All editors in the order of the tabs.
    pub fn theme_editor_panes(&self) -> Vec<Rc<FlatThemeEditorPane>> {
        self.editors.borrow().clone()
    }
    pub fn selected_editor(&self) -> Option<Rc<FlatThemeEditorPane>> {
        let c = self.tabbed_pane.selected_component()?;
        self.editors.borrow().iter().find(|e| e.component == c).cloned()
    }

    fn selected_tab_changed(&self) {
        if self.in_load_directory.get() {
            return;
        }
        self.enable_disable_actions();
        prefs::put_string(KEY_RECENT_FILE, self.selected_editor().map(|e| file_name(&e.file())).as_deref());
        self.notify_editor_selected();
    }

    fn enable_disable_actions(&self) {
        let dir_open = !self.directory_field.selected_item().is_null();
        let editor_open = dir_open && self.tabbed_pane.selected_tab().is_some();

        for c in [self.new_button, self.new_properties_file_menu_item] {
            c.set_enabled(dir_open);
        }
        for c in [
            self.save_all_menu_item,
            self.find_menu_item,
            self.insert_color_menu_item,
            self.activate_editor_menu_item,
            self.next_editor_menu_item,
            self.previous_editor_menu_item,
        ] {
            c.set_enabled(editor_open);
        }
    }

    fn notify_editor_selected(&self) {
        if let Some(e) = self.selected_editor() {
            e.selected();
        }
    }
    fn activate_editor(&self) {
        if let Some(e) = self.selected_editor() {
            e.request_focus();
        }
    }
    fn next_editor(&self) {
        self.navigate(1);
    }
    fn previous_editor(&self) {
        self.navigate(self.tabbed_pane.tab_count().saturating_sub(1));
    }
    fn navigate(&self, offset: usize) {
        if let Some(i) = self.tabbed_pane.selected_tab() {
            self.tabbed_pane.set_selected_tab(Some((i + offset) % self.tabbed_pane.tab_count()));
        }
    }
    fn find(&self) {
        if let Some(e) = self.selected_editor() {
            e.show_find_replace_bar(true);
        }
    }
    fn insert_color(&self) {
        self.perform_text_area_action(INSERT_COLOR);
    }
    fn pick_color(&self) {
        self.perform_text_area_action(PICK_COLOR);
    }
    fn perform_text_area_action(&self, action: &str) {
        if let Some(e) = self.selected_editor() {
            e.perform_text_area_action(action);
        }
    }

    /// Saves all modified files. Returns `false` if this has failed.
    pub fn save_all(&self) -> bool {
        self.theme_editor_panes().iter().all(|e| e.save_if_dirty())
    }
    fn save_all_files(&self) {
        self.save_all();
    }
    fn exit(&self) {
        window::request_close(self.this);
    }

    //---- new properties file ----

    fn new_properties_file(self: &Rc<Self>) {
        let dir = self.dir.borrow().clone();
        if let Some(dir) = dir {
            self.new_properties_file_in(dir, || {});
        }
    }

    /// Asks for the name of a new theme. `on_created` is invoked if the file was created.
    fn new_properties_file_in(self: &Rc<Self>, dir: PathBuf, on_created: impl FnOnce() + 'static) {
        let title = "New Properties File";
        let theme_name_field = Component::text_field("", 0);
        let base_theme_field = Component::combo_box(BASE_THEMES.map(|t| t.name));
        let gen_java_class_check_box = Component::check_box("Generate Java class");
        gen_java_class_check_box.set_mnemonic('G');

        let mut message: Vec<Message> = vec![
            Component::label("Theme name:").into(),
            theme_name_field.into(),
            Component::label("Base Theme:").into(),
            base_theme_field.into(),
            gen_java_class_check_box.into(),
        ];
        let themes_dir = dir.join("themes");
        let use_themes_dir_check_box = themes_dir.is_dir().then(|| Component::check_box("Create in 'themes' directory"));
        if let Some(c) = use_themes_dir_check_box {
            c.set_selected(true);
            message.push(c.into());
        }

        let pane = Component::option_pane(Message::List(message), PLAIN_MESSAGE, OK_CANCEL_OPTION);
        let t = self.clone();
        pane.set_option_validator(move |pane, v| {
            if v != OK_OPTION {
                return true;
            }
            let theme_name = theme_name_field.text().trim().to_string();
            if theme_name.is_empty() {
                return false;
            }
            let info = |message: String| {
                option_pane::show_message_dialog(Some(pane), message, Some(title), INFORMATION_MESSAGE);
            };
            if !is_java_identifier(&theme_name) {
                info(format!("'{theme_name}' is not a valid Java identifier."));
                return false;
            }

            let dir = if use_themes_dir_check_box.is_some_and(|c| c.is_selected()) { &themes_dir } else { &dir };
            let file = dir.join(format!("{theme_name}{PROPERTIES}"));
            if file.exists() {
                info(format!("Theme '{theme_name}' already exists."));
                return false;
            }

            let base_theme = &BASE_THEMES[base_theme_field.selected_index().unwrap_or(0)];
            let mut result = create_theme(&file, base_theme);
            if result.is_ok() && gen_java_class_check_box.is_selected() {
                result = create_theme_class(dir, &theme_name, base_theme);
            }
            if let Err(e) = result {
                logging::severe(&e.to_string());
                option_pane::show_message_dialog(Some(pane), format!("Failed to create '{}'.", file.display()), None, INFORMATION_MESSAGE);
                return false;
            }
            t.open_file(&file, true);
            true
        });
        option_pane::show_dialog(pane, Some(self.this), title, |_, v| {
            if v == OK_OPTION {
                on_created();
            }
        });
        theme_name_field.request_focus();
    }

    //---- view menu ----

    fn show_hide_preview(&self) {
        let show = self.preview_menu_item.is_selected();
        for e in self.theme_editor_panes() {
            e.show_preview(show);
        }
        prefs::put_bool(KEY_PREVIEW, show, true);

        self.preview_color_function_menu_item.set_enabled(show);
        if show {
            self.show_hide_color_function_preview();
        }
    }
    fn show_hide_color_function_preview(&self) {
        let show = self.preview_color_function_menu_item.is_selected();
        for e in self.theme_editor_panes() {
            e.show_color_function_preview(show);
        }
        prefs::put_bool(KEY_PREVIEW_COLOR_FUNCTION, show, true);
    }

    fn light_laf(&self) {
        self.apply_look_and_feel(FlatLightLaf::CLASS_NAME);
    }
    fn dark_laf(&self) {
        self.apply_look_and_feel(FlatDarkLaf::CLASS_NAME);
    }
    fn apply_look_and_feel(&self, class_name: &str) {
        if ui_manager::look_and_feel().is_some_and(|l| l.class_name() == class_name) {
            return;
        }
        set_look_and_feel(class_name);
        laf::update_ui();
        for e in self.theme_editor_panes() {
            e.update_theme(font_size_incr());
        }
        prefs::state().put(KEY_LAF, class_name);
    }

    fn incr_font_size(&self) {
        self.apply_font_size_incr(font_size_incr() + 1);
    }
    fn decr_font_size(&self) {
        self.apply_font_size_incr(font_size_incr() - 1);
    }
    fn reset_font_size(&self) {
        self.apply_font_size_incr(0);
    }
    fn apply_font_size_incr(&self, size_incr: i32) {
        let size_incr = size_incr.max(-5);
        if size_incr == font_size_incr() {
            return;
        }
        for e in self.theme_editor_panes() {
            e.update_font_size(size_incr);
        }
        prefs::state().put_int(KEY_FONT_SIZE_INCR, size_incr);
    }

    fn color_model_changed(&self) {
        SHOW_HSL.set(self.show_hslcolors_menu_item.is_selected());
        SHOW_RGB.set(self.show_rgbcolors_menu_item.is_selected());
        SHOW_LUMA.set(self.show_color_luma_menu_item.is_selected());

        prefs::put_bool(KEY_SHOW_HSL_COLORS, SHOW_HSL.get(), true);
        prefs::put_bool(KEY_SHOW_RGB_COLORS, SHOW_RGB.get(), false);
        prefs::put_bool(KEY_SHOW_COLOR_LUMA, SHOW_LUMA.get(), false);
        self.this.repaint();
    }

    //---- help menu ----

    fn about(&self) {
        let title_label = Component::label(TITLE);
        title_label.put_client_property(STYLE_CLASS, "h1");

        let link = "https://www.formdev.com/flatlaf/";
        let link_label = Component::label(&format!("<html><a href=\"#\">{link}</a></html>"));
        link_label.set_cursor(Cursor::Hand);
        flatlaf::ui::add_event_handler(
            link_label,
            Rc::new(move |c, e| {
                if matches!(e, Event::Mouse(m) if m.kind == MouseEventKind::Clicked) && desktop::browse(link).is_err() {
                    option_pane::show_message_dialog(Some(c), format!("Failed to open '{link}' in browser."), Some("About"), PLAIN_MESSAGE);
                }
                false
            }),
        );

        let message = Message::List(vec![
            title_label.into(),
            "Edits FlatLaf Swing look and feel theme files".into(),
            " ".into(),
            "FlatLaf: Copyright 2019 FormDev Software GmbH".into(),
            link_label.into(),
        ]);
        option_pane::show_message_dialog(Some(self.this), message, Some("About"), PLAIN_MESSAGE);
    }

    //---- state ----

    fn restore_state(&self) {
        let state = prefs::state();

        // restore directories history
        for dir in prefs_strings(KEY_DIRECTORIES).iter().map(Path::new).filter(|d| d.is_dir()) {
            add_directory(self.directory_field, dir);
        }

        // restore overlay color models
        SHOW_HSL.set(state.get_bool(KEY_SHOW_HSL_COLORS, true));
        SHOW_RGB.set(state.get_bool(KEY_SHOW_RGB_COLORS, false));
        SHOW_LUMA.set(state.get_bool(KEY_SHOW_COLOR_LUMA, false));

        // restore menu item selection
        self.preview_menu_item.set_selected(state.get_bool(KEY_PREVIEW, true));
        self.preview_color_function_menu_item.set_selected(state.get_bool(KEY_PREVIEW_COLOR_FUNCTION, true));
        self.preview_color_function_menu_item.set_enabled(self.preview_menu_item.is_selected());
        self.show_hslcolors_menu_item.set_selected(SHOW_HSL.get());
        self.show_rgbcolors_menu_item.set_selected(SHOW_RGB.get());
        self.show_color_luma_menu_item.set_selected(SHOW_LUMA.get());
    }

    fn save_directories(&self) {
        let directories: Vec<String> = self.directory_field.combo_items().iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
        put_prefs_strings(KEY_DIRECTORIES, &directories);
    }
    fn save_state(&self) {
        // save directories history
        self.save_directories();

        // save recent directory
        prefs::put_string(KEY_RECENT_DIRECTORY, self.dir.borrow().as_ref().map(|d| d.display().to_string()).as_deref());
    }

    fn restore_window_bounds(&self) {
        let w = self.this;
        let screen = window::screen_bounds(None);
        let bounds = prefs::state().get(KEY_WINDOW_BOUNDS).and_then(|s| parse_bounds(&s));
        if let Some(r) = bounds {
            // limit to screen size
            let (width, height) = (r.width.min(screen.width), r.height.min(screen.height));
            let x = r.x.min(screen.width - width).max(screen.x);
            let y = r.y.min(screen.height - height).max(screen.y);
            w.set_bounds(Rectangle::new(x, y, width, height));
            return;
        }

        // default window size
        w.set_size(scale(800).min(screen.width), screen.height - scale(100));
        window::set_location_relative_to(w, None);
    }

    fn save_window_bounds(&self) {
        let r = self.this.bounds();
        let v = [r.x, r.y, r.width, r.height].map(|v| unscale(v).to_string());
        prefs::state().put(KEY_WINDOW_BOUNDS, &v.join(","));
    }
}

/// Sets the look and feel of the theme editor.
pub(crate) fn set_look_and_feel(class_name: &str) {
    if class_name == FlatDarkLaf::CLASS_NAME {
        FlatDarkLaf::setup();
    } else {
        FlatLightLaf::setup();
    }
}

fn font_size_incr() -> i32 {
    prefs::state().get_int(KEY_FONT_SIZE_INCR, 0)
}

fn parse_bounds(s: &str) -> Option<Rectangle> {
    let v: Vec<i32> = s.split(',').map(|v| v.trim().parse().map(scale)).collect::<Result<_, _>>().ok()?;
    (v.len() >= 4).then(|| Rectangle::new(v[0], v[1], v[2], v[3]))
}

fn prefs_strings(key: &str) -> Vec<String> {
    (1..).map_while(|i| prefs::state().get(&format!("{key}{i}"))).collect()
}

fn put_prefs_strings(key: &str, strings: &[String]) {
    let state = prefs::state();
    for (i, s) in strings.iter().enumerate() {
        state.put(&format!("{key}{}", i + 1), s);
    }
    for i in strings.len() + 1.. {
        let key = format!("{key}{i}");
        if state.get(&key).is_none() {
            break;
        }
        state.remove(&key);
    }
}

//---- files ----

fn canonical_file(dir: &Path) -> PathBuf {
    let dir = fs::canonicalize(dir).or_else(|_| std::path::absolute(dir)).unwrap_or_else(|_| dir.to_path_buf());
    // do not use verbatim paths on Windows
    match dir.to_str().and_then(|s| s.strip_prefix(r"\\?\")).filter(|s| !s.starts_with("UNC")) {
        Some(s) => PathBuf::from(s),
        None => dir,
    }
}

fn file_name(file: &Path) -> String {
    file.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Properties files of a directory and of its `themes` subdirectory.
fn properties_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|f| file_name(f).ends_with(PROPERTIES)).collect();
    files.sort_by_key(|f| to_sort_name(&file_name(f)));

    // get files from "themes" subdirectory
    let themes_dir = dir.join("themes");
    if themes_dir.is_dir() {
        files.extend(properties_files(&themes_dir));
    }
    files
}

fn to_sort_name(name: &str) -> String {
    const CORE: [&str; 7] = ["FlatLaf", "FlatLightLaf", "FlatDarkLaf", "FlatIntelliJLaf", "FlatDarculaLaf", "FlatMacLightLaf", "FlatMacDarkLaf"];
    match name.strip_suffix(PROPERTIES).and_then(|n| CORE.iter().position(|c| *c == n)) {
        Some(i) => format!("\0{}", char::from(i as u8)),
        None => name.to_lowercase(),
    }
}

fn create_core_themes(dir: &Path) -> io::Result<()> {
    let content = "# To use this in your application, make sure that this properties file\n\
                   # is included in your application JAR (e.g. in package `com.myapp.themes`)\n\
                   # and invoke `FlatLaf.registerCustomDefaultsSource( \"com.myapp.themes\" );`\n\
                   # before setting the look and feel.\n\
                   # https://www.formdev.com/flatlaf/how-to-customize/#application_properties\n\
                   \n";
    fs::write(dir.join("FlatLightLaf.properties"), content)?;
    fs::write(dir.join("FlatDarkLaf.properties"), content)
}

/// Theme that can be extended.
struct BaseTheme {
    name: &'static str,
    /// Value of `@baseTheme`.
    id: &'static str,
    package: &'static str,
    class: &'static str,
}

const BASE_THEMES: [BaseTheme; 6] = [
    BaseTheme { name: FlatLightLaf::NAME, id: "light", package: "", class: "FlatLightLaf" },
    BaseTheme { name: FlatDarkLaf::NAME, id: "dark", package: "", class: "FlatDarkLaf" },
    BaseTheme { name: FlatIntelliJLaf::NAME, id: "intellij", package: "", class: "FlatIntelliJLaf" },
    BaseTheme { name: FlatDarculaLaf::NAME, id: "darcula", package: "", class: "FlatDarculaLaf" },
    BaseTheme { name: FlatMacLightLaf::NAME, id: "maclight", package: "themes.", class: "FlatMacLightLaf" },
    BaseTheme { name: FlatMacDarkLaf::NAME, id: "macdark", package: "themes.", class: "FlatMacDarkLaf" },
];

fn create_theme(file: &Path, base_theme: &BaseTheme) -> io::Result<()> {
    let id = base_theme.id;
    fs::write(file, format!("# base theme (light, dark, intellij, darcula, maclight or macdark); only used by theme editor\n@baseTheme = {id}\n"))
}

fn is_java_identifier(s: &str) -> bool {
    let start = |c: char| c.is_alphabetic() || c == '_' || c == '$';
    s.starts_with(start) && s.chars().all(|c| start(c) || c.is_numeric())
}

/// Creates a class, which can be used in Java applications.
fn create_theme_class(dir: &Path, theme_name: &str, base_theme: &BaseTheme) -> io::Result<()> {
    let relative = |d: &Path, separator: &str| dir.strip_prefix(d).unwrap_or(dir).iter().map(|n| n.to_string_lossy()).collect::<Vec<_>>().join(separator);
    let mut class_dir = dir.to_path_buf();
    let mut package = None;

    // search for "resources" parent directory that has "java" directory at same level
    if let Some(d) = dir.ancestors().find(|d| d.ends_with("resources")) {
        let java_dir = d.with_file_name("java");
        if java_dir.is_dir() {
            class_dir = java_dir.join(relative(d, "/"));
            fs::create_dir_all(&class_dir)?;
            package = Some(relative(d, "."));
        }
    }

    // search for "java" or "src" parent directories for package statement
    if package.is_none() {
        package = dir.ancestors().find(|d| d.ends_with("java") || d.ends_with("src")).map(|d| relative(d, "."));
    }

    // do not overwrite existing class
    let file = class_dir.join(format!("{theme_name}.java"));
    if file.exists() {
        return Ok(());
    }

    let package = package.filter(|p| !p.is_empty()).map(|p| format!("package {p};\n\n")).unwrap_or_default();
    let class = CLASS_TEMPLATE
        .replace("${themeClass}", theme_name)
        .replace("${themeBasePackage}", base_theme.package)
        .replace("${themeBaseClass}", base_theme.class);
    fs::write(file, package + &class)
}

const CLASS_TEMPLATE: &str = r#"import com.formdev.flatlaf.${themeBasePackage}${themeBaseClass};

public class ${themeClass}
	extends ${themeBaseClass}
{
	public static final String NAME = "${themeClass}";

	public static boolean setup() {
		return setup( new ${themeClass}() );
	}

	public static void installLafInfo() {
		installLafInfo( NAME, ${themeClass}.class );
	}

	@Override
	public String getName() {
		return NAME;
	}
}
"#;

//---- directory combo box ----

fn path_value(dir: &Path) -> Value {
    Value::from(dir.display().to_string())
}

fn index_of(c: Component, dir: &Path) -> Option<usize> {
    let v = path_value(dir);
    c.combo_items().iter().position(|i| *i == v)
}

/// Adds a directory at its sorted position.
fn add_directory(c: Component, dir: &Path) {
    // replace path separator with zero to order shorter names before longer
    // (e.g. c:\dir\sub before c:\dir2\sub)
    let key = |v: &Value| v.as_str().unwrap_or_default().replace(['/', '\\'], "\0").to_lowercase();
    let v = path_value(dir);
    let i = c.combo_items().iter().position(|i| key(i) > key(&v)).unwrap_or(c.combo_len());
    c.insert_combo_item(i, v);
}

/// Length of the part of a path that it has in common with another path.
fn common_parent_len(path: &str, previous: &str) -> Option<usize> {
    let d = Path::new(path).ancestors().skip(1).find(|d| d.parent().is_some() && d.to_str().is_some_and(|d| previous.starts_with(d)))?;
    d.to_str().map(str::len)
}

fn install_directory_renderer(combo_box: Component) {
    let renderer = Component::label("");
    // painted on top of the item
    let highlight_color: Rc<Cell<Option<Color>>> = Rc::default();
    let show_clear_icon: Rc<Cell<bool>> = Rc::default();
    let (highlight_color2, show_clear_icon2) = (highlight_color.clone(), show_clear_icon.clone());
    renderer.set_painter(move |g, c| {
        c.paint_ui(g);
        if let Some(color) = highlight_color2.get() {
            g.set_color(Color::rgba(color.r, color.g, color.b, 0x33));
            g.fill_rect(0, 0, c.width(), c.height());
        }
        if show_clear_icon2.get() {
            let (width, height) = (scale(CLEAR_WIDTH), c.height());
            let x = c.width() - width;

            // make clear button area brighter
            g.set_color(Color::rgba(255, 255, 255, 0x33));
            g.fill_rect(x, 0, width, height);

            // paint clear icon
            let icon = FlatClearIcon::new(true);
            if let Some(fg) = c.foreground() {
                let _ = icon.apply_style_property("clearIconColor", &Value::from(fg));
            }
            icon.paint_icon(Some(c), g, x + (width - icon.icon_width()) / 2, (height - icon.icon_height()) / 2);
        }
    });
    combo_box.set_combo_renderer(Some(Rc::new(move |list, value, state| {
        let path = value.as_str().unwrap_or_default();
        // no index if painted in the combo box
        let index = Some(state.index).filter(|i| *i < combo_box.combo_len());
        let previous = index.filter(|i| *i > 0 && !state.selected).and_then(|i| combo_box.combo_item(i - 1));
        let common = previous.as_ref().and_then(|p| common_parent_len(path, p.as_str().unwrap_or_default()));
        let value = match common {
            // dim parent directories that are the same as in previous item
            Some(n) => {
                let color = ["Label.disabledForeground", "Label.disabledText"].iter().find_map(|k| ui_manager::get_color(k)).unwrap_or(Color::GRAY);
                Value::from(format!("<html><span color=\"#{:06x}\">{}</span>{}</html>", color.rgb_u32() & 0xffffff, &path[..n], &path[n..]))
            }
            None => value.clone(),
        };
        configure_default_renderer(renderer, list, &value, state);
        let current = index.is_some() && index == combo_box.selected_index();
        highlight_color.set(current.then(|| ui_manager::get_color("List.selectionBackground")).flatten());
        show_clear_icon.set(index.is_some() && state.selected);
        renderer
    })));
    combo_box.on_dispose(move || renderer.dispose());
}

/// Removes a directory from the combo box if its clear icon is clicked in the popup.
fn install_clear_area(combo_box: Component, on_removed: impl Fn() + 'static) {
    const INSTALLED: &str = "FlatThemeFileEditor.clearArea";
    let on_removed = Rc::new(on_removed);
    combo_box.add_popup_menu_listener(move |c, e| {
        let Some(list) = c.combo_popup().map(|p| p.list).filter(|l| e == flatlaf::swing::menu::PopupMenuEvent::WillBecomeVisible && !l.client_property_bool(INSTALLED, false)) else { return };
        list.put_client_property(INSTALLED, true);
        let on_removed = on_removed.clone();
        flatlaf::ui::add_event_handler(
            list,
            Rc::new(move |list, e| {
                let Event::Mouse(m) = e else { return false };
                if !matches!(m.kind, MouseEventKind::Pressed | MouseEventKind::Released | MouseEventKind::Clicked) || m.x < list.width() - scale(CLEAR_WIDTH) {
                    return false;
                }
                if m.kind == MouseEventKind::Released {
                    let index = flatlaf::swing::list::index_at(list, m.point()).filter(|i| Some(*i) != combo_box.selected_index());
                    if let Some(i) = index {
                        combo_box.remove_combo_item(i);
                        on_removed();
                    }
                }
                true
            }),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_directories() {
        let c = Component::combo_box([] as [&str; 0]);
        for d in ["/a/dir2/sub", "/a/dir/sub", "/a/Dir", "/b"] {
            add_directory(c, Path::new(d));
        }
        let items: Vec<String> = c.combo_items().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        assert_eq!(items, ["/a/Dir", "/a/dir/sub", "/a/dir2/sub", "/b"]);
        assert_eq!(common_parent_len("/a/dir/sub", "/a/dir"), Some(6));
        assert_eq!(common_parent_len("/a/dir", "/a/x"), Some(2));
        assert_eq!(common_parent_len("/b", "/a"), None);
    }

    #[test]
    fn identifiers() {
        for (s, expected) in [("MyTheme", true), ("_a1", true), ("1a", false), ("a-b", false), ("", false)] {
            assert_eq!(is_java_identifier(s), expected, "{s}");
        }
    }

    fn find(c: Component, kind: Kind) -> Option<Component> {
        if c.kind() == kind {
            return Some(c);
        }
        c.children().into_iter().find_map(|c| find(c, kind))
    }

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("flatlaf-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        canonical_file(&d)
    }

    #[test]
    fn theme_class() {
        let root = temp_dir("theme-class");
        let dir = root.join("main/resources/com/myapp/themes");
        fs::create_dir_all(&dir).unwrap();
        let check = |file: PathBuf, start: &str| {
            create_theme_class(&dir, "MyTheme", &BASE_THEMES[5]).unwrap();
            let s = fs::read_to_string(file).unwrap();
            assert!(s.starts_with(start) && s.contains("import com.formdev.flatlaf.themes.FlatMacDarkLaf;\n\npublic class MyTheme\n\textends FlatMacDarkLaf\n"), "{s}");
        };
        check(dir.join("MyTheme.java"), "import");
        fs::create_dir_all(root.join("main/java")).unwrap();
        check(root.join("main/java/com/myapp/themes/MyTheme.java"), "package com.myapp.themes;\n\nimport");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn open_edit_and_save() {
        crate::resources::install();
        FlatLightLaf::setup();
        let dir = temp_dir("editor");
        fs::create_dir(dir.join("themes")).unwrap();
        for (name, text) in [("b", "x = 1\n"), ("FlatLaf", "@a = #f00\n"), ("themes/A", "@baseTheme = dark\n")] {
            fs::write(dir.join(format!("{name}.properties")), text).unwrap();
        }
        let e = FlatThemeFileEditor::new(Some(dir.clone()));
        let titles = || (0..e.tabbed_pane.tab_count()).map(|i| e.tabbed_pane.tab(i).unwrap().title.clone().unwrap()).collect::<Vec<_>>();
        assert_eq!(titles(), ["FlatLaf", "b", "A"]);
        assert_eq!(e.selected_directory(), Some(dir.clone()));

        // edit and save
        e.tabbed_pane.set_selected_tab(Some(1));
        let editor = e.selected_editor().unwrap();
        editor.text_area.set_text("x = 2\n");
        assert_eq!(titles(), ["FlatLaf", "* b", "A"]);
        assert!(e.save_all());
        assert_eq!(titles(), ["FlatLaf", "b", "A"]);
        assert_eq!(fs::read_to_string(dir.join("b.properties")).unwrap(), "x = 2\n");
        assert_eq!(prefs::state().get(KEY_RECENT_FILE).as_deref(), Some("b.properties"));

        // navigate
        e.next_editor();
        e.next_editor();
        assert_eq!(e.tabbed_pane.selected_tab(), Some(0));
        e.previous_editor();
        assert_eq!(e.tabbed_pane.selected_tab(), Some(2));

        // file was removed and another one created
        fs::remove_file(dir.join("b.properties")).unwrap();
        fs::write(dir.join("c.properties"), "").unwrap();
        e.update_directory();
        assert_eq!(titles(), ["FlatLaf", "A", "c"]);

        // new properties file
        e.new_properties_file();
        let pane = window::windows().into_iter().filter(|w| w.is_visible() && w.kind() == Kind::Dialog).find_map(|w| find(w, Kind::OptionPane)).unwrap();
        let field = find(pane, Kind::TextField).unwrap();
        pane.set_option_value(OK_OPTION);
        assert_eq!(pane.option_value(), None);
        field.set_text("Theme1");
        pane.set_option_value(OK_OPTION);
        assert_eq!(titles(), ["FlatLaf", "A", "c", "Theme1"]);
        assert!(fs::read_to_string(dir.join("themes/Theme1.properties")).unwrap().ends_with("\n@baseTheme = light\n"));

        // look and feel and preview
        e.dark_laf_menu_item.do_click();
        assert!(laf::is_laf_dark());
        e.preview_menu_item.do_click();
        e.preview_menu_item.do_click();
        e.this.dispose();
        fs::remove_dir_all(dir).unwrap();
    }
}
