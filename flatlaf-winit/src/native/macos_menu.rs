//! Screen menu bar and application menu on macOS.
//!
//! If the system property `apple.laf.useScreenMenuBar` is set, the menu bar of the active frame is
//! shown at the top of the screen. The items of a menu are created when the menu is opened.
//! The handlers of [`flatlaf::swing::desktop`] are used for the items of the application menu.

pub(crate) use imp::{click, init, sync};

/// Char that is used for a key in key equivalents of macOS menu items.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn key_equivalent(key: &str) -> Option<char> {
    let mut chars = key.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        // upper case letters would add the Shift key
        return c.to_lowercase().next();
    }
    if let Some(n) = key.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=24).contains(n)) {
        return char::from_u32(0xf704 + n - 1);
    }
    Some(match key {
        "ENTER" => '\r',
        "TAB" => '\t',
        "SPACE" => ' ',
        "ESCAPE" => '\u{1b}',
        "BACK_SPACE" => '\u{8}',
        "DELETE" => '\u{f728}',
        "UP" => '\u{f700}',
        "DOWN" => '\u{f701}',
        "LEFT" => '\u{f702}',
        "RIGHT" => '\u{f703}',
        "HOME" => '\u{f729}',
        "END" => '\u{f72b}',
        "PAGE_UP" => '\u{f72c}',
        "PAGE_DOWN" => '\u{f72d}',
        "COMMA" => ',',
        "PERIOD" | "DECIMAL" => '.',
        "SLASH" | "DIVIDE" => '/',
        "BACK_SLASH" => '\\',
        "SEMICOLON" => ';',
        "QUOTE" => '\'',
        "BACK_QUOTE" => '`',
        "OPEN_BRACKET" => '[',
        "CLOSE_BRACKET" => ']',
        "EQUALS" => '=',
        "MINUS" | "SUBTRACT" => '-',
        "PLUS" | "ADD" => '+',
        "MULTIPLY" | "ASTERISK" => '*',
        _ => return key.strip_prefix("NUMPAD").filter(|n| n.len() == 1).and_then(|n| n.chars().next()),
    })
}

#[cfg(target_os = "macos")]
mod imp {
    use std::cell::{Cell, RefCell};
    use std::ffi::{c_char, c_void};
    use std::rc::Rc;

