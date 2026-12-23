//! The event loop: keeps native windows in sync with frames, dialogs and popups.

use std::rc::Rc;
use std::time::{Duration, Instant};

use flatlaf::graphics::Graphics2D;
use flatlaf::laf::{client_properties as cp, system_properties};
use flatlaf::swing::{input, text, window};
use flatlaf::ui::component::{Cursor, Kind};
use flatlaf::ui::event::{modifiers, KeyEvent, KeyEventKind, MouseButton};
use flatlaf::ui::popup::{self, Popup};
use flatlaf::ui::{focus, timer};
use flatlaf::util::geom::{Point, Rectangle};
use flatlaf::Component;
use tiny_skia::{Pixmap, PremultipliedColorU8};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, Ime, MouseButton as WinitButton, MouseScrollDelta, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use winit::window::{CursorIcon, Icon, Window, WindowAttributes, WindowId, WindowLevel};

use crate::host::{self, add_dirty, STATE};
use crate::keys::{key_name, modifier_mask};
use crate::native::macos::{self, ButtonsSpacing};
use crate::native::macos_menu;
use crate::native::windows::{self, AttributeColor, CornerPreference};
use crate::native::opacity;
use crate::present::{Context, Presenter};
use crate::Task;

/// How long the window system may take to maximize or restore a window.
const STATE_CHANGE_TIMEOUT: Duration = Duration::from_millis(700);
/// Maximum time between two clicks of a double-click into the title bar.
const DOUBLE_CLICK_TIME: Duration = Duration::from_millis(500);
/// Mouse wheel rotation of one "click" in pixels (for touchpads).
const PIXELS_PER_WHEEL_CLICK: f64 = 48.0;

/// What a native window shows.
#[derive(Clone, PartialEq)]
enum Content {
    Window(Component),
    Popup(Popup),
}

/// Properties that were last applied to (or received from) the native window.
#[derive(Clone, PartialEq, Default)]
struct Properties {
    title: String,
    resizable: bool,
    undecorated: bool,
    maximized: bool,
    iconified: bool,
    full_screen: bool,
    always_on_top: bool,
    opacity: f32,
}

impl Properties {
    fn of(w: Component) -> Properties {
        let b = |n: &str| w.prop_bool(n);
        Properties {
            title: w.prop_str("title").unwrap_or_default().to_string(),
            resizable: b("resizable"),
            undecorated: b("undecorated"),
            // window system does not support bounds for maximized windows
            maximized: b("maximized") && window::maximized_bounds(w).is_none(),
            iconified: b("iconified"),
            full_screen: b("fullScreen"),
            always_on_top: b("alwaysOnTop"),
            opacity: window::opacity(w),
        }
    }
}

struct Native {
    content: Content,
    window: Rc<Window>,
    presenter: Presenter,
    /// whether the background is painted with a translucent color
    translucent: bool,
    pixmap: Option<Pixmap>,
    /// area of the pixmap that needs to be painted (in pixels)
    dirty: Option<Rectangle>,
    props: Properties,
    /// bounds of the component that were last sent to or received from the native window
    bounds: Rectangle,
    icon_images: usize,
    state_changed_at: Option<Instant>,
    cursor: Cursor,
    /// Component for which input methods are enabled.
    ime_owner: Option<Component>,
    /// Bounds of the caret, which the input method knows.
    ime_area: Rectangle,
    /// title bar on macOS
    title_bar: Option<macos::TitleBar>,
    title_bar_buttons: windows::TitleBarButtons,
}

impl Native {
    fn scale(&self) -> f64 {
        self.window.scale_factor()
    }
    fn to_logical(&self, x: f64, y: f64) -> Point {
        let s = self.scale();
        Point::new((x / s).floor() as i32, (y / s).floor() as i32)
    }
    /// The frame or dialog that receives input.
    fn target(&self) -> Option<Component> {
        match &self.content {
            Content::Window(w) => Some(*w),
            Content::Popup(p) => p.window(),
        }
        .filter(|w| w.is_alive())
    }
    fn add_dirty(&mut self, r: Rectangle) {
        let s = self.scale();
        let size = self.window.inner_size();
        let (x1, y1) = ((r.x as f64 * s).floor() as i32, (r.y as f64 * s).floor() as i32);
        let (x2, y2) = (((r.x + r.width) as f64 * s).ceil() as i32, ((r.y + r.height) as f64 * s).ceil() as i32);
        // one more pixel for antialiasing at fractional scale factors
        let r = Rectangle::new(x1 - 1, y1 - 1, x2 - x1 + 2, y2 - y1 + 2).intersection(&Rectangle::new(0, 0, size.width as i32, size.height as i32));
        if r.width > 0 && r.height > 0 {
            self.dirty = Some(self.dirty.map_or(r, |d| d.union(&r)));
        }
    }

