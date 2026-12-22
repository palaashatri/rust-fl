//! Compares typography of design systems (port of `FlatTypographyTest`).

use super::prelude::*;
use flatlaf::ui::component::Cursor;
use flatlaf_extras::desktop;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label54 = Component::label("");
        let label68 = Component::label("");
        let label69 = Component::label("");
        let label10 = Component::label("");
        let label11 = Component::label("");
        let label72 = Component::label("");
        let label28 = Component::label("");
        let label29 = Component::label("");
        let label1 = Component::label("");
        let label37 = Component::label("");
        let label46 = Component::label("");
        let link_label9 = link_label();
        let link_label1 = link_label();
        let link_label2 = link_label();
        let link_label3 = link_label();
        let label2 = Component::label("");
        let link_label4 = link_label();
        let link_label10 = link_label();
        let link_label8 = link_label();
        let link_label11 = link_label();
        let link_label5 = link_label();
        let link_label6 = link_label();
        let link_label7 = link_label();
        let font_preview69 = preview_panel();
        let font_preview93 = preview_panel();
        let font_preview40 = preview_panel();
        let font_preview35 = preview_panel();
        let font_preview85 = preview_panel();
        let font_preview70 = preview_panel();
        let font_preview36 = preview_panel();
        let font_preview51 = preview_panel();
        let font_preview1 = preview_panel();
        let font_preview11 = preview_panel();
        let font_preview19 = preview_panel();
        let font_preview27 = preview_panel();
        let font_preview41 = preview_panel();
        let font_preview86 = preview_panel();
        let font_preview71 = preview_panel();
        let font_preview37 = preview_panel();
        let font_preview47 = preview_panel();
        let font_preview54 = preview_panel();
        let font_preview62 = preview_panel();
        let separator3 = Component::separator(HORIZONTAL);
        let font_preview2 = preview_panel();
        let font_preview12 = preview_panel();
        let font_preview20 = preview_panel();
        let font_preview28 = preview_panel();
        let font_preview42 = preview_panel();
        let font_preview87 = preview_panel();
        let font_preview72 = preview_panel();
        let font_preview38 = preview_panel();
        let font_preview48 = preview_panel();
        let font_preview55 = preview_panel();
        let font_preview63 = preview_panel();
        let font_preview3 = preview_panel();
        let font_preview13 = preview_panel();
        let font_preview21 = preview_panel();
        let font_preview29 = preview_panel();
        let font_preview43 = preview_panel();
        let font_preview88 = preview_panel();
        let font_preview73 = preview_panel();
        let font_preview79 = preview_panel();
        let font_preview49 = preview_panel();
        let font_preview57 = preview_panel();
        let font_preview64 = preview_panel();
        let font_preview4 = preview_panel();
        let font_preview14 = preview_panel();
        let font_preview22 = preview_panel();
        let font_preview30 = preview_panel();
        let font_preview89 = preview_panel();
        let font_preview74 = preview_panel();
        let font_preview80 = preview_panel();
        let font_preview50 = preview_panel();
        let font_preview58 = preview_panel();
        let font_preview65 = preview_panel();
        let font_preview5 = preview_panel();
        let font_preview15 = preview_panel();
        let font_preview23 = preview_panel();
        let font_preview31 = preview_panel();
        let font_preview44 = preview_panel();
        let font_preview81 = preview_panel();
        let font_preview56 = preview_panel();
        let font_preview66 = preview_panel();
        let separator1 = Component::separator(HORIZONTAL);
        let font_preview7 = preview_panel();
        let font_preview6 = preview_panel();
        let font_preview16 = preview_panel();
        let font_preview24 = preview_panel();
        let font_preview32 = preview_panel();
        let font_preview45 = preview_panel();
        let font_preview90 = preview_panel();
        let font_preview98 = preview_panel();
        let font_preview75 = preview_panel();
        let font_preview82 = preview_panel();
        let font_preview95 = preview_panel();
        let font_preview52 = preview_panel();
        let font_preview59 = preview_panel();
        let font_preview67 = preview_panel();
        let separator2 = Component::separator(HORIZONTAL);
        let font_preview8 = preview_panel();
        let font_preview17 = preview_panel();
        let font_preview25 = preview_panel();
        let font_preview39 = preview_panel();
        let font_preview91 = preview_panel();
        let font_preview76 = preview_panel();
        let font_preview83 = preview_panel();
        let font_preview96 = preview_panel();
        let font_preview9 = preview_panel();
        let font_preview18 = preview_panel();
        let font_preview26 = preview_panel();
        let font_preview33 = preview_panel();
        let font_preview46 = preview_panel();
        let font_preview92 = preview_panel();
        let font_preview77 = preview_panel();
        let font_preview84 = preview_panel();
        let font_preview97 = preview_panel();
        let font_preview53 = preview_panel();
        let font_preview60 = preview_panel();
        let font_preview68 = preview_panel();
        let font_preview10 = preview_panel();
        let font_preview34 = preview_panel();
        let font_preview78 = preview_panel();
        let font_preview94 = preview_panel();
        let font_preview61 = preview_panel();
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[left]unrel[left]unrel[left]unrel[left]unrel[left]unrel[left]unrel[left]unrel[fill]unrel[left]unrel[left]unrel[left]unrel",
            "[top][bottom][bottom][bottom][bottom][][bottom][bottom][bottom][bottom][][bottom][][bottom][bottom][bottom]",
        )));
        label54.set_text("<html>FlatLaf<br><small>Windows</small></html>");
        label54.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label54, "cell 0 0");
        label68.set_text("<html>JetBrains<br><small>Windows</small></html>");
        label68.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label68, "cell 1 0");
        label69.set_text("<html>JetBrains<br><small>macOS</small></html>");
        label69.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label69, "cell 2 0");
        label10.set_text("macOS");
        label10.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label10, "cell 3 0");
        label11.set_text("Windows 10/11");
        label11.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label11, "cell 4 0");
        label72.set_text("<html>GitHub<br>Primer</html>");
        label72.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label72, "cell 5 0");
        label28.set_text("Material");
        label28.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label28, "cell 6 0");
        label29.set_text("Material 3");
        label29.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label29, "cell 7 0");
        label1.set_text("SAP Fiori");
        label1.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label1, "cell 8 0");
        label37.set_text("Atlassian");
        label37.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label37, "cell 9 0");
        label46.set_text("Iris");
        label46.put_client_property(STYLE_CLASS, "h1");
        this.add_to(label46, "cell 10 0");
        set_link(link_label9, "https://www.formdev.com/flatlaf/typography/");
        this.add_to(link_label9, "cell 0 1");
        set_link(link_label1, "https://jetbrains.design/intellij/principles/typography/");
        this.add_to(link_label1, "cell 1 1");
        set_link(link_label2, "https://developer.apple.com/design/human-interface-guidelines/macos/visual-design/typography/");
        this.add_to(link_label2, "cell 3 1");
        set_link(link_label3, "https://docs.microsoft.com/en-us/windows/apps/design/style/typography#type-ramp");
        this.add_to(link_label3, "cell 4 1");
        label2.set_text("/");
        this.add_to(label2, "cell 4 1");
        set_link(link_label4, "https://docs.microsoft.com/en-us/windows/apps/design/signature-experiences/typography#type-ramp");
        this.add_to(link_label4, "cell 4 1");
        set_link(link_label10, "https://primer.style/css/utilities/typography");
        this.add_to(link_label10, "cell 5 1");
        set_link(link_label8, "https://material.io/design/typography/the-type-system.html#type-scale");
        this.add_to(link_label8, "cell 6 1");
        set_link(link_label11, "https://m3.material.io/styles/typography/tokens");
        this.add_to(link_label11, "cell 7 1");
        set_link(link_label5, "https://experience.sap.com/fiori-design-web/typography/#headlines-and-font-styles-for-ui-controls");
        this.add_to(link_label5, "cell 8 1");
        set_link(link_label6, "https://atlassian.design/foundations/typography");
        this.add_to(link_label6, "cell 9 1");
        set_link(link_label7, "https://iris.alkamitech.com/foundations/typography.html");
        this.add_to(link_label7, "cell 10 1");
        preview(font_preview69, |p| { p.font_type = "H1"; p.font_size = 96; p.base_size = 16; p.light = true; });
        this.add_to(font_preview69, "cell 6 2");
        preview(font_preview93, |p| { p.base_size = 12; p.font_type = "H00"; p.font_size = 36; });
        this.add_to(font_preview93, "cell 0 3");
        preview(font_preview40, |p| { p.font_size = 68; p.font_type = "Disp"; p.base_size = 14; p.semibold = true; });
        this.add_to(font_preview40, "cell 4 2 1 2");
        preview(font_preview35, |p| { p.font_type = "Disp L"; p.font_size = 57; p.base_size = 16; });
        this.add_to(font_preview35, "cell 7 2");
        preview(font_preview85, |p| { p.font_size = 48; p.font_type = "H00"; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview85, "cell 5 3");
        preview(font_preview70, |p| { p.font_size = 60; p.font_type = "H2"; p.base_size = 16; p.light = true; });
        this.add_to(font_preview70, "cell 6 3");
        preview(font_preview36, |p| { p.font_size = 45; p.font_type = "Disp M"; p.base_size = 16; });
        this.add_to(font_preview36, "cell 7 3");
        preview(font_preview51, |p| { p.font_type = "h900"; p.font_size = 35; p.base_size = 14; p.semibold = true; });
        this.add_to(font_preview51, "cell 9 3");
        preview(font_preview1, |p| { p.base_size = 12; p.font_type = "H0"; p.font_size = 30; });
        this.add_to(font_preview1, "cell 0 4");
        preview(font_preview11, |p| { p.font_type = "H0"; p.font_size = 24; p.bold = true; p.base_size = 12; p.show_plain = true; });
        this.add_to(font_preview11, "cell 1 4");
        preview(font_preview19, |p| { p.font_type = "H0"; p.font_size = 25; p.bold = true; p.base_size = 13; p.show_plain = true; });
        this.add_to(font_preview19, "cell 2 4");
        preview(font_preview27, |p| { p.font_type = "Large Title"; p.font_size = 26; p.base_size = 13; });
        this.add_to(font_preview27, "cell 3 4");
        preview(font_preview41, |p| { p.font_type = "Title L"; p.font_size = 40; p.base_size = 14; p.semibold = true; });
        this.add_to(font_preview41, "cell 4 4");
        preview(font_preview86, |p| { p.font_size = 40; p.font_type = "H0"; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview86, "cell 5 4");
        preview(font_preview71, |p| { p.font_type = "H3"; p.font_size = 48; p.base_size = 16; });
        this.add_to(font_preview71, "cell 6 4");
        preview(font_preview37, |p| { p.font_size = 36; p.font_type = "Display S"; p.base_size = 16; });
        this.add_to(font_preview37, "cell 7 4");
        preview(font_preview47, |p| { p.font_type = "Header 1"; p.font_size = 36; p.base_size = 14; });
        this.add_to(font_preview47, "cell 8 4");
        preview(font_preview54, |p| { p.base_size = 14; p.font_type = "h800"; p.font_size = 29; p.semibold = true; });
        this.add_to(font_preview54, "cell 9 4");
        preview(font_preview62, |p| { p.base_size = 16; p.font_size = 44; p.font_type = "Hero"; });
        this.add_to(font_preview62, "cell 10 4");
        this.add_to(separator3, "cell 0 5 11 1,growx");
        preview(font_preview2, |p| { p.base_size = 12; p.font_size = 24; p.font_type = "H1"; p.semibold = true; p.show_plain = true; });
        this.add_to(font_preview2, "cell 0 6");
        preview(font_preview12, |p| { p.font_type = "H1"; p.font_size = 21; p.bold = true; p.base_size = 12; p.show_plain = true; });
        this.add_to(font_preview12, "cell 1 6");
        preview(font_preview20, |p| { p.font_type = "H1"; p.font_size = 22; p.bold = true; p.base_size = 13; p.show_plain = true; });
        this.add_to(font_preview20, "cell 2 6");
        preview(font_preview28, |p| { p.font_size = 22; p.font_type = "Title 1"; p.base_size = 13; });
        this.add_to(font_preview28, "cell 3 6");
        preview(font_preview42, |p| { p.font_type = "Title"; p.font_size = 28; p.base_size = 14; p.semibold = true; });
        this.add_to(font_preview42, "cell 4 6");
        preview(font_preview87, |p| { p.font_type = "H1"; p.font_size = 32; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview87, "cell 5 6");
        preview(font_preview72, |p| { p.font_type = "H4"; p.font_size = 34; p.base_size = 16; });
        this.add_to(font_preview72, "cell 6 6");
        preview(font_preview38, |p| { p.font_size = 32; p.font_type = "Headline L"; p.base_size = 16; });
        this.add_to(font_preview38, "cell 7 6");
        preview(font_preview48, |p| { p.font_type = "Header 2"; p.font_size = 24; p.base_size = 14; });
        this.add_to(font_preview48, "cell 8 6");
        preview(font_preview55, |p| { p.base_size = 14; p.font_type = "h700"; p.font_size = 24; p.semibold = true; });
        this.add_to(font_preview55, "cell 9 6");
        preview(font_preview63, |p| { p.base_size = 16; p.font_size = 32; p.font_type = "H1"; });
        this.add_to(font_preview63, "cell 10 6");
        preview(font_preview3, |p| { p.base_size = 12; p.font_size = 18; p.font_type = "H2"; p.semibold = true; p.show_plain = true; });
        this.add_to(font_preview3, "cell 0 7");
        preview(font_preview13, |p| { p.font_type = "H2"; p.font_size = 17; p.bold = true; p.base_size = 12; p.show_plain = true; });
        this.add_to(font_preview13, "cell 1 7");
        preview(font_preview21, |p| { p.font_type = "H2"; p.font_size = 18; p.bold = true; p.base_size = 13; p.show_plain = true; });
        this.add_to(font_preview21, "cell 2 7");
        preview(font_preview29, |p| { p.font_size = 17; p.font_type = "Title 2"; p.base_size = 13; });
        this.add_to(font_preview29, "cell 3 7");
        preview(font_preview43, |p| { p.font_type = "Subtitle"; p.font_size = 20; p.base_size = 14; p.semibold = true; });
        this.add_to(font_preview43, "cell 4 7");
        preview(font_preview88, |p| { p.font_size = 24; p.font_type = "H2"; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview88, "cell 5 7");
        preview(font_preview73, |p| { p.font_type = "H5"; p.font_size = 24; p.base_size = 16; });
        this.add_to(font_preview73, "cell 6 7");
        preview(font_preview79, |p| { p.font_type = "Headline M"; p.font_size = 28; p.base_size = 16; });
        this.add_to(font_preview79, "cell 7 7");
        preview(font_preview49, |p| { p.font_type = "Header 3"; p.font_size = 20; p.base_size = 14; });
        this.add_to(font_preview49, "cell 8 7");
        preview(font_preview57, |p| { p.base_size = 14; p.font_type = "h600"; p.font_size = 20; p.semibold = true; });
        this.add_to(font_preview57, "cell 9 7");
        preview(font_preview64, |p| { p.base_size = 16; p.font_type = "H2"; p.font_size = 24; });
        this.add_to(font_preview64, "cell 10 7");
        preview(font_preview4, |p| { p.base_size = 12; p.font_size = 15; p.font_type = "H3"; p.semibold = true; p.show_plain = true; });
        this.add_to(font_preview4, "cell 0 8");
        preview(font_preview14, |p| { p.font_type = "H3"; p.font_size = 15; p.bold = true; p.base_size = 12; p.show_plain = true; });
        this.add_to(font_preview14, "cell 1 8");
        preview(font_preview22, |p| { p.font_type = "H3"; p.font_size = 16; p.bold = true; p.base_size = 13; p.show_plain = true; });
        this.add_to(font_preview22, "cell 2 8");
        preview(font_preview30, |p| { p.font_type = "Title 3"; p.font_size = 15; p.base_size = 13; });
        this.add_to(font_preview30, "cell 3 8");
        preview(font_preview89, |p| { p.font_type = "H3"; p.font_size = 20; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview89, "cell 5 8");
        preview(font_preview74, |p| { p.font_type = "H6"; p.font_size = 20; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview74, "cell 6 8");
        preview(font_preview80, |p| { p.font_type = "Headline S"; p.font_size = 24; p.base_size = 16; });
        this.add_to(font_preview80, "cell 7 8");
        preview(font_preview50, |p| { p.font_type = "Header 4"; p.font_size = 18; p.base_size = 14; });
        this.add_to(font_preview50, "cell 8 8");
        preview(font_preview58, |p| { p.base_size = 14; p.font_type = "h500"; p.font_size = 16; p.semibold = true; });
        this.add_to(font_preview58, "cell 9 8");
        preview(font_preview65, |p| { p.base_size = 16; p.font_size = 20; p.font_type = "H3"; });
        this.add_to(font_preview65, "cell 10 8");
        preview(font_preview5, |p| { p.base_size = 12; p.font_size = 14; p.font_type = "Large"; });
        this.add_to(font_preview5, "cell 0 9");
        preview(font_preview15, |p| { p.font_type = "H4"; p.bold = true; p.font_size = 12; p.base_size = 12; });
        this.add_to(font_preview15, "cell 1 9");
        preview(font_preview23, |p| { p.font_type = "H4"; p.font_size = 13; p.bold = true; p.base_size = 13; });
        this.add_to(font_preview23, "cell 2 9");
        preview(font_preview31, |p| { p.font_type = "Headline"; p.font_size = 13; p.bold = true; p.base_size = 13; });
        this.add_to(font_preview31, "cell 3 9");
        preview(font_preview44, |p| { p.font_size = 18; p.font_type = "Body Large"; p.base_size = 14; });
        this.add_to(font_preview44, "cell 4 9");
        preview(font_preview81, |p| { p.font_type = "Title L"; p.font_size = 22; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview81, "cell 7 9");
        preview(font_preview56, |p| { p.font_type = "Large Text / Header 5"; p.font_size = 16; p.base_size = 14; });
        this.add_to(font_preview56, "cell 8 9");
        preview(font_preview66, |p| { p.base_size = 16; p.font_type = "H4"; p.font_size = 18; });
        this.add_to(font_preview66, "cell 10 9");
        this.add_to(separator1, "cell 0 10 11 1,growx");
        preview(font_preview7, |p| { p.font_type = "Default"; p.font_size = 12; p.base_size = 12; });
        this.add_to(font_preview7, "cell 0 11");
        preview(font_preview6, |p| { p.font_size = 12; p.bold = true; p.font_type = "H4"; p.base_size = 12; });
        this.add_to(font_preview6, "cell 0 11");
        preview(font_preview16, |p| { p.font_type = "Default"; p.font_size = 12; p.base_size = 12; });
        this.add_to(font_preview16, "cell 1 11");
        preview(font_preview24, |p| { p.font_type = "Default"; p.font_size = 13; p.base_size = 13; });
        this.add_to(font_preview24, "cell 2 11");
        preview(font_preview32, |p| { p.font_type = "Body"; p.font_size = 13; p.base_size = 13; });
        this.add_to(font_preview32, "cell 3 11");
        preview(font_preview45, |p| { p.font_type = "Body"; p.font_size = 14; p.base_size = 14; });
        this.add_to(font_preview45, "cell 4 11");
        preview(font_preview90, |p| { p.font_size = 16; p.font_type = "Body /"; p.base_size = 16; });
        this.add_to(font_preview90, "cell 5 11,alignx left,growx 0");
        preview(font_preview98, |p| { p.font_size = 16; p.font_type = "H4"; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview98, "cell 5 11");
        preview(font_preview75, |p| { p.font_size = 16; p.font_type = "Body 1 / Subtitle 1"; p.base_size = 16; });
        this.add_to(font_preview75, "cell 6 11");
        preview(font_preview82, |p| { p.font_size = 16; p.font_type = "Body L /"; p.base_size = 16; });
        this.add_to(font_preview82, "cell 7 11,alignx left,growx 0");
        preview(font_preview95, |p| { p.font_size = 16; p.font_type = "Title M"; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview95, "cell 7 11");
        preview(font_preview52, |p| { p.font_type = "Medium Text / Header 6"; p.font_size = 14; p.base_size = 14; });
        this.add_to(font_preview52, "cell 8 11");
        preview(font_preview59, |p| { p.base_size = 14; p.font_size = 14; p.font_type = "h400"; p.semibold = true; });
        this.add_to(font_preview59, "cell 9 11");
        preview(font_preview67, |p| { p.base_size = 16; p.font_size = 16; p.font_type = "Body"; });
        this.add_to(font_preview67, "cell 10 11");
        this.add_to(separator2, "cell 0 12 11 1,growx");
        preview(font_preview8, |p| { p.font_type = "Medium"; p.font_size = 11; p.base_size = 12; });
        this.add_to(font_preview8, "cell 0 13");
        preview(font_preview17, |p| { p.font_type = "Medium"; p.font_size = 12; p.base_size = 12; });
        this.add_to(font_preview17, "cell 1 13");
        preview(font_preview25, |p| { p.font_type = "Medium"; p.font_size = 12; p.base_size = 13; });
        this.add_to(font_preview25, "cell 2 13");
        preview(font_preview39, |p| { p.font_size = 12; p.font_type = "Callout"; p.base_size = 13; });
        this.add_to(font_preview39, "cell 3 13");
        preview(font_preview91, |p| { p.font_type = "H5"; p.font_size = 14; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview91, "cell 5 13");
        preview(font_preview76, |p| { p.font_type = "Body 2 / Subtitle 2"; p.font_size = 14; p.base_size = 16; });
        this.add_to(font_preview76, "cell 6 13");
        preview(font_preview83, |p| { p.font_type = "Body M /"; p.font_size = 14; p.base_size = 16; });
        this.add_to(font_preview83, "cell 7 13,alignx left,growx 0");
        preview(font_preview96, |p| { p.font_type = "Title S / Label L"; p.font_size = 14; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview96, "cell 7 13");
        preview(font_preview9, |p| { p.font_type = "Small"; p.font_size = 10; p.base_size = 12; });
        this.add_to(font_preview9, "cell 0 14");
        preview(font_preview18, |p| { p.font_type = "Small"; p.font_size = 12; p.base_size = 12; });
        this.add_to(font_preview18, "cell 1 14");
        preview(font_preview26, |p| { p.font_type = "Small"; p.font_size = 11; p.base_size = 13; });
        this.add_to(font_preview26, "cell 2 14");
        preview(font_preview33, |p| { p.font_type = "Subheadline"; p.font_size = 11; p.base_size = 13; });
        this.add_to(font_preview33, "cell 3 14");
        preview(font_preview46, |p| { p.font_type = "Caption"; p.font_size = 12; p.base_size = 14; });
        this.add_to(font_preview46, "cell 4 14");
        preview(font_preview92, |p| { p.font_size = 12; p.font_type = "H6"; p.base_size = 12; p.semibold = true; });
        this.add_to(font_preview92, "cell 5 14");
        preview(font_preview77, |p| { p.font_size = 12; p.font_type = "Caption"; p.base_size = 16; });
        this.add_to(font_preview77, "cell 6 14");
        preview(font_preview84, |p| { p.font_type = "Body S /"; p.font_size = 12; p.base_size = 16; });
        this.add_to(font_preview84, "cell 7 14,alignx left,growx 0");
        preview(font_preview97, |p| { p.font_type = "Label M"; p.font_size = 12; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview97, "cell 7 14");
        preview(font_preview53, |p| { p.font_type = "Small Text"; p.font_size = 12; p.base_size = 14; });
        this.add_to(font_preview53, "cell 8 14");
        preview(font_preview60, |p| { p.base_size = 14; p.font_type = "h300 / h200"; p.font_size = 12; p.semibold = true; });
        this.add_to(font_preview60, "cell 9 14");
        preview(font_preview68, |p| { p.base_size = 16; p.font_type = "Small"; p.font_size = 14; });
        this.add_to(font_preview68, "cell 10 14");
        preview(font_preview10, |p| { p.font_type = "Mini"; p.font_size = 9; p.base_size = 12; });
        this.add_to(font_preview10, "cell 0 15");
        preview(font_preview34, |p| { p.font_size = 10; p.font_type = "Footnote / Caption 1+2"; p.base_size = 13; });
        this.add_to(font_preview34, "cell 3 15");
        preview(font_preview78, |p| { p.font_type = "Overline"; p.font_size = 10; p.base_size = 16; });
        this.add_to(font_preview78, "cell 6 15");
        preview(font_preview94, |p| { p.font_size = 11; p.font_type = "Label S"; p.base_size = 16; p.semibold = true; });
        this.add_to(font_preview94, "cell 7 15");
        preview(font_preview61, |p| { p.base_size = 14; p.font_size = 11; p.font_type = "h100"; p.semibold = true; });
        this.add_to(font_preview61, "cell 9 15");
        Form {
            this,
        }
    }
}

pub struct FlatTypographyTest {
    form: Form,
}

impl Deref for FlatTypographyTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatTypographyTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatTypographyTest> {
        Rc::new(FlatTypographyTest { form: Form::new(test_panel()) })
    }
}

//---- links ----

fn link_label() -> Component {
    let l = Component::label("<html><a href=\"#\">Details</a></html>");
    l.set_cursor(Cursor::Hand);
    l
}

fn set_link(label: Component, link: &'static str) {
    flatlaf::ui::add_event_handler(
        label,
        Rc::new(move |label, e| {
            if let Event::Mouse(m) = e {
                if m.kind == MouseEventKind::Clicked && desktop::browse(link).is_err() {
                    show_message_dialog(label.window(), format!("Failed to open '{link}' in browser."), Some("Browse"), PLAIN_MESSAGE);
                }
            }
            false
        }),
    );
}

//---- font previews ----

#[derive(Default)]
struct FontPreview {
    font_type: &'static str,
    font_size: i32,
    base_size: i32,
    light: bool,
    semibold: bool,
    bold: bool,
    show_plain: bool,
}

/// Panel with two preview labels and a description label.
fn preview_panel() -> Component {
    let p = Component::panel(MigLayout::new("insets 0,hidemode 3", "[left]", "[]0[]"));
    p.add_to(Component::label("preview"), "cell 0 0");
    let plain = Component::label("");
    plain.set_visible(false);
    p.add_to(plain, "cell 0 0");
    let description = Component::label("description");
    description.put_client_property(STYLE_CLASS, "small");
    description.set_enabled(false);
    p.add_to(description, "cell 0 1");
    p
}

fn preview(panel: Component, init: impl FnOnce(&mut FontPreview)) {
    let mut p = FontPreview::default();
    init(&mut p);

    // fonts
    let default_font = || ui_manager::get_font("defaultFont").or_else(|| ui_manager::get_font("Label.font"));
    let base_font = match (p.light, p.semibold) {
        (true, _) => ui_manager::get_font("light.font"),
        (_, true) => ui_manager::get_font("semibold.font"),
        _ => None,
    };
    let style = if p.bold { Font::BOLD } else { Font::PLAIN };
    let [label, plain, description] = panel.children()[..] else { return };
    label.set_text(p.font_type);
    label.set_font(base_font.or_else(default_font).map(|f| f.derive(style, p.font_size as f32)));
    plain.set_text(p.font_type);
    plain.set_font(default_font().map(|f| f.derive_size(p.font_size as f32)));
    plain.set_visible(p.show_plain);

    // description
    let mut s = p.font_size.to_string();
    if p.base_size > 0 && p.font_size != p.base_size {
        s.push_str(&format!("  {:+}  {:.2}x", p.font_size - p.base_size, p.font_size as f32 / p.base_size as f32));
    }
    for (is, text) in [(p.light, "light"), (p.semibold, "semibold"), (p.bold, "bold")] {
        if is {
            s.push_str("  ");
            s.push_str(text);
        }
    }
    description.set_text(&s);
}