    use flatlaf::graphics::Image;
    use flatlaf::laf::input_maps::KeyStroke;
    use flatlaf::laf::system_properties;
    use flatlaf::swing::desktop::{self, Action};
    use flatlaf::swing::menu::{self, PopupMenuEvent};
    use flatlaf::swing::window;
    use flatlaf::ui::flat_ui_utils::active_window;
    use flatlaf::ui::{timer, Kind};
    use flatlaf::Component;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, ProtocolObject, Sel};
    use objc2::{declare_class, ffi, msg_send, msg_send_id, mutability, sel, ClassType, DeclaredClass};
    use objc2_app_kit::{NSApplication, NSControlStateValueOn, NSEvent, NSEventModifierFlags, NSImage, NSMenu, NSMenuDelegate, NSMenuItem};
    use objc2_foundation::{MainThreadMarker, NSData, NSObject, NSObjectProtocol, NSProcessInfo, NSSize, NSString};
    use winit::event_loop::EventLoopBuilder;
    use winit::platform::macos::EventLoopBuilderExtMacOS;

    use super::key_equivalent;

    //---- menus ----

    struct MenuVars {
        /// popup menu of which the items are shown
        popup_menu: Component,
        /// whether all items are disabled because a modal dialog is shown
        blocked: bool,
        /// components of the items; the index is the tag of the item
        items: RefCell<Vec<Component>>,
        /// delegates of sub menus (menus do not retain their delegates)
        sub_menus: RefCell<Vec<Retained<MenuDelegate>>>,
    }

    declare_class!(
        /// Creates the items of a menu when it is opened and handles clicks.
        struct MenuDelegate;

        // SAFETY: NSObject has no subclassing requirements, and the class does not implement `Drop`
        unsafe impl ClassType for MenuDelegate {
            type Super = NSObject;
            type Mutability = mutability::MainThreadOnly;
            const NAME: &'static str = "FlatLafMenuDelegate";
        }

        impl DeclaredClass for MenuDelegate {
            type Ivars = MenuVars;
        }

        unsafe impl NSObjectProtocol for MenuDelegate {}

        unsafe impl NSMenuDelegate for MenuDelegate {
            #[method(menuNeedsUpdate:)]
            fn menu_needs_update(&self, m: &NSMenu) {
                self.update(m);
            }

            #[method(menuWillOpen:)]
            fn menu_will_open(&self, _m: &NSMenu) {
                OPEN_MENUS.set(OPEN_MENUS.get() + 1);
            }

            #[method(menuDidClose:)]
            fn menu_did_close(&self, _m: &NSMenu) {
                OPEN_MENUS.set((OPEN_MENUS.get() - 1).max(0));
                let p = self.ivars().popup_menu;
                if p.is_alive() {
                    p.fire_popup_menu(PopupMenuEvent::WillBecomeInvisible);
                }
            }
        }

        unsafe impl MenuDelegate {
            /// Accelerators are only displayed. Key events are always sent to the window because
            /// the focused component gets them first.
            #[method(menuHasKeyEquivalent:forEvent:target:action:)]
            fn has_key_equivalent(&self, _m: &NSMenu, _e: &NSEvent, _target: *mut *mut AnyObject, _action: *mut c_void) -> bool {
                false
            }

            #[method(itemClicked:)]
            fn item_clicked(&self, item: &NSMenuItem) {
                // SAFETY: function has no preconditions
                let tag = unsafe { item.tag() };
                let c = usize::try_from(tag).ok().and_then(|i| self.ivars().items.borrow().get(i).copied());
                if let Some(c) = c {
                    later(move || {
                        if c.is_alive() {
                            menu::click_item(c, false);
                        }
                    });
                }
            }
        }
    );

    impl MenuDelegate {
        fn new(mtm: MainThreadMarker, popup_menu: Component, blocked: bool) -> Retained<Self> {
            let this = mtm.alloc().set_ivars(MenuVars { popup_menu, blocked, items: RefCell::default(), sub_menus: RefCell::default() });
            // SAFETY: `init` of NSObject
            unsafe { msg_send_id![super(this), init] }
        }

        /// Recreates the items.
        fn update(&self, m: &NSMenu) {
            let vars = self.ivars();
            if !vars.popup_menu.is_alive() {
                return;
            }
            // hide popup menus in windows
            menu::clear_selected_path();
            vars.popup_menu.fire_popup_menu(PopupMenuEvent::WillBecomeVisible);

            let mtm = MainThreadMarker::from(m);
            let mut items = Vec::new();
            let mut sub_menus = Vec::new();
            // SAFETY: invoked on the main thread; the target and the delegates live as long as the items
            unsafe {
                m.removeAllItems();
                for c in vars.popup_menu.children().into_iter().filter(|c| c.is_visible()) {
                    if c.kind() == Kind::PopupMenuSeparator {
                        m.addItem(&NSMenuItem::separatorItem(mtm));
                        continue;
                    }
                    if !c.kind().is_menu_item() {
                        continue;
                    }
                    let item = NSMenuItem::new(mtm);
                    item.setTitle(&NSString::from_str(&c.text()));
                    item.setEnabled(c.is_enabled() && !vars.blocked);
                    if let Some(i) = icon(c) {
                        item.setImage(Some(&i));
                    }
                    if c.kind() == Kind::Menu {
                        let (sub, delegate) = new_menu(mtm, c, vars.blocked);
                        item.setSubmenu(Some(&sub));
                        sub_menus.push(delegate);
                    } else {
                        item.setTag(items.len() as isize);
                        items.push(c);
                        item.setTarget(Some(self));
                        item.setAction(Some(sel!(itemClicked:)));
                        if matches!(c.kind(), Kind::CheckBoxMenuItem | Kind::RadioButtonMenuItem) && c.is_selected() {
                            item.setState(NSControlStateValueOn);
                        }
                        set_accelerator(&item, c);
                    }
                    m.addItem(&item);
                }
            }
            vars.items.replace(items);
            vars.sub_menus.replace(sub_menus);
        }
    }

    fn new_menu(mtm: MainThreadMarker, menu: Component, blocked: bool) -> (Retained<NSMenu>, Retained<MenuDelegate>) {
        let delegate = MenuDelegate::new(mtm, menu.popup_menu(), blocked);
        let m = NSMenu::new(mtm);
        // SAFETY: invoked on the main thread; the caller keeps the delegate
        unsafe {
            m.setTitle(&NSString::from_str(&menu.text()));
            m.setAutoenablesItems(false);
            m.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        }
        (m, delegate)
    }

    fn set_accelerator(item: &NSMenuItem, c: Component) {
        let Some(ks) = c.prop_str("accelerator").and_then(|a| KeyStroke::parse(&a)) else { return };
        let Some(key) = key_equivalent(&ks.key) else { return };
        let mut mask = NSEventModifierFlags::empty();
        for (m, flag) in [
            (KeyStroke::SHIFT, NSEventModifierFlags::NSEventModifierFlagShift),
            (KeyStroke::CTRL, NSEventModifierFlags::NSEventModifierFlagControl),
            (KeyStroke::ALT, NSEventModifierFlags::NSEventModifierFlagOption),
            (KeyStroke::META, NSEventModifierFlags::NSEventModifierFlagCommand),
        ] {
            if ks.modifiers & m != 0 {
                mask |= flag;
            }
        }
        // SAFETY: invoked on the main thread
        unsafe { item.setKeyEquivalent(&NSString::from_str(&key.to_string())) };
        item.setKeyEquivalentModifierMask(mask);
    }

    fn icon(c: Component) -> Option<Retained<NSImage>> {
        let icon = c.icon()?;
        let (w, h) = (icon.icon_width(), icon.icon_height());
        if w <= 0 || h <= 0 {
            return None;
        }
        // for high resolution screens
        let png = Image::paint(w as u32 * 2, h as u32 * 2, |g| {
            g.scale(2.0, 2.0);
            icon.paint_icon(Some(c), g, 0, 0);
        })?
        .encode_png()?;
        let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&png))?;
        // SAFETY: function has no preconditions
        unsafe { image.setSize(NSSize::new(w as f64, h as f64)) };
        Some(image)
    }

    /// Runs a function in the event loop.
    fn later(f: impl FnOnce() + 'static) {
        timer::invoke_later(f);
        // wake up
        if let Some(t) = crate::ui_thread() {
            t.invoke_later(|| ());
        }
    }

    //---- application menu ----

    declare_class!(
        /// Handles the items "About" and "Preferences" of the application menu.
        struct ApplicationMenuTarget;

        // SAFETY: NSObject has no subclassing requirements, and the class does not implement `Drop`
        unsafe impl ClassType for ApplicationMenuTarget {
            type Super = NSObject;
            type Mutability = mutability::MainThreadOnly;
            const NAME: &'static str = "FlatLafApplicationMenuTarget";
        }

        impl DeclaredClass for ApplicationMenuTarget {}

        unsafe impl ApplicationMenuTarget {
            #[method(about:)]
            fn about(&self, sender: Option<&AnyObject>) {
                if desktop::has_handler(Action::About) {
                    later(|| {
                        desktop::invoke(Action::About, |_| ());
                    });
                } else {
                    let app = NSApplication::sharedApplication(MainThreadMarker::from(self));
                    // SAFETY: standard action of NSApplication
                    unsafe { app.orderFrontStandardAboutPanel(sender) };
                }
            }

            #[method(preferences:)]
            fn preferences(&self, _sender: Option<&AnyObject>) {
                later(|| {
                    desktop::invoke(Action::Preferences, |_| ());
                });
            }
        }
    );

    /// `applicationShouldTerminate:` of the application delegate: invokes the quit handler.
    unsafe extern "C" fn should_terminate(_this: *mut AnyObject, _cmd: Sel, _sender: *mut AnyObject) -> usize {
        const CANCEL: usize = 0;
        const NOW: usize = 1;
        let response = Rc::new(Cell::new(None));
        let returned = Rc::new(Cell::new(false));
        let (r, late) = (response.clone(), returned.clone());
        let handled = desktop::invoke(Action::Quit, move |quit| {
            r.set(Some(quit));
            if quit && late.get() {
                // the handler has shown a dialog
                crate::exit();
            }
        });
        returned.set(true);
        if !handled || response.get() == Some(true) {
            NOW
        } else {
            CANCEL
        }
    }

    fn install_quit_handler(app: &NSApplication) {
        // SAFETY: the function has the signature that is described by the types; adding a method
        // has no effect if the class already has it
        unsafe {
            let delegate: *mut AnyObject = msg_send![app, delegate];
            if let Some(d) = delegate.as_ref() {
                let f: unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject) -> usize = should_terminate;
                let class = std::ptr::from_ref(d.class()).cast_mut().cast();
                ffi::class_addMethod(class, sel!(applicationShouldTerminate:).as_ptr(), Some(std::mem::transmute::<unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject) -> usize, unsafe extern "C" fn()>(f)), c"Q@:@".as_ptr().cast::<c_char>());
            }
            // the application checks which methods the delegate has when it is set
            let _: () = msg_send![app, setDelegate: delegate];
        }
    }

    fn application_menu(app: &NSApplication, target: &ApplicationMenuTarget, preferences: bool) -> Retained<NSMenuItem> {
        let mtm = MainThreadMarker::from(app);
        let name = system_properties::get(system_properties::APPLE_APPLICATION_NAME).unwrap_or_else(|| NSProcessInfo::processInfo().processName().to_string());
        let m = NSMenu::new(mtm);
        let add = |title: &str, action: Option<Sel>, target: Option<&AnyObject>, key: &str, mask: NSEventModifierFlags| {
            let item = NSMenuItem::new(mtm);
            // SAFETY: invoked on the main thread; the target is never released
            unsafe {
                item.setTitle(&NSString::from_str(title));
                item.setAction(action);
                item.setTarget(target);
                item.setKeyEquivalent(&NSString::from_str(key));
            }
            item.setKeyEquivalentModifierMask(mask);
            m.addItem(&item);
            item
        };
        let command = NSEventModifierFlags::NSEventModifierFlagCommand;
        let separator = || m.addItem(&NSMenuItem::separatorItem(mtm));
        add(&format!("About {name}"), Some(sel!(about:)), Some(target), "", command);
        separator();
        if preferences {
            add("Settings…", Some(sel!(preferences:)), Some(target), ",", command);
            separator();
        }
        let services = NSMenu::new(mtm);
        add("Services", None, None, "", command).setSubmenu(Some(&services));
        separator();
        add(&format!("Hide {name}"), Some(sel!(hide:)), None, "h", command);
        add("Hide Others", Some(sel!(hideOtherApplications:)), None, "h", command | NSEventModifierFlags::NSEventModifierFlagOption);
        add("Show All", Some(sel!(unhideAllApplications:)), None, "", command);
        separator();
        add(&format!("Quit {name}"), Some(sel!(terminate:)), None, "q", command);
        // SAFETY: invoked on the main thread
        unsafe {
            app.setServicesMenu(Some(&services));
            m.setTitle(&NSString::from_str(&name));
        }
        let item = NSMenuItem::new(mtm);
        item.setSubmenu(Some(&m));
        item
    }

    //---- menu bar ----

    /// Content of the menu bar; the native menu bar is recreated if it changes.
    #[derive(PartialEq)]
    struct Content {
        menu_bar: Option<Component>,
        /// component, text and whether it is enabled
        menus: Vec<(Component, String, bool)>,
        blocked: bool,
        preferences: bool,
    }

    struct State {
        content: Content,
        _delegates: Vec<Retained<MenuDelegate>>,
    }

    thread_local! {
        static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
        static TARGET: RefCell<Option<Retained<ApplicationMenuTarget>>> = const { RefCell::new(None) };
        static OPEN_MENUS: Cell<i32> = const { Cell::new(0) };
    }

    /// Invoked before the event loop is created.
    pub fn init<T: 'static>(builder: &mut EventLoopBuilder<T>) {
        builder.with_default_menu(false);
        if let Some(name) = system_properties::get(system_properties::APPLE_APPLICATION_NAME) {
            // SAFETY: function has no preconditions
            unsafe { NSProcessInfo::processInfo().setProcessName(&NSString::from_str(&name)) };
        }
        window::set_screen_menu_bar_supported(true);
        desktop::set_supported(&[Action::About, Action::Preferences, Action::Quit]);
        STATE.with(|s| s.take());
        OPEN_MENUS.set(0);
    }

    fn find_menu_bar() -> Option<(Component, Component)> {
        let mut w = active_window();
        while let Some(x) = w {
            // dialogs use the menu bar of their owner
            if let Some(m) = window::menu_bar(x).filter(|m| m.is_visible() && window::is_screen_menu_bar(*m)) {
                return Some((x, m));
            }
            w = window::owner(x);
        }
        None
    }

    /// Updates the menu bar if necessary.
    pub fn sync() {
        let Some(mtm) = MainThreadMarker::new() else { return };
        if OPEN_MENUS.get() > 0 {
            return;
        }
        let found = find_menu_bar();
        if active_window().is_none() && STATE.with_borrow(|s| s.as_ref().is_some_and(|s| s.content.menu_bar.is_none_or(|m| m.is_alive()))) {
            // application is not active
            return;
        }
        let menu_bar = found.map(|f| f.1);
        let menus: Vec<_> = menu_bar.map(menu::sub_elements).unwrap_or_default().into_iter().filter(|m| m.kind() == Kind::Menu && m.is_visible()).map(|m| (m, m.text(), m.is_enabled())).collect();
        let content = Content { menu_bar, menus, blocked: found.is_some_and(|f| window::modal_blocker(f.0).is_some()), preferences: desktop::has_handler(Action::Preferences) };
        let first = STATE.with_borrow(Option::is_none);
        if STATE.with_borrow(|s| s.as_ref().is_some_and(|s| s.content == content)) {
            return;
        }

        let app = NSApplication::sharedApplication(mtm);
        if first {
            install_quit_handler(&app);
        }
        let target = TARGET.with_borrow_mut(|t| {
            // SAFETY: `init` of NSObject
            t.get_or_insert_with(|| unsafe { msg_send_id![super(mtm.alloc::<ApplicationMenuTarget>().set_ivars(())), init] }).clone()
        });
        let bar = NSMenu::new(mtm);
        bar.addItem(&application_menu(&app, &target, content.preferences));
        let mut delegates = Vec::new();
        for (m, text, enabled) in &content.menus {
            let (native, delegate) = new_menu(mtm, *m, content.blocked);
            let item = NSMenuItem::new(mtm);
            // SAFETY: invoked on the main thread
            unsafe {
                item.setTitle(&NSString::from_str(text));
                item.setEnabled(*enabled);
            }
            item.setSubmenu(Some(&native));
            bar.addItem(&item);
            delegates.push(delegate);
        }
        app.setMainMenu(Some(&bar));
        // releases the old delegates
        STATE.with(|s| s.replace(Some(State { content, _delegates: delegates })));
    }

    /// Clicks an item.
    pub fn click(path: &[&str]) -> bool {
        let Some(mtm) = MainThreadMarker::new() else { return false };
        // SAFETY: invoked on the main thread
        unsafe {
            let Some(mut m) = NSApplication::sharedApplication(mtm).mainMenu() else { return false };
            for (i, title) in path.iter().enumerate() {
                let index = m.indexOfItemWithTitle(&NSString::from_str(title));
                let Some(item) = (index >= 0).then(|| m.itemAtIndex(index)).flatten().filter(|item| item.isEnabled()) else { return false };
                if i == path.len() - 1 {
                    m.performActionForItemAtIndex(index);
                    return true;
                }
                let Some(sub) = item.submenu() else { return false };
                if let Some(d) = sub.delegate() {
                    let _: () = msg_send![&*d, menuNeedsUpdate: &*sub];
                }
                m = sub;
            }
        }
        false
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use winit::event_loop::EventLoopBuilder;

    pub fn init<T: 'static>(_builder: &mut EventLoopBuilder<T>) {}
    pub fn sync() {}
    pub fn click(_path: &[&str]) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::key_equivalent;

    #[test]
    fn key_equivalents() {
        assert_eq!(key_equivalent("S"), Some('s'));
        assert_eq!(key_equivalent("1"), Some('1'));
        assert_eq!(key_equivalent("F1"), Some('\u{f704}'));
        assert_eq!(key_equivalent("F12"), Some('\u{f70f}'));
        assert_eq!(key_equivalent("COMMA"), Some(','));
        assert_eq!(key_equivalent("NUMPAD5"), Some('5'));
        assert_eq!(key_equivalent("UNKNOWN"), None);
    }
}