    /// Paints the components and shows the result.
    fn paint(&mut self) {
        // popup may be hidden, but the native window still exists until the next call of App::sync()
        if matches!(&self.content, Content::Popup(p) if !p.is_visible()) {
            return;
        }
        let PhysicalSize { width, height } = self.window.inner_size();
        if width == 0 || height == 0 {
            return;
        }
        let full = Rectangle::new(0, 0, width as i32, height as i32);
        if self.pixmap.as_ref().is_none_or(|p| (p.width(), p.height()) != (width, height)) {
            self.pixmap = Pixmap::new(width, height);
            self.dirty = Some(full);
        }
        let dirty = self.dirty.take().map(|d| d.intersection(&full));
        let scale = self.scale() as f32;
        let Some(pixmap) = self.pixmap.as_mut() else { return };
        if let Some(d) = dirty.filter(|d| d.width > 0 && d.height > 0) {
            if self.translucent {
                for row in pixmap.pixels_mut().chunks_mut(width as usize).skip(d.y as usize).take(d.height as usize) {
                    row[d.x as usize..(d.x + d.width) as usize].fill(PremultipliedColorU8::TRANSPARENT);
                }
            }
            let mut g = Graphics2D::new(pixmap);
            g.clip_rect_i(d.x, d.y, d.width, d.height);
            g.scale(scale, scale);
            match &self.content {
                Content::Window(w) => {
                    let w = *w;
                    // the window may be a bit larger than the component if the scale factor is fractional
                    if let Some(bg) = w.background().filter(|_| !self.translucent) {
                        g.set_color(bg);
                        g.fill_rect(0, 0, (width as f32 / scale).ceil() as i32, (height as f32 / scale).ceil() as i32);
                    }
                    w.paint(&mut g);
                    popup::paint_popups(w, &mut g);
                }
                Content::Popup(p) => {
                    let b = p.bounds();
                    if let Some(bg) = p.contents().background() {
                        g.set_color(bg);
                        g.fill_rect(0, 0, b.width + 1, b.height + 1);
                    }
                    g.translate(-b.x as f32, -b.y as f32);
                    p.paint(&mut g);
                }
            }
        }

        self.presenter.present(pixmap, dirty, self.props.opacity);
    }
}

pub struct App {
    init: Option<Box<dyn FnOnce()>>,
    context: Option<Context>,
    natives: Vec<Native>,
    modifiers: ModifiersState,
    /// native window that has the focus
    focused: Option<WindowId>,
    /// window for which the last activation was sent
    active: Option<Component>,
    mouse: Point,
    /// key whose "pressed" event was consumed
    skip_typed: bool,
    /// when the native title bar was pressed (macOS)
    caption_pressed_at: Option<Instant>,
}

impl App {
    pub fn new(init: Box<dyn FnOnce()>) -> App {
        App { init: Some(init), context: None, natives: Vec::new(), modifiers: ModifiersState::empty(), focused: None, active: None, mouse: Point::new(0, 0), skip_typed: false, caption_pressed_at: None }
    }

    fn index(&self, id: WindowId) -> Option<usize> {
        self.natives.iter().position(|n| n.window.id() == id)
    }
    fn index_of(&self, w: Component) -> Option<usize> {
        self.natives.iter().position(|n| n.content == Content::Window(w))
    }

    //---- creating and updating native windows ----

    fn open(&mut self, el: &ActiveEventLoop, attrs: WindowAttributes, content: Content, bounds: Rectangle, props: Properties) {
        let window = match el.create_window(attrs) {
            Ok(w) => Rc::new(w),
            Err(e) => {
                flatlaf::util::logging::severe(&format!("Failed to create window: {e}"));
                return;
            }
        };
        let translucent = matches!(content, Content::Window(w) if is_translucent(w));
        let context = match &self.context {
            Some(c) => c,
            None => match Context::new(window.clone()) {
                Ok(c) => self.context.insert(c),
                Err(e) => {
                    flatlaf::util::logging::severe(&format!("Failed to access display: {e}"));
                    return;
                }
            },
        };
        let presenter = match Presenter::new(context, window.clone(), translucent) {
            Ok(s) => s,
            Err(e) => {
                flatlaf::util::logging::severe(&format!("Failed to paint window: {e}"));
                return;
            }
        };
        if let Content::Window(w) = &content {
            STATE.with(|s| {
                s.windows.borrow_mut().push((*w, window.clone()));
                if let Some(t) = window.theme() {
                    s.system_theme.set(Some(t));
                }
            });
        }
        window.request_redraw();
        self.natives.push(Native {
            content,
            window,
            presenter,
            translucent,
            pixmap: None,
            dirty: None,
            props,
            bounds,
            icon_images: 0,
            state_changed_at: None,
            cursor: Cursor::Default,
            ime_owner: None,
            ime_area: Rectangle::default(),
            title_bar: None,
            title_bar_buttons: Default::default(),
        });
        let n = self.natives.last().unwrap();
        if let Content::Popup(p) = &n.content {
            set_popup_border(&n.window, p);
        }
    }

