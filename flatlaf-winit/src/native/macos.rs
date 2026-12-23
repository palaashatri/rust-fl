//! Functions for macOS windows (port of `FlatNativeMacLibrary`).

pub use super::macos_dialogs::{options, run_on_main_loop, show_file_chooser, show_message_dialog, FileChooserCallback, FileChooserParams};
use flatlaf::util::geom::Rectangle;
use flatlaf::Component;
use winit::window::Window;

/// Space around the close/minimize/zoom buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonsSpacing {
    #[default]
    Default,
    Medium,
    /// Requires macOS 11 (same as `Medium` on older versions).
    Large,
}

/// Properties of the title bar (client properties `apple.awt.*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TitleBar {
    pub full_window_content: bool,
    pub transparent: bool,
    pub title_visible: bool,
    pub spacing: ButtonsSpacing,
    pub dark: bool,
}

/// Whether the functions are available and not disabled ([`super::library::is_used`]).
pub fn is_loaded() -> bool {
    cfg!(target_os = "macos") && super::library::is_used()
}

fn with<R>(w: Component, f: impl FnOnce(&Window) -> Option<R>) -> Option<R> {
    crate::host::native_window(w).and_then(|n| f(&n))
}

/// Uses the light or dark appearance for the title bar.
pub fn set_window_appearance(w: Component, dark: bool) -> bool {
    with(w, |n| imp::set_window_appearance(n, dark)).is_some()
}
/// Adds space around the close/minimize/zoom buttons, which also makes the title bar higher.
pub fn set_window_buttons_spacing(w: Component, s: ButtonsSpacing) -> bool {
    with(w, |n| imp::set_window_buttons_spacing(n, s)).is_some()
}
/// Bounds of the close/minimize/zoom buttons including the space around them.
/// The width is zero if the window is in full screen mode.
pub fn window_buttons_bounds(w: Component) -> Option<Rectangle> {
    with(w, imp::window_buttons_bounds)
}
/// Whether the window is in (native) full screen mode.
pub fn is_window_full_screen(w: Component) -> bool {
    with(w, imp::is_window_full_screen).unwrap_or(false)
}
/// Enters or exits (native) full screen mode.
pub fn toggle_window_full_screen(w: Component) -> bool {
    with(w, imp::toggle_window_full_screen).is_some()
}

/// Clicks an item of the screen menu bar, e.g. `["File", "Open"]`. Intended for tests.
pub fn click_screen_menu_item(path: &[&str]) -> bool {
    super::macos_menu::click(path)
}

#[cfg(target_os = "macos")]
pub(crate) use imp::set_window_alpha;
pub(crate) use imp::{forget, set_title_bar, set_window_image, set_window_rounded_border, window_buttons_bounds as buttons_bounds};

#[cfg(target_os = "macos")]
mod imp {
    use std::cell::RefCell;
    use std::ptr::NonNull;

