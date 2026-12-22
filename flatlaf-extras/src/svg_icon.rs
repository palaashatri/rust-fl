//! SVG icon (port of `FlatSVGIcon`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use flatlaf::defaults::ui_manager;
use flatlaf::graphics::{Graphics2D, Image};
use flatlaf::icons::Icon;
use flatlaf::laf::icon_colors::FlatIconColors;
use flatlaf::util::gray_filter::GrayFilter;
use flatlaf::util::{logging, ui_scale};
use flatlaf::{Color, Component, Rectangle};

use crate::{resources, SvgDocument};

thread_local! {
    static CACHE: RefCell<HashMap<String, Option<Rc<SvgDocument>>>> = RefCell::default();
    static CACHE_ENABLED: Cell<bool> = const { Cell::new(true) };
    static LOGGING_ENABLED: Cell<bool> = const { Cell::new(true) };
    static GLOBAL_FILTER: Rc<ColorFilter> = Rc::new(ColorFilter::palette());
}

fn log(message: String) {
    if FlatSVGIcon::is_logging_enabled() {
        logging::config(&message);
    }
}

/// Loads a SVG resource; uses the cache.
pub(crate) fn load_svg(name: &str) -> Option<Rc<SvgDocument>> {
    if let Some(d) = CACHE.with(|c| c.borrow().get(name).cloned()) {
        return d;
    }
    let data = resources::get(name)?;
    let document = match SvgDocument::load(&data) {
        Ok(d) => Some(Rc::new(d)),
        Err(e) => {
            log(format!("FlatSVGIcon: failed to load '{name}': {e}"));
            None
        }
    };
    if CACHE_ENABLED.get() {
        CACHE.with(|c| c.borrow_mut().insert(name.to_string(), document.clone()));
    }
    document
}

/// An icon that loads and paints SVG.
///
/// If the icon is created from a resource name (see [`resources`]) and the current theme is
/// dark, then a dark variant of the icon is used if there is one: for `"copy.svg"`,
/// the dark variant is `"copy_dark.svg"`.
///
/// Colors of the default icon color palette ([`FlatIconColors`]) are replaced by the colors that
/// the current theme specifies. See [`ColorFilter`] for other ways to change colors.
#[derive(Clone)]
pub struct FlatSVGIcon {
    name: Option<String>,
    width: i32,
    height: i32,
    scale: f32,
    disabled: bool,
    color_filter: RefCell<Option<Rc<ColorFilter>>>,
    document: RefCell<Option<Rc<SvgDocument>>>,
    dark: Cell<bool>,
    load_failed: Cell<bool>,
}

impl fmt::Debug for FlatSVGIcon {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FlatSVGIcon({})", self.name.as_deref().unwrap_or("data"))
    }
}

