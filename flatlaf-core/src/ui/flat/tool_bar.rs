//! Tool bars (port of `FlatToolBarUI`).

use std::any::Any;
use std::cell::Cell;

use crate::defaults::ui_manager;
use crate::defaults::value::Value;
use crate::graphics::Graphics2D;
use crate::laf::input_maps;
use crate::swing::button::button_group;
use crate::swing::constants::HORIZONTAL;
use crate::swing::tool_bar;
use crate::ui::component::{Component, Kind};
use crate::ui::event::{Event, KeyEventKind};
use crate::ui::flat_ui_utils as fuu;
use crate::ui::styles::FlatToolBarUIStyle;
use crate::ui::styling::StyleFields;
use crate::ui::{focus, install_border, install_colors_and_font, install_opaque, with_ui, ComponentUI};
use crate::util::geom::Rectangle;
use crate::util::ui_scale::{scale, scale_f};

pub struct FlatToolBarUI {
    pub s: FlatToolBarUIStyle,
    /// Last focused component.
    focused: Cell<Option<Component>>,
    old_focusable_buttons: Cell<bool>,
}

impl FlatToolBarUI {
    #[allow(clippy::new_without_default)]
    pub fn new() -> FlatToolBarUI {
        let s = FlatToolBarUIStyle::new();
        let old = Cell::new(s.focusable_buttons.get());
        FlatToolBarUI { s, focused: Cell::new(None), old_focusable_buttons: old }
    }

    fn set_buttons_focusable(&self, c: Component, focusable: bool) {
        for b in c.children().into_iter().filter(|b| b.kind().is_button()) {
            b.set_focusable(focusable);
        }
    }

    /// Moves the focus to the next (or previous) component of the tool bar.
    fn navigate(&self, c: Component, forward: bool) {
        let v = c.children();
        let n = v.len();
        let Some(i) = focus::focus_owner().and_then(|f| v.iter().position(|x| *x == f || x.is_ancestor_of(f))) else { return };
        let next = (1..n).map(|d| v[if forward { (i + d) % n } else { (i + n - d) % n }]).find(|x| x.is_enabled() && x.is_visible() && x.is_focusable());
        if let Some(x) = next {
            x.request_focus();
        }
    }

    fn paint_button_group(&self, g: &mut Graphics2D, c: Component) {
        let Some(bg) = fuu::derive_color(self.s.hover_button_group_background.get().as_ref(), c.background()) else { return };
        // find hovered button that is in a button group
        let hovered = c.children().into_iter().filter(|b| b.kind().is_button() && b.prop_bool("rollover")).find_map(button_group);
        let Some(group) = hovered else { return };
        // get bounds of buttons in group
        let horizontal = c.prop_int("orientation") == HORIZONTAL;
        let mut rects: Vec<Rectangle> = group.buttons().into_iter().filter(|b| b.parent() == Some(c)).map(|b| b.bounds()).collect();
        rects.sort_by_key(|r| if horizontal { r.x } else { r.y });

        let old = fuu::set_rendering_hints(g);
        g.set_color(bg);
        // paint group backgrounds; the maximum separator width is 10
        let max_sep = scale(10);
        let arc = scale_f(self.s.hover_button_group_arc.get() as f32);
        let mut paint = |r: Rectangle| fuu::paint_component_background(g, r.x, r.y, r.width, r.height, 0.0, arc);
        let mut current: Option<Rectangle> = None;
        for r in rects {
            current = match current {
                None => Some(r),
                // connect to previous button if the gap is not too large
                Some(p) if if horizontal { p.x + p.width + max_sep >= r.x } else { p.y + p.height + max_sep >= r.y } => Some(p.union(&r)),
                Some(p) => {
                    paint(p);
                    Some(r)
                }
            };
        }
        if let Some(r) = current {
            paint(r);
        }
        fuu::reset_rendering_hints(g, old);
    }
}

/// Repaints the background of a button group if a button of the group is hovered.
pub(crate) fn repaint_button_group(b: Component) {
    let Some(c) = b.parent().filter(|p| p.kind() == Kind::ToolBar) else { return };
    let Some(group) = button_group(b) else { return };
    if !with_ui::<FlatToolBarUI, _>(c, |ui| ui.s.hover_button_group_background.is_some()).unwrap_or(false) {
        return;
    }
    let r = group.buttons().into_iter().filter(|b| b.parent() == Some(c)).map(|b| b.bounds()).reduce(|a, b| a.union(&b));
    if let Some(r) = r {
        c.repaint_rect(r);
    }
}

