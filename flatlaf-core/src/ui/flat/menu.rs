//! Menus (port of `FlatMenuBarUI`, `FlatMenuUI`, `FlatMenuItemUI`,
//! `FlatCheckBoxMenuItemUI`, `FlatRadioButtonMenuItemUI`, `FlatMenuItemRenderer`
//! and `FlatPopupMenuUI`).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::arrow_button::ArrowStyle;
use crate::swing::html::HtmlView;
use crate::defaults::ui_manager;
use crate::defaults::value::{UIColor, Value};
use crate::graphics::{FontMetrics, Graphics2D};
use crate::icons::Icon;
use crate::laf;
use crate::laf::input_maps::KeyStroke;
use crate::style_fields;
use crate::swing::button::{self, LabelLayout, LabelSpec, LabeledProps};
use crate::swing::layout::{BoxLayout, GridLayout};
use crate::swing::{menu, window};
use crate::ui::component::{Component, Kind};
use crate::ui::event::Event;
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::{FlatMenuBarUIStyle, FlatMenuItemRendererStyle, FlatPopupMenuUIStyle};
use crate::ui::styling::{self, StyleFields, StyleResult};
use crate::ui::{install_border, install_colors_and_font, install_opaque, with_ui, ComponentUI, LayoutManager};
use crate::util::color::Color;
use crate::util::font::Font;
use crate::util::geom::{Dimension, Insets, Rectangle};
use crate::util::system_info;
use crate::util::ui_scale::{scale, scale_f, scale_insets};

//---- FlatMenuBarUI ----

/// Delegate for menu bars.
pub struct FlatMenuBarUI {
    pub s: FlatMenuBarUIStyle,
}

impl FlatMenuBarUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatMenuBarUI {
        FlatMenuBarUI { s: FlatMenuBarUIStyle::new() }
    }
    fn background(&self, c: Component) -> Option<Color> {
        // paint background if opaque or if having custom background color
        let bg = c.background();
        if c.is_opaque() {
            return bg;
        }
        if !c.background_prop().ui_resource {
            return None;
        }
        // paint background if menu bar is not the "main" menu bar
        let Some(rp) = window::root_pane(c).filter(|rp| window::is_window_root_pane(*rp) && window::menu_bar(*rp) == Some(c)) else { return bg };
        // use parent background for unified title pane
        let bg = if use_unified_background(c) { fuu::parent_background(c) } else { bg };
        // paint background in full screen mode
        if window::is_full_screen(rp) {
            return bg;
        }
        // do not paint background if menu bar is embedded in title pane
        if window::is_menu_bar_embedded(rp) {
            None
        } else {
            bg
        }
    }
}

/// `FlatMenuBarUI.useUnifiedBackground()`: whether the menu bar uses the
/// background color of the title pane.
pub fn use_unified_background(c: Component) -> bool {
    ui_manager::get_bool("TitlePane.unifiedBackground")
        && window::root_pane(c).is_some_and(|rp| window::is_window_root_pane(rp) && window::menu_bar(rp) == Some(c) && window::has_window_decorations(rp))
}