impl FlatSVGIcon {
    /// Creates an icon from a SVG resource with the size specified in the SVG.
    pub fn new(name: &str) -> FlatSVGIcon {
        FlatSVGIcon::create(Some(name), -1, -1, 1.0, false)
    }
    /// Creates an icon from a SVG resource with the given size, which is scaled by the
    /// user scale factor.
    pub fn with_size(name: &str, width: i32, height: i32) -> FlatSVGIcon {
        FlatSVGIcon::create(Some(name), width, height, 1.0, false)
    }
    /// Creates an icon from a SVG resource; the size specified in the SVG is scaled by a factor.
    pub fn with_scale(name: &str, scale: f32) -> FlatSVGIcon {
        FlatSVGIcon::create(Some(name), -1, -1, scale, false)
    }
    /// Creates an icon from SVG data. There is no dark variant.
    pub fn from_data(data: &[u8]) -> Result<FlatSVGIcon, String> {
        let icon = FlatSVGIcon::create(None, -1, -1, 1.0, false);
        *icon.document.borrow_mut() = Some(Rc::new(SvgDocument::load(data)?));
        Ok(icon)
    }
    /// Creates an icon from a SVG file. There is no dark variant.
    pub fn from_file(path: impl AsRef<std::path::Path>) -> std::io::Result<FlatSVGIcon> {
        FlatSVGIcon::from_data(&std::fs::read(path)?).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    fn create(name: Option<&str>, width: i32, height: i32, scale: f32, disabled: bool) -> FlatSVGIcon {
        FlatSVGIcon {
            name: name.map(str::to_string),
            width,
            height,
            scale,
            disabled,
            color_filter: RefCell::default(),
            document: RefCell::default(),
            dark: Cell::new(false),
            load_failed: Cell::new(false),
        }
    }

    /// Resource name; `None` if created from data or a file.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    /// Custom icon width; `-1` if the width of the SVG is used.
    pub fn width(&self) -> i32 {
        self.width
    }
    /// Custom icon height; `-1` if the height of the SVG is used.
    pub fn height(&self) -> i32 {
        self.height
    }
    pub fn scale(&self) -> f32 {
        self.scale
    }
    /// Whether the icon is painted in "disabled" state.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Creates an icon with the given size from this icon.
    pub fn derive(&self, width: i32, height: i32) -> FlatSVGIcon {
        FlatSVGIcon { width, height, ..self.clone() }
    }
    /// Creates an icon with the given scaling from this icon.
    pub fn derive_scale(&self, scale: f32) -> FlatSVGIcon {
        FlatSVGIcon { scale, ..self.clone() }
    }
    /// Creates an icon from this icon that is painted grayed.
    pub fn derive_disabled(&self) -> FlatSVGIcon {
        FlatSVGIcon { disabled: true, ..self.clone() }
    }

    pub fn color_filter(&self) -> Option<Rc<ColorFilter>> {
        self.color_filter.borrow().clone()
    }
    /// Sets the filter that is used to change colors of this icon.
    ///
    /// Colors that this filter does not change are passed to the global filter
    /// ([`ColorFilter::global`]).
    pub fn set_color_filter(&self, filter: Option<Rc<ColorFilter>>) -> &FlatSVGIcon {
        *self.color_filter.borrow_mut() = filter;
        self
    }

    fn update(&self) {
        let Some(name) = &self.name else { return };
        if self.load_failed.get() {
            return;
        }
        let dark = flatlaf::laf::is_laf_dark();
        if self.dark.get() == dark && self.document.borrow().is_some() {
            return;
        }
        self.dark.set(dark);
        let dark_name = dark.then(|| dark_name(name)).filter(|n| resources::exists(n));
        let name = dark_name.as_deref().unwrap_or(name);
        if !resources::exists(name) {
            log(format!("FlatSVGIcon: resource '{name}' not found (use 'flatlaf_extras::resources::register()' to register resources)"));
            self.load_failed.set(true);
            *self.document.borrow_mut() = None;
            return;
        }
        let document = load_svg(name);
        self.load_failed.set(document.is_none());
        *self.document.borrow_mut() = document;
    }

    /// Whether the SVG was found and could be loaded.
    pub fn has_found(&self) -> bool {
        self.update();
        self.document.borrow().is_some()
    }

    fn scale_size(&self, size: i32) -> i32 {
        let s = ui_scale::scale(size);
        if self.scale != 1.0 {
            (s as f32 * self.scale + 0.5).floor() as i32
        } else {
            s
        }
    }
    fn size(&self, custom: i32, of: impl Fn(&SvgDocument) -> f32) -> i32 {
        if custom > 0 {
            return self.scale_size(custom);
        }
        self.update();
        self.scale_size(self.document.borrow().as_ref().map_or(16, |d| (of(d) + 0.5).floor() as i32))
    }

    /// Paints the icon to images with the size of the icon and twice the size
    /// (`FlatSVGIcon.getImage()`), e.g. for use with
    /// [`ScaledImageIcon`](flatlaf::icons::ScaledImageIcon).
    pub fn images(&self) -> Vec<Image> {
        let (w, h) = (self.icon_width(), self.icon_height());
        let paint = |factor: u32| {
            Image::paint(w as u32 * factor, h as u32 * factor, |g| {
                g.scale(factor as f32, factor as f32);
                self.paint_icon(None, g, 0, 0);
            })
        };
        [paint(1), paint(2)].into_iter().flatten().collect()
    }

    //---- global settings ----

    pub fn is_logging_enabled() -> bool {
        LOGGING_ENABLED.get()
    }
    /// Enables/disables logging of icons that can not be loaded.
    pub fn set_logging_enabled(enabled: bool) {
        LOGGING_ENABLED.set(enabled);
    }
    pub fn is_svg_document_cache_enabled() -> bool {
        CACHE_ENABLED.get()
    }
    /// Enables/disables sharing of SVG documents between icons that use the same resource.
    pub fn set_svg_document_cache_enabled(enabled: bool) {
        CACHE_ENABLED.set(enabled);
        if !enabled {
            FlatSVGIcon::clear_svg_document_cache();
        }
    }
    pub fn clear_svg_document_cache() {
        CACHE.with(|c| c.borrow_mut().clear());
    }
}

/// `"icon.svg"` --> `"icon_dark.svg"`
fn dark_name(name: &str) -> String {
    match name.rfind('.') {
        Some(i) if i > 0 => format!("{}_dark{}", &name[..i], &name[i..]),
        _ => format!("{name}_dark"),
    }
}

impl Icon for FlatSVGIcon {
    fn icon_width(&self) -> i32 {
        self.size(self.width, SvgDocument::width)
    }
    fn icon_height(&self) -> i32 {
        self.size(self.height, SvgDocument::height)
    }
    fn paint_icon(&self, c: Option<Component>, g: &mut Graphics2D, x: i32, y: i32) {
        self.update();
        let (w, h) = (self.icon_width(), self.icon_height());
        // check whether icon is outside of clipping area
        if g.clip_bounds().is_some_and(|b| !b.intersects(&Rectangle::new(x, y, w, h))) {
            return;
        }
        let Some(document) = self.document.borrow().clone() else {
            g.set_color(Color::rgb(255, 0, 0));
            return g.fill_rect(x, y, w, h);
        };
        let gray_filter = self.disabled.then(|| {
            let f = ui_manager::get("Component.grayFilter");
            f.as_object::<GrayFilter>().copied().unwrap_or_else(|| GrayFilter::create_disabled_icon_filter(self.dark.get()))
        });
        let custom = self.color_filter();
        let global = ColorFilter::global();
        let filter = |color: Color| {
            let filtered = custom.as_ref().map_or(color, |f| f.filter(c, color));
            let filtered = if filtered != color { filtered } else { global.filter(c, color) };
            match &gray_filter {
                Some(f) => Color::from_argb(f.filter_argb(filtered.argb())),
                None => filtered,
            }
        };
        // used for "currentColor"
        let foreground = match c {
            Some(c) => c.foreground(),
            None => ui_manager::get_color("Label.foreground"),
        };
        g.with_saved(|g| {
            g.translate_i(x, y);
            g.clip_rect_i(0, 0, w, h);
            let user = ui_scale::user_scale_factor();
            let factor = |size: i32, svg_size: f32| if size > 0 { size as f32 / svg_size } else { 1.0 };
            g.scale(
                user * self.scale * factor(self.width, document.width()),
                user * self.scale * factor(self.height, document.height()),
            );
            document.render(g, foreground.unwrap_or(Color::BLACK), &filter);
        });
    }
    fn is_ui_resource(&self) -> bool {
        false
    }
    fn disabled_icon(&self) -> Option<Rc<dyn Icon>> {
        Some(Rc::new(self.derive_disabled()))
    }
    fn clone_icon(&self) -> Option<Rc<dyn Icon>> {
        Some(Rc::new(self.clone()))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- class ColorFilter ----

/// Function that maps a color to another color.
pub type ColorMapper = Rc<dyn Fn(Color) -> Color>;
/// Function that maps a color to another color for the component that paints the icon.
pub type ComponentColorMapper = Rc<dyn Fn(Option<Component>, Color) -> Color>;

/// A color filter that can modify colors of a painted [`FlatSVGIcon`].
///
/// The filter can be a mapping of single colors, separately for light and dark themes, and/or
/// functions:
///
/// ```
/// use flatlaf_extras::ColorFilter;
/// use flatlaf::Color;
///
/// let filter = ColorFilter::new();
/// filter.add(Color::BLACK, Color::rgb(0, 0, 255));
/// assert_eq!(filter.filter(None, Color::BLACK), Color::rgb(0, 0, 255));
///
/// let brighter = ColorFilter::with_mapper(|c| c.brighter());
/// ```
#[derive(Default)]
pub struct ColorFilter {
    rgb_to_key: HashMap<u32, &'static str>,
    colors: RefCell<Option<HashMap<Color, Color>>>,
    dark_colors: RefCell<Option<HashMap<Color, Color>>>,
    mapper: RefCell<Option<ColorMapper>>,
    mapper_ex: RefCell<Option<ComponentColorMapper>>,
}

impl fmt::Debug for ColorFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ColorFilter({} colors)", self.light_color_map().len())
    }
}

impl ColorFilter {
    /// Filter that maps the default color palette to colors of the theme.
    fn palette() -> ColorFilter {
        ColorFilter { rgb_to_key: FlatIconColors::values().iter().map(|c| (c.rgb, c.key)).collect(), ..Default::default() }
    }
    /// The global filter that is applied to all icons.
    pub fn global() -> Rc<ColorFilter> {
        GLOBAL_FILTER.with(|f| f.clone())
    }

