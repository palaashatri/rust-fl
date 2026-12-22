//! Disabled icons of different look and feels (port of `FlatDisabledIconsTest`).

use super::prelude::*;
use flatlaf::util::gray_filter::GrayFilter;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub enabled_tool_bar: Component,
    pub current_laf_tool_bar: Component,
    pub basic_laf_tool_bar: Component,
    pub basic_laf_brighter_check_box: Component,
    pub basic_laf_percent_slider: Component,
    pub basic_laf_percent_value: Component,
    pub metal_laf_tool_bar: Component,
    pub metal_laf_min_slider: Component,
    pub metal_laf_min_value: Component,
    pub metal_laf_max_slider: Component,
    pub metal_laf_max_value: Component,
    pub plastic_tool_bar: Component,
    pub intellij_text_tool_bar: Component,
    pub intellij_text_filter_controller: Rc<FilterController>,
    pub intellij_light_tool_bar: Component,
    pub intellij_light_filter_controller: Rc<FilterController>,
    pub intellij_dark_tool_bar: Component,
    pub intellij_dark_filter_controller: Rc<FilterController>,
    pub netbeans_tool_bar: Component,
    pub zip_tool_bar: Component,
    pub zip_button: Component,
    pub selected_check_box: Component,
    pub palette_icons_check_box: Component,
    pub basic_laf_reset_button: Component,
    pub metal_laf_reset_button: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let enabled_label = Component::label("");
        let enabled_tool_bar = Component::tool_bar(HORIZONTAL);
        let button1 = Component::toggle_button("");
        let button2 = Component::toggle_button("");
        let button3 = Component::toggle_button("");
        let button4 = Component::toggle_button("");
        let button5 = Component::toggle_button("");
        let button6 = Component::toggle_button("");
        let button7 = Component::toggle_button("");
        let button8 = Component::toggle_button("");
        let button9 = Component::toggle_button("");
        let button10 = Component::toggle_button("");
        let button11 = Component::toggle_button("");
        let button12 = Component::toggle_button("");
        let button13 = Component::toggle_button("");
        let button14 = Component::toggle_button("");
        let button15 = Component::toggle_button("");
        let button16 = Component::toggle_button("");
        let button17 = Component::toggle_button("");
        let button18 = Component::toggle_button("");
        let current_label = Component::label("");
        let current_laf_tool_bar = Component::tool_bar(HORIZONTAL);
        let basic_laf_label = Component::label("");
        let basic_laf_tool_bar = Component::tool_bar(HORIZONTAL);
        let panel2 = Component::panel(FlowLayout::centered());
        let basic_laf_brighter_check_box = Component::check_box("");
        let basic_laf_percent_label = Component::label("");
        let basic_laf_percent_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let basic_laf_percent_value = Component::label("");
        let basic_laf_reset_button = Component::button("");
        let metal_laf_label = Component::label("");
        let metal_laf_tool_bar = Component::tool_bar(HORIZONTAL);
        let panel4 = Component::panel(FlowLayout::centered());
        let metal_laf_min_label = Component::label("");
        let metal_laf_min_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let metal_laf_min_value = Component::label("");
        let metal_laf_reset_button = Component::button("");
        let metal_laf_max_label = Component::label("");
        let metal_laf_max_slider = Component::slider(HORIZONTAL, 0, 100, 50);
        let metal_laf_max_value = Component::label("");
        let plastic_label = Component::label("");
        let plastic_tool_bar = Component::tool_bar(HORIZONTAL);
        let intellij_text_label = Component::label("");
        let intellij_text_tool_bar = Component::tool_bar(HORIZONTAL);
        let intellij_text_filter_controller = FilterController::new();
        let intellij_light_label = Component::label("");
        let intellij_light_tool_bar = Component::tool_bar(HORIZONTAL);
        let intellij_light_filter_controller = FilterController::new();
        let intellij_dark_label = Component::label("");
        let intellij_dark_tool_bar = Component::tool_bar(HORIZONTAL);
        let intellij_dark_filter_controller = FilterController::new();
        let netbeans_label = Component::label("");
        let netbeans_tool_bar = Component::tool_bar(HORIZONTAL);
        let zip_tool_bar = Component::tool_bar(HORIZONTAL);
        let zip_button = Component::toggle_button("");
        let selected_check_box = Component::check_box("");
        let palette_icons_check_box = Component::check_box("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill][fill][left][fill]",
            "[][][center][center][center][center][center][center][center]para[center][]",
        )));
        enabled_label.set_text("enabled");
        this.add_to(enabled_label, "cell 0 0");
        button1.set_icon(test_icon("disabled_icons_test/netbeans-cut24.gif"));
        enabled_tool_bar.add(button1);
        button2.set_icon(test_icon("disabled_icons_test/netbeans-copy24.gif"));
        enabled_tool_bar.add(button2);
        button3.set_icon(test_icon("disabled_icons_test/netbeans-paste24.gif"));
        enabled_tool_bar.add(button3);
        button4.set_icon(test_icon("disabled_icons_test/netbeans-undo24.gif"));
        enabled_tool_bar.add(button4);
        button5.set_icon(test_icon("disabled_icons_test/netbeans-redo24.gif"));
        enabled_tool_bar.add(button5);
        button6.set_icon(test_icon("disabled_icons_test/netbeans-find24.gif"));
        enabled_tool_bar.add(button6);
        enabled_tool_bar.add(button7);
        enabled_tool_bar.add(button8);
        enabled_tool_bar.add(button9);
        enabled_tool_bar.add(button10);
        enabled_tool_bar.add(button11);
        enabled_tool_bar.add(button12);
        enabled_tool_bar.add(button13);
        enabled_tool_bar.add(button14);
        enabled_tool_bar.add(button15);
        enabled_tool_bar.add(button16);
        enabled_tool_bar.add(button17);
        enabled_tool_bar.add(button18);
        this.add_to(enabled_tool_bar, "cell 1 0");
        current_label.set_text("current LaF");
        this.add_to(current_label, "cell 0 1");
        this.add_to(current_laf_tool_bar, "cell 1 1");
        basic_laf_label.set_text("Basic LaF");
        this.add_to(basic_laf_label, "cell 0 2");
        this.add_to(basic_laf_tool_bar, "cell 1 2");
        panel2.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3,gap 0 0",
            "[60,fill][fill][25,right]rel[fill]",
            "[center][center]",
        )));
        basic_laf_brighter_check_box.set_text("brighter");
        panel2.add_to(basic_laf_brighter_check_box, "cell 0 0 2 1,alignx left,growx 0");
        basic_laf_percent_label.set_text("Percent");
        panel2.add_to(basic_laf_percent_label, "cell 0 1");
        basic_laf_percent_slider.set_tooltip_text(Some("Percent"));
        basic_laf_percent_slider.set_value(0);
        panel2.add_to(basic_laf_percent_slider, "cell 1 1");
        basic_laf_percent_value.set_text("000");
        panel2.add_to(basic_laf_percent_value, "cell 2 1");
        basic_laf_reset_button.set_text("Reset");
        panel2.add_to(basic_laf_reset_button, "cell 3 0 1 2");
        this.add_to(panel2, "cell 2 2");
        metal_laf_label.set_text("Metal LaF");
        this.add_to(metal_laf_label, "cell 0 3");
        this.add_to(metal_laf_tool_bar, "cell 1 3");
        panel4.set_layout(Some(MigLayout::new(
            "insets 0,hidemode 3,gap 0 0",
            "[60,fill][fill][25,right]rel[fill]",
            "[center][center]",
        )));
        metal_laf_min_label.set_text("Min");
        panel4.add_to(metal_laf_min_label, "cell 0 0");
        metal_laf_min_slider.set_prop("maximum", 255);
        panel4.add_to(metal_laf_min_slider, "cell 1 0");
        metal_laf_min_value.set_text("000");
        panel4.add_to(metal_laf_min_value, "cell 2 0");
        metal_laf_reset_button.set_text("Reset");
        panel4.add_to(metal_laf_reset_button, "cell 3 0 1 2");
        metal_laf_max_label.set_text("Max");
        panel4.add_to(metal_laf_max_label, "cell 0 1");
        metal_laf_max_slider.set_prop("maximum", 255);
        panel4.add_to(metal_laf_max_slider, "cell 1 1");
        metal_laf_max_value.set_text("000");
        panel4.add_to(metal_laf_max_value, "cell 2 1");
        this.add_to(panel4, "cell 2 3");
        plastic_label.set_text("Plastic LaF");
        this.add_to(plastic_label, "cell 0 4");
        this.add_to(plastic_tool_bar, "cell 1 4");
        intellij_text_label.set_text("IntelliJ text");
        this.add_to(intellij_text_label, "cell 0 5");
        this.add_to(intellij_text_tool_bar, "cell 1 5");
        this.add_to(intellij_text_filter_controller.this, "cell 2 5");
        intellij_light_label.set_text("IntelliJ light");
        this.add_to(intellij_light_label, "cell 0 6");
        this.add_to(intellij_light_tool_bar, "cell 1 6");
        this.add_to(intellij_light_filter_controller.this, "cell 2 6");
        intellij_dark_label.set_text("IntelliJ dark");
        this.add_to(intellij_dark_label, "cell 0 7");
        this.add_to(intellij_dark_tool_bar, "cell 1 7");
        this.add_to(intellij_dark_filter_controller.this, "cell 2 7");
        netbeans_label.set_text("NetBeans");
        this.add_to(netbeans_label, "cell 0 8");
        this.add_to(netbeans_tool_bar, "cell 1 8");
        zip_button.set_icon(test_icon("disabled_icons_test/zip128.png"));
        zip_tool_bar.add(zip_button);
        this.add_to(zip_tool_bar, "cell 1 9 3 1");
        selected_check_box.set_text("selected");
        this.add_to(selected_check_box, "cell 0 10");
        palette_icons_check_box.set_text("palette icons");
        this.add_to(palette_icons_check_box, "cell 1 10,alignx left,growx 0");
        Form {
            this,
            enabled_tool_bar,
            current_laf_tool_bar,
            basic_laf_tool_bar,
            basic_laf_brighter_check_box,
            basic_laf_percent_slider,
            basic_laf_percent_value,
            metal_laf_tool_bar,
            metal_laf_min_slider,
            metal_laf_min_value,
            metal_laf_max_slider,
            metal_laf_max_value,
            plastic_tool_bar,
            intellij_text_tool_bar,
            intellij_text_filter_controller,
            intellij_light_tool_bar,
            intellij_light_filter_controller,
            intellij_dark_tool_bar,
            intellij_dark_filter_controller,
            netbeans_tool_bar,
            zip_tool_bar,
            zip_button,
            selected_check_box,
            palette_icons_check_box,
            basic_laf_reset_button,
            metal_laf_reset_button,
        }
    }
}

