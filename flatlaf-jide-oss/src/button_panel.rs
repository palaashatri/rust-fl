//! Panel for the buttons of a dialog (`com.jidesoft.dialog.ButtonPanel`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use flatlaf::component_type;
use flatlaf::swing::button::set_default_button;
use flatlaf::swing::constants::{BOTTOM, CENTER, LEADING, LEFT, TOP, VERTICAL};
use flatlaf::swing::scroll::{set_scrollable, Scrollable};
use flatlaf::swing::window;
use flatlaf::ui::LayoutManager;
use flatlaf::util::ui_scale::scale;
use flatlaf::{Component, Dimension, Rectangle, Value};

/// Group of a button in a [`ButtonPanel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonType {
    /// E.g. "OK" or "Yes" (letter `A` in button orders).
    #[default]
    Affirmative,
    /// E.g. "Cancel" (letter `C`).
    Cancel,
    /// Letter `H`. At the opposite side by default.
    Help,
    /// Letter `O`.
    Other,
}

impl ButtonType {
    fn name(self) -> &'static str {
        match self {
            ButtonType::Affirmative => "AFFIRMATIVE",
            ButtonType::Cancel => "CANCEL",
            ButtonType::Help => "HELP",
            ButtonType::Other => "OTHER",
        }
    }
    fn of(c: Component) -> ButtonType {
        let constraint = c.layout_constraints();
        let name = constraint.as_ref().and_then(|v| v.as_str()).unwrap_or_default();
        [ButtonType::Cancel, ButtonType::Help, ButtonType::Other].into_iter().find(|t| t.name() == name).unwrap_or_default()
    }
    fn from_letter(c: char) -> Option<ButtonType> {
        match c.to_ascii_uppercase() {
            'A' => Some(ButtonType::Affirmative),
            'C' => Some(ButtonType::Cancel),
            'H' => Some(ButtonType::Help),
            'O' => Some(ButtonType::Other),
            _ => None,
        }
    }
}

/// How the sizes of the buttons are computed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SizeConstraint {
    /// All buttons have the size of the largest button.
    #[default]
    SameSize,
    /// Buttons have their preferred width, but are not smaller than the minimum button width.
    NoLessThan,
}

/// Change of a button by its name. See [`ButtonPanel::fire`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ButtonEvent {
    Show,
    Hide,
    Enable,
    Disable,
    Text(String),
    Mnemonic(char),
    ToolTip(String),
    Focus,
    SetDefault,
    ClearDefault,
}

struct Data {
    alignment: Cell<i32>,
    order: RefCell<String>,
    opposite_order: RefCell<String>,
    size_constraint: Cell<SizeConstraint>,
    group_gap: Cell<i32>,
    button_gap: Cell<i32>,
    min_button_width: Cell<i32>,
}

component_type! {
    /// A panel for the buttons of a dialog. Sorts the buttons by [type](ButtonType), so that the
    /// order can be changed for a platform. Buttons have the same size.
    ButtonPanel, Data
}

/// Client property of a button, which should always have its preferred width.
pub const KEEP_PREFERRED_WIDTH: &str = "keepPreferredWidth";