    /// Creates a filter that does not change any color.
    pub fn new() -> ColorFilter {
        ColorFilter::default()
    }
    /// Creates a filter that uses a function.
    pub fn with_mapper(f: impl Fn(Color) -> Color + 'static) -> ColorFilter {
        let filter = ColorFilter::new();
        filter.set_mapper(Some(Rc::new(f)));
        filter
    }
    /// Creates a filter that uses a function, which also gets the component that paints the icon.
    pub fn with_component_mapper(f: impl Fn(Option<Component>, Color) -> Color + 'static) -> ColorFilter {
        let filter = ColorFilter::new();
        filter.set_component_mapper(Some(Rc::new(f)));
        filter
    }

    pub fn mapper(&self) -> Option<ColorMapper> {
        self.mapper.borrow().clone()
    }
    pub fn set_mapper(&self, f: Option<ColorMapper>) {
        *self.mapper.borrow_mut() = f;
    }
    pub fn component_mapper(&self) -> Option<ComponentColorMapper> {
        self.mapper_ex.borrow().clone()
    }
    pub fn set_component_mapper(&self, f: Option<ComponentColorMapper>) {
        *self.mapper_ex.borrow_mut() = f;
    }

    /// Color mappings used in light themes.
    pub fn light_color_map(&self) -> HashMap<Color, Color> {
        self.colors.borrow().clone().unwrap_or_default()
    }
    /// Color mappings used in dark themes.
    pub fn dark_color_map(&self) -> HashMap<Color, Color> {
        self.dark_colors.borrow().clone().unwrap_or_else(|| self.light_color_map())
    }