pub struct FlatDisabledIconsTest {
    form: Form,
    tool_bars: [Component; 9],
    old_icons: RefCell<Vec<Option<Rc<dyn Icon>>>>,
}

impl Deref for FlatDisabledIconsTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatDisabledIconsTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [basic_laf_brighter_check_box] => basic_laf_changed);
        connect!(self, on_change, [basic_laf_percent_slider] => basic_laf_changed);
        connect!(self, on_action, [basic_laf_reset_button] => basic_laf_reset);
        connect!(self, on_change, [metal_laf_min_slider, metal_laf_max_slider] => metal_laf_changed);
        connect!(self, on_action, [metal_laf_reset_button] => metal_laf_reset);
        connect!(self, on_action, [selected_check_box] => selected_changed);
        connect!(self, on_action, [palette_icons_check_box] => palette_icons_changed);
    }
}

impl FlatDisabledIconsTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatDisabledIconsTest> {
        let f = Form::new(test_panel());
        let tool_bars = [
            f.enabled_tool_bar,
            f.current_laf_tool_bar,
            f.basic_laf_tool_bar,
            f.metal_laf_tool_bar,
            f.plastic_tool_bar,
            f.intellij_text_tool_bar,
            f.intellij_light_tool_bar,
            f.intellij_dark_tool_bar,
            f.netbeans_tool_bar,
        ];
        let t = Rc::new(FlatDisabledIconsTest { form: f, tool_bars, old_icons: RefCell::default() });
        t.connect();