impl ButtonPanel {
    /// `alignment` is `LEFT`, `CENTER`, `RIGHT`, `LEADING` or `TRAILING` for horizontal panels,
    /// `TOP` or `BOTTOM` for vertical panels.
    pub fn new(alignment: i32) -> ButtonPanel {
        let c = Component::panel(Rc::new(ButtonPanelLayout));
        let data = Data {
            alignment: Cell::new(alignment),
            order: RefCell::new("ACO".into()),
            opposite_order: RefCell::new("H".into()),
            size_constraint: Cell::default(),
            group_gap: Cell::new(5),
            button_gap: Cell::new(5),
            min_button_width: Cell::new(75),
        };
        ButtonPanel::attach(c, data)
    }
    /// A panel whose view size in a scroll pane has the full width (or height if vertical) of the buttons
    /// (`ScrollableButtonPanel`).
    pub fn scrollable(alignment: i32) -> ButtonPanel {
        let p = ButtonPanel::new(alignment);
        set_scrollable(p.component, Some(Rc::new(ScrollableButtons)));
        p
    }
    fn changed(&self) {
        self.component.revalidate();
        self.component.repaint();
    }
    pub fn add_button(&self, b: Component, t: ButtonType) {
        self.component.add_with(b, Value::str(t.name()));
        self.changed();
    }
    pub fn insert_button(&self, b: Component, t: ButtonType, index: usize) {
        self.component.insert(b, index, Some(Value::str(t.name())));
        self.changed();
    }
    pub fn remove_button(&self, b: Component) {
        self.component.remove(b);
        self.changed();
    }
    /// The button with a [name](Component::set_name).
    pub fn button_by_name(&self, name: &str) -> Option<Component> {
        self.component.children().into_iter().find(|c| c.name().as_deref() == Some(name))
    }
    pub fn alignment(&self) -> i32 {
        self.data.alignment.get()
    }
    pub fn set_alignment(&self, v: i32) {
        self.data.alignment.set(v);
        self.changed();
    }
    fn is_vertical(&self) -> bool {
        matches!(self.alignment(), TOP | BOTTOM)
    }
    /// Order of the buttons with the letters of the [types](ButtonType). Default is `"ACO"`.
    pub fn button_order(&self) -> String {
        self.data.order.borrow().clone()
    }
    pub fn set_button_order(&self, order: &str) {
        *self.data.order.borrow_mut() = order.to_string();
        self.changed();
    }
    /// Order of the buttons at the opposite side. Default is `"H"`.
    pub fn opposite_button_order(&self) -> String {
        self.data.opposite_order.borrow().clone()
    }
    pub fn set_opposite_button_order(&self, order: &str) {
        *self.data.opposite_order.borrow_mut() = order.to_string();
        self.changed();
    }
    pub fn size_constraint(&self) -> SizeConstraint {
        self.data.size_constraint.get()
    }
    pub fn set_size_constraint(&self, v: SizeConstraint) {
        self.data.size_constraint.set(v);
        self.changed();
    }
    /// Space between buttons with different types.
    pub fn group_gap(&self) -> i32 {
        self.data.group_gap.get()
    }
    pub fn set_group_gap(&self, v: i32) {
        self.data.group_gap.set(v);
        self.changed();
    }
    /// Space between buttons of the same type.
    pub fn button_gap(&self) -> i32 {
        self.data.button_gap.get()
    }
    pub fn set_button_gap(&self, v: i32) {
        self.data.button_gap.set(v);
        self.changed();
    }
    pub fn min_button_width(&self) -> i32 {
        self.data.min_button_width.get()
    }
    pub fn set_min_button_width(&self, v: i32) {
        self.data.min_button_width.set(v);
        self.changed();
    }

    /// Changes the button with a name. Pages of a dialog use this to control its buttons.
    pub fn fire(&self, button_name: &str, event: ButtonEvent) {
        let Some(b) = self.button_by_name(button_name) else { return };
        let set_default = |b| {
            if let Some(w) = self.component.window() {
                set_default_button(window::root_pane(w).unwrap_or(w), b);
            }
        };
        match event {
            ButtonEvent::Show => b.set_visible(true),
            ButtonEvent::Hide => b.set_visible(false),
            ButtonEvent::Enable => b.set_enabled(true),
            ButtonEvent::Disable => b.set_enabled(false),
            ButtonEvent::Text(t) => b.set_text(&t),
            ButtonEvent::Mnemonic(c) => b.set_mnemonic(c),
            ButtonEvent::ToolTip(t) => b.set_tooltip_text(Some(&t)),
            ButtonEvent::Focus => b.request_focus(),
            ButtonEvent::SetDefault => set_default(Some(b)),
            ButtonEvent::ClearDefault => set_default(None),
        }
        self.changed();
    }