    fn open_window(&mut self, el: &ActiveEventLoop, w: Component) {
        // on Windows, title bars are painted by the look and feel
        #[cfg(windows)]
        if let Some(rp) = window::root_pane(w).filter(|rp| {
            flatlaf::laf::supports_native_window_decorations() && !w.prop_bool("undecorated") && !window::has_window_decorations(*rp) && window::use_window_decorations(w) && flatlaf::laf::current_flatlaf().is_some_and(|l| l.supports_window_decorations())
        }) {
            let style = if w.kind() == Kind::Frame { window::decoration::FRAME } else { window::decoration::PLAIN_DIALOG };
            w.set_prop("undecorated", true);
            rp.set_prop("windowDecorationStyle", style);
            w.validate();
        }

        let props = Properties::of(w);
        let b = w.bounds();
        let mut attrs = Window::default_attributes()
            .with_title(props.title.clone())
            .with_inner_size(LogicalSize::new(b.width.max(1), b.height.max(1)))
            .with_resizable(props.resizable)
            .with_decorations(!props.undecorated)
            .with_maximized(props.maximized)
            .with_transparent(is_translucent(w))
            .with_window_level(level(&props));
        let opacity = props.opacity;
        if props.full_screen {
            attrs = attrs.with_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
        }
        // window managers place windows better than we do, if no location was set
        if b.x != 0 || b.y != 0 {
            attrs = attrs.with_position(LogicalPosition::new(b.x, b.y));
        }
        attrs = platform::window(attrs, w, window::owner(w).and_then(host::native_window), props.undecorated);
        let undecorated = props.undecorated;
        self.open(el, attrs, Content::Window(w), b, props);
        if let Some(n) = host::native_window(w).filter(|_| undecorated && !is_translucent(w)) {
            windows::extend_frame(&n, true);
        }
        self.sync_minimum_size(w);
        if let Some(n) = host::native_window(w).filter(|_| opacity < 1.0) {
            opacity::set_window_opacity(&n, opacity);
        }
    }

    fn sync_minimum_size(&self, w: Component) {
        if let Some(n) = self.index_of(w).map(|i| &self.natives[i]) {
            let m = w.with(|d| d.minimum_size);
            n.window.set_min_inner_size(m.map(|m| LogicalSize::new(m.width.max(1), m.height.max(1))));
        }
    }

    /// Applies changes of frames, dialogs and popups to native windows.
    fn sync(&mut self, el: &ActiveEventLoop) {
        // close windows
        let open = window::windows();
        self.natives.retain(|n| match &n.content {
            Content::Window(w) if !open.contains(w) => {
                macos::forget(&n.window);
                false
            }
            // whether pixels may be translucent can be specified only when creating a native window
            Content::Window(w) if is_translucent(*w) != n.translucent => {
                macos::forget(&n.window);
                STATE.with(|s| s.windows.borrow_mut().retain(|x| x.0 != *w));
                false
            }
            Content::Window(_) => true,
            Content::Popup(_) => true,
        });
        STATE.with(|s| s.windows.borrow_mut().retain(|w| open.contains(&w.0)));

        // open new windows
        for w in &open {
            if self.index_of(*w).is_none() {
                self.open_window(el, *w);
            }
        }

        for n in &mut self.natives {
            if let Content::Window(w) = n.content {
                sync_window(n, w);
            }
        }
        self.sync_popups(el, &open);
        macos_menu::sync();

        for w in STATE.with(|s| s.to_front.take()) {
            if let Some(n) = host::native_window(w) {
                n.focus_window();
                n.request_user_attention(Some(winit::window::UserAttentionType::Informational));
            }
        }

        // validate layout (may change bounds of components) and request painting
        for w in open.iter().filter(|w| w.is_alive()) {
            w.validate();
        }
        for (root, r) in STATE.with(|s| s.dirty.take()) {
            for n in &mut self.natives {
                match &n.content {
                    Content::Window(w) if *w == root => n.add_dirty(r),
                    Content::Popup(p) if p.is_visible() && p.container() == root => n.add_dirty(r),
                    // popup that is painted into its owner window
                    Content::Window(w) => {
                        if let Some(p) = popup::popups(*w).into_iter().find(|p| p.container() == root && !p.is_native()) {
                            let b = p.bounds();
                            n.add_dirty(Rectangle::new(r.x + b.x, r.y + b.y, r.width, r.height));
                        }
                    }
                    _ => {}
                }
            }
        }
        for n in &mut self.natives {
            if n.dirty.is_some() {
                n.window.request_redraw();
            }
        }
        self.update_cursor();
    }

    /// Popups that do not fit into the window are shown in their own native windows.
    fn sync_popups(&mut self, el: &ActiveEventLoop, open: &[Component]) {
        let is_wayland = STATE.with(|s| s.is_wayland.get());
        let mut wanted = Vec::new();
        for w in open {
            let Some(n) = host::native_window(*w) else { continue };
            for p in popup::popups(*w) {
                let b = p.outer_bounds();
                let native = !is_wayland && n.inner_position().is_ok() && b.intersection(&w.local_bounds()) != b;
                p.set_native(native);
                if native {
                    wanted.push((p, n.clone()));
                }
            }
        }
        // reuse native windows because creating windows is slow
        let mut unused: Vec<usize> = (0..self.natives.len()).filter(|i| matches!(&self.natives[*i].content, Content::Popup(p) if !wanted.iter().any(|w| w.0 == *p))).collect();
        for (p, owner) in wanted {
            let Ok(origin) = owner.inner_position() else { continue };
            let sf = owner.scale_factor();
            let b = p.bounds();
            let f = |v: i32| (v as f64 * sf).round() as i32;
            let pos = PhysicalPosition::new(origin.x + f(b.x), origin.y + f(b.y));
            let size = PhysicalSize::new(f(b.width).max(1) as u32, f(b.height).max(1) as u32);
            // screen bounds in pixels
            let screen = Rectangle::new(pos.x, pos.y, size.width as i32, size.height as i32);
            let existing = self.natives.iter().position(|n| n.content == Content::Popup(p.clone())).or_else(|| {
                let i = unused.pop()?;
                self.natives[i].content = Content::Popup(p.clone());
                self.natives[i].pixmap = None;
                set_popup_border(&self.natives[i].window, &p);
                Some(i)
            });
            let Some(i) = existing else {
                let attrs = Window::default_attributes()
                    .with_title("popup")
                    .with_inner_size(size)
                    .with_position(pos)
                    .with_resizable(false)
                    .with_decorations(false)
                    .with_active(false)
                    .with_window_level(WindowLevel::AlwaysOnTop);
                let attrs = platform::popup(attrs, &owner);
                self.open(el, attrs, Content::Popup(p), screen, Properties::default());
                continue;
            };
            let n = &mut self.natives[i];
            if n.bounds != screen {
                if (n.bounds.width, n.bounds.height) != (screen.width, screen.height) {
                    let _ = n.window.request_inner_size(size);
                }
                n.window.set_outer_position(pos);
                n.bounds = screen;
            }
            if n.pixmap.is_none() {
                n.window.request_redraw();
            }
        }
        unused.sort_unstable();
        for i in unused.into_iter().rev() {
            self.natives.remove(i);
        }
    }