        let light_or_dark = ["menu-cut", "menu-paste", "show", "showReadAccess", "showWriteAccess", "search"];
        let names = light_or_dark.iter().map(|n| (n, "")).chain(light_or_dark.iter().map(|n| (n, "@2x")));
        for (b, (name, suffix)) in t.enabled_tool_bar.children().into_iter().skip(6).zip(names) {
            b.set_icon(LightOrDarkIcon::new(name, suffix));
        }

        let icons: Vec<Option<Rc<dyn Icon>>> = t.enabled_tool_bar.children().iter().map(|b| b.icon()).collect();
        let zip_icon = t.zip_button.icon();
        for tool_bar in &t.tool_bars[1..] {
            for icon in &icons {
                tool_bar.add(disabled_button(icon.clone()));
            }
            t.zip_tool_bar.add(disabled_button(zip_icon.clone()));
        }
        t.set_filter(PLASTIC, plastic_filter);
        t.set_filter(NETBEANS, netbeans_filter);
        t.basic_laf_reset();
        t.metal_laf_reset();
        // defaults for light and dark are the values from intellijlaf.properties and darcula.properties
        for (controller, row, brightness, contrast) in [
            (&t.intellij_text_filter_controller, INTELLIJ_TEXT, 20, 0),
            (&t.intellij_light_filter_controller, INTELLIJ_LIGHT, 33, -35),
            (&t.intellij_dark_filter_controller, INTELLIJ_DARK, -70, -70),
        ] {
            controller.defaults.set((brightness, contrast));
            let this = Rc::downgrade(&t);
            controller.connect(move |filter| {
                if let Some(t) = this.upgrade() {
                    t.set_filter(row, move |rgb| filter.filter_argb(rgb));
                }
            });
            controller.reset();
        }
        t
    }
    /// Uses a filter for the buttons in a tool bar.
    fn set_filter(&self, row: usize, filter: impl Fn(u32) -> u32 + 'static) {
        let filter: Filter = Rc::new(filter);
        let buttons = self.tool_bars[row].children();
        for b in buttons.into_iter().chain(self.zip_tool_bar.child(row)) {
            b.put_client_property(FILTER, Value::Object(Rc::new(filter.clone())));
            update_disabled_icon(b);
        }
    }
    fn selected_changed(&self) {
        let selected = self.selected_check_box.is_selected();
        for tool_bar in self.tool_bars.iter().chain([&self.zip_tool_bar]) {
            tool_bar.children().iter().for_each(|b| b.set_selected(selected));
        }
    }
    fn palette_icons_changed(&self) {
        let mut old_icons = self.old_icons.borrow_mut();
        let icons = if self.palette_icons_check_box.is_selected() {
            *old_icons = self.enabled_tool_bar.children().iter().map(|b| b.icon()).collect();
            COLOR_NAMES.iter().map(|name| color_icon(ui_manager::get_color(name).unwrap_or(Color::BLACK))).collect()
        } else {
            std::mem::take(&mut *old_icons)
        };
        for tool_bar in self.tool_bars {
            for (b, icon) in tool_bar.children().into_iter().zip(&icons) {
                b.set_icon(icon.clone());
                update_disabled_icon(b);
            }
        }
    }
    fn basic_laf_changed(&self) {
        let brighter = self.basic_laf_brighter_check_box.is_selected();
        let percent = self.basic_laf_percent_slider.value();
        self.basic_laf_percent_value.set_text(&percent.to_string());
        self.set_filter(BASIC, move |rgb| basic_filter(rgb, brighter, percent));
    }
    fn basic_laf_reset(&self) {
        self.basic_laf_brighter_check_box.set_selected(true);
        self.basic_laf_percent_slider.set_value(50);
        self.basic_laf_changed();
    }
    fn metal_laf_changed(&self) {
        let (min, max) = (self.metal_laf_min_slider.value(), self.metal_laf_max_slider.value());
        self.metal_laf_min_value.set_text(&min.to_string());
        self.metal_laf_max_value.set_text(&max.to_string());
        self.set_filter(METAL, move |rgb| metal_filter(rgb, min, max));
    }
    fn metal_laf_reset(&self) {
        self.metal_laf_min_slider.set_value(180);
        self.metal_laf_max_slider.set_value(215);
        self.metal_laf_changed();
    }
}

