//! Shows all available fonts (port of `FlatFontsTest`).

use super::prelude::*;
use flatlaf::swing::list::ListCellRenderer;
use flatlaf::swing::selection::SelectionMode;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub preview_family_name_label: Component,
    pub families_list: Component,
    pub preview_panel: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let families_label = Component::label("");
        let preview_family_name_label = Component::label("");
        let families_scroll_pane = Component::new(Kind::ScrollPane);
        let families_list = Component::list([] as [&str; 0]);
        let separator1 = Component::separator(HORIZONTAL);
        let scroll_pane1 = Component::new(Kind::ScrollPane);
        let preview_panel = Component::panel(FlowLayout::centered());
        this.set_border(None);
        this.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[230:230,fill]para[grow,fill]",
            "[top][][][800,grow,fill]",
        )));
        families_label.set_text("Families:");
        this.add_to(families_label, "cell 0 0");
        preview_family_name_label.set_text("name");
        preview_family_name_label.put_client_property(STYLE_CLASS, "h1");
        this.add_to(preview_family_name_label, "cell 1 1");
        families_list.set_selection_mode(SelectionMode::Single);
        families_scroll_pane.set_viewport_view(Some(families_list));
        this.add_to(families_scroll_pane, "cell 0 1 1 3,growy");
        this.add_to(separator1, "cell 1 2");
        scroll_pane1.set_border(empty_border());
        preview_panel.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[fill]",
            "[]",
        )));
        scroll_pane1.set_viewport_view(Some(preview_panel));
        this.add_to(scroll_pane1, "cell 1 3");
        Form {
            this,
            preview_family_name_label,
            families_list,
            preview_panel,
        }
    }
}

pub struct FlatFontsTest {
    form: Form,
}

impl Deref for FlatFontsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatFontsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        install_fonts();
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatFontsTest> {
        let t = Rc::new(FlatFontsTest { form: Form::new(Component::panel(FlowLayout::centered())) });
        let mut families: BTreeMap<String, Vec<Font>> = BTreeMap::new();
        for font in fonts::all_fonts() {
            families.entry(font.family().to_string()).or_default().push(font);
        }
        let items = families.into_iter().map(|(name, fonts)| Value::Object(Rc::new(FontFamily { name, fonts })));
        t.families_list.set_list_renderer(Some(font_family_renderer()));
        t.families_list.set_list_items(items.collect());
        let this = t.clone();
        t.families_list.on_selection(move |_| this.family_changed());
        t.families_list.set_selected_index(Some(0));
        t.family_changed();
        let list = t.families_list;
        invoke_later(move || list.request_focus());
        t
    }
    fn family_changed(&self) {
        self.preview_family_name_label.set_text("");
        self.preview_panel.remove_all();
        let item = self.families_list.selected_index().and_then(|i| self.families_list.list_item(i)).unwrap_or(Value::Null);
        if let Some(family) = item.as_object::<FontFamily>() {
            self.preview_family_name_label.set_text(&family.name);
            for font in &family.fonts {
                let label = Component::label(&format!("{} {}", family.name, style_name(font)));
                label.set_font(Some(font.derive_size(scale(36) as f32)));
                self.preview_panel.add_to(label, "wrap");
            }
        }
        self.preview_panel.revalidate();
        self.preview_panel.repaint();
    }
}

struct FontFamily {
    name: String,
    fonts: Vec<Font>,
}

fn style_name(font: &Font) -> &'static str {
    match (font.is_bold(), font.is_italic()) {
        (false, false) => "Regular",
        (true, false) => "Bold",
        (false, true) => "Italic",
        (true, true) => "Bold Italic",
    }
}

/// Creates a renderer that shows the family name and the available styles.
fn font_family_renderer() -> ListCellRenderer {
    let panel = Component::panel(MigLayout::new("insets 2 6 2 6,hidemode 3", "[fill]", "[]0[]"));
    let family_name_label = Component::label("text");
    panel.add_to(family_name_label, "cell 0 0");
    let family_description_label = Component::label("text");
    panel.add_to(family_description_label, "cell 0 1");
    Rc::new(move |list, value, st| {
        if let Some(family) = value.as_object::<FontFamily>() {
            family_name_label.set_text(&family.name);
            family_description_label.set_text(&family.fonts.iter().map(style_name).collect::<Vec<_>>().join(", "));
        }
        family_name_label.set_font(ui_manager::get_font("large.font"));
        family_description_label.set_font(ui_manager::get_font("small.font"));
        family_description_label.set_enabled(st.selected);
        let (background, foreground) = if st.selected { ("selectionBackground", "selectionForeground") } else { ("", "") };
        let color = |name: &str, default: Option<Color>| if name.is_empty() { default } else { list.prop(name).as_color() };
        panel.set_background(color(background, list.background()));
        let foreground = color(foreground, list.foreground());
        family_name_label.set_foreground(foreground);
        family_description_label.set_foreground(foreground);
        panel
    })
}