/// The tool bar of a button, if its buttons are only accessible with arrow keys
/// (`FlatToolBarFocusTraversalPolicy`).
pub(crate) fn traversal_tool_bar(b: Component) -> Option<Component> {
    let c = b.parent().filter(|p| p.kind() == Kind::ToolBar && b.kind().is_button())?;
    with_ui::<FlatToolBarUI, _>(c, |ui| ui.s.arrow_keys_only_navigation.get() && ui.s.focusable_buttons.get()).filter(|x| *x).map(|_| c)
}
/// The recently focused component of the tool bar that contains `next`, if entering the tool bar.
pub(crate) fn recent_component(next: Component, current: Component) -> Option<Component> {
    let c = traversal_tool_bar(next)?;
    if c.is_ancestor_of(current) {
        return None;
    }
    with_ui::<FlatToolBarUI, _>(c, |ui| ui.focused.get())?.filter(|f| f.is_alive() && f.parent() == Some(c) && f.is_enabled() && f.is_visible() && f.is_focusable())
}

impl ComponentUI for FlatToolBarUI {
    fn perform_named_action(&self, c: Component, action: &str) -> bool {
        match action {
            "navigateRight" | "navigateDown" => self.navigate(c, true),
            "navigateLeft" | "navigateUp" => self.navigate(c, false),
            _ => return false,
        }
        true
    }
    fn is_title_bar_caption_at(&self, _c: Component, _x: i32, _y: i32) -> Option<Option<bool>> {
        Some(None)
    }
    fn install_ui(&self, c: Component) {
        install_border(c, "ToolBar.");
        install_colors_and_font(c, "ToolBar.");
        install_opaque(c, true);
        c.install_prop("rollover", ui_manager::get_bool("ToolBar.isRollover"));
        // disable floatable (if not enabled by the application)
        c.install_prop("floatable", ui_manager::get_bool("ToolBar.floatable"));
        if !self.s.focusable_buttons.get() {
            self.set_buttons_focusable(c, false);
        }
    }
    fn uninstall_ui(&self, c: Component) {
        if !self.s.focusable_buttons.get() {
            self.set_buttons_focusable(c, true);
        }
    }
    fn component_added(&self, c: Component, child: Component) {
        tool_bar::update_separator(c, child, false);
        if !self.s.focusable_buttons.get() && child.kind().is_button() {
            child.set_focusable(false);
        }
    }
    fn component_removed(&self, _c: Component, child: Component) {
        if !self.s.focusable_buttons.get() && child.kind().is_button() {
            child.set_focusable(true);
        }
    }
    fn property_change(&self, c: Component, name: &str, _old: &Value, _new: &Value) {
        if name == "orientation" {
            tool_bar::orientation_changed(c);
        }
    }

    fn paint(&self, g: &mut Graphics2D, c: Component) {
        self.paint_button_group(g, c);
    }
    fn preferred_size(&self, _c: Component) -> Option<crate::util::geom::Dimension> {
        None
    }

    fn handle_event(&self, c: Component, e: &Event) -> bool {
        match e {
            Event::Mouse(m) => tool_bar::docking_mouse(c, m),
            Event::Key(k) if k.kind == KeyEventKind::Pressed => {
                let action = input_maps::lookup_action("ToolBar.ancestorInputMap", &k.key_stroke());
                action.is_some_and(|a| self.perform_named_action(c, &a))
            }
            _ => false,
        }
    }

    //---- styling ----

    fn style_type(&self, _c: Component) -> Option<String> {
        Some("ToolBar".into())
    }
    fn style_fields(&self) -> Vec<&dyn StyleFields> {
        vec![&self.s]
    }
    fn style_applied(&self, c: Component) {
        let focusable = self.s.focusable_buttons.get();
        if self.old_focusable_buttons.replace(focusable) != focusable {
            self.set_buttons_focusable(c, focusable);
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Remembers the focused component of tool bars.
pub(crate) fn focus_changed(c: Component) {
    if let Some(t) = c.parent().filter(|p| p.kind() == Kind::ToolBar) {
        with_ui::<FlatToolBarUI, _>(t, |ui| ui.focused.set(Some(c)));
    }
}
