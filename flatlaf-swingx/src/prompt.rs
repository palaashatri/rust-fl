//! Text components that show a prompt while they are empty, and components inside of text
//! fields (`org.jdesktop.swingx.prompt`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::graphics::Graphics2D;
use flatlaf::laf::client_properties::{TEXT_FIELD_LEADING_COMPONENT, TEXT_FIELD_TRAILING_COMPONENT};
use flatlaf::swing::constants::{CENTER, LEADING, RIGHT, TRAILING};
use flatlaf::swing::text::Formatter;
use flatlaf::ui::border::FlatEmptyBorder;
use flatlaf::ui::component::Prop;
use flatlaf::ui::flat::text::editor_rect;
use flatlaf::ui::flat_ui_utils::clip_string_if_necessary;
use flatlaf::ui::Kind;
use flatlaf::util::font::Font;
use flatlaf::util::ui_scale::scale;
use flatlaf::{ui_manager, Color, Component, Dimension, Insets, Value};

use crate::layout::HorizontalLayout;
use crate::painter::Painter;

//---- prompts ----

/// What happens with the prompt if an empty text component has the focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusBehavior {
    ShowPrompt,
    /// The prompt looks like a selected text.
    HighlightPrompt,
    #[default]
    HidePrompt,
}

/// Prompt of a text component (`PromptSupport`).
#[derive(Clone, Default)]
pub struct Prompt {
    pub text: String,
    /// `None` for the color of disabled texts.
    pub foreground: Option<Color>,
    /// Background of the text component while the prompt is shown.
    pub background: Option<Color>,
    pub background_painter: Option<Rc<dyn Painter>>,
    pub focus_behavior: FocusBehavior,
    /// Font styles; `None` for the font of the text component.
    pub bold: Option<bool>,
    pub italic: Option<bool>,
}

impl Prompt {
    pub fn new(text: &str) -> Prompt {
        Prompt { text: text.to_string(), ..Prompt::default() }
    }
}

const PROMPT_KEY: &str = "__flatlaf.swingx.prompt";

fn cell(c: Component) -> Option<Rc<RefCell<Prompt>>> {
    match c.client_property(PROMPT_KEY) {
        Value::Object(o) => o.downcast::<RefCell<Prompt>>().ok(),
        _ => None,
    }
}
/// The prompt of a text component, or an empty prompt.
pub fn prompt(c: Component) -> Prompt {
    cell(c).map(|p| p.borrow().clone()).unwrap_or_default()
}
/// Sets the prompt of a text field or text area.
pub fn set_prompt(c: Component, p: Prompt) {
    if let Some(old) = cell(c) {
        *old.borrow_mut() = p;
    } else {
        c.put_client_property(PROMPT_KEY, Value::Object(Rc::new(RefCell::new(p))));
        c.set_painter(paint);
    }
    c.repaint();
}
/// Changes some attributes of the prompt.
pub fn update_prompt(c: Component, f: impl FnOnce(&mut Prompt)) {
    let mut p = prompt(c);
    f(&mut p);
    set_prompt(c, p);
}

fn paint(g: &mut Graphics2D, c: Component) {
    let p = prompt(c);
    let focused = c.has_focus();
    if !c.text().is_empty() || (focused && p.focus_behavior == FocusBehavior::HidePrompt) {
        return c.paint_ui(g);
    }

    // paint component with another background (does not notify listeners)
    let old = p.background.map(|b| c.with_mut(|d| std::mem::replace(&mut d.background, prop(b))));
    c.paint_ui(g);
    if let Some(old) = old {
        c.with_mut(|d| d.background = old);
    }

    let r = editor_rect(c);
    if let Some(b) = &p.background_painter {
        g.with_saved(|g| {
            g.translate_i(r.x, r.y);
            g.clip_rect_i(0, 0, r.width, r.height);
            b.paint(g, Some(c), r.width, r.height);
        });
    }
    let mut font = c.font_or_default();
    if p.bold.is_some() || p.italic.is_some() {
        let style = if p.bold == Some(true) { Font::BOLD } else { 0 } | if p.italic == Some(true) { Font::ITALIC } else { 0 };
        font = font.derive_style(style);
    }
    let fm = flatlaf::graphics::FontMetrics::new(&font);
    let highlight = focused && p.focus_behavior == FocusBehavior::HighlightPrompt;
    let color = |key: &str| ui_manager::get_color(key);
    let lines: Vec<String> = if c.kind() == Kind::TextArea {
        let width = if c.prop_bool("lineWrap") { r.width } else { i32::MAX };
        wrap(&p.text, |s| fm.string_width(s) <= width)
    } else {
        vec![clip_string_if_necessary(&fm, &p.text, r.width)]
    };
    let mut y = if c.kind() == Kind::TextArea { r.y } else { r.y + (r.height - fm.height()) / 2 };
    let ltr = c.is_left_to_right();
    g.set_font(&font);
    for l in lines {
        let w = fm.string_width(&l);
        let x = match c.prop_int("horizontalAlignment") {
            CENTER => (r.width - w) / 2,
            RIGHT => r.width - w,
            LEADING if !ltr => r.width - w,
            TRAILING if ltr => r.width - w,
            _ if c.kind() == Kind::TextArea && !ltr => r.width - w,
            _ => 0,
        };
        if let Some(bg) = color("TextField.selectionBackground").filter(|_| highlight) {
            g.set_color(bg);
            g.fill_rect(r.x + x, y, w, fm.height());
        }
        let fg = if highlight { color("TextField.selectionForeground") } else { p.foreground.or_else(|| color("TextField.placeholderForeground")) };
        if let Some(fg) = fg {
            g.set_color(fg);
        }
        g.draw_string(&l, (r.x + x) as f32, (y + fm.ascent()) as f32);
        y += fm.height();
    }
}