// indexes of tool bars
const BASIC: usize = 2;
const METAL: usize = 3;
const PLASTIC: usize = 4;
const INTELLIJ_TEXT: usize = 5;
const INTELLIJ_LIGHT: usize = 6;
const INTELLIJ_DARK: usize = 7;
const NETBEANS: usize = 8;

const COLOR_NAMES: [&str; 17] = [
    "Actions.Red",
    "Actions.Yellow",
    "Actions.Green",
    "Actions.Blue",
    "Actions.Grey",
    "Actions.GreyInline",
    "Objects.Grey",
    "Objects.Blue",
    "Objects.Green",
    "Objects.Yellow",
    "Objects.YellowDark",
    "Objects.Purple",
    "Objects.Pink",
    "Objects.Red",
    "Objects.RedStatus",
    "Objects.GreenAndroid",
    "Objects.BlackText",
];

//---- buttons ----

/// Converts an ARGB value.
type Filter = Rc<dyn Fn(u32) -> u32>;

const FILTER: &str = "filter";

fn disabled_button(icon: Option<Rc<dyn Icon>>) -> Component {
    let b = Component::toggle_button("");
    b.set_icon(icon);
    b.set_enabled(false);
    on_update_ui(b, move || update_disabled_icon(b));
    b
}

/// Creates the disabled icon with the filter of the button (if it has one).
fn update_disabled_icon(b: Component) {
    let filter = b.client_property(FILTER);
    let (Some(filter), Some(icon)) = (filter.as_object::<Filter>(), b.icon()) else { return };
    let icon = icon.as_any();
    let image_icon = icon.downcast_ref::<ImageIcon>().or_else(|| icon.downcast_ref::<LightOrDarkIcon>().map(|i| &i.current().0));
    if let Some(i) = image_icon {
        b.set_prop("disabledIcon", icon_value(Some(Rc::new(ImageIcon::with_size(i.image.filter(|rgb| filter(rgb)), i.width, i.height)))));
    }
}