    fn update_cursor(&mut self) {
        for n in &mut self.natives {
            let Some(w) = n.target() else { continue };
            let c = input::cursor(w);
            if n.cursor != c {
                n.cursor = c;
                n.window.set_cursor(cursor_icon(c));
            }
        }
    }

    /// Informs the toolkit about the window that has the focus.
    fn sync_activation(&mut self) {
        let w = self.focused.and_then(|id| self.index(id)).and_then(|i| self.natives[i].target());
        if self.active.filter(|a| a.is_alive()) != w || self.active.is_some_and(|a| !a.is_alive()) {
            self.active = w;
            input::window_activated(w);
            // a modal dialog blocks the window
            if let Some(d) = w.and_then(window::modal_blocker) {
                STATE.with(|s| s.to_front.borrow_mut().push(d));
            }
        }
        // input methods are used in text components only
        let owner = ime_owner();
        for n in &mut self.natives {
            let Content::Window(w) = n.content else { continue };
            let text = owner.filter(|c| w.is_alive() && c.window() == Some(w));
            if n.ime_owner != text {
                if n.ime_owner.is_some() {
                    // also end the composition if another component gets the focus
                    n.window.set_ime_allowed(false);
                }
                if text.is_some() {
                    n.window.set_ime_allowed(true);
                }
                n.ime_owner = text;
                n.ime_area = Rectangle::default();
            }
            if let Some(c) = text {
                let l = c.location_in_root();
                let r = text::model_to_view(c, c.caret_position());
                // X11 uses only the location and shows the window of the input method below it
                let below = if cfg!(all(unix, not(target_os = "macos"))) && !STATE.with(|s| s.is_wayland.get()) { r.height } else { 0 };
                let area = Rectangle::new(l.x + r.x, l.y + r.y + below, r.width.max(1), r.height);
                if n.ime_area != area {
                    n.ime_area = area;
                    n.window.set_ime_cursor_area(LogicalPosition::new(area.x, area.y), LogicalSize::new(area.width, area.height));
                }
            }
        }
    }

    //---- input ----

    /// Mouse location relative to the frame or dialog.
    fn mouse_location(&self, i: usize, p: PhysicalPosition<f64>) -> Point {
        let n = &self.natives[i];
        let l = n.to_logical(p.x, p.y);
        match &n.content {
            Content::Popup(p) if p.is_visible() => {
                let b = p.bounds();
                Point::new(l.x + b.x, l.y + b.y)
            }
            _ => l,
        }
    }

    fn key(&mut self, w: Component, e: winit::event::KeyEvent) {
        let mods = modifier_mask(self.modifiers);
        let pressed = e.state == ElementState::Pressed;
        if pressed {
            update_caps_lock(&e, self.modifiers);
        }
        let key = key_name(&e.key_without_modifiers(), e.location).or_else(|| key_name(&e.logical_key, e.location));
        if let Some(key) = &key {
            let kind = if pressed { KeyEventKind::Pressed } else { KeyEventKind::Released };
            // modifiers of the event include the key itself when pressed, but not when released
            let bit = match key.as_str() {
                "SHIFT" => modifiers::SHIFT,
                "CONTROL" => modifiers::CTRL,
                "ALT" => modifiers::ALT,
                "META" => modifiers::META,
                _ => 0,
            };
            let mods = if pressed { mods | bit } else { mods & !bit };
            let consumed = input::key_event(w, &KeyEvent { kind, key: key.clone(), ch: None, modifiers: mods, consumed: false });
            if pressed {
                self.skip_typed = consumed;
            }
        } else {
            self.skip_typed = false;
        }
        if !pressed || self.skip_typed {
            return;
        }
        if let Some(t) = &e.text {
            // Ctrl+Alt is AltGr on Windows
            let alt_gr = self.modifiers.control_key() && self.modifiers.alt_key();
            type_text(t, if alt_gr { mods & modifiers::SHIFT } else { mods });
        }
    }

