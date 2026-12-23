//! Dumps settings of the desktop that have influence on the look and feel (port of `FlatDesktopPropertiesDump`).

use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::PathBuf;

use flatlaf::laf::LookAndFeel;
use flatlaf_winit::SystemTheme;

use super::{command_output, write_file, KdeConfig};

/// Writes the settings to `<current folder>/dumps/desktop-properties`. Must be invoked on the UI thread.
pub fn dump() -> Result<PathBuf, String> {
    let scale = flatlaf_winit::screens().iter().find(|s| s.main).map_or(1.0, |s| s.scale_factor);
    let mut s = String::new();
    let _ = writeln!(s, "Version:        {}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(s, "OS:             {}", std::env::consts::OS);
    let _ = writeln!(s, "\nScreen scale:   {scale:?}\n");
    for (key, value) in properties() {
        let _ = writeln!(s, "{key:<40} {value}");
    }
    let os = match std::env::consts::OS {
        "windows" => "win",
        "macos" => "mac",
        os => os,
    };
    let file = PathBuf::from("dumps/desktop-properties").join(format!("desktop-properties-{os}--{scale:?}s.txt"));
    write_file(&file, &s)?;
    Ok(file)
}

fn properties() -> BTreeMap<String, String> {
    let mut p = BTreeMap::new();
    let mut put = |key: &str, value: Option<String>| {
        if let Some(v) = value {
            p.insert(key.to_string(), v);
        }
    };

    // used by the look and feel
    let theme = flatlaf_winit::system_theme().map(|t| if t == SystemTheme::Dark { "dark" } else { "light" });
    put("flatlaf.systemTheme", theme.map(String::from));
    put("flatlaf.textHints", Some(format!("{:?}", flatlaf::graphics::default_text_hints())));
    let defaults = flatlaf::laf::themes::FlatLightLaf::new().get_defaults();
    let font = defaults.get_raw("defaultFont").and_then(|v| v.as_font().cloned());
    put("flatlaf.defaultFont", font.map(|f| format!("{} {} {}", f.family(), f.style_name(), f.size())));

    if cfg!(windows) {
        const DESKTOP: &str = r"HKCU\Control Panel\Desktop";
        const PERSONALIZE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        const DWM: &str = r"HKCU\Software\Microsoft\Windows\DWM";
        for (path, name) in [
            (DESKTOP, "FontSmoothing"),
            (DESKTOP, "FontSmoothingGamma"),
            (DESKTOP, "FontSmoothingOrientation"),
            (DESKTOP, "FontSmoothingType"),
            (DESKTOP, "MenuShowDelay"),
            (DESKTOP, "UserPreferencesMask"),
            (DESKTOP, "WheelScrollLines"),
            (DESKTOP, "Win8DpiScaling"),
            (DESKTOP, "LogPixels"),
            (r"HKCU\Software\Microsoft\Accessibility", "TextScaleFactor"),
            (PERSONALIZE, "AppsUseLightTheme"),
            (PERSONALIZE, "SystemUsesLightTheme"),
            (PERSONALIZE, "ColorPrevalence"),
            (PERSONALIZE, "EnableTransparency"),
            (DWM, "AccentColor"),
            (DWM, "ColorizationColor"),
            (DWM, "ColorizationColorBalance"),
            (DWM, "ColorPrevalence"),
        ] {
            let out = command_output("reg", &["query", path, "/v", name]);
            put(&format!("win.{}.{name}", path.rsplit('\\').next().unwrap_or("").replace(' ', "")), out.and_then(|o| registry_value(&o, name)));
        }
    } else if cfg!(target_os = "macos") {
        for name in [
            "AppleInterfaceStyle",
            "AppleInterfaceStyleSwitchesAutomatically",
            "AppleAccentColor",
            "AppleHighlightColor",
            "AppleAntiAliasingThreshold",
            "AppleFontSmoothing",
            "AppleScrollerPagingBehavior",
            "AppleShowScrollBars",
            "AppleKeyboardUIMode",
            "AppleActionOnDoubleClick",
            "NSWindowResizeTime",
        ] {
            put(&format!("apple.{name}"), command_output("defaults", &["read", "-g", name]));
        }
    } else {
        let settings = command_output("gsettings", &["list-recursively", "org.gnome.desktop.interface"]).unwrap_or_default();
        for line in settings.lines() {
            // "<schema> <key> <value>"
            let mut parts = line.splitn(3, ' ');
            if let (Some(_), Some(key), Some(value)) = (parts.next(), parts.next(), parts.next()) {
                put(&format!("gnome.{key}"), Some(value.trim_matches('\'').to_string()));
            }
        }
        let kdeglobals = KdeConfig::read("kdeglobals");
        for (group, key) in [
            ("General", "font"),
            ("General", "fixed"),
            ("General", "ColorScheme"),
            ("General", "AccentColor"),
            ("General", "XftAntialias"),
            ("General", "XftSubPixel"),
            ("General", "XftHintStyle"),
            ("KDE", "widgetStyle"),
            ("KDE", "SingleClick"),
            ("KScreen", "ScreenScaleFactors"),
        ] {
            put(&format!("kde.{group}.{key}"), kdeglobals.get(group, key));
        }
    }
    p
}

/// Value in the output of `reg query`: `    <name>    <type>    <value>`.
fn registry_value(output: &str, name: &str) -> Option<String> {
    let line = output.lines().map(str::trim).find_map(|l| l.strip_prefix(name).filter(|r| r.starts_with(' ')))?;
    Some(line.trim().split_once("    ")?.1.trim().to_string())
}

#[test]
fn registry() {
    let out = "\r\nHKEY_CURRENT_USER\\Control Panel\\Desktop\r\n    FontSmoothing    REG_SZ    2\r\n\r\n";
    assert_eq!(registry_value(out, "FontSmoothing").as_deref(), Some("2"));
    assert_eq!(registry_value(out, "Font"), None);
}