fn prop(c: Color) -> Prop<Color> {
    let mut p: Prop<Color> = Prop::default();
    p.value = Some(c);
    p
}

fn wrap(text: &str, fits: impl Fn(&str) -> bool) -> Vec<String> {
    let mut lines = Vec::new();
    for l in text.split('\n') {
        let mut line = String::new();
        for w in l.split(' ') {
            let longer = if line.is_empty() { w.to_string() } else { format!("{line} {w}") };
            if line.is_empty() || fits(&longer) {
                line = longer;
            } else {
                lines.push(std::mem::replace(&mut line, w.to_string()));
            }
        }
        lines.push(line);
    }
    lines
}

//---- buddies ----

/// Side of a text field at which a buddy is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuddyPosition {
    Left,
    Right,
}

/// Components inside of a text field (`BuddySupport`).
#[derive(Default)]
struct Buddies {
    left: RefCell<Vec<Component>>,
    right: RefCell<Vec<Component>>,
    margin: Cell<Insets>,
}

const BUDDIES_KEY: &str = "__flatlaf.swingx.buddies";

fn buddies_of(c: Component) -> Rc<Buddies> {
    if let Value::Object(o) = c.client_property(BUDDIES_KEY) {
        if let Ok(b) = o.downcast::<Buddies>() {
            return b;
        }
    }
    let b = Rc::new(Buddies::default());
    c.put_client_property(BUDDIES_KEY, Value::Object(b.clone()));
    b
}
fn list(b: &Buddies, p: BuddyPosition) -> &RefCell<Vec<Component>> {
    match p {
        BuddyPosition::Left => &b.left,
        BuddyPosition::Right => &b.right,
    }
}

/// Components at the given side of a text field, from left to right.
pub fn buddies(field: Component, p: BuddyPosition) -> Vec<Component> {
    list(&buddies_of(field), p).borrow().clone()
}
/// Replaces the components at one side.
pub fn set_buddies(field: Component, p: BuddyPosition, components: Vec<Component>) {
    *list(&buddies_of(field), p).borrow_mut() = components;
    install(field, p);
}
/// Adds a component inside of the text field. Components at the left side are arranged from left
/// to right; those at the right side too.
pub fn add_buddy(field: Component, p: BuddyPosition, buddy: impl Into<Component>) {
    list(&buddies_of(field), p).borrow_mut().push(buddy.into());
    install(field, p);
}
/// Adds empty space.
pub fn add_buddy_gap(field: Component, p: BuddyPosition, width: i32) {
    let gap = Component::panel(flatlaf::swing::layout::BorderLayout::new(0, 0));
    gap.set_opaque(false);
    gap.set_preferred_size(Some(Dimension::new(scale(width), 0)));
    add_buddy(field, p, gap);
}
pub fn is_buddy(field: Component, c: Component) -> bool {
    let b = buddies_of(field);
    let found = b.left.borrow().contains(&c) || b.right.borrow().contains(&c);
    found
}
pub fn remove_buddy(field: Component, c: Component) {
    for p in [BuddyPosition::Left, BuddyPosition::Right] {
        list(&buddies_of(field), p).borrow_mut().retain(|b| *b != c);
        install(field, p);
    }
}
pub fn remove_all_buddies(field: Component) {
    set_buddies(field, BuddyPosition::Left, Vec::new());
    set_buddies(field, BuddyPosition::Right, Vec::new());
}
/// Space between the border of the text field and the components.
pub fn outer_margin(field: Component) -> Insets {
    buddies_of(field).margin.get()
}
pub fn set_outer_margin(field: Component, margin: Insets) {
    buddies_of(field).margin.set(margin);
    install(field, BuddyPosition::Left);
    install(field, BuddyPosition::Right);
}