    fn arrange(&self) -> Arrangement {
        let d = &self.data;
        let visible: Vec<_> = self.component.children().into_iter().filter(|c| c.is_visible()).map(|c| (c, ButtonType::of(c))).collect();
        let groups = |order: &str| -> Vec<Vec<Component>> {
            let types = order.chars().filter_map(ButtonType::from_letter);
            types.map(|t| visible.iter().filter(|b| b.1 == t).map(|b| b.0).collect::<Vec<_>>()).filter(|g| !g.is_empty()).collect()
        };
        let vertical = self.is_vertical();
        let min = scale(d.min_button_width.get());
        // all buttons of a vertical panel, or of one side of a horizontal panel have the same size
        let height = visible.iter().map(|b| b.0.preferred_size().height).max().unwrap_or(0);
        let side = |order: &str| {
            let groups = groups(order);
            let keep = |c: &Component| c.client_property_bool(KEEP_PREFERRED_WIDTH, false);
            let max = groups.iter().flatten().filter(|c| !keep(c)).map(|c| c.preferred_size().width).max().unwrap_or(0).max(min);
            let mut pos = 0;
            let mut items = Vec::new();
            for (i, g) in groups.iter().enumerate() {
                for (k, c) in g.iter().enumerate() {
                    if k > 0 {
                        pos += scale(d.button_gap.get());
                    } else if i > 0 {
                        pos += scale(d.group_gap.get());
                    }
                    let w = c.preferred_size().width;
                    let w = match d.size_constraint.get() {
                        _ if keep(c) => w,
                        SizeConstraint::SameSize => max,
                        SizeConstraint::NoLessThan => w.max(min),
                    };
                    items.push((*c, pos, w));
                    pos += if vertical { height } else { w };
                }
            }
            Side { items, length: pos }
        };
        Arrangement { main: side(&d.order.borrow()), opposite: side(&d.opposite_order.borrow()), height, vertical, gap: scale(d.group_gap.get()) }
    }
}

struct Side {
    /// component, location and width
    items: Vec<(Component, i32, i32)>,
    length: i32,
}

struct Arrangement {
    main: Side,
    opposite: Side,
    /// height of buttons
    height: i32,
    vertical: bool,
    gap: i32,
}

impl Arrangement {
    fn size(&self) -> Dimension {
        let between = if self.main.items.is_empty() || self.opposite.items.is_empty() { 0 } else { self.gap };
        let length = self.main.length + self.opposite.length + between;
        if self.vertical {
            let width = self.main.items.iter().chain(&self.opposite.items).map(|i| i.2).max().unwrap_or(0);
            Dimension::new(width, length)
        } else {
            Dimension::new(length, self.height)
        }
    }
}

struct ButtonPanelLayout;

impl LayoutManager for ButtonPanelLayout {
    fn preferred_layout_size(&self, parent: Component) -> Dimension {
        let d = ButtonPanel::of(parent).map_or_else(Dimension::default, |p| p.arrange().size());
        let i = parent.insets();
        Dimension::new(d.width + i.width(), d.height + i.height())
    }
    fn layout_container(&self, parent: Component) {
        let Some(p) = ButtonPanel::of(parent) else { return };
        let a = p.arrange();
        let r = parent.local_bounds().inset(parent.insets());
        let length = if a.vertical { r.height } else { r.width };
        let ltr = parent.is_left_to_right();
        // positions of the sides in reading direction
        let align = match p.alignment() {
            CENTER => CENTER,
            TOP | LEADING => LEFT,
            LEFT if ltr => LEFT,
            flatlaf::swing::constants::RIGHT if !ltr => LEFT,
            _ => BOTTOM,
        };
        let (main, opposite) = match align {
            CENTER => {
                let total = if a.vertical { a.size().height } else { a.size().width };
                let start = (length - total) / 2;
                (start + total - a.main.length, start)
            }
            LEFT => (0, length - a.opposite.length),
            _ => (length - a.main.length, 0),
        };
        for (side, start) in [(&a.main, main), (&a.opposite, opposite)] {
            for &(c, pos, w) in &side.items {
                let pos = start + pos;
                if a.vertical {
                    c.set_bounds_xywh(r.x, r.y + pos, r.width, a.height);
                } else {
                    let x = if ltr { pos } else { length - pos - w };
                    c.set_bounds_xywh(r.x + x, r.y + (r.height - a.height) / 2, w, a.height);
                }
            }
        }
    }
}