    use block2::RcBlock;
    use flatlaf::util::color::Color;
    use flatlaf::util::geom::Rectangle;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send, msg_send_id, ClassType};
    use objc2_app_kit::{
        NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSBitmapImageRep, NSColor, NSDeviceRGBColorSpace, NSToolbar, NSView, NSWindow, NSWindowButton, NSWindowDidExitFullScreenNotification,
        NSWindowStyleMask, NSWindowTitleVisibility, NSWindowToolbarStyle, NSWindowWillEnterFullScreenNotification, NSWindowWillExitFullScreenNotification,
    };
    use objc2_foundation::{MainThreadMarker, NSNotification, NSNotificationCenter, NSNotificationName, NSObject, NSOperatingSystemVersion, NSProcessInfo};
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use winit::window::Window;

    use super::{ButtonsSpacing, TitleBar};

    /// Data of windows that use a toolbar to increase the space around the buttons.
    struct WindowData {
        window: usize,
        observers: Vec<Retained<NSObject>>,
        /// size that is used while the toolbar is not visible
        last_button_area_width: i32,
        last_title_bar_height: i32,
    }

    thread_local! {
        static DATA: RefCell<Vec<WindowData>> = const { RefCell::new(Vec::new()) };
    }

    fn id(w: &NSWindow) -> usize {
        std::ptr::from_ref(w) as usize
    }
    fn with_data<R>(w: &NSWindow, f: impl FnOnce(&mut WindowData) -> R) -> Option<R> {
        DATA.with(|d| d.borrow_mut().iter_mut().find(|d| d.window == id(w)).map(f))
    }

    fn ns_view(w: &Window) -> Option<Retained<NSView>> {
        MainThreadMarker::new()?;
        match w.window_handle().ok()?.as_raw() {
            // SAFETY: `ns_view` is a valid view as long as the window exists, and this is the main thread
            RawWindowHandle::AppKit(h) => unsafe { Retained::retain(h.ns_view.as_ptr().cast()) },
            _ => None,
        }
    }
    fn ns_window(w: &Window) -> Option<Retained<NSWindow>> {
        ns_view(w)?.window()
    }
    fn is_macos_11_or_later() -> bool {
        // SAFETY: function has no preconditions
        unsafe { NSProcessInfo::processInfo().isOperatingSystemAtLeastVersion(NSOperatingSystemVersion { majorVersion: 11, minorVersion: 0, patchVersion: 0 }) }
    }

    pub fn set_window_appearance(w: &Window, dark: bool) -> Option<()> {
        let w = ns_window(w)?;
        // SAFETY: the names are constants of AppKit
        let a = unsafe { NSAppearance::appearanceNamed(if dark { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua }) };
        if let Some(a) = a {
            // SAFETY: invoked on the main thread
            unsafe { w.setAppearance(Some(&a)) };
        }
        Some(())
    }

    pub fn set_title_bar(w: &Window, t: &TitleBar) -> Option<()> {
        let n = ns_window(w)?;
        let mask = n.styleMask();
        let new = if t.full_window_content { mask | NSWindowStyleMask::FullSizeContentView } else { mask & !NSWindowStyleMask::FullSizeContentView };
        if new != mask {
            n.setStyleMask(new);
        }
        n.setTitlebarAppearsTransparent(t.transparent);
        n.setTitleVisibility(if t.title_visible { NSWindowTitleVisibility::NSWindowTitleVisible } else { NSWindowTitleVisibility::NSWindowTitleHidden });
        // window is moved by the look and feel if the content fills the title bar
        n.setMovable(!t.full_window_content);
        set_window_buttons_spacing(w, t.spacing);
        set_window_appearance(w, t.dark)
    }

    pub fn set_window_buttons_spacing(w: &Window, s: ButtonsSpacing) -> Option<()> {
        let mtm = MainThreadMarker::new()?;
        let w = ns_window(w)?;
        let macos_11 = is_macos_11_or_later();
        let s = if !macos_11 && s == ButtonsSpacing::Large { ButtonsSpacing::Medium } else { s };
        // SAFETY: invoked on the main thread; toolbar style is available since macOS 11
        unsafe {
            let old = match w.toolbar() {
                None => ButtonsSpacing::Default,
                Some(_) if macos_11 && w.toolbarStyle() == NSWindowToolbarStyle::Unified => ButtonsSpacing::Large,
                Some(_) => ButtonsSpacing::Medium,
            };
            if s == old {
                return Some(());
            }

            // add/remove toolbar
            let toolbar = (s != ButtonsSpacing::Default).then(|| {
                let t = NSToolbar::init(mtm.alloc());
                #[allow(deprecated)] // necessary for older macOS versions
                t.setShowsBaselineSeparator(false);
                if is_full_screen(&w) {
                    t.setVisible(false);
                }
                t
            });
            w.setToolbar(toolbar.as_deref());
            if macos_11 {
                w.setToolbarStyle(match s {
                    ButtonsSpacing::Default => NSWindowToolbarStyle::Automatic,
                    ButtonsSpacing::Medium => NSWindowToolbarStyle::UnifiedCompact,
                    ButtonsSpacing::Large => NSWindowToolbarStyle::Unified,
                });
            }
        }

        // When the window becomes full screen, it is necessary to hide the toolbar
        // because it otherwise is shown non-transparent and hides components.
        if s == ButtonsSpacing::Default {
            forget_window(&w);
        } else if with_data(&w, |d| (d.last_button_area_width, d.last_title_bar_height) = (0, 0)).is_none() {
            add_full_screen_observers(&w);
        }
        Some(())
    }

    fn add_full_screen_observers(w: &NSWindow) {
        fn observe(w: &NSWindow, name: &NSNotificationName, f: impl Fn(&NSWindow) + 'static) -> Retained<NSObject> {
            let block = RcBlock::new(move |n: NonNull<NSNotification>| {
                // SAFETY: the notification is valid while the block is invoked, and its object is the window for
                // which the observer was added. The block must not capture the window because
                // the notification center retains it.
                let w: Option<Retained<NSWindow>> = unsafe { msg_send_id![n.as_ref(), object] };
                if let Some(w) = w {
                    f(&w);
                }
            });
            // SAFETY: windows are objects; notifications of windows are sent on the main thread
            unsafe { NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(Some(name), Some(w.as_ref()), None, &block) }
        }
        // SAFETY: the names are constants of AppKit; observers are invoked on the main thread
        let observers = unsafe {
            vec![
                observe(w, NSWindowWillEnterFullScreenNotification, |w| {
                    if let Some(t) = w.toolbar() {
                        // remember size of the button area, which is used while the toolbar is hidden
                        let (width, height) = (button_area_width(w), title_bar_height(w));
                        with_data(w, |d| (d.last_button_area_width, d.last_title_bar_height) = (width, height));
                        t.setVisible(false);
                    }
                }),
                observe(w, NSWindowWillExitFullScreenNotification, |w| {
                    if w.toolbar().is_some() {
                        set_window_buttons_hidden(w, true);
                    }
                }),
                observe(w, NSWindowDidExitFullScreenNotification, |w| {
                    if let Some(t) = w.toolbar() {
                        set_window_buttons_hidden(w, false);
                        t.setVisible(true);
                    }
                    with_data(w, |d| (d.last_button_area_width, d.last_title_bar_height) = (0, 0));
                }),
            ]
        };
        DATA.with(|d| d.borrow_mut().push(WindowData { window: id(w), observers, last_button_area_width: 0, last_title_bar_height: 0 }));
    }

    fn forget_window(w: &NSWindow) {
        let removed: Vec<WindowData> = DATA.with(|d| {
            let mut d = d.borrow_mut();
            let (removed, keep) = std::mem::take(&mut *d).into_iter().partition(|d| d.window == id(w));
            *d = keep;
            removed
        });
        for o in removed.iter().flat_map(|d| &d.observers) {
            // SAFETY: the object was returned when adding the observer
            unsafe { NSNotificationCenter::defaultCenter().removeObserver(o) };
        }
    }
    /// Releases the data of a window that will be closed.
    pub fn forget(w: &Window) {
        if let Some(w) = ns_window(w) {
            forget_window(&w);
        }
    }

    fn buttons(w: &NSWindow) -> impl Iterator<Item = Retained<objc2_app_kit::NSButton>> + '_ {
        [NSWindowButton::NSWindowCloseButton, NSWindowButton::NSWindowMiniaturizeButton, NSWindowButton::NSWindowZoomButton].into_iter().filter_map(|b| w.standardWindowButton(b))
    }
    fn set_window_buttons_hidden(w: &NSWindow, hidden: bool) {
        for b in buttons(w) {
            b.setHidden(hidden);
        }
    }
    fn button_area_width(w: &NSWindow) -> i32 {
        let r = buttons(w).fold(None, |r: Option<(i32, i32)>, b| {
            let f = b.frame();
            let (x1, x2) = (f.origin.x as i32, (f.origin.x + f.size.width) as i32);
            Some(r.map_or((x1, x2), |r| (r.0.min(x1), r.1.max(x2))))
        });
        // 'right' is the actual button area width (from left window edge);
        // adding 'left' to add same empty space on right side as on left side
        r.map_or(0, |(left, right)| right + left)
    }
    fn title_bar_height(w: &NSWindow) -> i32 {
        // SAFETY: invoked on the main thread
        let title_bar = w.standardWindowButton(NSWindowButton::NSWindowCloseButton).and_then(|b| unsafe { b.superview() });
        title_bar.map_or(0, |v| v.bounds().size.height as i32)
    }
    fn is_full_screen(w: &NSWindow) -> bool {
        w.styleMask().contains(NSWindowStyleMask::FullScreen)
    }

    pub fn window_buttons_bounds(w: &Window) -> Option<Rectangle> {
        let w = ns_window(w)?;
        let (last_width, last_height) = with_data(&w, |d| (d.last_button_area_width, d.last_title_bar_height)).unwrap_or_default();
        let width = if is_full_screen(&w) {
            // buttons are hidden
            0
        } else if last_width > 0 {
            // window is in transition from full screen, and the toolbar is not yet visible
            last_width
        } else {
            button_area_width(&w)
        };
        Some(Rectangle::new(0, 0, width, if last_height > 0 { last_height } else { title_bar_height(&w) }))
    }
    pub fn is_window_full_screen(w: &Window) -> Option<bool> {
        ns_window(w).map(|w| is_full_screen(&w))
    }
    pub fn toggle_window_full_screen(w: &Window) -> Option<()> {
        ns_window(w)?.toggleFullScreen(None);
        Some(())
    }

    /// Rounded corners and border of popups.
    pub fn set_window_rounded_border(w: &Window, radius: f32, border_width: f32, border_color: Option<Color>) -> Option<()> {
        let n = ns_window(w)?;
        let v = ns_view(w)?;
        let color = border_color.map(|c| {
            let f = |v: i32| v as f64 / 255.0;
            // SAFETY: function has no preconditions
            unsafe { NSColor::colorWithDeviceRed_green_blue_alpha(f(c.red()), f(c.green()), f(c.blue()), f(c.alpha())) }
        });
        n.setHasShadow(true);
        v.setWantsLayer(true);
        // SAFETY: messages of CALayer with matching types; invoked on the main thread
        unsafe {
            let layer: Option<Retained<AnyObject>> = msg_send_id![&v, layer];
            if let Some(l) = layer {
                let () = msg_send![&l, setCornerRadius: radius as f64];
                let () = msg_send![&l, setMasksToBounds: true];
                let () = msg_send![&l, setOpaque: false];
                let () = msg_send![&l, setBorderWidth: if color.is_some() { border_width as f64 } else { 0.0 }];
                if let Some(c) = color {
                    let c: *mut CGColor = msg_send![&c, CGColor];
                    let () = msg_send![&l, setBorderColor: c];
                }
                let () = msg_send![&l, removeAllAnimations];
            }
            n.setBackgroundColor(Some(&NSColor::clearColor()));
            n.setOpaque(false);
            n.invalidateShadow();
        }
        Some(())
    }

    /// Opacity of the window.
    pub fn set_window_alpha(w: &Window, alpha: f64) -> Option<()> {
        let n = ns_window(w)?;
        // SAFETY: invoked on the main thread
        unsafe { n.setAlphaValue(alpha) };
        Some(())
    }

    /// Replaces the image that was shown by `softbuffer` with an image that may be translucent.
    /// `rgba` are the pixels, multiplied with alpha.
    pub fn set_window_image(w: &Window, width: u32, height: u32, rgba: &[u8]) -> Option<()> {
        let v = ns_view(w)?;
        // SAFETY: buffer of the image is large enough because its size is the same as used for `rgba`
        let image = unsafe {
            let i = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                width as isize,
                height as isize,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                width as isize * 4,
                32,
            )?;
            let data = i.bitmapData();
            if data.is_null() || rgba.len() != (width * height * 4) as usize {
                return None;
            }
            std::ptr::copy_nonoverlapping(rgba.as_ptr(), data, rgba.len());
            i
        };
        // SAFETY: messages of CALayer and CATransaction with matching types; invoked on the main thread
        unsafe {
            let layer: Option<Retained<AnyObject>> = msg_send_id![&v, layer];
            let layers: Option<Retained<AnyObject>> = msg_send_id![&layer?, sublayers];
            let last: Option<Retained<AnyObject>> = msg_send_id![&layers?, lastObject];
            let last = last?;
            let cg_image: *mut CGImage = msg_send![&image, CGImage];
            let () = msg_send![class!(CATransaction), begin];
            let () = msg_send![class!(CATransaction), setDisableActions: true];
            let () = msg_send![&last, setOpaque: false];
            let () = msg_send![&last, setContents: cg_image.cast::<AnyObject>()];
            let () = msg_send![class!(CATransaction), commit];
        }
        Some(())
    }

    /// Opaque type of Core Graphics.
    #[repr(C)]
    struct CGImage {
        _private: [u8; 0],
    }
    // SAFETY: encoding of `CGImageRef`
    unsafe impl objc2::RefEncode for CGImage {
        const ENCODING_REF: objc2::Encoding = objc2::Encoding::Pointer(&objc2::Encoding::Struct("CGImage", &[]));
    }

    /// Opaque type of Core Graphics.
    #[repr(C)]
    struct CGColor {
        _private: [u8; 0],
    }
    // SAFETY: encoding of `CGColorRef`
    unsafe impl objc2::RefEncode for CGColor {
        const ENCODING_REF: objc2::Encoding = objc2::Encoding::Pointer(&objc2::Encoding::Struct("CGColor", &[]));
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use flatlaf::util::color::Color;
    use flatlaf::util::geom::Rectangle;
    use winit::window::Window;

    use super::{ButtonsSpacing, TitleBar};

    pub fn set_window_appearance(_w: &Window, _dark: bool) -> Option<()> {
        None
    }
    pub fn set_title_bar(_w: &Window, _t: &TitleBar) -> Option<()> {
        None
    }
    pub fn set_window_buttons_spacing(_w: &Window, _s: ButtonsSpacing) -> Option<()> {
        None
    }
    pub fn forget(_w: &Window) {}
    pub fn window_buttons_bounds(_w: &Window) -> Option<Rectangle> {
        None
    }
    pub fn is_window_full_screen(_w: &Window) -> Option<bool> {
        None
    }
    pub fn toggle_window_full_screen(_w: &Window) -> Option<()> {
        None
    }
    pub fn set_window_image(_w: &Window, _width: u32, _height: u32, _rgba: &[u8]) -> Option<()> {
        None
    }
    pub fn set_window_rounded_border(_w: &Window, _radius: f32, _border_width: f32, _border_color: Option<Color>) -> Option<()> {
        None
    }
}
