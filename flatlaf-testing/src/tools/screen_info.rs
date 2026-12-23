//! Displays information about screens connected to a computer (port of `FlatScreenInfo`).

use std::fmt::Write;

use flatlaf::laf::system_properties;
use flatlaf_winit::Screen;

use super::{command_output, or_null, KdeConfig};

/// Text with information about the screens. Must be invoked on the UI thread.
pub fn screen_info() -> String {
    let screens = flatlaf_winit::screens();
    let mut s = String::new();
    let scales: Vec<String> = screens.iter().map(|s| format!("{}%", (s.scale_factor * 100.0) as i32)).collect();
    let _ = writeln!(s, "Scale factors:  {}", scales.join(" / "));
    let _ = writeln!(s, "Version:        {}", env!("CARGO_PKG_VERSION"));
    let _ = writeln!(s, "OS name:        {}", std::env::consts::OS);
    let _ = writeln!(s, "OS version:     {}", or_null(os_version()));
    let _ = writeln!(s, "OS arch:        {}", std::env::consts::ARCH);
    s += &describe(&screens);
    s += "\n\n";

    for key in [
        system_properties::UI_SCALE,
        system_properties::UI_SCALE_ENABLED,
        system_properties::UI_SCALE_ALLOW_SCALE_DOWN,
        "flatlaf.uiScale.fontSizeDivider",
    ] {
        let _ = writeln!(s, "{:<33} {}", format!("{key}:"), or_null(system_properties::get(key)));
    }
    s += "\n";

    for name in ["XDG_CURRENT_DESKTOP", "XDG_SESSION_TYPE", "GNOME_DESKTOP_SESSION_ID", "KDE_FULL_SESSION", "GDK_SCALE", "WINIT_X11_SCALE_FACTOR"] {
        let _ = writeln!(s, "{:<26} {}", format!("{name}:"), or_null(std::env::var(name).ok()));
    }
    s += "\n";

    let (kdeglobals, kcmfonts, kwinrc) = (KdeConfig::read("kdeglobals"), KdeConfig::read("kcmfonts"), KdeConfig::read("kwinrc"));
    let _ = writeln!(s, "kdeglobals: [General]  font:                  {}", or_null(kdeglobals.get("General", "font")));
    let _ = writeln!(s, "kcmfonts:   [General]  forceFontDPI:          {}", or_null(kcmfonts.get("General", "forceFontDPI")));
    let _ = writeln!(s, "kwinrc:     [Xwayland] Scale:                 {}", or_null(kwinrc.get("Xwayland", "Scale")));
    let _ = writeln!(s, "kdeglobals: [KScreen]  ScreenScaleFactors:    {}", or_null(kdeglobals.get("KScreen", "ScreenScaleFactors")));
    let _ = writeln!(s, "kdeglobals: [KScreen]  XwaylandClientsScale:  {}", or_null(kdeglobals.get("KScreen", "XwaylandClientsScale")));
    s
}

fn os_version() -> Option<String> {
    if cfg!(windows) {
        command_output("cmd", &["/c", "ver"])
    } else if cfg!(target_os = "macos") {
        command_output("sw_vers", &["-productVersion"])
    } else {
        command_output("uname", &["-r"])
    }
}

fn describe(screens: &[Screen]) -> String {
    let mut s = String::new();
    for screen in screens {
        let ((w, h), b) = (screen.size, screen.bounds);
        let _ = writeln!(s, "\nID:      {}{}", screen.name, if screen.main { " (main)" } else { "" });
        let _ = writeln!(s, "Size:    {w} x {h} / {} Bit / {} Hz", or_null(screen.bit_depth), or_null(screen.refresh_rate));
        let _ = write!(s, "Bounds:  {} x {} / x {} / y {}", b.width, b.height, b.x, b.y);
        let scale = |size: u32, user: i32| (f64::from(size) / f64::from(user.max(1)) * 1000.0).round() / 1000.0;
        let (sx, sy) = (scale(w, b.width), scale(h, b.height));
        if sx != 1.0 || sy != 1.0 {
            let _ = write!(s, "   (scale {})", if sx == sy { sx.to_string() } else { format!("{sx} / {sy}") });
        }
        let _ = writeln!(s, "\nScale:   {}", screen.scale_factor);

        // report warning if screen bounds intersects with another screen
        for other in screens.iter().filter(|o| !std::ptr::eq(*o, screen)) {
            let r = other.bounds.intersection(&b);
            if r.width > 0 && r.height > 0 {
                let _ = writeln!(s, "Warning: bounds of this screen intersect with bounds of {}", other.name);
                let _ = writeln!(s, "         this can lead to misplaced popups");
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use flatlaf::Rectangle;

    #[test]
    fn overlapping_screens() {
        let screen = |name: &str, bounds: Rectangle, scale_factor: f64| Screen {
            name: name.to_string(),
            main: name == "A",
            size: ((f64::from(bounds.width) * scale_factor) as u32, (f64::from(bounds.height) * scale_factor) as u32),
            bit_depth: Some(24),
            refresh_rate: Some(60.0),
            bounds,
            scale_factor,
        };
        let a = screen("A", Rectangle::new(0, 0, 1000, 800), 2.0);
        let text = describe(&[a.clone(), screen("B", Rectangle::new(1000, 0, 500, 500), 1.0)]);
        assert!(text.starts_with("\nID:      A (main)\nSize:    2000 x 1600 / 24 Bit / 60 Hz\nBounds:  1000 x 800 / x 0 / y 0   (scale 2)\nScale:   2\n"), "{text}");
        assert!(!text.contains("Warning"), "{text}");
        let text = describe(&[a, screen("B", Rectangle::new(900, 0, 500, 500), 1.0)]);
        assert_eq!(text.matches("Warning").count(), 2, "{text}");
    }
}
