//! Popups and popup menus (port of `FlatPopupTest`).

use super::prelude::*;
use flatlaf::util::geom::Point;
use flatlaf::laf::system_properties;
use flatlaf::ui::popup::{self, Popup};
use flatlaf::util::animator::Animator;
use flatlaf::ui::border::LineBorder;

#[allow(dead_code)]
pub struct Form {
    pub this: Component,
    pub label1: Component,
    pub label2: Component,
    pub show_popup_menu_button: Component,
    pub show_direct_popup_button: Component,
    pub show_large_popup_menu_button: Component,
    pub show_popup_button: Component,
    pub hide_popup_button: Component,
    pub move_popup_down_button: Component,
    pub move_popup_right_button: Component,
    pub count_label: Component,
    pub count_field: Component,
    pub label4: Component,
    pub moving_tool_tip_panel: Component,
    pub popup_menu1: Component,
    pub menu_item1: Component,
    pub menu_item2: Component,
    pub menu1: Component,
    pub menu_item3: Component,
    pub menu_item4: Component,
    pub popup_menu2: Component,
    pub menu_item5: Component,
    pub menu_item6: Component,
    pub menu_item7: Component,
    pub menu_item8: Component,
    pub menu_item9: Component,
    pub menu_item10: Component,
    pub menu_item11: Component,
    pub menu_item12: Component,
    pub menu_item13: Component,
    pub menu_item14: Component,
    pub menu_item15: Component,
    pub menu_item16: Component,
    pub menu_item17: Component,
    pub menu_item18: Component,
    pub menu_item19: Component,
    pub menu_item20: Component,
    pub menu_item21: Component,
    pub menu2: Component,
    pub menu_item22: Component,
    pub menu_item23: Component,
}

impl Form {
    fn new(this: Component) -> Form {
        let label1 = Component::label("");
        let label2 = Component::label("");
        let show_popup_menu_button = Component::button("");
        let show_direct_popup_button = Component::button("");
        let show_large_popup_menu_button = Component::button("");
        let show_popup_button = Component::button("");
        let hide_popup_button = Component::button("");
        let move_popup_down_button = Component::button("");
        let move_popup_right_button = Component::button("");
        let count_label = Component::label("");
        let count_field = Component::spinner(Rc::new(SpinnerNumberModel::default()));
        let label4 = Component::label("");
        let moving_tool_tip_panel = moving_tool_tip_panel();
        let popup_menu1 = Component::new_popup_menu();
        let menu_item1 = Component::menu_item("");
        let menu_item2 = Component::menu_item("");
        let menu1 = Component::menu("");
        let menu_item3 = Component::menu_item("");
        let menu_item4 = Component::menu_item("");
        let popup_menu2 = Component::new_popup_menu();
        let menu_item5 = Component::menu_item("");
        let menu_item6 = Component::menu_item("");
        let menu_item7 = Component::menu_item("");
        let menu_item8 = Component::menu_item("");
        let menu_item9 = Component::menu_item("");
        let menu_item10 = Component::menu_item("");
        let menu_item11 = Component::menu_item("");
        let menu_item12 = Component::menu_item("");
        let menu_item13 = Component::menu_item("");
        let menu_item14 = Component::menu_item("");
        let menu_item15 = Component::menu_item("");
        let menu_item16 = Component::menu_item("");
        let menu_item17 = Component::menu_item("");
        let menu_item18 = Component::menu_item("");
        let menu_item19 = Component::menu_item("");
        let menu_item20 = Component::menu_item("");
        let menu_item21 = Component::menu_item("");
        let menu2 = Component::menu("");
        let menu_item22 = Component::menu_item("");
        let menu_item23 = Component::menu_item("");
        this.set_layout(Some(MigLayout::new(
            "ltr,insets dialog,hidemode 3",
            "[fill][fill][fill][fill][fill][fill][grow,fill]",
            "[][][][][][][grow,fill]",
        )));
        label1.set_text("Label with light-weight tooltip");
        label1.set_tooltip_text(Some("some tip"));
        this.add_to(label1, "cell 0 0");
        label2.set_text("Label with heavy-weight tooltip");
        label2.set_tooltip_text(Some("some tip\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n13\n14\n15\n16\n17\n18\n19\n20\n21\n22\n23\n24\n25"));
        this.add_to(label2, "cell 0 1");
        show_popup_menu_button.set_text("show light-weight JPopupMenu");
        this.add_to(show_popup_menu_button, "cell 0 2");
        show_direct_popup_button.set_text("show direct move/resize popup");
        this.add_to(show_direct_popup_button, "cell 2 2 2 1");
        show_large_popup_menu_button.set_text("show heavy-weight JPopupMenu");
        this.add_to(show_large_popup_menu_button, "cell 0 3");
        show_popup_button.set_text("show medium-weight popup");
        this.add_to(show_popup_button, "cell 0 4");
        hide_popup_button.set_text("hide");
        this.add_to(hide_popup_button, "cell 1 4");
        move_popup_down_button.set_text("move down");
        this.add_to(move_popup_down_button, "cell 2 4");
        move_popup_right_button.set_text("move right");
        this.add_to(move_popup_right_button, "cell 3 4");
        count_label.set_text("Count:");
        this.add_to(count_label, "cell 4 4");
        count_field.set_spinner_model(Rc::new(SpinnerNumberModel::int(1, Some(1), None, 1)));
        this.add_to(count_field, "cell 5 4");
        label4.set_text("(switches to heavy-weight when moving outside of window)");
        this.add_to(label4, "cell 0 5 4 1,alignx right,growx 0");
        this.add_to(moving_tool_tip_panel, "cell 0 6 7 1");
        menu_item1.set_text("text");
        popup_menu1.add(menu_item1);
        menu_item2.set_text("text");
        popup_menu1.add(menu_item2);
        menu1.set_text("text");
        menu_item3.set_text("text");
        menu1.add(menu_item3);
        menu_item4.set_text("text");
        menu1.add(menu_item4);
        popup_menu1.add(menu1);
        menu_item5.set_text("text");
        popup_menu2.add(menu_item5);
        menu_item6.set_text("text");
        popup_menu2.add(menu_item6);
        menu_item7.set_text("text");
        popup_menu2.add(menu_item7);
        menu_item8.set_text("text");
        popup_menu2.add(menu_item8);
        menu_item9.set_text("text");
        popup_menu2.add(menu_item9);
        menu_item10.set_text("text");
        popup_menu2.add(menu_item10);
        menu_item11.set_text("text");
        popup_menu2.add(menu_item11);
        menu_item12.set_text("text");
        popup_menu2.add(menu_item12);
        menu_item13.set_text("text");
        popup_menu2.add(menu_item13);
        menu_item14.set_text("text");
        popup_menu2.add(menu_item14);
        menu_item15.set_text("text");
        popup_menu2.add(menu_item15);
        menu_item16.set_text("text");
        popup_menu2.add(menu_item16);
        menu_item17.set_text("text");
        popup_menu2.add(menu_item17);
        menu_item18.set_text("text");
        popup_menu2.add(menu_item18);
        menu_item19.set_text("text");
        popup_menu2.add(menu_item19);
        menu_item20.set_text("text");
        popup_menu2.add(menu_item20);
        menu_item21.set_text("text");
        popup_menu2.add(menu_item21);
        menu2.set_text("text");
        menu_item22.set_text("text");
        menu2.add(menu_item22);
        menu_item23.set_text("text");
        menu2.add(menu_item23);
        popup_menu2.add(menu2);
        Form {
            this,
            label1,
            label2,
            show_popup_menu_button,
            show_direct_popup_button,
            show_large_popup_menu_button,
            show_popup_button,
            hide_popup_button,
            move_popup_down_button,
            move_popup_right_button,
            count_label,
            count_field,
            label4,
            moving_tool_tip_panel,
            popup_menu1,
            menu_item1,
            menu_item2,
            menu1,
            menu_item3,
            menu_item4,
            popup_menu2,
            menu_item5,
            menu_item6,
            menu_item7,
            menu_item8,
            menu_item9,
            menu_item10,
            menu_item11,
            menu_item12,
            menu_item13,
            menu_item14,
            menu_item15,
            menu_item16,
            menu_item17,
            menu_item18,
            menu_item19,
            menu_item20,
            menu_item21,
            menu2,
            menu_item22,
            menu_item23,
        }
    }
}

