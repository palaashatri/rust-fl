//! Preferences of the demo.

use std::cell::{Cell, RefCell};
use std::net::{Ipv4Addr, UdpSocket};
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use flatlaf::laf::intellij_theme::IntelliJTheme;
use flatlaf::laf::themes::{create_core_laf, FlatLightLaf};
use flatlaf::laf::{self, system_properties, FlatLaf, FlatPropertiesLaf};
use flatlaf::util::logging;
use flatlaf_extras::prefs::Preferences;

use crate::prelude::*;

pub const KEY_LAF_CLASS_NAME: &str = "lafClassName";
pub const KEY_LAF_THEME_FILE: &str = "lafThemeFile";
pub const KEY_SYSTEM_SCALE_FACTOR: &str = "systemScaleFactor";
pub const KEY_LAF_SYNC: &str = "lafSync";

/// Class names of look and feels that are loaded from a file.
pub const PROPERTIES_LAF: &str = "com.formdev.flatlaf.FlatPropertiesLaf";
pub const THEME_LAF: &str = "com.formdev.flatlaf.IntelliJTheme$ThemeLaf";

thread_local! {
    static STATE: RefCell<Option<Preferences>> = const { RefCell::new(None) };
    static SYNC: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
    static NOTIFY_ENABLED: Cell<bool> = const { Cell::new(true) };
}

pub fn init(root: &str) {
    init_with(Preferences::user_node(root));
}
pub fn init_with(p: Preferences) {
    STATE.with(|s| *s.borrow_mut() = Some(p));
}
/// Preferences of the application (in memory if not initialized).
pub fn state() -> Preferences {
    STATE.with(|s| s.borrow_mut().get_or_insert_with(Preferences::in_memory).clone())
}

/// Creates a core theme or a bundled IntelliJ theme.
pub fn create_laf(class_name: &str) -> Option<FlatLaf> {
    create_core_laf(class_name).or_else(|| flatlaf_intellij_themes::create_by_name(class_name))
}

/// `UIManager.setLookAndFeel( className )`
pub fn set_look_and_feel(class_name: &str) -> Result<(), String> {
    let laf = create_laf(class_name).ok_or_else(|| format!("Look and feel '{class_name}' not found."))?;
    laf::setup(Rc::new(laf));
    Ok(())
}

/// Loads a theme from a `.properties` or `.theme.json` file.
pub fn load_theme_file(file: &Path) -> Result<FlatLaf, String> {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    match name.strip_suffix(".properties") {
        Some(name) => FlatPropertiesLaf::from_file(name, file),
        None => IntelliJTheme::from_file(file).map(IntelliJTheme::create_laf),
    }
    .map_err(|e| e.to_string())
}

/// Enables the look and feel given in the command line or the last used one.
pub fn setup_laf(args: &[String]) {
    let r = match args.first() {
        Some(a) => set_look_and_feel(a),
        None => restore_laf(),
    };
    if let Err(e) = r {
        logging::severe(&e);
        FlatLightLaf::setup();
    }
    ui_manager::add_property_change_listener(|name, _, _| {
        if name == "lookAndFeel" {
            if let Some(l) = ui_manager::look_and_feel() {
                state().put(KEY_LAF_CLASS_NAME, &l.class_name());
            }
            notify_laf_change();
        }
    });
}

fn restore_laf() -> Result<(), String> {
    let class_name = state().get_or(KEY_LAF_CLASS_NAME, FlatLightLaf::CLASS_NAME);
    if class_name == PROPERTIES_LAF || class_name == THEME_LAF {
        let file = state().get_or(KEY_LAF_THEME_FILE, "");
        if file.is_empty() {
            FlatLightLaf::setup();
        } else {
            laf::setup(Rc::new(load_theme_file(Path::new(&file))?));
        }
        return Ok(());
    }
    set_look_and_feel(&class_name)
}

//---- system scale factor ----

/// Uses the saved scale factor. Must be invoked before the first window is shown.
pub fn init_system_scale() {
    if system_properties::get(system_properties::UI_SCALE).is_some() {
        return;
    }
    if let Some(f) = state().get(KEY_SYSTEM_SCALE_FACTOR) {
        println!("FlatLaf: setting '{}' to {f}", system_properties::UI_SCALE);
        println!("         use 'Alt+Shift+F1...12' to change it to 1x...4x");
        system_properties::set(system_properties::UI_SCALE, &f);
    }
}