struct ScrollableButtons;

impl Scrollable for ScrollableButtons {
    fn preferred_viewport_size(&self, c: Component) -> Dimension {
        c.preferred_size()
    }
    fn unit_increment(&self, c: Component, visible: Rectangle, orientation: i32, _direction: i32) -> i32 {
        match c.children().first() {
            Some(b) if orientation == VERTICAL => b.height() + scale(5),
            Some(b) => b.width() + scale(5),
            None => visible.height,
        }
    }
    fn tracks_width(&self, c: Component, viewport: Dimension) -> bool {
        ButtonPanel::of(c).is_some_and(|p| p.is_vertical()) || viewport.width > c.preferred_size().width
    }
    fn tracks_height(&self, c: Component, viewport: Dimension) -> bool {
        ButtonPanel::of(c).is_some_and(|p| !p.is_vertical()) || viewport.height > c.preferred_size().height
    }
}

/// Names of the buttons that are used in dialogs (`ButtonNames`) with their texts (`ButtonResources`).
pub mod button_names {
    use flatlaf::Component;

    macro_rules! names {
        ($($id:ident $name:literal $text:literal $mnemonic:literal,)*) => {
            $(pub const $id: &str = $name;)*
            /// name, text and mnemonic (or a space)
            const BUTTONS: &[(&str, &str, char)] = &[$(($name, $text, $mnemonic),)*];
        };
    }
    names! {
        APPLY "APPLY" "Apply" 'A',
        BACK "BACK" "< Back" 'B',
        BROWSE "BROWSE" "Browse" 'B',
        CANCEL "CANCEL" "Cancel" ' ',
        CLEAR "CLEAR" "Clear" 'C',
        CLOSE "CLOSE" "Close" 'C',
        CONTINUE "CONTINUE" "Continue" 'C',
        DETAILS "DETAILS" "Details" 'D',
        EDIT "EDIT" "Edit" 'E',
        EXIT "EXIT" "Exit" 'x',
        FIND "FIND" "Find" 'F',
        FIND_NEXT "FIND_NEXT" "Find Next" 'N',
        FINISH "FINISH" "Finish" 'F',
        FORWARD "FORWARD" "Forward" 'F',
        HELP "HELP" "Help" 'H',
        NEW "NEW" "New" 'N',
        NEXT "NEXT" "Next >" 'N',
        NO "NO" "No" 'N',
        OK "OK" "OK" ' ',
        OPEN "OPEN" "Open" 'O',
        PRINT "PRINT" "Print" 'P',
        REPLACE "REPLACE" "Replace" 'R',
        RESET "RESET" "Reset" 'R',
        RETRY "RETRY" "Retry" 'R',
        RUN "RUN" "Run" 'R',
        SAVE "SAVE" "Save" 'S',
        SAVE_AS "SAVE_AS" "Save As" 'A',
        STOP "STOP" "Stop" 'S',
        YES "YES" "Yes" 'Y',
    }

    /// Creates a button with a name, and with its standard text and mnemonic.
    pub fn button(name: &str) -> Component {
        let (_, text, mnemonic) = BUTTONS.iter().find(|b| b.0 == name).copied().unwrap_or((name, name, ' '));
        let b = Component::button(text);
        b.set_name(Some(name));
        if mnemonic != ' ' {
            b.set_mnemonic(mnemonic);
        }
        b
    }
}