//---- icons ----

/// Icon that uses different images for light and dark themes.
#[derive(Debug)]
struct LightOrDarkIcon {
    light: MultiResolutionIcon,
    dark: MultiResolutionIcon,
}

/// Image and icon that also uses the image for scale factor 2x (if available).
#[derive(Debug)]
struct MultiResolutionIcon(ImageIcon, Rc<dyn Icon>);

impl LightOrDarkIcon {
    #[allow(clippy::new_ret_no_self)]
    fn new(name: &str, suffix: &str) -> Option<Rc<dyn Icon>> {
        let load = |dark: &str| {
            let path = format!("disabled_icons_test/intellij-{name}{dark}{suffix}");
            let icon = image_icon(&format!("{path}.png"))?;
            let icon2x = image_icon(&format!("{path}@2x.png"));
            let painted: Rc<dyn Icon> = match icon2x {
                Some(i) => Rc::new(ScaledImageIcon::multi_resolution(vec![icon.image.clone(), i.image.clone()], icon.width, icon.height)),
                None => icon.clone(),
            };
            Some(MultiResolutionIcon((*icon).clone(), painted))
        };
        Some(Rc::new(LightOrDarkIcon { light: load("")?, dark: load("_dark")? }))
    }
    fn current(&self) -> &MultiResolutionIcon {
        if laf::is_laf_dark() { &self.dark } else { &self.light }
    }
}

