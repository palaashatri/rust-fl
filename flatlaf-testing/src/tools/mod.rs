//! Development tools (see `flatlaf-tools --help`).

pub mod desktop_properties;
pub mod ij_themes;
pub mod screen_info;
pub mod ui_defaults_dump;
pub mod ui_defaults_keys;

use std::path::{Path, PathBuf};

/// Root folder of the repository.
pub fn root_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Writes a file and creates its folder if necessary.
pub fn write_file(file: &Path, content: &str) -> Result<(), String> {
    let write = || {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(file, content)
    };
    write().map_err(|e: std::io::Error| format!("{}: {e}", file.display()))
}

/// First part of a key; used to group keys.
fn key_prefix(key: &str) -> &str {
    match key.find('.') {
        Some(i) if i > 0 => &key[..i],
        _ => key.strip_suffix("UI").unwrap_or(""),
    }
}

/// Text of an optional value in the format of Java.
fn or_null<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or("null".to_string(), |v| v.to_string())
}

/// Entries of a KDE config file.
struct KdeConfig(Vec<String>);

impl KdeConfig {
    /// Reads a file in the configuration folder of KDE 5 or later, 4 or 3.
    fn read(filename: &str) -> KdeConfig {
        let home = std::env::home_dir().unwrap_or_default();
        let file = [".config", ".kde4/share/config", ".kde/share/config"].iter().map(|d| home.join(d).join(filename)).find(|f| f.is_file());
        KdeConfig(file.and_then(|f| std::fs::read(f).ok()).map(|b| String::from_utf8_lossy(&b).lines().map(String::from).collect()).unwrap_or_default())
    }
    fn get(&self, group: &str, key: &str) -> Option<String> {
        let header = format!("[{group}]");
        let entries = self.0.iter().skip_while(|l| !l.starts_with(&header)).skip(1).take_while(|l| !l.starts_with('['));
        entries.filter_map(|l| l.split_once('=')).find(|(k, _)| *k == key).map(|(_, v)| v.to_string())
    }
}

/// Output of a program; `None` if it is not installed or failed.
fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(program).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes() {
        assert_eq!(["Button.arc", "ButtonUI", "activeCaption", ".x"].map(key_prefix), ["Button", "Button", "", ""]);
    }

    #[test]
    fn kde_config() {
        let c = KdeConfig("[KDE]\nfont=a\n[General]\nfontx=1\nfont=Noto Sans,10\n[Icons]\nTheme=b".lines().map(String::from).collect());
        assert_eq!(c.get("General", "font").as_deref(), Some("Noto Sans,10"));
        assert_eq!(c.get("General", "Theme"), None);
        assert_eq!(c.get("Other", "font"), None);
    }
}