    fn event(&mut self, el: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        let Some(i) = self.index(id) else { return };
        let is_popup = matches!(self.natives[i].content, Content::Popup(_));
        let Some(w) = self.natives[i].target() else { return };
        let mods = modifier_mask(self.modifiers);
        // windows may be on screens with different scale factors
        flatlaf::graphics::set_device_scale(self.natives[i].scale() as f32);
        match e {
            WindowEvent::RedrawRequested => {
                w.validate();
                self.natives[i].paint();
            }
            WindowEvent::CloseRequested if !is_popup => {
                if let Some(d) = window::modal_blocker(w) {
                    STATE.with(|s| s.to_front.borrow_mut().push(d));
                } else {
                    window::request_close(w);
                }
            }
            WindowEvent::Resized(size) => {
                let n = &mut self.natives[i];
                n.dirty = Some(Rectangle::new(0, 0, size.width as i32, size.height as i32));
                if !is_popup && size.width > 0 && size.height > 0 {
                    let s = n.scale();
                    let (width, height) = ((size.width as f64 / s).round() as i32, (size.height as f64 / s).round() as i32);
                    if (width, height) != (w.width(), w.height()) {
                        input::window_moved(w);
                    }
                    n.bounds.width = width;
                    n.bounds.height = height;
                    w.set_size(width, height);
                    update_state(n, w);
                }
                self.sync(el);
                if let Some(i) = self.index(id) {
                    // paint immediately to avoid flicker
                    self.natives[i].paint();
                }
            }
            WindowEvent::Moved(_) if !is_popup => {
                let n = &mut self.natives[i];
                if let Ok(p) = n.window.outer_position() {
                    let s = n.scale();
                    let (x, y) = ((p.x as f64 / s).round() as i32, (p.y as f64 / s).round() as i32);
                    if (x, y) != (w.x(), w.y()) {
                        input::window_moved(w);
                        n.bounds.x = x;
                        n.bounds.y = y;
                        w.set_location(x, y);
                    }
                }
                update_state(n, w);
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.natives[i].pixmap = None;
                input::window_moved(w);
                window::scale_factor_changed(w, self.natives[i].scale() as f32);
            }
            WindowEvent::ThemeChanged(t) => {
                let listeners = STATE.with(|s| {
                    s.system_theme.set(Some(t));
                    s.theme_listeners.borrow().clone()
                });
                for l in listeners {
                    l(t);
                }
            }
            WindowEvent::Focused(f) => {
                if f {
                    self.focused = Some(id);
                } else if self.focused == Some(id) {
                    // applied later because another window may get the focus
                    self.focused = None;
                }
                update_state(&mut self.natives[i], w);
            }
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse = self.mouse_location(i, position);
                input::mouse_moved(w, self.mouse, mods);
            }
            WindowEvent::CursorLeft { .. } => input::mouse_left(w),
            WindowEvent::MouseInput { state, button, .. } => {
                let b = match button {
                    WinitButton::Left => MouseButton::Left,
                    WinitButton::Right => MouseButton::Right,
                    WinitButton::Middle => MouseButton::Middle,
                    _ => return,
                };
                let n = &self.natives[i];
                if state == ElementState::Pressed && b == MouseButton::Left && !is_popup && is_mac_title_bar_caption_at(n, w, self.mouse) {
                    if self.caption_pressed_at.take().is_some_and(|t| t.elapsed() < DOUBLE_CLICK_TIME) {
                        n.window.set_maximized(!n.window.is_maximized());
                    } else {
                        self.caption_pressed_at = Some(Instant::now());
                        let _ = n.window.drag_window();
                    }
                    return;
                }
                if state == ElementState::Pressed {
                    input::mouse_pressed(w, self.mouse, b, mods);
                } else {
                    input::mouse_released(w, self.mouse, b, mods);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy, precise) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x as f64, y as f64, false),
                    MouseScrollDelta::PixelDelta(p) => {
                        let s = self.natives[i].scale() * PIXELS_PER_WHEEL_CLICK;
                        (p.x / s, p.y / s, true)
                    }
                };
                input::mouse_wheel(w, self.mouse, -dx, -dy, precise, mods);
            }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => self.key(w, event),
            WindowEvent::Ime(Ime::Commit(t)) => {
                compose_text("", None);
                type_text(&t, 0);
            }
            WindowEvent::Ime(Ime::Preedit(t, cursor)) => compose_text(&t, cursor),
            WindowEvent::Ime(Ime::Disabled) => compose_text("", None),
            _ => {}
        }
    }
}

impl ApplicationHandler<Task> for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let Some(init) = self.init.take() else { return };
        host::install();
        STATE.with(|s| {
            s.is_wayland.set(platform::is_wayland(el));
            *s.monitor.borrow_mut() = el.primary_monitor().or_else(|| el.available_monitors().next());
            *s.monitors.borrow_mut() = el.available_monitors().collect();
            s.system_theme.set(el.system_theme());
        });
        // windows usually get their size before they are shown
        flatlaf::graphics::set_device_scale(host::monitor(None).map_or(1.0, |m| m.1 as f32));
        init();
        self.sync(el);
    }
    fn user_event(&mut self, _el: &ActiveEventLoop, f: Task) {
        f();
    }
    fn new_events(&mut self, _el: &ActiveEventLoop, _cause: StartCause) {}
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, e: WindowEvent) {
        self.event(el, id, e);
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        timer::run_due(Instant::now());
        self.sync(el);
        self.sync_activation();
        self.sync(el);
        let exit = STATE.with(|s| s.exit.get() || (s.exit_on_last_window_closed.get() && self.init.is_none() && window::windows().is_empty()));
        if exit {
            self.natives.clear();
            self.context = None;
            el.exit();
            return;
        }
        el.set_control_flow(match timer::next_deadline() {
            Some(t) => ControlFlow::WaitUntil(t),
            None => ControlFlow::Wait,
        });
    }
}

