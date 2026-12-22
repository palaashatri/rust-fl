//! FlatLaf icons painted at different scale factors (port of `FlatPaintingIconsTest`).

use super::prelude::*;
use flatlaf::defaults::value::InstanceParams;
use flatlaf::registry;
use flatlaf::ui::flat_ui_utils as fuu;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub scroll_pane: Component,
    pub panel: Component,
    pub scale_slider: Component,
    pub pixels_check_box: Component,
    pub pixels_scale_label: Component,
    pub pixels_scale_slider: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let scroll_pane = Component::new(Kind::ScrollPane);
        let panel = Component::panel(FlowLayout::centered());
        let panel1 = Component::panel(FlowLayout::centered());
        let scale_label = Component::label("");
        let scale_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let pixels_check_box = Component::check_box("");
        let pixels_scale_label = Component::label("");
        let pixels_scale_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        this.set_layout(Some(BorderLayout::new(0, 0)));
        scroll_pane.set_border(None);
        panel.set_layout(Some(MigLayout::new(
            "insets dialog,hidemode 3",
            "[left]",
            "[top]",
        )));
        scroll_pane.set_viewport_view(Some(panel));
        this.add_to(scroll_pane, BORDER_CENTER);
        panel1.set_layout(Some(MigLayout::new(
            "hidemode 3",
            "[fill][grow,fill]para[fill]",
            "[]",
        )));
        scale_label.set_text("Scale:");
        scale_label.set_label_for(Some(scale_slider));
        scale_label.set_mnemonic('S');
        panel1.add_to(scale_label, "cell 0 0");
        scale_slider.set_prop("maximum", 64);
        scale_slider.set_value(16);
        scale_slider.set_prop("paintTicks", true);
        scale_slider.set_prop("majorTickSpacing", 8);
        scale_slider.set_prop("paintLabels", true);
        scale_slider.set_prop("minorTickSpacing", 1);
        scale_slider.set_prop("snapToTicks", true);
        panel1.add_to(scale_slider, "cell 1 0");
        pixels_check_box.set_text("pixels");
        pixels_check_box.set_mnemonic('P');
        panel1.add_to(pixels_check_box, "cell 2 0");
        pixels_scale_label.set_text("Scale:");
        pixels_scale_label.set_enabled(false);
        pixels_scale_label.set_label_for(Some(pixels_scale_slider));
        pixels_scale_label.set_mnemonic('C');
        panel1.add_to(pixels_scale_label, "cell 2 0");
        pixels_scale_slider.set_prop("minimum", 100);
        pixels_scale_slider.set_prop("maximum", 600);
        pixels_scale_slider.set_prop("minorTickSpacing", 25);
        pixels_scale_slider.set_prop("majorTickSpacing", 100);
        pixels_scale_slider.set_prop("snapToTicks", true);
        pixels_scale_slider.set_prop("paintTicks", true);
        pixels_scale_slider.set_prop("paintLabels", true);
        pixels_scale_slider.set_enabled(false);
        panel1.add_to(pixels_scale_slider, "cell 2 0");
        this.add_to(panel1, NORTH);
        Form {
            this,
            scroll_pane,
            panel,
            scale_slider,
            pixels_check_box,
            pixels_scale_label,
            pixels_scale_slider,
        }
    }
}

pub struct FlatPaintingIconsTest {
    form: Form,
    zoom: Rc<Zoom>,
}

impl Deref for FlatPaintingIconsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatPaintingIconsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_change, [scale_slider] => scale_changed);
        connect!(self, on_action, [pixels_check_box] => pixels_changed);
        connect!(self, on_change, [pixels_scale_slider] => pixels_scale_changed);
    }
}