impl ComponentUI for FlatMenuBarUI {
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        action == "takeFocus" && menu::take_focus(c)
    }
    fn install_ui(&self, c: Component) {
        install_opaque(c, false);
        install_colors_and_font(c, "MenuBar.");
        install_border(c, "MenuBar.");
        if c.layout().is_none() {
            c.set_layout(Some(Rc::new(FlatMenuBarLayout(BoxLayout { vertical: false }))));
        }
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        if let Some(bg) = self.background(c) {
            g.set_color(bg);
            g.fill_rect(0, 0, c.width(), c.height());
        }
        self.paint(g, c);
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("MenuBar".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        styling::apply_to_fields_or_border(&self.style_fields(), c, key, value)
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut v = styling::infos_chain(&self.style_fields());
        styling::add_border_infos(&mut v, c);
        v
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        styling::value_chain(&self.style_fields(), key).or_else(|| c.border().and_then(|b| b.styleable_value(key)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Layout of menu bars (port of `FlatMenuBarUI.FlatMenuBarLayout`).
struct FlatMenuBarLayout(BoxLayout);

impl LayoutManager for FlatMenuBarLayout {
    fn preferred_layout_size(&self, p: Component) -> Dimension {
        self.0.preferred_layout_size(p)
    }
    fn minimum_layout_size(&self, p: Component) -> Dimension {
        self.0.minimum_layout_size(p)
    }
    fn maximum_layout_size(&self, p: Component) -> Dimension {
        self.0.maximum_layout_size(p)
    }
    fn layout_container(&self, p: Component) {
        self.0.layout_container(p);
        // The only purpose of the code below is to make sure that a horizontal glue,
        // which can be used to move window and displays the window title in embedded menu bar,
        // is always visible within the menu bar bounds and has a minimum width.
        let Some(min_title_width) = window::embedded_menu_bar_min_title_width(p) else { return };
        let children = p.children();
        let Some(gi) = children.iter().rposition(|c| window::is_horizontal_glue(*c)) else { return };
        let glue = children[gi];
        let gb = glue.bounds();
        if gb.width >= min_title_width {
            return;
        }
        let i = p.insets();
        let mut offset = min_title_width - gb.width;
        if p.is_left_to_right() {
            // move glue to left if necessary
            let mut gx = gb.x;
            let min_x = p.width() - i.right - min_title_width;
            if min_x < gx {
                offset -= gx - min_x;
                gx = min_x;
                // shrink components in front of glue
                for c in children[..gi].iter().rev() {
                    let b = c.bounds();
                    if b.x > min_x {
                        c.set_bounds_xywh(min_x, b.y, 0, b.height);
                    } else {
                        c.set_size(min_x - b.x, b.height);
                        break;
                    }
                }
            }
            glue.set_bounds_xywh(gx, gb.y, min_title_width, gb.height);
            // move components after glue
            for c in &children[gi + 1..] {
                c.set_location(c.x() + offset, c.y());
            }
        } else {
            let mut gx = gb.x - offset;
            let min_x = i.left;
            if min_x > gx {
                offset -= gx - min_x;
                gx = min_x;
                let x = gx + min_title_width;
                for c in children[..gi].iter().rev() {
                    let b = c.bounds();
                    if b.x + b.width < x {
                        c.set_bounds_xywh(x, b.y, 0, b.height);
                    } else {
                        c.set_bounds_xywh(x, b.y, b.width - (x - b.x), b.height);
                        break;
                    }
                }
            }
            glue.set_bounds_xywh(gx, gb.y, min_title_width, gb.height);
            for c in &children[gi + 1..] {
                c.set_location(c.x() - offset, c.y());
            }
        }
    }
}

//---- FlatMenuItemUI ----

style_fields! {
    /// Styleable fields of `BasicMenuItemUI`.
    pub struct BasicMenuItemStyle(prefix: &str) {
        "selectionBackground" selection_background: Option<UIColor> = ui_manager::get_ui_color(&format!("{prefix}.selectionBackground")),
        "selectionForeground" selection_foreground: Option<UIColor> = ui_manager::get_ui_color(&format!("{prefix}.selectionForeground")),
        "disabledForeground" disabled_foreground: Option<UIColor> = ui_manager::get_ui_color(&format!("{prefix}.disabledForeground")),
        "acceleratorForeground" accelerator_foreground: Option<UIColor> = ui_manager::get_ui_color(&format!("{prefix}.acceleratorForeground")),
        "acceleratorSelectionForeground" accelerator_selection_foreground: Option<UIColor> = ui_manager::get_ui_color(&format!("{prefix}.acceleratorSelectionForeground")),
    }
}

/// Defaults of the menu bar used by top level menus (`FlatMenuUI.FlatMenuRenderer`).
struct MenuBarDefaults {
    selection_insets: Option<Insets>,
    selection_embedded_insets: Option<Insets>,
    selection_arc: i32,
    hover_background: Option<UIColor>,
    selection_background: Option<UIColor>,
    selection_foreground: Option<UIColor>,
    underline_selection_background: Option<UIColor>,
    underline_selection_color: Option<UIColor>,
    underline_selection_height: i32,
}

type SharedIcon = (RefCell<Option<Rc<dyn Icon>>>, Cell<bool>);

/// Delegate for menu items and menus.
pub struct FlatMenuItemUI {
    prefix: &'static str,
    pub base: BasicMenuItemStyle,
    pub r: FlatMenuItemRendererStyle,
    check_icon: SharedIcon,
    arrow_icon: SharedIcon,
    accelerator_delimiter: String,
    menu_bar: MenuBarDefaults,
}

fn center_offset(a: i32, b: i32) -> i32 {
    a / 2 - b / 2
}

fn is_armed_or_selected(c: Component) -> bool {
    c.is_armed() || (c.kind() == Kind::Menu && c.is_selected())
}

/// Whether a menu is in a menu bar that uses a `GridLayout` with multiple rows.
fn is_in_vertical_menu_bar(c: Component) -> bool {
    c.is_top_level_menu()
        && c.parent().and_then(|p| p.layout()).is_some_and(|l| {
            let l: &dyn Any = &*l;
            l.downcast_ref::<GridLayout>().is_some_and(|g| g.rows != 1)
        })
}

fn is_underline_selection() -> bool {
    ui_manager::get_string("MenuItem.selectionType").as_deref() == Some("underline")
}

#[derive(Default)]
struct Rects {
    label: LabelLayout,
    accel: Rectangle,
    arrow: Rectangle,
}

impl FlatMenuItemUI {
    pub fn new(prefix: &'static str) -> FlatMenuItemUI {
        let icon = |n: &str| (RefCell::new(ui_manager::get_icon(&format!("{prefix}.{n}"))), Cell::new(true));
        let r = FlatMenuItemRendererStyle::new();
        r.accelerator_font.set(ui_manager::get_font("MenuItem.acceleratorFont"));
        if r.minimum_icon_size.get().is_none() {
            r.minimum_icon_size.set(Some(Dimension::new(16, 16)));
        }
        let color = |n: &str| ui_manager::get_ui_color(&format!("MenuBar.{n}"));
        FlatMenuItemUI {
            prefix,
            base: BasicMenuItemStyle::new(prefix),
            r,
            check_icon: icon("checkIcon"),
            arrow_icon: icon("arrowIcon"),
            accelerator_delimiter: ui_manager::get_string("MenuItem.acceleratorDelimiter").unwrap_or_else(|| "+".into()),
            menu_bar: MenuBarDefaults {
                selection_insets: ui_manager::get_insets("MenuBar.selectionInsets"),
                selection_embedded_insets: ui_manager::get_insets("MenuBar.selectionEmbeddedInsets"),
                selection_arc: ui_manager::get_int("MenuBar.selectionArc"),
                hover_background: color("hoverBackground"),
                selection_background: color("selectionBackground"),
                selection_foreground: color("selectionForeground"),
                underline_selection_background: color("underlineSelectionBackground"),
                underline_selection_color: color("underlineSelectionColor"),
                underline_selection_height: ui_manager::get_int_or("MenuBar.underlineSelectionHeight", -1),
            },
        }
    }

    fn check(&self) -> Option<Rc<dyn Icon>> {
        self.check_icon.0.borrow().clone()
    }
    fn arrow(&self, c: Component) -> Option<Rc<dyn Icon>> {
        if c.is_top_level_menu() && !is_in_vertical_menu_bar(c) {
            return None;
        }
        self.arrow_icon.0.borrow().clone()
    }
    fn menu_bar_style<T>(&self, c: Component, f: impl FnOnce(&FlatMenuBarUIStyle) -> Option<T>) -> Option<T> {
        with_ui::<FlatMenuBarUI, _>(c.parent()?, |ui| f(&ui.s)).flatten()
    }

    //---- layout ----

    fn font(&self, c: Component) -> Font {
        // top level menus use font of menu bar if font is not set explicitly
        if c.is_top_level_menu() && !c.is_font_set() {
            if let Some(f) = c.parent().and_then(|p| p.font()) {
                return f;
            }
        }
        c.font_or_default()
    }
    fn accelerator_metrics(&self, c: Component) -> FontMetrics {
        FontMetrics::new(&self.r.accelerator_font.get().unwrap_or_else(|| c.font_or_default()))
    }
    fn max_icons_width(&self, c: Component) -> i32 {
        if !self.r.vertically_align_text.get() {
            return 0;
        }
        let Some(p) = c.parent() else { return 0 };
        p.children().into_iter().filter(|c| c.kind().is_menu_item()).filter_map(|c| c.icon()).map(|i| i.icon_width()).max().unwrap_or(0)
    }
    fn icon_size(&self, c: Component) -> Option<Dimension> {
        let icon = c.icon();
        if c.is_top_level_menu() && icon.is_none() {
            return None;
        }
        let icon = icon.or_else(|| self.check());
        let min = self.r.minimum_icon_size.get().unwrap_or_default();
        let (w, h) = icon.map(|i| (i.icon_width(), i.icon_height())).unwrap_or_default();
        Some(Dimension::new(w.max(self.max_icons_width(c)).max(scale(min.width)), h.max(scale(min.height))))
    }
    fn layout_label(&self, c: Component, view: Rectangle) -> LabelLayout {
        let Some(p) = c.props::<LabeledProps>() else { return LabelLayout::default() };
        button::layout_compound_label(
            &FontMetrics::new(&self.font(c)),
            &LabelSpec {
                ltr: c.is_left_to_right(),
                text: p.text.get().as_deref(),
                icon_size: self.icon_size(c),
                vertical_alignment: p.vertical_alignment.get(),
                horizontal_alignment: p.horizontal_alignment.get(),
                vertical_text_position: p.vertical_text_position.get(),
                horizontal_text_position: p.horizontal_text_position.get(),
                icon_text_gap: scale(p.icon_text_gap.get()),
            },
            view,
        )
    }
    fn accelerator_gap(&self, c: Component) -> i32 {
        scale(if c.is_top_level_menu() { c.prop_int("iconTextGap") } else { self.r.text_accelerator_gap.get() })
    }

    fn preferred_item_size(&self, c: Component) -> Dimension {
        let max = i16::MAX as i32;
        let l = self.layout_label(c, Rectangle::new(0, 0, max, max));
        let r = l.icon_rect.union(&l.text_rect);
        let (mut w, mut h) = (r.width, r.height);
        let accel = self.accelerator_text(c);
        if let Some(t) = &accel {
            let fm = self.accelerator_metrics(c);
            w += self.accelerator_gap(c) + fm.string_width(t);
            h = h.max(fm.height());
        }
        if let Some(a) = self.arrow(c) {
            if accel.is_none() {
                w += scale(self.r.text_no_accelerator_gap.get());
            }
            w += scale(self.r.accelerator_arrow_gap.get()) + a.icon_width();
            h = h.max(a.icon_height());
        }
        let i = c.insets();
        w += i.left + i.right;
        h += i.top + i.bottom;
        // minimum width
        if !c.is_top_level_menu() {
            w = w.max(scale(fuu::minimum_width(c, self.r.minimum_width.get())));
        }
        Dimension::new(w, h)
    }

    fn layout_item(&self, c: Component, view: Rectangle) -> Rects {
        let mut r = Rects::default();
        let top = c.is_top_level_menu();
        let arrow = self.arrow(c);
        if let Some(a) = &arrow {
            r.arrow.width = a.icon_width();
            r.arrow.height = a.icon_height();
        }
        r.arrow.y = view.y + center_offset(view.height, r.arrow.height);
        let accel = self.accelerator_text(c);
        if let Some(t) = &accel {
            let fm = self.accelerator_metrics(c);
            r.accel.width = fm.string_width(t);
            r.accel.height = fm.height();
            r.accel.y = view.y + center_offset(view.height, r.accel.height);
        }
        let gap = if top { 0 } else { scale(self.r.accelerator_arrow_gap.get()) };
        let ltr = c.is_left_to_right();
        if ltr {
            r.arrow.x = view.x + view.width - r.arrow.width;
            r.accel.x = r.arrow.x - gap - r.accel.width;
        } else {
            r.arrow.x = view.x;
            r.accel.x = r.arrow.x + gap + r.arrow.width;
        }
        // width of accelerator, arrow and gaps
        let mut aw = r.accel.width + r.arrow.width;
        if accel.is_some() {
            aw += self.accelerator_gap(c);
        }
        if arrow.is_some() {
            if accel.is_none() {
                aw += scale(self.r.text_no_accelerator_gap.get());
            }
            aw += scale(self.r.accelerator_arrow_gap.get());
        }
        let mut label = view;
        label.width -= aw;
        if !ltr {
            label.x += aw;
        }
        r.label = self.layout_label(c, label);
        r
    }

    //---- painting ----

    fn is_hover(&self, c: Component) -> bool {
        c.is_rollover() && !c.is_armed() && !c.is_selected() && c.is_enabled()
    }
    fn derive_background(&self, c: Component, bg: Option<UIColor>) -> Option<Color> {
        let base = if c.is_opaque() { c.background() } else { fuu::parent_background(c) };
        fuu::derive_color(bg.as_ref(), base)
    }

    fn paint_background(&self, g: &mut Graphics2D, c: Component) {
        if c.is_opaque() {
            if let Some(bg) = c.background() {
                g.set_color(bg);
                g.fill_rect(0, 0, c.width(), c.height());
            }
        }
        // paint hover background of top level menus
        if c.is_top_level_menu() && self.is_hover(c) {
            let bg = self.menu_bar_style(c, |s| s.hover_background.get()).or_else(|| self.menu_bar.hover_background.clone());
            if is_underline_selection() {
                if let Some(bg) = self.derive_background(c, bg) {
                    g.set_color(bg);
                    g.fill_rect(0, 0, c.width(), c.height());
                }
            } else {
                self.paint_selection(g, c, bg);
            }
        }
    }

    fn paint_selection(&self, g: &mut Graphics2D, c: Component, bg: Option<UIColor>) {
        let mut bg = bg;
        let mut insets = self.r.selection_insets.get();
        let mut arc = self.r.selection_arc.get();
        if c.is_top_level_menu() {
            if !self.is_hover(c) {
                bg = self.menu_bar_style(c, |s| s.selection_background.get()).or_else(|| self.menu_bar.selection_background.clone()).or(bg);
            }
            // get insets from menu bar
            let embedded = window::root_pane(c).is_some_and(|rp| window::is_window_root_pane(rp) && window::menu_bar(rp) == c.parent() && window::is_menu_bar_embedded(rp));
            insets = if embedded {
                self.menu_bar_style(c, |s| s.selection_embedded_insets.get()).or(self.menu_bar.selection_embedded_insets)
            } else {
                self.menu_bar_style(c, |s| s.selection_insets.get()).or(self.menu_bar.selection_insets)
            };
            arc = self.menu_bar_style(c, |s| Some(s.selection_arc.get()).filter(|a| *a != -1)).unwrap_or(self.menu_bar.selection_arc);
        }
        let Some(bg) = self.derive_background(c, bg) else { return };
        let arc = scale_f(arc as f32 / 2.0);
        g.set_color(bg);
        fuu::paint_selection(g, 0, 0, c.width(), c.height(), insets.map(scale_insets), arc, arc, arc, arc, 0);
    }

    fn paint_underline_selection(&self, g: &mut Graphics2D, c: Component) {
        let mut bg = self.r.underline_selection_background.get();
        let mut color = self.r.underline_selection_color.get();
        let mut height = self.r.underline_selection_height.get();
        if c.is_top_level_menu() {
            bg = self.menu_bar_style(c, |s| s.underline_selection_background.get()).or_else(|| self.menu_bar.underline_selection_background.clone()).or(bg);
            color = self.menu_bar_style(c, |s| s.underline_selection_color.get()).or_else(|| self.menu_bar.underline_selection_color.clone()).or(color);
            height = self
                .menu_bar_style(c, |s| Some(s.underline_selection_height.get()).filter(|h| *h != -1))
                .or(Some(self.menu_bar.underline_selection_height).filter(|h| *h != -1))
                .unwrap_or(height);
        }
        let (w, h) = (c.width(), c.height());
        if let Some(bg) = self.derive_background(c, bg) {
            g.set_color(bg);
            g.fill_rect(0, 0, w, h);
        }
        let uh = scale(height);
        if let Some(color) = color {
            g.set_color(color.color);
        }
        if c.is_top_level_menu() {
            g.fill_rect(0, h - uh, w, uh);
        } else if c.is_left_to_right() {
            g.fill_rect(0, 0, uh, h);
        } else {
            g.fill_rect(w - uh, 0, uh, h);
        }
    }

    fn icon_for_painting(&self, c: Component) -> (Option<Rc<dyn Icon>>, bool) {
        let icon = c.icon();
        if icon.is_none() {
            return (if c.is_top_level_menu() { None } else { self.check() }, true);
        }
        let Some(p) = c.props::<LabeledProps>() else { return (icon, false) };
        if !c.is_enabled() {
            return (p.disabled_icon.get().or_else(|| icon.and_then(|i| crate::icons::disabled_icon(c, i))), false);
        }
        if c.is_pressed() && c.is_armed() {
            if let Some(i) = p.pressed_icon.get() {
                return (Some(i), false);
            }
        }
        if is_armed_or_selected(c) {
            if let Some(i) = p.selected_icon.get() {
                return (Some(i), false);
            }
        }
        (icon, false)
    }

    fn paint_icon(&self, g: &mut Graphics2D, c: Component, r: Rectangle) {
        let (icon, is_check) = self.icon_for_painting(c);
        // if checkbox/radiobutton menu item is selected and also has a custom icon,
        // then use filled icon background to indicate selection (instead of using checkIcon)
        if c.is_selected() && self.check().is_some() && !is_check {
            let r = fuu::add_insets_rect(r, scale_insets(self.r.check_margins.get().unwrap_or_default()));
            let bg = if is_underline_selection() { self.r.underline_selection_check_background.get() } else { self.r.check_background.get() };
            if let Some(bg) = fuu::derive_color(bg.as_ref(), self.base.selection_background.color()) {
                g.set_color(bg);
                g.fill_rect(r.x, r.y, r.width, r.height);
            }
        }
        paint_icon(g, c, icon, r);
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_text(&self, g: &mut Graphics2D, c: Component, r: Rectangle, text: &str, mnemonic: i32, font: &Font, fg: Option<Color>, sel_fg: Option<Color>) {
        if text.is_empty() {
            return;
        }
        let fg = if !c.is_enabled() {
            self.base.disabled_foreground.color()
        } else if is_armed_or_selected(c) && !is_underline_selection() {
            sel_fg
        } else {
            fg
        };
        let Some(fg) = fg else { return };
        g.set_font(font);
        g.set_color(fg);
        let fm = FontMetrics::new(font);
        if HtmlView::paint_text(g, c, text, font, r) {
            return;
        }
        fuu::draw_string_underline_char_at(Some(c), g, text, mnemonic, r.x, r.y + fm.ascent());
    }

    /// Text shown for the accelerator.
    fn accelerator_text(&self, c: Component) -> Option<String> {
        let a = c.prop_str("accelerator")?;
        let ks = KeyStroke::parse(&a)?;
        let ltr = c.is_left_to_right();
        let mut s = String::new();
        let mac = system_info::is_macos();
        if ks.modifiers != 0 {
            if !mac {
                s.push_str(&modifiers_text(ks.modifiers));
                s.push_str(&self.accelerator_delimiter);
            } else if ltr {
                s.push_str(&macos_modifiers_text(ks.modifiers, ltr));
            }
        }
        match ks.typed {
            Some(ch) => s.push(ch),
            None => s.push_str(&key_text(&ks.key)),
        }
        if ks.modifiers != 0 && !ltr && mac {
            s.push_str(&macos_modifiers_text(ks.modifiers, ltr));
        }
        Some(s)
    }
}

fn paint_icon(g: &mut Graphics2D, c: Component, icon: Option<Rc<dyn Icon>>, r: Rectangle) {
    let Some(icon) = icon else { return };
    // center because the real icon may be smaller than dimension in iconRect
    let x = r.x + center_offset(r.width, icon.icon_width());
    let y = r.y + center_offset(r.height, icon.icon_height());
    icon.paint_icon(Some(c), g, x, y);
}

/// `InputEvent.getModifiersExText()`
pub fn modifiers_text(m: u32) -> String {
    let mut v = Vec::new();
    for (bit, name) in [(KeyStroke::META, "Meta"), (KeyStroke::CTRL, "Ctrl"), (KeyStroke::ALT, "Alt"), (KeyStroke::SHIFT, "Shift"), (KeyStroke::ALT_GRAPH, "Alt Graph")] {
        if m & bit != 0 {
            v.push(name);
        }
    }
    v.join("+")
}

fn macos_modifiers_text(m: u32, ltr: bool) -> String {
    let mut s = String::new();
    if m & KeyStroke::CTRL != 0 {
        s.push('\u{2303}');
    }
    if m & (KeyStroke::ALT | KeyStroke::ALT_GRAPH) != 0 {
        s.push('\u{2325}');
    }
    if m & KeyStroke::SHIFT != 0 {
        s.push('\u{21E7}');
    }
    if m & KeyStroke::META != 0 {
        s.push('\u{2318}');
    }
    if ltr {
        s
    } else {
        s.chars().rev().collect()
    }
}

/// `KeyEvent.getKeyText()`
pub fn key_text(key: &str) -> String {
    if system_info::is_macos() {
        let s = match key {
            "ENTER" => "\u{23CE}",
            "BACK_SPACE" => "\u{232B}",
            "DELETE" => "\u{2326}",
            "ESCAPE" => "\u{238B}",
            "TAB" => "\u{21E5}",
            "SPACE" => "\u{2423}",
            "LEFT" => "\u{2190}",
            "UP" => "\u{2191}",
            "RIGHT" => "\u{2192}",
            "DOWN" => "\u{2193}",
            "PAGE_UP" => "\u{21DE}",
            "PAGE_DOWN" => "\u{21DF}",
            "HOME" => "\u{2196}",
            "END" => "\u{2198}",
            _ => "",
        };
        if !s.is_empty() {
            return s.into();
        }
    }
    let s = match key {
        "ESCAPE" => "Escape",
        "BACK_SPACE" => "Backspace",
        "PAGE_UP" => "Page Up",
        "PAGE_DOWN" => "Page Down",
        "PRINTSCREEN" => "Print Screen",
        "CAPS_LOCK" => "Caps Lock",
        "NUM_LOCK" => "Num Lock",
        "SCROLL_LOCK" => "Scroll Lock",
        "OPEN_BRACKET" => "Open Bracket",
        "CLOSE_BRACKET" => "Close Bracket",
        "BACK_SLASH" => "Back Slash",
        "BACK_QUOTE" => "Back Quote",
        "MULTIPLY" => "NumPad *",
        "ADD" => "NumPad +",
        "SUBTRACT" => "NumPad -",
        "DECIMAL" => "NumPad .",
        "DIVIDE" => "NumPad /",
        "PLUS" => "Plus",
        "CONTROL" => "Ctrl",
        _ => {
            if let Some(n) = key.strip_prefix("NUMPAD") {
                return format!("NumPad-{n}");
            }
            let is_f_key = key.len() > 1 && key.starts_with('F') && key[1..].chars().all(|c| c.is_ascii_digit());
            if key.chars().count() <= 1 || is_f_key {
                return key.into();
            }
            // e.g. ENTER -> Enter
            let mut c = key.chars();
            return c.next().into_iter().collect::<String>() + &c.as_str().to_lowercase().replace('_', " ");
        }
    };
    s.into()
}

impl ComponentUI for FlatMenuItemUI {
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        menu::perform_action(c, action)
    }
    fn install_ui(&self, c: Component) {
        let prefix = format!("{}.", self.prefix);
        install_colors_and_font(c, &prefix);
        install_border(c, &prefix);
        install_opaque(c, ui_manager::get(&format!("{prefix}opaque")).as_bool().unwrap_or(true));
        c.install_prop("margin", ui_manager::get_insets(&format!("{prefix}margin")));
        c.install_prop("borderPainted", ui_manager::get_bool(&format!("{prefix}borderPainted")));
        c.install_prop("iconTextGap", ui_manager::get_int_or("MenuItem.iconTextGap", 4));
        c.install_prop("rolloverEnabled", true);
    }
    fn update(&self, g: &mut Graphics2D, c: Component) {
        // background is painted in paint()
        self.paint(g, c);
    }
    fn paint(&self, g: &mut Graphics2D, c: Component) {
        let view = c.local_bounds().inset(c.insets());
        let r = self.layout_item(c, view);
        let top = c.is_top_level_menu();
        let underline = is_underline_selection();
        self.paint_background(g, c);
        if is_armed_or_selected(c) {
            if underline {
                self.paint_underline_selection(g, c);
            } else {
                self.paint_selection(g, c, self.base.selection_background.get());
            }
        }
        self.paint_icon(g, c, r.label.icon_rect);
        // text
        let mnemonic = if laf::is_show_mnemonics() { c.prop_int("displayedMnemonicIndex") } else { -1 };
        let fg = if top { c.parent().and_then(|p| p.foreground()) } else { c.foreground() };
        let sel = self.base.selection_foreground.get();
        let sel = if top && !underline {
            self.menu_bar_style(c, |s| s.selection_foreground.get()).or_else(|| self.menu_bar.selection_foreground.clone()).or(sel)
        } else {
            sel
        };
        self.paint_text(g, c, r.label.text_rect, &c.text(), mnemonic, &self.font(c), fg, sel.map(|c| c.color));
        // accelerator
        if let Some(t) = self.accelerator_text(c) {
            let f = self.r.accelerator_font.get().unwrap_or_else(|| c.font_or_default());
            self.paint_text(g, c, r.accel, &t, -1, &f, self.base.accelerator_foreground.color(), self.base.accelerator_selection_foreground.color());
        }
        // arrow
        paint_icon(g, c, self.arrow(c), r.arrow);
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        Some(self.preferred_item_size(c))
    }
    fn minimum_size(&self, c: Component) -> Option<Dimension> {
        // avoid that top level menus (in menu bar) are made smaller if horizontal space is rare
        if c.is_top_level_menu() {
            Some(c.preferred_size())
        } else {
            None
        }
    }
    fn maximum_size(&self, c: Component) -> Option<Dimension> {
        if c.is_top_level_menu() {
            Some(Dimension::new(c.preferred_size().width, i16::MAX as i32))
        } else {
            None
        }
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Mouse(m) => menu::handle_mouse_event(c, m),
            Event::Wheel(w) => menu::handle_wheel(c, w),
            _ => false,
        }
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some(self.prefix.into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.r, &self.base]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        let icons = [&self.check_icon, &self.arrow_icon];
        if let Some(k) = key.strip_prefix("icon.") {
            for i in icons {
                let r = styling::apply_to_icon(&i.0, &i.1, key, k, value);
                if r.is_ok() {
                    return r;
                }
            }
            return styling::unknown(key);
        }
        if key == "selectionForeground" {
            for i in icons {
                let _ = styling::apply_to_icon(&i.0, &i.1, key, key, value);
            }
        }
        styling::apply_to_fields_or_component(&self.style_fields(), c, key, value)
    }
    fn styleable_infos(&self, _c: Component) -> Vec<(String, &'static str)> {
        let mut v = styling::infos_chain(&self.style_fields());
        for i in [&self.check_icon, &self.arrow_icon] {
            if let Some(i) = i.0.borrow().as_ref().filter(|i| i.is_styleable()) {
                let mut infos = i.styleable_infos();
                infos.retain(|(k, _)| k != "selectionForeground");
                styling::put_all_prefix_key(&mut v, "icon.", infos);
            }
        }
        v
    }
    fn styleable_value(&self, _c: Component, key: &str) -> Option<Value> {
        if let Some(k) = key.strip_prefix("icon.") {
            return [&self.check_icon, &self.arrow_icon].iter().find_map(|i| i.0.borrow().as_ref().filter(|i| i.is_styleable()).and_then(|i| i.styleable_value(k)));
        }
        styling::value_chain(&self.style_fields(), key)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

//---- FlatPopupMenuUI ----

/// Delegate for popup menus.
pub struct FlatPopupMenuUI {
    pub s: FlatPopupMenuUIStyle,
}

impl FlatPopupMenuUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatPopupMenuUI {
        FlatPopupMenuUI { s: FlatPopupMenuUIStyle::new() }
    }
}

/// Style of the arrow buttons used to scroll popup menus.
pub(crate) fn scroll_arrow_style(menu: Component) -> ArrowStyle {
    with_ui::<FlatPopupMenuUI, _>(menu, |ui| ArrowStyle {
        arrow_type: ui.s.arrow_type.get(),
        foreground: ui.s.scroll_arrow_color.get(),
        hover_background: ui.s.hover_scroll_arrow_background.get(),
        ..Default::default()
    })
    .unwrap_or_default()
}

impl ComponentUI for FlatPopupMenuUI {
    fn install_ui(&self, c: Component) {
        install_opaque(c, true);
        install_colors_and_font(c, "PopupMenu.");
        install_border(c, "PopupMenu.");
        if c.layout().is_none() {
            c.set_layout(Some(BoxLayout::vertical()));
        }
    }
    fn preferred_size(&self, c: Component) -> Option<Dimension> {
        (c.child_count() == 0).then(Dimension::default)
    }
    fn minimum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn maximum_size(&self, _c: Component) -> Option<Dimension> {
        None
    }
    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Wheel(w) => menu::handle_wheel(c, w),
            Event::Mouse(_) => true,
            _ => false,
        }
    }
    fn style_type(&self, _c: Component) -> Option<String> {
        Some("PopupMenu".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn apply_style_property(&self, c: Component, key: &str, value: &Value) -> StyleResult {
        styling::apply_to_fields_or_border(&self.style_fields(), c, key, value)
    }
    fn styleable_infos(&self, c: Component) -> Vec<(String, &'static str)> {
        let mut v = styling::infos_chain(&self.style_fields());
        styling::add_border_infos(&mut v, c);
        v
    }
    fn styleable_value(&self, c: Component, key: &str) -> Option<Value> {
        styling::value_chain(&self.style_fields(), key).or_else(|| c.border().and_then(|b| b.styleable_value(key)))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