/// Sends the characters typed by the user.
/// Shows text of an input method that is not yet committed. `cursor` is in bytes.
fn compose_text(t: &str, cursor: Option<(usize, usize)>) {
    let chars = |bytes: usize| t.char_indices().take_while(|(i, _)| *i < bytes).count();
    if let Some(c) = ime_owner() {
        text::set_composed_text(c, t, cursor.map(|(a, b)| (chars(a), chars(b))));
    }
}

/// Component that uses input methods.
fn ime_owner() -> Option<Component> {
    focus::focus_owner().filter(|c| c.kind().is_text_component() && c.is_enabled() && c.prop("editable").as_bool() != Some(false) && c.kind() != Kind::PasswordField)
}

fn type_text(t: &str, mods: u32) {
    for ch in t.chars().filter(|c| !c.is_control()) {
        // the active window may have changed after the first character
        let Some(w) = flatlaf::ui::flat_ui_utils::active_window() else { return };
        input::key_event(w, &KeyEvent { kind: KeyEventKind::Typed, key: String::new(), ch: Some(ch), modifiers: mods, consumed: false });
    }
}

/// Winit does not provide the state of Caps Lock, but it can be derived from typed letters.
fn update_caps_lock(e: &winit::event::KeyEvent, m: ModifiersState) {
    if e.logical_key == Key::Named(NamedKey::CapsLock) && !e.repeat {
        focus::set_caps_lock_on(!focus::is_caps_lock_on());
    } else if let Key::Character(s) = &e.logical_key {
        if let Some(ch) = s.chars().next().filter(|c| c.is_ascii_alphabetic()) {
            focus::set_caps_lock_on(ch.is_uppercase() != m.shift_key());
        }
    }
}

/// Whether the window has a translucent background (`Window.setBackground()`), or the pixels need to be translucent
/// to support the opacity of the window.
fn is_translucent(w: Component) -> bool {
    w.background().is_some_and(|c| c.alpha() < 255) || (window::opacity(w) < 1.0 && STATE.with(|s| s.is_wayland.get()))
}

fn level(p: &Properties) -> WindowLevel {
    if p.always_on_top {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    }
}

/// Lets the window system paint rounded corners and border of a popup
/// (port of `FlatPopupFactory.setupRoundedBorder()`).
fn set_popup_border(n: &Window, p: &Popup) {
    let radius = p.border_corner_radius();
    let native = radius > 0 && system_properties::get_boolean(system_properties::USE_ROUNDED_POPUP_BORDER, true) && (macos::is_loaded() || windows::is_dwm_rounded_corners_supported());
    if let Some(h) = windows::hwnd_of(n) {
        let corners = match radius {
            _ if !native => CornerPreference::DoNotRound,
            ..=4 => CornerPreference::RoundSmall,
            _ => CornerPreference::Round,
        };
        windows::dwm_set_window_corner_preference(h, corners);
        windows::dwm_set_window_attribute_color(h, windows::DWMWA_BORDER_COLOR, p.border_color().filter(|_| native).map_or(AttributeColor::Default, AttributeColor::Color));
    }
    if native {
        macos::set_window_rounded_border(n, radius as f32, p.rounded_border_width(), p.border_color());
    }
    p.set_native_border(native);
}

/// Applies client properties of the root pane to the title bar of a macOS window.
fn sync_mac_title_bar(n: &mut Native, w: Component) {
    if !macos::is_loaded() {
        return;
    }
    let Some(rp) = window::root_pane(w) else { return };
    let spacing = match rp.client_property_str(cp::MACOS_WINDOW_BUTTONS_SPACING).as_deref() {
        Some(cp::MACOS_WINDOW_BUTTONS_SPACING_MEDIUM) => ButtonsSpacing::Medium,
        Some(cp::MACOS_WINDOW_BUTTONS_SPACING_LARGE) => ButtonsSpacing::Large,
        _ => ButtonsSpacing::Default,
    };
    let t = macos::TitleBar {
        full_window_content: rp.client_property_bool(cp::APPLE_FULL_WINDOW_CONTENT, false),
        transparent: rp.client_property_bool(cp::APPLE_TRANSPARENT_TITLE_BAR, false),
        title_visible: rp.client_property_bool(cp::APPLE_WINDOW_TITLE_VISIBLE, true),
        spacing,
        dark: flatlaf::laf::is_laf_dark(),
    };
    if n.title_bar.replace(t) != Some(t) {
        macos::set_title_bar(&n.window, &t);
    }
    // bounds for placeholders
    let bounds = if t.full_window_content { macos::buttons_bounds(&n.window) } else { None };
    let old = rp.client_property(cp::FULL_WINDOW_CONTENT_BUTTONS_BOUNDS);
    if old.as_object::<Rectangle>().copied() != bounds {
        rp.put_client_property(cp::FULL_WINDOW_CONTENT_BUTTONS_BOUNDS, bounds.map_or(flatlaf::Value::Null, |b| flatlaf::Value::Object(Rc::new(b))));
    }
}

