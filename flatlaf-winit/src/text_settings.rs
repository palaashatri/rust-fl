//! Text antialiasing settings of the desktop (`awt.font.desktophints`).

use flatlaf::graphics::{TextAntialiasing, TextHints};
use flatlaf::laf::system_properties;

/// Reads the settings of the desktop, unless overridden with system property `awt.useSystemAAFontSettings`.
pub(crate) fn text_hints() -> TextHints {
    let aa = system_properties::get(system_properties::AWT_USE_SYSTEM_AA_FONT_SETTINGS).and_then(|v| TextAntialiasing::parse(&v));
    let mut hints = desktop_hints().unwrap_or_default();
    if let Some(aa) = aa {
        hints.antialiasing = aa;
    }
    hints
}

#[cfg(windows)]
fn desktop_hints() -> Option<TextHints> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, FE_FONTSMOOTHINGCLEARTYPE, FE_FONTSMOOTHINGORIENTATIONBGR, SPI_GETFONTSMOOTHING, SPI_GETFONTSMOOTHINGCONTRAST, SPI_GETFONTSMOOTHINGORIENTATION, SPI_GETFONTSMOOTHINGTYPE,
    };
    let get = |action: u32| {
        let mut value = 0u32;
        // SAFETY: these actions write one 32-bit value
        (unsafe { SystemParametersInfoW(action, 0, (&raw mut value).cast(), 0) } != 0).then_some(value)
    };
    if get(SPI_GETFONTSMOOTHING)? == 0 {
        return Some(TextHints::new(TextAntialiasing::Off));
    }
    if get(SPI_GETFONTSMOOTHINGTYPE) != Some(FE_FONTSMOOTHINGCLEARTYPE) {
        return None;
    }
    let bgr = get(SPI_GETFONTSMOOTHINGORIENTATION) == Some(FE_FONTSMOOTHINGORIENTATIONBGR);
    let mut hints = TextHints::new(if bgr { TextAntialiasing::LcdHbgr } else { TextAntialiasing::LcdHrgb });
    if let Some(contrast) = get(SPI_GETFONTSMOOTHINGCONTRAST) {
        hints.lcd_contrast = (contrast / 10).clamp(100, 250);
    }
    Some(hints)
}

/// Same settings as used by GTK and KDE applications.
#[cfg(not(any(windows, target_os = "macos")))]
fn desktop_hints() -> Option<TextHints> {
    if flatlaf::util::system_info::is_kde() {
        let config = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from).or_else(|| std::env::home_dir().map(|h| h.join(".config")))?;
        return kde_hints(&std::fs::read_to_string(config.join("kdeglobals")).ok()?);
    }
    let get = |key: &str| {
        let out = std::process::Command::new("gsettings").args(["get", "org.gnome.desktop.interface", key]).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string())
    };
    let antialiasing = get("font-antialiasing")?;
    let order = if antialiasing == "rgba" { get("font-rgba-order") } else { None };
    gnome_hints(&antialiasing, order.as_deref())
}

/// macOS does not use the subpixels of LCD screens since version 10.14.
#[cfg(target_os = "macos")]
fn desktop_hints() -> Option<TextHints> {
    None
}

#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
fn lcd_order(order: &str) -> Option<TextHints> {
    Some(TextHints::new(match order {
        "rgb" | "rgba" => TextAntialiasing::LcdHrgb,
        "bgr" => TextAntialiasing::LcdHbgr,
        "vrgb" => TextAntialiasing::LcdVrgb,
        "vbgr" => TextAntialiasing::LcdVbgr,
        _ => return None,
    }))
}

#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
fn gnome_hints(antialiasing: &str, order: Option<&str>) -> Option<TextHints> {
    match antialiasing {
        "none" => Some(TextHints::new(TextAntialiasing::Off)),
        "rgba" => lcd_order(order.unwrap_or("rgb")),
        _ => None,
    }
}

#[cfg_attr(any(windows, target_os = "macos"), allow(dead_code))]
fn kde_hints(kdeglobals: &str) -> Option<TextHints> {
    let general = kdeglobals.lines().map(str::trim).skip_while(|l| *l != "[General]").skip(1).take_while(|l| !l.starts_with('['));
    let entries: Vec<(&str, &str)> = general.filter_map(|l| l.split_once('=')).collect();
    let get = |key: &str| entries.iter().find(|e| e.0 == key).map(|e| e.1);
    if get("XftAntialias") == Some("false") {
        return Some(TextHints::new(TextAntialiasing::Off));
    }
    lcd_order(get("XftSubPixel")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_settings() {
        let hints = |aa| Some(TextHints::new(aa));
        assert_eq!(gnome_hints("grayscale", None), None);
        assert_eq!(gnome_hints("none", None), hints(TextAntialiasing::Off));
        assert_eq!(gnome_hints("rgba", Some("rgb")), hints(TextAntialiasing::LcdHrgb));
        assert_eq!(gnome_hints("rgba", Some("vbgr")), hints(TextAntialiasing::LcdVbgr));

        assert_eq!(kde_hints("[KDE]\nXftSubPixel=rgb\n[General]\nfixed=x\n"), None);
        assert_eq!(kde_hints("[General]\nXftAntialias=true\nXftSubPixel=bgr\n[KDE]\n"), hints(TextAntialiasing::LcdHbgr));
        assert_eq!(kde_hints("[General]\nXftAntialias=true\nXftSubPixel=none\n"), None);
        assert_eq!(kde_hints("[General]\nXftAntialias=false\nXftSubPixel=rgb\n"), hints(TextAntialiasing::Off));
    }
}