    /// Adds color mappings that are used in light and dark themes.
    pub fn add_all(&self, colors: impl IntoIterator<Item = (Color, Color)>) -> &ColorFilter {
        for (from, to) in colors {
            self.add(from, to);
        }
        self
    }
    /// Adds a color mapping that is used in light and dark themes.
    pub fn add(&self, from: Color, to: Color) -> &ColorFilter {
        self.colors.borrow_mut().get_or_insert_with(HashMap::new).insert(from, to);
        if let Some(d) = self.dark_colors.borrow_mut().as_mut() {
            d.insert(from, to);
        }
        self
    }
    /// Adds a color mapping that is different in light and dark themes.
    pub fn add_light_dark(&self, from: Color, to_light: Option<Color>, to_dark: Option<Color>) -> &ColorFilter {
        let mut light = self.colors.borrow_mut();
        let light = light.get_or_insert_with(HashMap::new);
        let mut dark = self.dark_colors.borrow_mut();
        let dark = dark.get_or_insert_with(|| light.clone());
        if let Some(c) = to_light {
            light.insert(from, c);
        }
        if let Some(c) = to_dark {
            dark.insert(from, c);
        }
        self
    }
    /// Removes a color mapping.
    pub fn remove(&self, from: Color) -> &ColorFilter {
        for m in [&self.colors, &self.dark_colors] {
            if let Some(m) = m.borrow_mut().as_mut() {
                m.remove(&from);
            }
        }
        self
    }
    /// Removes all color mappings.
    pub fn remove_all(&self) -> &ColorFilter {
        *self.colors.borrow_mut() = None;
        *self.dark_colors.borrow_mut() = None;
        self
    }

    /// Returns the color that is used for `color`. `c` is the component that paints the icon.
    pub fn filter(&self, c: Option<Component>, color: Color) -> Color {
        let mut color = self.apply_mappings(color);
        if let Some(f) = self.mapper() {
            color = f(color);
        }
        if let Some(f) = self.component_mapper() {
            color = f(c, color);
        }
        color
    }
    fn apply_mappings(&self, color: Color) -> Color {
        let dark = self.dark_colors.borrow();
        let map = match dark.as_ref() {
            Some(d) if flatlaf::laf::is_laf_dark() => d.get(&color).copied(),
            _ => self.colors.borrow().as_ref().and_then(|m| m.get(&color).copied()),
        };
        if let Some(c) = map {
            return c;
        }
        // RGB is mapped to a key in UI defaults, which contains the real color;
        // IntelliJ themes define such theme specific icon colors
        let theme = self.rgb_to_key.get(&(color.rgb_u32() & 0xffffff)).and_then(|key| ui_manager::get_color(key));
        theme.map_or(color, |t| t.with_alpha(color.alpha() as u8))
    }

    /// Creates a mapper function from a gray filter.
    pub fn gray_filter_mapper(filter: GrayFilter) -> ColorMapper {
        Rc::new(move |c| Color::from_argb(filter.filter_argb(c.argb())))
    }
}
