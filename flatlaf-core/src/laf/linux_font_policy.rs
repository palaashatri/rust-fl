//! Default font on Linux (port of `com.formdev.flatlaf.LinuxFontPolicy`).
//!
//! On GNOME (and most other desktops) the font is read from
//! `gsettings get org.gnome.desktop.interface font-name`; on KDE from `kdeglobals`.

use crate::util::font::Font;
use crate::util::system_info;

pub(crate) fn get_font() -> Font {
    if system_info::is_kde() {
        get_kde_font()
    } else {
        get_gnome_font()
    }
}

fn gnome_font_name() -> Option<String> {
    if let Ok(v) = std::env::var("FLATLAF_GTK_FONT_NAME") {
        return Some(v);
    }
    let out = std::process::Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "font-name"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn get_gnome_font() -> Font {
    let font_name = gnome_font_name().unwrap_or_else(|| "sans 10".to_string());

    let mut family = String::new();
    let mut style = Font::PLAIN;
    let mut dsize = 10.0f64;

    for word in font_name.split_whitespace() {
        let mut word = word.to_string();
        if word.ends_with(',') {
            word = word[..word.len() - 1].trim().to_string();
        }
        let lword = word.to_lowercase();
        if lword == "italic" || lword == "oblique" {
            style |= Font::ITALIC;
        } else if lword == "bold" {
            style |= Font::BOLD;
        } else if word.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            if let Ok(d) = word.parse::<f64>() {
                dsize = d;
            }
        } else {
            if lword.starts_with("semi-") || lword.starts_with("demi-") {
                word = format!("{}{}", &word[..4], &word[5..]);
            } else if lword.starts_with("extra-") || lword.starts_with("ultra-") {
                word = format!("{}{}", &word[..5], &word[6..]);
            }
            family = if family.is_empty() { word } else { format!("{} {}", family, word) };
        }
    }

    if family.starts_with("Ubuntu") && !super::system_properties::get_boolean(super::system_properties::USE_UBUNTU_FONT, false) {
        family = "Liberation Sans".to_string();
    }

    // the Rust port relies on system scaling (like Java 9+): pango points to pixels
    dsize *= 96.0 / 72.0;
    let size = ((dsize + 0.5) as i32).max(1);

    if let Some(logical) = map_fc_name(&family.to_lowercase()) {
        family = logical.to_string();
    }

    create_font_ex(&family, style, size)
}

fn create_font_ex(family: &str, mut style: i32, size: i32) -> Font {
    let mut family = family.to_string();
    loop {
        let font = super::create_composite_font(&family, style, size);
        if family == Font::DIALOG || font.family() != Font::DIALOG {
            return font;
        }
        let Some(index) = family.rfind(' ') else { return super::create_composite_font(Font::DIALOG, style, size) };
        let last = family[index + 1..].to_lowercase();
        if last.contains("bold") || last.contains("heavy") || last.contains("black") {
            style |= Font::BOLD;
        }
        family.truncate(index);
    }
}

fn map_fc_name(name: &str) -> Option<&'static str> {
    match name {
        "sans" | "sans-serif" => Some("sansserif"),
        "serif" => Some("serif"),
        "monospace" => Some("monospaced"),
        _ => None,
    }
}

fn get_kde_font() -> Font {
    let kdeglobals = read_config("kdeglobals");
    let kcmfonts = read_config("kcmfonts");
    let kwinrc = read_config("kwinrc");

    let general_font = get_config_entry(&kdeglobals, "General", "font");
    let force_font_dpi = get_config_entry(&kcmfonts, "General", "forceFontDPI");
    let scale = get_config_entry(&kwinrc, "Xwayland", "Scale");

    let mut family = "sansserif".to_string();
    let mut style = Font::PLAIN;
    let mut size = 10;

    if let Some(gf) = general_font {
        let strs: Vec<&str> = gf.split(',').collect();
        let parsed = (|| -> Option<()> {
            family = strs.first()?.to_string();
            size = strs.get(1)?.parse().ok()?;
            let weight: i32 = strs.get(4)?.parse().ok()?;
            let bold_weight = if strs.len() >= 16 { 700 } else { 75 };
            if weight >= bold_weight {
                style |= Font::BOLD;
            }
            if strs.get(5) == Some(&"1") {
                style |= Font::ITALIC;
            }
            Some(())
        })();
        if parsed.is_none() {
            crate::util::logging::config(&format!("FlatLaf: Failed to parse 'font={}'.", gf));
        }
    }

    // system scaling is done by the windowing backend, so forceFontDPI is not used
    let _ = force_font_dpi;
    let dpi = 96.0;

    let mut xwayland_scale = 1.0f64;
    if let Some(s) = scale {
        if let Ok(v) = s.parse::<f64>() {
            if v > 0.0 {
                xwayland_scale = v;
            }
        }
    }

    let font_scale = (dpi / 72.0) * xwayland_scale;
    let size = ((size as f64 * font_scale + 0.5) as i32).max(1);
    super::create_composite_font(&family, style, size)
}

fn read_config(filename: &str) -> Vec<String> {
    let Some(home) = std::env::var_os("HOME") else { return Vec::new() };
    let home = std::path::PathBuf::from(home);
    for dir in [".config", ".kde4/share/config", ".kde/share/config"] {
        let file = home.join(dir).join(filename);
        if file.is_file() {
            return std::fs::read_to_string(file).map(|s| s.lines().map(String::from).collect()).unwrap_or_default();
        }
    }
    Vec::new()
}

fn get_config_entry(config: &[String], group: &str, key: &str) -> Option<String> {
    let mut in_group = false;
    for line in config {
        if !in_group {
            if line.starts_with('[') && line.len() >= group.len() + 2 && line[1..].starts_with(group) && line.as_bytes()[group.len() + 1] == b']' {
                in_group = true;
            }
        } else {
            if line.starts_with('[') {
                return None;
            }
            if line.len() >= key.len() + 2 && line.starts_with(key) && line.as_bytes()[key.len()] == b'=' {
                return Some(line[key.len() + 1..].to_string());
            }
        }
    }
    None
}