impl Icon for LightOrDarkIcon {
    fn icon_width(&self) -> i32 {
        self.current().1.icon_width()
    }
    fn icon_height(&self) -> i32 {
        self.current().1.icon_height()
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        self.current().1.paint_icon(c, g, x, y);
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn disabled_icon(&self) -> Option<Rc<dyn Icon>> {
        let image = self.current().0.image.gray_filtered(&GrayFilter::create_disabled_icon_filter(laf::is_laf_dark()));
        Some(Rc::new(ImageIcon::new(image)))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn color_icon(color: Color) -> Option<Rc<dyn Icon>> {
    let image = Image::paint(scale(16) as u32, scale(16) as u32, |g| {
        g.set_color(color);
        g.fill_rect(scale(1), scale(2), scale(14), scale(12));
    })?;
    Some(Rc::new(ImageIcon::new(image)))
}

//---- filter controller ----

/// Sliders for brightness and contrast of a gray filter.
pub struct FilterController {
    this: Component,
    brightness_slider: Component,
    brightness_value: Component,
    contrast_slider: Component,
    contrast_value: Component,
    reset_button: Component,
    defaults: Cell<(i32, i32)>,
}

impl FilterController {
    fn new() -> Rc<FilterController> {
        let this = Component::panel(MigLayout::new("insets 0,hidemode 3,gap 0 0", "[60,fill][fill][25,right]rel[fill]", "[center][center]"));
        let row = |y: i32, text: &str| {
            let (slider, value) = (Component::slider(HORIZONTAL, -100, 100, 50), Component::label("-000"));
            this.add_to(Component::label(text), &format!("cell 0 {y}"));
            this.add_to(slider, &format!("cell 1 {y}"));
            this.add_to(value, &format!("cell 2 {y}"));
            (slider, value)
        };
        let (brightness_slider, brightness_value) = row(0, "Brightness");
        let (contrast_slider, contrast_value) = row(1, "Contrast");
        let reset_button = Component::button("Reset");
        this.add_to(reset_button, "cell 3 0 1 2");
        Rc::new(FilterController { this, brightness_slider, brightness_value, contrast_slider, contrast_value, reset_button, defaults: Cell::default() })
    }
    /// Invokes a function if the filter was changed.
    fn connect(self: &Rc<Self>, changed: impl Fn(GrayFilter) + 'static) {
        let changed = Rc::new(changed);
        for slider in [self.brightness_slider, self.contrast_slider] {
            let (this, changed) = (self.clone(), changed.clone());
            slider.on_change(move |_| {
                let (brightness, contrast) = (this.brightness_slider.value(), this.contrast_slider.value());
                this.brightness_value.set_text(&brightness.to_string());
                this.contrast_value.set_text(&contrast.to_string());
                changed(GrayFilter::new(brightness, contrast, 100));
            });
        }
        let this = self.clone();
        self.reset_button.on_action(move |_| this.reset());
    }
    fn reset(&self) {
        let (brightness, contrast) = self.defaults.get();
        self.brightness_slider.set_value(brightness);
        self.contrast_slider.set_value(contrast);
    }
}

//---- filters ----

fn with_gray(rgb: u32, gray: i32) -> u32 {
    let gray = gray.clamp(0, 255) as u32;
    (rgb & 0xff000000) | (gray << 16) | (gray << 8) | gray
}

fn components(rgb: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((rgb >> shift) & 0xff) as f32)
}

/// Gray filter of Basic look and feel, which makes images brighter or darker by a percentage.
fn basic_filter(rgb: u32, brighter: bool, percent: i32) -> u32 {
    let [r, g, b] = components(rgb);
    let gray = ((0.30 * r + 0.59 * g + 0.11 * b) / 3.0) as i32;
    let gray = if brighter { 255 - (255 - gray) * (100 - percent) / 100 } else { gray * (100 - percent) / 100 };
    with_gray(rgb, gray)
}

/// Filter of Metal look and feel, which maps the luminance to a range of gray values.
fn metal_filter(rgb: u32, min: i32, max: i32) -> u32 {
    let [r, g, b] = components(rgb);
    let luminance = 0.2125 * r + 0.7154 * g + 0.0721 * b + 0.5;
    with_gray(rgb, (min as f32 + luminance * (max - min) as f32 / 255.0) as i32)
}

/// Filter of JGoodies Plastic look and feel, which makes the average of the color components brighter.
fn plastic_filter(rgb: u32) -> u32 {
    let average = components(rgb).iter().sum::<f32>() / 3.0 / 255.0;
    with_gray(rgb, ((0.35 + 0.65 * average) * 255.0) as i32)
}

/// Filter of NetBeans, which reduces the contrast to a quarter.
fn netbeans_filter(rgb: u32) -> u32 {
    (rgb & 0xff000000) | (0x888888 + ((rgb >> 2) & 0x3f3f3f))
}