/// Tells Windows the bounds of the title bar buttons, which is needed for snap layouts.
fn sync_title_bar_buttons(n: &mut Native, w: Component) {
    if !windows::is_loaded() {
        return;
    }
    let title_pane = window::root_pane(w).and_then(flatlaf::ui::flat::root_pane::title_pane);
    let buttons = title_pane.filter(|_| window::modal_blocker(w).is_none()).map(|t| {
        // the resize areas at the edges of the window are above the buttons
        let resizable = w.prop_bool("resizable") && !window::is_maximized(w) && !window::is_full_screen(w);
        let border = if resizable { flatlaf::util::ui_scale::scale(flatlaf::ui::flat_ui_utils::ui_int("RootPane.borderDragThickness", 5)) } else { 0 };
        let area = Rectangle::new(border, border, w.width() - border * 2, w.height() - border * 2);
        let s = n.scale();
        let bounds = |b: Component| {
            let l = b.location_in_root();
            let r = Rectangle::new(l.x, l.y, b.width(), b.height()).intersection(&area);
            let p = |v: i32| (v as f64 * s).round() as i32;
            (b.is_showing() && !r.is_empty()).then(|| Rectangle::new(p(r.x), p(r.y), p(r.right()) - p(r.x), p(r.bottom()) - p(r.y)))
        };
        windows::TitleBarButtons { minimize: bounds(t.iconify_button), maximize: bounds(t.maximize_button).or_else(|| bounds(t.restore_button)), close: bounds(t.close_button) }
    });
    let buttons = buttons.unwrap_or_default();
    if n.title_bar_buttons != buttons {
        n.title_bar_buttons = buttons;
        windows::set_title_bar_buttons(&n.window, buttons);
    }
}

/// Whether the mouse is in the area of the native title bar, and not at a component that handles mouse events.
fn is_mac_title_bar_caption_at(n: &Native, w: Component, p: Point) -> bool {
    n.title_bar.is_some_and(|t| t.full_window_content)
        && !window::is_full_screen(w)
        && macos::buttons_bounds(&n.window).is_some_and(|b| p.y < b.height)
        && window::root_pane(w).is_some_and(|rp| flatlaf::ui::flat::title_pane::is_title_bar_caption_at(rp, p.x, p.y, None))
}

/// Applies changed properties to the native window.
fn sync_window(n: &mut Native, w: Component) {
    let new = Properties::of(w);
    let old = std::mem::replace(&mut n.props, new.clone());
    if old != new {
        if old.title != new.title {
            n.window.set_title(&new.title);
        }
        if old.resizable != new.resizable {
            n.window.set_resizable(new.resizable);
        }
        if old.undecorated != new.undecorated {
            n.window.set_decorations(!new.undecorated);
            windows::extend_frame(&n.window, new.undecorated && !n.translucent);
        }
        if old.always_on_top != new.always_on_top {
            n.window.set_window_level(level(&new));
        }
        if old.opacity != new.opacity {
            opacity::set_window_opacity(&n.window, new.opacity);
            // if not supported by the window system, it is applied to the pixels
            n.window.request_redraw();
        }
        if old.maximized != new.maximized {
            n.window.set_maximized(new.maximized);
        }
        if old.iconified != new.iconified {
            n.window.set_minimized(new.iconified);
        }
        if old.full_screen != new.full_screen {
            n.window.set_fullscreen(new.full_screen.then_some(winit::window::Fullscreen::Borderless(None)));
        }
        if (old.maximized, old.iconified, old.full_screen) != (new.maximized, new.iconified, new.full_screen) {
            n.state_changed_at = Some(Instant::now());
        }
    }

    let b = w.bounds();
    if b != n.bounds {
        if (b.width, b.height) != (n.bounds.width, n.bounds.height) && !new.maximized && !new.full_screen {
            let _ = n.window.request_inner_size(LogicalSize::new(b.width.max(1), b.height.max(1)));
        }
        if (b.x, b.y) != (n.bounds.x, n.bounds.y) {
            n.window.set_outer_position(LogicalPosition::new(b.x, b.y));
        }
        n.bounds = b;
    }

    sync_mac_title_bar(n, w);
    sync_title_bar_buttons(n, w);

    // icon (dialogs use the icon of the owner)
    let images = std::iter::successors(Some(w), |w| window::owner(*w)).map(window::icon_images).find(|i| !i.is_empty()).unwrap_or_default();
    let count = images.iter().map(|i| i.width() as usize * i.height() as usize).sum::<usize>();
    if count != n.icon_images {
        n.icon_images = count;
        let icon = images.iter().filter(|i| i.width() <= 256).max_by_key(|i| i.width()).or(images.first()).and_then(|i| {
            let rgba = i.pixmap().pixels().iter().flat_map(|p| {
                let p = p.demultiply();
                [p.red(), p.green(), p.blue(), p.alpha()]
            });
            Icon::from_rgba(rgba.collect(), i.width(), i.height()).ok()
        });
        n.window.set_window_icon(icon);
    }
}

