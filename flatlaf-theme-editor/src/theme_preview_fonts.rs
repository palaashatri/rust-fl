//! Previews font styles (port of `FlatThemePreviewFonts`).

use flatlaf::util::ui_scale;

use crate::prelude::*;

#[derive(Clone, Copy)]
pub struct Form {
    pub this: Component,
    pub scale_value_label: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let headings_label = Component::label("");
        let h00_preview = FontPreview::new();
        let h0_preview = FontPreview::new();
        let h1_preview = FontPreview::new();
        let h2_preview = FontPreview::new();
        let h3_preview = FontPreview::new();
        let h4_preview = FontPreview::new();
        let text_label = Component::label("");
        let large_preview = FontPreview::new();
        let default_preview = FontPreview::new();
        let medium_preview = FontPreview::new();
        let small_preview = FontPreview::new();
        let mini_preview = FontPreview::new();
        let light_preview = FontPreview::new();
        let semibold_preview = FontPreview::new();
        let monospaced_preview = FontPreview::new();
        let scale_label = Component::label("");
        let scale_value_label = Component::label("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[left]unrel",
            "[][bottom][bottom][bottom][bottom][bottom][bottom]para[][bottom][bottom][bottom][bottom][bottom]para[][]para[]para[]",
        )));
        headings_label.set_text("Headings");
        headings_label.put_client_property(STYLE_CLASS, "h3");
        this.add_to(headings_label, "cell 0 0");
        h00_preview.set_font_type("H00");
        h00_preview.set_font_style("h00");
        this.add_to(h00_preview.this, "cell 0 1,gapx 12");
        h0_preview.set_font_type("H0");
        h0_preview.set_font_style("h0");
        this.add_to(h0_preview.this, "cell 0 2,gapx 12");
        h1_preview.set_font_type("H1");
        h1_preview.set_font_style("h1");
        h1_preview.set_font_style_regular("h1.regular");
        this.add_to(h1_preview.this, "cell 0 3,gapx 12");
        h2_preview.set_font_type("H2");
        h2_preview.set_font_style("h2");
        h2_preview.set_font_style_regular("h2.regular");
        this.add_to(h2_preview.this, "cell 0 4,gapx 12");
        h3_preview.set_font_type("H3");
        h3_preview.set_font_style("h3");
        h3_preview.set_font_style_regular("h3.regular");
        this.add_to(h3_preview.this, "cell 0 5,gapx 12");
        h4_preview.set_font_type("H4");
        h4_preview.set_font_style("h4");
        this.add_to(h4_preview.this, "cell 0 6,gapx 12");
        text_label.set_text("Text");
        text_label.put_client_property(STYLE_CLASS, "h3");
        this.add_to(text_label, "cell 0 7");
        large_preview.set_font_type("Large");
        large_preview.set_font_style("large");
        this.add_to(large_preview.this, "cell 0 8,gapx 12");
        default_preview.set_font_type("Default");
        this.add_to(default_preview.this, "cell 0 9,gapx 12");
        medium_preview.set_font_type("Medium");
        medium_preview.set_font_style("medium");
        this.add_to(medium_preview.this, "cell 0 10,gapx 12");
        small_preview.set_font_type("Small");
        small_preview.set_font_style("small");
        this.add_to(small_preview.this, "cell 0 11,gapx 12");
        mini_preview.set_font_type("Mini");
        mini_preview.set_font_style("mini");
        this.add_to(mini_preview.this, "cell 0 12,gapx 12");
        light_preview.set_font_type("Light");
        light_preview.set_font_style("light");
        this.add_to(light_preview.this, "cell 0 13,gapx 12");
        semibold_preview.set_font_type("Semibold");
        semibold_preview.set_font_style("semibold");
        this.add_to(semibold_preview.this, "cell 0 14,gapx 12");
        monospaced_preview.set_font_type("Monospaced");
        monospaced_preview.set_font_style("monospaced");
        this.add_to(monospaced_preview.this, "cell 0 15,gapx 12");
        scale_label.set_text("Fonts in preview are scaled by:");
        this.add_to(scale_label, "cell 0 16,gapx 12");
        scale_value_label.set_text("1x");
        scale_value_label.put_client_property(STYLE_CLASS, "h2");
        this.add_to(scale_value_label, "cell 0 16");
        Form {
            this,
            scale_value_label,
        }
    }
}

pub struct FlatThemePreviewFonts {
    form: Form,
}

impl Deref for FlatThemePreviewFonts {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

/// Formats a scale factor with at most two fraction digits.
fn format_scale(v: f32) -> String {
    let s = format!("{v:.2}");
    format!("{}x", s.trim_end_matches('0').trim_end_matches('.'))
}

impl FlatThemePreviewFonts {
    pub fn new() -> Rc<FlatThemePreviewFonts> {
        let t = FlatThemePreviewFonts { form: Form::new(Component::panel(BorderLayout::new(0, 0))) };
        t.scale_value_label.set_text(&format_scale(ui_scale::user_scale_factor()));
        Rc::new(t)
    }
}

/// Shows a text in the font of a style class.
#[derive(Clone, Copy)]
struct FontPreview {
    this: Component,
    preview_label: Component,
    preview2_label: Component,
}

impl FontPreview {
    fn new() -> FontPreview {
        let this = Component::panel(MigLayout::new("insets 0,hidemode 3", "[90,left][fill]", "[]0"));
        let preview_label = Component::label("preview");
        this.add_to(preview_label, "cell 0 0");
        let preview2_label = Component::label("preview");
        preview2_label.set_visible(false);
        this.add_to(preview2_label, "cell 0 0,gapx 0");
        let desc_label = Component::label("description");
        desc_label.put_client_property(STYLE_CLASS, "medium");
        this.add_to(desc_label, "cell 1 0");

        let update_description = move || {
            let Some(base) = ui_manager::get_font("defaultFont").or_else(|| ui_manager::get_font("Label.font")) else { return };
            let font = preview_label.font_or_default();
            let (size, base_size) = (font.size(), base.size());
            desc_label.set_text(&format!(
                "{}  {size} {}{}  ({:+}  {})",
                font.family(),
                if font.is_bold() { " bold" } else { "" },
                if font.is_italic() { " italic" } else { "" },
                size - base_size,
                format_scale(size as f32 / base_size as f32)
            ));
        };
        update_description();
        preview_label.add_property_listener(Rc::new(move |_, name, _, _| {
            if name == "font" {
                update_description();
            }
        }));
        FontPreview { this, preview_label, preview2_label }
    }
    fn set_font_type(&self, font_type: &str) {
        self.preview_label.set_text(font_type);
        self.preview2_label.set_text(&format!(" / {font_type}"));
    }
    fn set_font_style(&self, style_class: &str) {
        self.preview_label.put_client_property(STYLE_CLASS, style_class);
    }
    fn set_font_style_regular(&self, style_class: &str) {
        self.preview2_label.put_client_property(STYLE_CLASS, style_class);
        self.preview2_label.set_visible(true);
    }
}