/// Registers Alt+Shift+F1, F2, ... to change the scale factor.
pub fn register_system_scale_factors(frame: Component) {
    let factors: &[&str] = &["", "1", "1.25", "1.5", "1.75", "2", "2.25", "2.5", "2.75", "3", "3.5", "4"];
    for (i, f) in factors.iter().enumerate() {
        register_key(window::content_pane(frame), &format!("alt shift F{}", i + 1), move || apply_system_scale_factor(frame, f));
    }
}

fn apply_system_scale_factor(frame: Component, factor: &'static str) {
    let message = format!("Change system scale factor to {} and exit?", if factor.is_empty() { "default" } else { factor });
    let title = frame.prop_str("title").unwrap_or_default();
    option_pane::show_confirm_dialog(Some(frame), message.as_str(), Some(&title), YES_NO_OPTION, QUESTION_MESSAGE, move |v| {
        if v == YES_OPTION {
            state().put_or_remove(KEY_SYSTEM_SCALE_FACTOR, factor, "");
            flatlaf_winit::exit();
        }
    });
}

//---- synchronization of the theme between running applications ----

const MULTICAST_ADDRESS: Ipv4Addr = Ipv4Addr::new(224, 63, 31, 41);
const MULTICAST_PORT: u16 = 36584;

/// Identifies this process in messages.
fn process_id() -> u64 {
    static ID: OnceLock<u64> = OnceLock::new();
    *ID.get_or_init(|| {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        (t.as_nanos() as u64) ^ (u64::from(std::process::id()) << 32)
    })
}

/// Registers Alt+Shift+S to enable or disable the synchronization.
pub fn init_laf_sync(frame: Component) {
    register_key(window::content_pane(frame), "alt shift S", || {
        let enabled = !state().get_bool(KEY_LAF_SYNC, false);
        state().put_bool(KEY_LAF_SYNC, enabled);
        if enabled {
            listen_to_laf_change();
        } else if let Some(stop) = SYNC.take() {
            stop.store(true, Ordering::Relaxed);
        }
    });
    if state().get_bool(KEY_LAF_SYNC, false) {
        println!("FlatLaf: theme sync enabled; use Alt+Shift+S to disable it");
        listen_to_laf_change();
    }
}

fn listen_to_laf_change() {
    let Some(ui) = flatlaf_winit::ui_thread() else { return };
    if SYNC.with(|s| s.borrow().is_some()) {
        return;
    }
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, MULTICAST_PORT)).and_then(|s| {
        s.join_multicast_v4(&MULTICAST_ADDRESS, &Ipv4Addr::UNSPECIFIED)?;
        s.set_read_timeout(Some(Duration::from_millis(500)))?;
        Ok(s)
    });
    let socket = match socket {
        Ok(s) => s,
        Err(e) => return logging::severe(&format!("FlatLaf: theme sync failed: {e}")),
    };
    let stop = Arc::new(AtomicBool::new(false));
    SYNC.set(Some(stop.clone()));
    std::thread::spawn(move || {
        let mut buffer = [0; 8];
        while !stop.load(Ordering::Relaxed) {
            if !matches!(socket.recv(&mut buffer), Ok(8)) || u64::from_be_bytes(buffer) == process_id() {
                continue;
            }
            let sent = ui.invoke_later(|| {
                // read preferences written by the other process
                init(crate::PREFS_ROOT_PATH);
                NOTIFY_ENABLED.set(false);
                match restore_laf() {
                    Ok(()) => laf::update_ui(),
                    Err(e) => logging::severe(&e),
                }
                NOTIFY_ENABLED.set(true);
            });
            if !sent {
                break;
            }
        }
    });
}

fn notify_laf_change() {
    if !NOTIFY_ENABLED.get() || SYNC.with(|s| s.borrow().is_none()) {
        return;
    }
    invoke_later(|| {
        let r = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).and_then(|s| s.send_to(&process_id().to_be_bytes(), (MULTICAST_ADDRESS, MULTICAST_PORT)));
        if let Err(e) = r {
            logging::severe(&format!("FlatLaf: theme sync failed: {e}"));
        }
    });
}