impl FlatPaintingIconsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatPaintingIconsTest> {
        let zoom = Rc::new(Zoom { scale: Cell::new(16), paint_pixels: Cell::new(false), paint_pixels_scale: Cell::new(1.0) });
        let t = Rc::new(FlatPaintingIconsTest { form: Form::new(Component::panel(FlowLayout::centered())), zoom });
        t.connect();
        set_slider_labels(t.pixels_scale_slider, scale_labels());
        set_unit_increment(t.scroll_pane, 25);
        for names in ICONS {
            for (i, name) in names.iter().enumerate() {
                t.add_icon_painter(name, i == names.len() - 1);
            }
        }
        t
    }
    fn add_icon_painter(&self, name: &str, wrap: bool) {
        let params = InstanceParams { class_name: format!("com.formdev.flatlaf.icons.{name}"), params: Vec::new(), resolved: Vec::new() };
        let Some(icon) = registry::create_instance(&params).as_icon() else { return };
        self.panel.add_to(Component::label(name), "split 2, flowy");
        self.panel.add_to(icon_painter(icon, self.zoom.clone()), if wrap { "wrap" } else { "" });
    }
    fn scale_changed(&self) {
        self.zoom.scale.set(self.scale_slider.value().max(1));
        self.panel.children().iter().for_each(|c| c.revalidate());
        self.panel.repaint();
    }
    fn pixels_changed(&self) {
        let paint_pixels = self.pixels_check_box.is_selected();
        self.zoom.paint_pixels.set(paint_pixels);
        self.pixels_scale_label.set_enabled(paint_pixels);
        self.pixels_scale_slider.set_enabled(paint_pixels);
        self.panel.repaint();
    }
    fn pixels_scale_changed(&self) {
        self.zoom.paint_pixels_scale.set(self.pixels_scale_slider.value() as f32 / 100.0);
        self.panel.repaint();
    }
}

/// Rows with class names of icons.
const ICONS: [&[&str]; 5] = [
    &["FlatFileViewDirectoryIcon", "FlatFileViewFileIcon", "FlatFileViewComputerIcon", "FlatFileViewHardDriveIcon", "FlatFileViewFloppyDriveIcon"],
    &[
        "FlatFileChooserNewFolderIcon",
        "FlatFileChooserUpFolderIcon",
        "FlatFileChooserHomeFolderIcon",
        "FlatFileChooserDetailsViewIcon",
        "FlatFileChooserListViewIcon",
    ],
    &["FlatTreeClosedIcon", "FlatTreeOpenIcon", "FlatTreeLeafIcon", "FlatTreeCollapsedIcon", "FlatTreeExpandedIcon"],
    &["FlatSearchIcon", "FlatSearchWithHistoryIcon", "FlatClearIcon", "FlatRevealIcon", "FlatCapsLockIcon"],
    &["FlatOptionPaneErrorIcon", "FlatOptionPaneInformationIcon", "FlatOptionPaneWarningIcon", "FlatOptionPaneQuestionIcon", "FlatHelpButtonIcon"],
];

pub struct Zoom {
    scale: Cell<i32>,
    paint_pixels: Cell<bool>,
    paint_pixels_scale: Cell<f32>,
}

impl Zoom {
    /// Scale factor for an icon. Large icons are less enlarged.
    fn scale_for(&self, icon: &dyn Icon) -> i32 {
        let scale = self.scale.get();
        match icon.icon_width() {
            ..=16 => scale,
            17..=24 => (scale as f32 * 0.75) as i32,
            25..=32 => scale / 2,
            w => (scale as f32 * (16.0 / w as f32)) as i32,
        }
    }
}

fn icon_painter(icon: Rc<dyn Icon>, zoom: Rc<Zoom>) -> Component {
    let (i, z) = (icon.clone(), zoom.clone());
    let c = painted_component(0, 0, move |g, c| paint_icon(g, c, &*icon, &zoom));
    c.set_size_filter(move |_, kind, d| {
        let s = z.scale_for(&*i);
        if matches!(kind, SizeKind::Maximum) { d } else { Dimension::new(scale(i.icon_width() * s), scale(i.icon_height() * s)) }
    });
    c
}

fn paint_icon(g: &mut Graphics2D, c: Component, icon: &dyn Icon, zoom: &Zoom) {
    let old = fuu::set_rendering_hints(g);
    let scale = zoom.scale_for(icon) as f32;
    let pixels_scale = zoom.paint_pixels_scale.get();
    if !zoom.paint_pixels.get() {
        // paint icon as vector
        g.with_saved(|g| {
            g.scale(scale, scale);
            icon.paint_icon(Some(c), g, 0, 0);
        });
    } else {
        // paint icon to an image and draw enlarged image
        let size = |i: i32| (i as f32 * pixels_scale).round().max(1.0) as u32;
        let image = Image::paint(size(icon.icon_width()), size(icon.icon_height()), |g| {
            fuu::set_rendering_hints(g);
            g.scale(pixels_scale, pixels_scale);
            icon.paint_icon(Some(c), g, 0, 0);
        });
        if let Some(image) = image {
            g.draw_image_scaled(&image, 0.0, 0.0, c.width() as f32, c.height() as f32);
        }
    }
    paint_pixel_grid(g, c, scale / pixels_scale);
    fuu::reset_rendering_hints(g, old);
}