fn install(field: Component, p: BuddyPosition) {
    let b = buddies_of(field);
    let list = list(&b, p).borrow().clone();
    let leading = (p == BuddyPosition::Left) == field.is_left_to_right();
    let key = if leading { TEXT_FIELD_LEADING_COMPONENT } else { TEXT_FIELD_TRAILING_COMPONENT };
    let m = b.margin.get();
    let side = if p == BuddyPosition::Left { m.left } else { m.right };
    if list.is_empty() && side == 0 {
        field.put_client_property(key, Value::Null);
        return;
    }
    let panel = Component::panel(HorizontalLayout::new(0));
    panel.set_opaque(false);
    let (left, right) = if p == BuddyPosition::Left { (m.left, 0) } else { (0, m.right) };
    panel.set_border(Some(Rc::new(FlatEmptyBorder::new(Insets::new(m.top, left, m.bottom, right)))));
    list.iter().for_each(|b| panel.add(*b));
    field.put_client_property(key, Value::Object(Rc::new(panel)));
}

/// A button without border and background for text fields (`BuddyButton`).
pub fn buddy_button(text: &str) -> Component {
    let b = Component::button(text);
    b.set_focusable(false);
    b.set_prop("contentAreaFilled", false);
    b.set_prop("borderPainted", false);
    b.set_border(Some(Rc::new(FlatEmptyBorder::new(Insets::default()))));
    b
}

//---- components ----

struct NoData;

macro_rules! prompt_methods {
    ($name:ident) => {
        impl $name {
            pub fn prompt(&self) -> Prompt {
                prompt(self.component)
            }
            pub fn set_prompt(&self, text: &str) {
                update_prompt(self.component, |p| p.text = text.to_string());
            }
            pub fn set_prompt_colors(&self, foreground: Option<Color>, background: Option<Color>) {
                update_prompt(self.component, |p| (p.foreground, p.background) = (foreground, background));
            }
            pub fn set_prompt_style(&self, bold: bool, italic: bool) {
                update_prompt(self.component, |p| (p.bold, p.italic) = (Some(bold), Some(italic)));
            }
            pub fn set_focus_behavior(&self, b: FocusBehavior) {
                update_prompt(self.component, |p| p.focus_behavior = b);
            }
        }
    };
}
macro_rules! buddy_methods {
    ($name:ident) => {
        impl $name {
            pub fn add_buddy(&self, buddy: impl Into<Component>, p: BuddyPosition) {
                add_buddy(self.component, p, buddy);
            }
            pub fn add_gap(&self, width: i32, p: BuddyPosition) {
                add_buddy_gap(self.component, p, width);
            }
            pub fn buddies(&self, p: BuddyPosition) -> Vec<Component> {
                buddies(self.component, p)
            }
            pub fn remove_all_buddies(&self) {
                remove_all_buddies(self.component);
            }
            pub fn outer_margin(&self) -> Insets {
                outer_margin(self.component)
            }
            pub fn set_outer_margin(&self, margin: Insets) {
                set_outer_margin(self.component, margin);
            }
        }
    };
}

component_type! {
    /// A text field with prompt and components inside of the field (`JXTextField`).
    JXTextField, NoData
}
component_type! {
    /// A formatted text field with prompt and components inside of the field (`JXFormattedTextField`).
    JXFormattedTextField, NoData
}
component_type! {
    /// A text area with prompt (`JXTextArea`).
    JXTextArea, NoData
}
prompt_methods!(JXTextField);
prompt_methods!(JXFormattedTextField);
prompt_methods!(JXTextArea);
buddy_methods!(JXTextField);
buddy_methods!(JXFormattedTextField);

impl JXTextField {
    pub fn new(prompt: &str) -> JXTextField {
        let f = JXTextField::attach(Component::text_field("", 0), NoData);
        f.set_prompt(prompt);
        f
    }
}
impl JXFormattedTextField {
    pub fn new(prompt: &str, formatter: Rc<dyn Formatter>) -> JXFormattedTextField {
        let f = JXFormattedTextField::attach(Component::formatted_text_field(formatter, Value::Null), NoData);
        f.set_prompt(prompt);
        f
    }
}
impl JXTextArea {
    pub fn new(prompt: &str) -> JXTextArea {
        let f = JXTextArea::attach(Component::text_area("", 0, 0), NoData);
        f.set_prompt(prompt);
        f
    }
}