/// Updates the properties of the window after the user has maximized or iconified it.
fn update_state(n: &mut Native, w: Component) {
    let p = Properties::of(w);
    // on macOS, `winit` temporarily changes the style of such windows, which sends an event that invokes this function again;
    // the user can not maximize them
    let is_fixed = cfg!(target_os = "macos") && (p.undecorated || !p.resizable);
    let maximized = if is_fixed { p.maximized } else { n.window.is_maximized() };
    let (maximized, iconified, full_screen) = (maximized, n.window.is_minimized().unwrap_or(p.iconified), n.window.fullscreen().is_some());
    if (maximized, iconified, full_screen) == (p.maximized, p.iconified, p.full_screen) {
        n.state_changed_at = None;
        return;
    }
    // window system needs some time to maximize the window
    if n.state_changed_at.is_some_and(|t| t.elapsed() < STATE_CHANGE_TIMEOUT) || p != n.props {
        return;
    }
    n.state_changed_at = None;
    n.props = Properties { maximized, iconified, full_screen, ..p };
    let maximized = maximized || (w.prop_bool("maximized") && window::maximized_bounds(w).is_some());
    window::state_changed_by_host(w, maximized, iconified, full_screen);
    add_dirty(w, w.local_bounds());
}

fn cursor_icon(c: Cursor) -> CursorIcon {
    match c {
        Cursor::Default => CursorIcon::Default,
        Cursor::Text => CursorIcon::Text,
        Cursor::Hand => CursorIcon::Pointer,
        Cursor::Wait => CursorIcon::Wait,
        Cursor::Move => CursorIcon::Move,
        Cursor::ResizeN => CursorIcon::NResize,
        Cursor::ResizeS => CursorIcon::SResize,
        Cursor::ResizeE => CursorIcon::EResize,
        Cursor::ResizeW => CursorIcon::WResize,
        Cursor::ResizeNE => CursorIcon::NeResize,
        Cursor::ResizeNW => CursorIcon::NwResize,
        Cursor::ResizeSE => CursorIcon::SeResize,
        Cursor::ResizeSW => CursorIcon::SwResize,
        Cursor::ResizeEW => CursorIcon::EwResize,
        Cursor::ResizeNS => CursorIcon::NsResize,
        Cursor::Copy => CursorIcon::Copy,
        Cursor::NoDrop => CursorIcon::NoDrop,
    }
}

/// Platform specific window attributes.
mod platform {
    use super::*;

    #[cfg(all(unix, not(target_os = "macos")))]
    mod imp {
        use super::*;
        use winit::platform::wayland::ActiveEventLoopExtWayland;
        use winit::platform::x11::{WindowAttributesExtX11, WindowType};

        pub fn is_wayland(el: &ActiveEventLoop) -> bool {
            el.is_wayland()
        }
        pub fn window(a: WindowAttributes, w: Component, _owner: Option<Rc<Window>>, _undecorated: bool) -> WindowAttributes {
            // window class used by desktop environments
            let class = std::env::current_exe().ok().and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned())).unwrap_or_default();
            let a = a.with_name(class.clone(), class);
            if window::window_type(w) == flatlaf::swing::window::WindowType::Utility {
                a.with_x11_window_type(vec![WindowType::Utility])
            } else if w.kind() == Kind::Dialog {
                a.with_x11_window_type(vec![WindowType::Dialog])
            } else {
                a
            }
        }
        pub fn popup(a: WindowAttributes, _owner: &Window) -> WindowAttributes {
            a.with_override_redirect(true).with_x11_window_type(vec![WindowType::PopupMenu])
        }
    }

    #[cfg(windows)]
    mod imp {
        use super::*;
        use winit::platform::windows::{CornerPreference, WindowAttributesExtWindows};
        use crate::native::windows::hwnd_of as hwnd;

        pub fn is_wayland(_el: &ActiveEventLoop) -> bool {
            false
        }
        pub fn window(a: WindowAttributes, w: Component, owner: Option<Rc<Window>>, undecorated: bool) -> WindowAttributes {
            let a = a.with_skip_taskbar(window::window_type(w) == window::WindowType::Utility);
            let a = match owner.and_then(|o| hwnd(&o)) {
                Some(h) => a.with_owner_window(h),
                None => a,
            };
            // keep shadow and rounded corners if the title bar is painted by the look and feel
            a.with_undecorated_shadow(undecorated && !is_translucent(w) && !windows::use_extended_frame()).with_corner_preference(CornerPreference::Round)
        }
        pub fn popup(a: WindowAttributes, owner: &Window) -> WindowAttributes {
            let a = match hwnd(owner) {
                Some(h) => a.with_owner_window(h),
                None => a,
            };
            a.with_skip_taskbar(true).with_undecorated_shadow(true).with_drag_and_drop(false).with_corner_preference(CornerPreference::DoNotRound)
        }
    }

    #[cfg(not(any(windows, all(unix, not(target_os = "macos")))))]
    mod imp {
        use super::*;

        pub fn is_wayland(_el: &ActiveEventLoop) -> bool {
            false
        }
        pub fn window(a: WindowAttributes, _w: Component, _owner: Option<Rc<Window>>, _undecorated: bool) -> WindowAttributes {
            a
        }
        pub fn popup(a: WindowAttributes, _owner: &Window) -> WindowAttributes {
            a
        }
    }

    pub use imp::*;
}