pub struct FlatPopupTest {
    form: Form,
    popups: RefCell<Vec<Popup>>,
    popup_panels: RefCell<Vec<Component>>,
    animator: RefCell<Option<Animator>>,
}

impl Deref for FlatPopupTest {
    type Target = Form;
    fn deref(&self) -> &Form {
        &self.form
    }
}

impl FlatPopupTest {
    fn connect(self: &Rc<Self>) {
        connect!(self, on_action, [show_popup_menu_button] => show_popup_menu);
        connect!(self, on_action, [show_direct_popup_button] => show_direct_popup);
        connect!(self, on_action, [show_large_popup_menu_button] => show_large_popup_menu);
        connect!(self, on_action, [show_popup_button] => show_popup);
        connect!(self, on_action, [hide_popup_button] => hide_popup);
        connect!(self, on_action, [move_popup_down_button] => move_popup_down);
        connect!(self, on_action, [move_popup_right_button] => move_popup_right);
    }
}

impl FlatPopupTest {
    pub fn show(frame: &Rc<FlatTestFrame>) {
        frame.set_content(|| Self::new().this);
    }
    pub fn new() -> Rc<FlatPopupTest> {
        let form = Form::new(test_panel());
        let t = Rc::new(FlatPopupTest { form, popups: RefCell::default(), popup_panels: RefCell::default(), animator: RefCell::default() });
        t.connect();
        add_popup_menu_listener(t.popup_menu1, "popupMenu1");
        add_popup_menu_listener(t.popup_menu2, "popupMenu2");
        let this = Rc::downgrade(&t);
        on_update_ui(t.this, move || {
            if let Some(t) = this.upgrade() {
                t.popup_menu1.update_component_tree_ui();
                t.popup_menu2.update_component_tree_ui();
                t.popup_panels.borrow().iter().for_each(|p| p.update_component_tree_ui());
            }
        });
        t
    }
    fn show_popup_menu(&self) {
        self.popup_menu1.show_popup(self.show_popup_menu_button, 0, self.show_popup_menu_button.height());
    }
    fn show_large_popup_menu(&self) {
        self.popup_menu2.show_popup(self.show_large_popup_menu_button, 0, self.show_large_popup_menu_button.height());
    }
    fn show_popup(&self) {
        self.show_popup_at(0, 0);
    }
    fn show_popup_at(&self, x_offset: i32, y_offset: i32) {
        self.hide_popup();
        self.create_popup_panels();
        let panels = self.popup_panels.borrow();
        let Some(first) = panels.first() else { return };
        let x_offset2 = first.preferred_size().width + scale(10);
        let button = self.show_popup_button;
        let pt = popup::to_window(button, Point::new(x_offset, button.height() + y_offset));
        *self.popups.borrow_mut() = panels.iter().zip(0..).map(|(panel, i)| popup::show(Some(self.this), *panel, pt.x + x_offset2 * i, pt.y)).collect();
    }
    fn hide_popup(&self) {
        self.popups.take().iter().for_each(Popup::hide);
    }
    fn move_popup_down(self: &Rc<Self>) {
        self.move_popup(0, 600);
    }
    fn move_popup_right(self: &Rc<Self>) {
        self.move_popup(600, 0);
    }
    fn move_popup(self: &Rc<Self>, x_offset: i32, y_offset: i32) {
        self.show_popup();
        let t = self.clone();
        let animator = Animator::new(1500, move |fraction| t.show_popup_at((fraction * x_offset as f32) as i32, (fraction * y_offset as f32) as i32));
        animator.start();
        *self.animator.borrow_mut() = Some(animator);
    }
    fn create_popup_panels(&self) {
        let count = self.count_field.spinner_value().as_int().unwrap_or(1).max(0) as usize;
        let mut panels = self.popup_panels.borrow_mut();
        if panels.len() == count {
            return;
        }
        panels.drain(..).for_each(|p| p.dispose());
        panels.extend((0..count).map(|i| {
            let p = Component::panel(FlowLayout::centered());
            p.set_background(Some(random_color()));
            p.add(Component::label(&format!("popup {}", i + 1)));
            p
        }));
    }
    fn show_direct_popup(&self) {
        let content = Component::panel(MigLayout::new("hidemode 3", "[fill][fill][fill]", "[]"));
        let buttons = ["Resize", "Move", "Hide"].map(Component::button);
        for (i, b) in buttons.into_iter().enumerate() {
            content.add_to(b, &format!("cell {i} 0"));
        }
        content.put_client_property(POPUP_FORCE_HEAVY_WEIGHT, true);

        let button = self.show_direct_popup_button;
        let pt = popup::to_window(button, Point::new(0, button.height() + 10));

        system_properties::set(system_properties::USE_ROUNDED_POPUP_BORDER, "false");
        ui_manager::put("Popup.dropShadowColor", Color::RED);
        ui_manager::put("Popup.dropShadowInsets", Insets::new(5, 5, 5, 5));
        ui_manager::put("Popup.dropShadowOpacity", 1.0f32);
        let popup = popup::show(Some(button), content, pt.x, pt.y);
        system_properties::clear(system_properties::USE_ROUNDED_POPUP_BORDER);
        ui_manager::put("Popup.dropShadowColor", Value::Null);
        ui_manager::put("Popup.dropShadowInsets", Value::Null);
        ui_manager::put("Popup.dropShadowOpacity", Value::Null);

        let [resize_button, move_button, hide_button] = buttons;
        let p = popup.clone();
        resize_button.on_action(move |_| {
            let b = p.bounds();
            p.set_size(b.width + 20, b.height + 50);
        });
        let p = popup.clone();
        move_button.on_action(move |_| {
            let b = p.bounds();
            p.set_location(b.x + 20, b.y + 50);
        });
        hide_button.on_action(move |_| {
            // the button must not be disposed while it is handling the event
            let p = popup.clone();
            invoke_later(move || {
                p.hide();
                p.contents().dispose();
            });
        });
    }
}

fn add_popup_menu_listener(popup_menu: Component, name: &'static str) {
    popup_menu.add_popup_menu_listener(move |_, e| println!("{e:?} {name}"));
}

/// Pseudo random color (the time is random enough here).
fn random_color() -> Color {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    Color::from_argb(0xff000000 | (nanos.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as u32)
}

/// Panel with a tool tip that shows the mouse location and follows the mouse.
fn moving_tool_tip_panel() -> Component {
    let p = Component::panel(FlowLayout::centered());
    p.set_border(Some(Rc::new(LineBorder::new(Color::RED, 1))));
    p.set_tooltip_provider(|_, p| Some(format!("{},{}", p.x, p.y)));
    // multiply Y by two to make it possible to move tool tip outside of window
    p.set_tooltip_location_provider(|_, p| Some(Point::new(p.x, p.y * 2)));
    p.add(Component::label("moving tooltip area"));
    p
}
