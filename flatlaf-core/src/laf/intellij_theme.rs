//! IntelliJ `.theme.json` themes (port of `com.formdev.flatlaf.IntelliJTheme`).
//!
//! Converts IntelliJ Platform theme files to FlatLaf UI defaults.

use super::{FlatLaf, ThemeSource};
use crate::defaults::loader;
use crate::defaults::properties::Properties;
use crate::json::{self, Json};
use crate::util::system_info;
use indexmap::IndexMap;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::OnceLock;

/// A parsed IntelliJ theme.
#[derive(Clone, Debug)]
pub struct IntelliJTheme {
    pub name: String,
    pub dark: bool,
    pub author: String,
    json_colors: Option<IndexMap<String, String>>,
    json_ui: Option<IndexMap<String, Json>>,
    json_icons: Option<IndexMap<String, Json>>,
    named_colors: std::cell::RefCell<HashMap<String, String>>,
}

impl IntelliJTheme {
    /// Parses an IntelliJ theme from JSON text.
    pub fn parse(text: &str) -> Result<IntelliJTheme, json::ParseError> {
        let json = json::parse(text)?;
        let name = json.get("name").and_then(Json::as_str).unwrap_or("").to_string();
        let dark = json.get("dark").and_then(Json::as_str).is_some_and(|s| s.eq_ignore_ascii_case("true"));
        let author = json.get("author").and_then(Json::as_str).unwrap_or("").to_string();
        let json_colors = json.get("colors").and_then(Json::as_object).map(|m| {
            m.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect()
        });
        let json_ui = json.get("ui").and_then(Json::as_object).cloned();
        let json_icons = json.get("icons").and_then(Json::as_object).cloned();
        Ok(IntelliJTheme { name, dark, author, json_colors, json_ui, json_icons, named_colors: Default::default() })
    }

    /// Loads an IntelliJ theme from a file.
    pub fn from_file(path: impl AsRef<std::path::Path>) -> std::io::Result<IntelliJTheme> {
        let text = std::fs::read_to_string(path)?;
        IntelliJTheme::parse(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))
    }

    /// Creates a look and feel for this theme (port of `IntelliJTheme.createLaf()`).
    pub fn create_laf(self) -> FlatLaf {
        let name = self.name.clone();
        self.create_laf_with_class(&name, "com.formdev.flatlaf.IntelliJTheme$ThemeLaf", &[])
    }

    /// Creates a look and feel with a specific name and class name (used by the bundled IntelliJ themes,
    /// e.g. `com.formdev.flatlaf.intellijthemes.FlatArcIJTheme`). `extra_classes` are additional
    /// classes whose properties are loaded after `IntelliJTheme$ThemeLaf`.
    pub fn create_laf_with_class(self, name: &str, class_name: &str, extra_classes: &[&str]) -> FlatLaf {
        let dark = self.dark;
        let mut classes: Vec<String> = vec![
            "FlatLaf".into(),
            if dark { "FlatDarkLaf" } else { "FlatLightLaf" }.into(),
            if dark { "FlatDarculaLaf" } else { "FlatIntelliJLaf" }.into(),
            "IntelliJTheme$ThemeLaf".into(),
        ];
        classes.extend(extra_classes.iter().map(|s| s.to_string()));
        FlatLaf::new_with_source(name, class_name, dark, classes, ThemeSource::IntelliJ(Rc::new(self)))
    }

    /// Parses JSON text and sets the theme as current look and feel.
    pub fn setup(text: &str) -> bool {
        match IntelliJTheme::parse(text) {
            Ok(t) => t.create_laf().setup(),
            Err(e) => {
                crate::util::logging::severe(&format!("FlatLaf: Failed to load IntelliJ theme ({})", e));
                false
            }
        }
    }

    /// Applies the theme to properties (port of `IntelliJTheme.applyProperties()`).
    pub(crate) fn apply_properties(&self, properties: &mut Properties) {
        let Some(json_ui) = &self.json_ui else { return };
        let dark = self.dark;
        PUT_FILTER.with(|f| *f.borrow_mut() = Some(loader::PrefixFilter::new(dark)));
        struct ResetFilter;
        impl Drop for ResetFilter {
            fn drop(&mut self) {
                PUT_FILTER.with(|f| *f.borrow_mut() = None);
            }
        }
        let _reset = ResetFilter;

        put(properties, "Component.isIntelliJTheme", Some("true"));
        put(properties, "Button.paintShadow", Some("true"));
        put(properties, "Button.shadowWidth", Some(if dark { "2" } else { "1" }));

        let mut theme_specific = self.remove_theme_specific_props(properties);
        let mut json_ui_keys: HashSet<String> = HashSet::new();

        self.load_named_colors(properties, &mut json_ui_keys);

        for (k, v) in json_ui {
            self.apply(k, v, properties, &mut json_ui_keys);
        }

        copy_if_set_in_json(properties, &json_ui_keys, "@background", &["Panel.background", "*.background"]);
        copy_if_set_in_json(properties, &json_ui_keys, "@foreground", &["CheckBox.foreground", "*.foreground"]);
        copy_if_set_in_json(
            properties,
            &json_ui_keys,
            "@accentBaseColor",
            &["ColorPalette.accent", "ColorPalette.accentColor", "ProgressBar.foreground", "*.selectionBackground"],
        );
        copy_if_set_in_json(properties, &json_ui_keys, "@accentUnderlineColor", &["*.underlineColor", "TabbedPane.underlineColor"]);
        copy_if_set_in_json(properties, &json_ui_keys, "@selectionBackground", &["*.selectionBackground"]);
        copy_if_set_in_json(properties, &json_ui_keys, "@selectionForeground", &["*.selectionForeground"]);
        copy_if_set_in_json(properties, &json_ui_keys, "@selectionInactiveBackground", &["*.selectionInactiveBackground"]);
        copy_if_set_in_json(properties, &json_ui_keys, "@selectionInactiveForeground", &["*.selectionInactiveForeground"]);

        self.apply_icons_color_palette(properties);
        self.apply_check_box_colors(properties);

        // copy values
        for (dst, src) in tables().ui_key_copying.iter() {
            if let Some(v) = properties.get(src).map(String::from) {
                put(properties, dst, Some(&v));
            }
        }

        // IDEA does not paint button background if disabled, but FlatLaf does
        put(properties, "Button.disabledBackground", Some("@disabledBackground"));
        put(properties, "ToggleButton.disabledBackground", Some("@disabledBackground"));

        fix_start_end(properties, &json_ui_keys, "Button.startBackground", "Button.endBackground", "Button.background");
        fix_start_end(properties, &json_ui_keys, "Button.startBorderColor", "Button.endBorderColor", "Button.borderColor");
        fix_start_end(properties, &json_ui_keys, "Button.default.startBackground", "Button.default.endBackground", "Button.default.background");
        fix_start_end(properties, &json_ui_keys, "Button.default.startBorderColor", "Button.default.endBorderColor", "Button.default.borderColor");

        // IDEA uses TextField.background for editable ComboBox and Spinner
        let tf_bg = get(properties, &theme_specific, "TextField.background");
        put(properties, "ComboBox.editableBackground", tf_bg.as_deref());
        put(properties, "Spinner.background", tf_bg.as_deref());

        put_all(
            properties,
            tf_bg.as_deref(),
            &["EditorPane.background", "FormattedTextField.background", "PasswordField.background", "TextArea.background", "TextPane.background"],
        );
        let sel_bg = get(properties, &theme_specific, "TextField.selectionBackground");
        put_all(
            properties,
            sel_bg.as_deref(),
            &[
                "EditorPane.selectionBackground",
                "FormattedTextField.selectionBackground",
                "PasswordField.selectionBackground",
                "TextArea.selectionBackground",
                "TextPane.selectionBackground",
            ],
        );
        let sel_fg = get(properties, &theme_specific, "TextField.selectionForeground");
        put_all(
            properties,
            sel_fg.as_deref(),
            &[
                "EditorPane.selectionForeground",
                "FormattedTextField.selectionForeground",
                "PasswordField.selectionForeground",
                "TextArea.selectionForeground",
                "TextPane.selectionForeground",
            ],
        );

        put_all(
            properties,
            Some("@disabledBackground"),
            &[
                "ComboBox.disabledBackground",
                "EditorPane.disabledBackground",
                "EditorPane.inactiveBackground",
                "FormattedTextField.disabledBackground",
                "FormattedTextField.inactiveBackground",
                "PasswordField.disabledBackground",
                "PasswordField.inactiveBackground",
                "Spinner.disabledBackground",
                "TextArea.disabledBackground",
                "TextArea.inactiveBackground",
                "TextField.disabledBackground",
                "TextField.inactiveBackground",
                "TextPane.disabledBackground",
                "TextPane.inactiveBackground",
            ],
        );

        put(
            properties,
            "Desktop.background",
            Some(if dark { "lighten($Panel.background,5%)" } else { "darken($Panel.background,5%)" }),
        );

        // limit tree row height
        let row_height: i32 = properties.get("Tree.rowHeight").and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        if row_height > 22 {
            put(properties, "Tree.rowHeight", Some("22"));
        }

        // theme specific wildcard replacements
        let mut wildcard_props: Vec<(String, String)> = Vec::new();
        theme_specific.retain(|k, v| {
            if k.starts_with("*.") {
                wildcard_props.push((k.clone(), v.clone()));
                false
            } else {
                true
            }
        });
        for (k, v) in &wildcard_props {
            apply_wildcard(properties, k, v);
        }

        // apply theme specific properties at the end to allow overwriting
        for (key, value) in theme_specific.iter() {
            let mut value = value.clone();
            if key.starts_with("[style]") {
                if let Some(old) = properties.get(key) {
                    value = format!("{}; {}", old, value);
                }
            }
            put(properties, key, Some(&value));
        }
    }

    fn remove_theme_specific_props(&self, properties: &mut Properties) -> IndexMap<String, String> {
        let keys: Vec<String> = properties.keys().filter(|k| k.starts_with('{')).cloned().collect();

        let name = self.name.replace(' ', "_");
        let author = self.author.replace(' ', "_");
        let prefixes = [
            format!("{{{}}}", name),
            format!("{{{}---{}}}", name, author),
            format!("{{author-{}}}", author),
            if self.dark { "{*-dark}".to_string() } else { "{*-light}".to_string() },
            "{*}".to_string(),
        ];
        let mut maps: Vec<IndexMap<String, String>> = vec![IndexMap::new(); prefixes.len()];
        for key in keys {
            let value = properties.remove(&key).unwrap_or_default();
            for (i, prefix) in prefixes.iter().enumerate() {
                if let Some(rest) = key.strip_prefix(prefix.as_str()) {
                    maps[i].insert(rest.to_string(), value);
                    break;
                }
            }
        }
        let mut result = IndexMap::new();
        for m in maps.into_iter().rev() {
            for (k, v) in m {
                result.insert(k, v);
            }
        }
        result
    }

    fn load_named_colors(&self, properties: &mut Properties, json_ui_keys: &mut HashSet<String>) {
        let Some(colors) = &self.json_colors else { return };
        let mut named = self.named_colors.borrow_mut();
        named.clear();
        for (key, value) in colors {
            if can_parse_color(value) {
                named.insert(key.clone(), value.clone());
                let ui_key = format!("ColorPalette.{}", key);
                put(properties, &ui_key, Some(value));
                json_ui_keys.insert(ui_key);
            }
        }
    }

    fn apply(&self, key: &str, value: &Json, properties: &mut Properties, json_ui_keys: &mut HashSet<String>) {
        match value {
            Json::Object(map) => {
                if map.contains_key("os.default") || map.contains_key("os.windows") || map.contains_key("os.mac") || map.contains_key("os.linux") {
                    let os_key = match system_info::platform() {
                        system_info::Platform::Windows => Some("os.windows"),
                        system_info::Platform::MacOS => Some("os.mac"),
                        system_info::Platform::Linux => Some("os.linux"),
                        _ => None,
                    };
                    if let Some(v) = os_key.and_then(|k| map.get(k)) {
                        self.apply(key, v, properties, json_ui_keys);
                    } else if let Some(v) = map.get("os.default") {
                        self.apply(key, v, properties, json_ui_keys);
                    }
                } else {
                    for (k, v) in map {
                        self.apply(&format!("{}.{}", key, k), v, properties, json_ui_keys);
                    }
                }
            }
            _ => {
                let value_str = match value {
                    Json::Str(s) => s.clone(),
                    Json::Array(a) => format!("{:?}", a),
                    Json::Object(_) => unreachable!(),
                };
                if value_str.is_empty() {
                    return;
                }

                if key.ends_with(".border")
                    || key.ends_with(".rowHeight")
                    || key == "ComboBox.padding"
                    || key == "Spinner.padding"
                    || key == "Tree.leftChildIndent"
                    || key == "Tree.rightChildIndent"
                {
                    return;
                }
                if key.ends_with("Icon") {
                    return;
                }

                let t = tables();
                let key: String = t.ui_key_mapping.get(key).cloned().unwrap_or_else(|| key.to_string());
                if key.is_empty() {
                    return;
                }

                if let Some(dot) = key.find('.') {
                    if dot > 0 && t.excludes_starts_with.contains(&key[..dot + 1]) {
                        return;
                    }
                    if let Some(dot2) = key[dot + 1..].find('.').map(|i| i + dot + 1) {
                        if t.excludes_starts_with.contains(&key[..dot2 + 1]) {
                            return;
                        }
                    }
                }
                if UI_KEY_EXCLUDES_CONTAINS.iter().any(|s| key.contains(s)) {
                    return;
                }
                if UI_KEY_DO_NOT_OVERRIDE.contains(&key.as_str()) && json_ui_keys.contains(&key) {
                    return;
                }

                json_ui_keys.insert(key.clone());

                let mut value_str = value_str.trim().to_string();
                let mut ui_value = self.named_colors.borrow().get(&value_str).cloned();

                if ui_value.is_none() {
                    if !value_str.starts_with('#') && (key.ends_with("ground") || key.ends_with("Color")) {
                        value_str = fix_color_if_valid(&format!("#{}", value_str), &value_str);
                    } else if let Some(rest) = value_str.strip_prefix("##") {
                        value_str = fix_color_if_valid(&format!("#{}", rest), &value_str);
                    } else if key.ends_with(".border") || key.ends_with("Border") {
                        let mut parts: Vec<String> = value_str.split(',').map(String::from).collect();
                        if parts.len() == 5 && !parts[4].starts_with('#') {
                            parts[4] = format!("#{}", parts[4]);
                            value_str = parts.join(",");
                        }
                    }

                    match loader::parse_value(&key, &value_str, None) {
                        Ok(_) => ui_value = Some(value_str),
                        Err(ex) => {
                            loader::log_parse_error(&key, &value_str, &ex, true);
                            return;
                        }
                    }
                }
                let ui_value = ui_value.unwrap();

                if apply_wildcard(properties, &key, &ui_value) {
                    return;
                }
                put(properties, &key, Some(&ui_value));
            }
        }
    }

    fn apply_icons_color_palette(&self, properties: &mut Properties) {
        let Some(palette) = self.json_icons.as_ref().and_then(|i| i.get("ColorPalette")).and_then(Json::as_object) else { return };
        for (key, value) in palette {
            let Some(value) = value.as_str() else { continue };
            if key.starts_with("Checkbox.") || key.starts_with('#') {
                continue;
            }
            let key = if self.dark { key.strip_suffix(".Dark").unwrap_or(key) } else { key };
            if let Some(color) = self.to_color(value) {
                put(properties, key, Some(&color));
            }
        }
    }

    fn to_color(&self, value: &str) -> Option<String> {
        let mut value = value.to_string();
        if let Some(rest) = value.strip_prefix("##") {
            value = fix_color_if_valid(&format!("#{}", rest), &value);
        }
        if let Some(c) = self.named_colors.borrow().get(&value) {
            return Some(c.clone());
        }
        if can_parse_color(&value) {
            Some(value)
        } else {
            None
        }
    }

    fn apply_check_box_colors(&self, properties: &mut Properties) {
        let Some(palette) = self.json_icons.as_ref().and_then(|i| i.get("ColorPalette")).and_then(Json::as_object) else { return };
        let t = tables();
        let mut modified = false;
        for (key, value) in palette {
            let Some(value) = value.as_str() else { continue };
            if !key.starts_with("Checkbox.") {
                continue;
            }
            let key = if self.dark { key.strip_suffix(".Dark").unwrap_or(key) } else { key.as_str() };
            let Some(new_key) = t.checkbox_key_mapping.get(key) else { continue };
            let prefix = "CheckBox.icon.";
            let new_key = if !self.dark && new_key.starts_with(prefix) {
                format!("CheckBox.icon[filled].{}", &new_key[prefix.len()..])
            } else {
                new_key.clone()
            };
            if let Some(color) = self.to_color(value) {
                put(properties, &new_key, Some(&color));
                if let Some(key2) = t.checkbox_duplicate_colors.get(&format!("{}.Dark", key)) {
                    let key2 = if self.dark { key2.strip_suffix(".Dark").unwrap_or(key2) } else { key2.as_str() };
                    if let Some(nk2) = t.checkbox_key_mapping.get(key2) {
                        put(properties, nk2, Some(&color));
                    }
                }
            }
            modified = true;
        }

        if modified {
            properties.remove("CheckBox.icon.focusWidth");
            let v = properties.get("CheckBox.icon.focusedBorderColor").map(String::from);
            put(properties, "CheckBox.icon.hoverBorderColor", v.as_deref());

            properties.remove("CheckBox.icon[filled].focusWidth");
            let v = properties.get("CheckBox.icon[filled].focusedBorderColor").map(String::from);
            put(properties, "CheckBox.icon[filled].hoverBorderColor", v.as_deref());
            let v = properties.get("CheckBox.icon[filled].selectedBackground").map(String::from);
            put(properties, "CheckBox.icon[filled].focusedSelectedBackground", v.as_deref());

            if self.dark {
                for key in [
                    "CheckBox.icon.focusedBorderColor",
                    "CheckBox.icon.focusedSelectedBorderColor",
                    "CheckBox.icon[filled].focusedBorderColor",
                    "CheckBox.icon[filled].focusedSelectedBorderColor",
                ] {
                    if let Some(c) = properties.get(key).map(String::from) {
                        put(properties, key, Some(&format!("fade({}, 65%)", c)));
                    }
                }
            }
        }
    }
}

fn get(properties: &Properties, theme_specific: &IndexMap<String, String>, key: &str) -> Option<String> {
    theme_specific.get(key).cloned().or_else(|| properties.get(key).map(String::from))
}

thread_local! {
    static PUT_FILTER: std::cell::RefCell<Option<loader::PrefixFilter>> = const { std::cell::RefCell::new(None) };
}

/// Like `Properties.put()` of the properties created by `UIDefaultsLoader.newUIProperties()`,
/// which processes key prefixes.
fn put(properties: &mut Properties, key: &str, value: Option<&str>) {
    match value {
        Some(v) => {
            let key = PUT_FILTER.with(|f| match f.borrow().as_ref() {
                Some(filter) => filter.filter(key),
                None => Some(key.to_string()),
            });
            if let Some(key) = key {
                properties.insert(key, v);
            }
        }
        None => {
            properties.remove(key);
        }
    }
}

fn put_all(properties: &mut Properties, value: Option<&str>, keys: &[&str]) {
    for k in keys {
        put(properties, k, value);
    }
}

fn copy_if_set_in_json(properties: &mut Properties, json_ui_keys: &HashSet<String>, dest: &str, srcs: &[&str]) {
    for src in srcs {
        if json_ui_keys.contains(*src) {
            if let Some(v) = properties.get(src).map(String::from) {
                put(properties, dest, Some(&v));
                break;
            }
        }
    }
}

fn fix_start_end(properties: &mut Properties, json_ui_keys: &HashSet<String>, start: &str, end: &str, key: &str) {
    if json_ui_keys.contains(start) && json_ui_keys.contains(end) {
        put(properties, key, Some(&format!("${}", start)));
    }
}

fn apply_wildcard(properties: &mut Properties, key: &str, value: &str) -> bool {
    if !key.starts_with("*.") {
        return false;
    }
    let tail = &key[1..];
    let t = tables();
    let keys: Vec<String> = properties.keys().cloned().collect();
    for k in keys {
        if k.starts_with('*')
            || k.starts_with('@')
            || k.starts_with("HelpButton.")
            || k.starts_with("JX")
            || k.starts_with("Jide")
            || k.starts_with("ProgressBar.selection")
            || k.starts_with("TitlePane.")
            || k.starts_with("ToggleButton.tab.")
            || k == "Desktop.background"
            || k == "DesktopIcon.background"
            || k == "TabbedPane.focusColor"
            || k.ends_with(".hoverBackground")
            || k.ends_with(".pressedBackground")
        {
            continue;
        }
        let km = t.ui_key_inverse_mapping.get(&k).cloned().unwrap_or_else(|| k.clone());
        if km.ends_with(tail) && !k.starts_with("CheckBox.icon.") {
            put(properties, &k, Some(value));
        }
    }
    put(properties, key, Some(value));
    true
}

fn fix_color_if_valid(new_color: &str, color: &str) -> String {
    if loader::parse_color_rgba(new_color).is_ok() {
        new_color.to_string()
    } else {
        color.to_string()
    }
}

fn can_parse_color(value: &str) -> bool {
    match loader::parse_color(value) {
        Ok(_) => true,
        Err(e) => {
            crate::util::logging::severe(&format!("FlatLaf: Failed to parse color: '{}' ({})", value, e));
            false
        }
    }
}

const UI_KEY_EXCLUDES_CONTAINS: &[&str] = &[".darcula."];
const UI_KEY_DO_NOT_OVERRIDE: &[&str] = &["TabbedPane.selectedForeground"];

struct Tables {
    excludes_starts_with: HashSet<&'static str>,
    ui_key_mapping: HashMap<String, String>,
    ui_key_copying: Vec<(String, String)>,
    ui_key_inverse_mapping: HashMap<String, String>,
    checkbox_key_mapping: HashMap<String, String>,
    checkbox_duplicate_colors: HashMap<String, String>,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let excludes_starts_with: HashSet<&'static str> = [
            "ActionButton.", "ActionToolbar.", "ActionsList.", "AppInspector.", "AssignedMnemonic.", "Autocomplete.",
            "AvailableMnemonic.",
            "Badge.", "Banner.", "BigSpinner.", "Bookmark.", "BookmarkIcon.", "BookmarkMnemonicAssigned.", "BookmarkMnemonicAvailable.",
            "BookmarkMnemonicCurrent.", "BookmarkMnemonicIcon.", "Borders.", "Breakpoint.",
            "Canvas.", "CellEditor.", "Code.", "CodeWithMe.", "ColumnControlButton.", "CombinedDiff.", "ComboBoxButton.",
            "CompilationCharts.", "CompletionPopup.", "ComplexPopup.", "Content.", "ContextHelp.", "CurrentMnemonic.", "Counter.",
            "Debugger.", "DebuggerPopup.", "DebuggerTabs.", "DefaultTabs.", "Dialog.", "DialogWrapper.",
            "DisclosureButton.", "DragAndDrop.",
            "Editor.", "EditorGroupsTabs.", "EditorTabs.",
            "FileColor.", "FindPopup.", "FlameGraph.", "Focus.",
            "Git.", "Github.", "GotItTooltip.", "Group.", "Gutter.", "GutterTooltip.",
            "HeaderColor.", "HelpTooltip.", "Hg.",
            "IconBadge.", "InformationHint.", "InlineBanner.", "InplaceRefactoringPopup.",
            "Lesson.", "LineProfiler.", "Link.", "LiveIndicator.",
            "MainMenu.", "MainToolbar.", "MainWindow.", "MemoryIndicator.", "MlModelBinding.", "MnemonicIcon.",
            "NavBar.", "NewClass.", "NewPSD.", "Notification.", "Notifications.", "NotificationsToolwindow.",
            "OnePixelDivider.", "OptionButton.", "Outline.",
            "ParameterInfo.", "PresentationAssistant.", "Plugins.", "Profiler.", "ProgressIcon.", "PsiViewer.",
            "Resizable.", "Review.", "ReviewList.", "RunToolbar.", "RunWidget.",
            "ScreenView.", "SearchEverywhere.", "SearchFieldWithExtension.", "SearchMatch.", "SearchOption.",
            "SearchResults.", "SegmentedButton.", "Settings.", "SidePanel.", "Space.", "SpeedSearch.", "StateWidget.",
            "StatusBar.", "StripeToolbar.",
            "Tag.", "TipOfTheDay.", "ToolbarComboWidget.", "ToolWindow.", "TrialWidget.",
            "UIDesigner.", "UnattendedHostStatus.",
            "ValidationTooltip.", "VersionControl.",
            "WelcomeScreen.",
            "darcula.", "dropArea.", "icons.", "intellijlaf.", "macOSWindow.", "material.", "tooltips.",
            "Checkbox.", "Toolbar.", "Tooltip.", "UiDesigner.", "link.",
        ]
        .into_iter()
        .collect();

        let mapping: &[(&str, &str)] = &[
            ("*.fontFace", ""),
            ("*.fontSize", ""),
            ("Button.minimumSize", ""),
            ("CheckBox.iconSize", ""),
            ("ComboBox.background", ""),
            ("ComboBox.buttonBackground", ""),
            ("ComboBox.nonEditableBackground", "ComboBox.background"),
            ("ComboBox.ArrowButton.background", "ComboBox.buttonEditableBackground"),
            ("ComboBox.ArrowButton.disabledIconColor", "ComboBox.buttonDisabledArrowColor"),
            ("ComboBox.ArrowButton.iconColor", "ComboBox.buttonArrowColor"),
            ("ComboBox.ArrowButton.nonEditableBackground", "ComboBox.buttonBackground"),
            ("Component.inactiveErrorFocusColor", "Component.error.borderColor"),
            ("Component.errorFocusColor", "Component.error.focusedBorderColor"),
            ("Component.inactiveWarningFocusColor", "Component.warning.borderColor"),
            ("Component.warningFocusColor", "Component.warning.focusedBorderColor"),
            ("Component.inactiveSuccessFocusColor", "Component.success.borderColor"),
            ("Component.successFocusColor", "Component.success.focusedBorderColor"),
            ("Label.disabledForegroundColor", ""),
            ("Link.activeForeground", "Component.linkColor"),
            ("Menu.border", "Menu.margin"),
            ("MenuItem.border", "MenuItem.margin"),
            ("PopupMenu.border", "PopupMenu.borderInsets"),
            ("ProgressBar.background", ""),
            ("ProgressBar.foreground", ""),
            ("ProgressBar.trackColor", "ProgressBar.background"),
            ("ProgressBar.progressColor", "ProgressBar.foreground"),
            ("RadioButton.iconSize", ""),
            ("ScrollBar.trackColor", "ScrollBar.track"),
            ("ScrollBar.thumbColor", "ScrollBar.thumb"),
            ("Separator.separatorColor", "Separator.foreground"),
            ("Slider.buttonColor", "Slider.thumbColor"),
            ("Slider.buttonBorderColor", ""),
            ("Slider.thumb", ""),
            ("Slider.track", ""),
            ("Slider.trackDisabled", ""),
            ("Slider.trackWidth", ""),
            ("DefaultTabs.underlinedTabBackground", "TabbedPane.selectedBackground"),
            ("DefaultTabs.underlinedTabForeground", "TabbedPane.selectedForeground"),
            ("DefaultTabs.inactiveUnderlineColor", "TabbedPane.inactiveUnderlineColor"),
            ("TabbedPane.tabAreaInsets", ""),
            ("TableHeader.cellBorder", ""),
            ("TableHeader.height", ""),
            ("TitlePane.infoForeground", "TitlePane.foreground"),
            ("TitlePane.inactiveInfoForeground", "TitlePane.inactiveForeground"),
        ];
        let ui_key_mapping: HashMap<String, String> = mapping.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let ui_key_inverse_mapping: HashMap<String, String> = mapping.iter().map(|(a, b)| (b.to_string(), a.to_string())).collect();

        let ui_key_copying = vec![
            ("Menu.selectionBackground".to_string(), "List.selectionBackground".to_string()),
            ("MenuItem.selectionBackground".to_string(), "List.selectionBackground".to_string()),
            ("CheckBoxMenuItem.selectionBackground".to_string(), "List.selectionBackground".to_string()),
            ("RadioButtonMenuItem.selectionBackground".to_string(), "List.selectionBackground".to_string()),
        ];

        let checkbox_key_mapping: HashMap<String, String> = [
            ("Checkbox.Background.Default", "CheckBox.icon.background"),
            ("Checkbox.Background.Disabled", "CheckBox.icon.disabledBackground"),
            ("Checkbox.Border.Default", "CheckBox.icon.borderColor"),
            ("Checkbox.Border.Disabled", "CheckBox.icon.disabledBorderColor"),
            ("Checkbox.Focus.Thin.Default", "CheckBox.icon.focusedBorderColor"),
            ("Checkbox.Focus.Wide", "CheckBox.icon.focusColor"),
            ("Checkbox.Foreground.Disabled", "CheckBox.icon.disabledCheckmarkColor"),
            ("Checkbox.Background.Selected", "CheckBox.icon.selectedBackground"),
            ("Checkbox.Border.Selected", "CheckBox.icon.selectedBorderColor"),
            ("Checkbox.Foreground.Selected", "CheckBox.icon.checkmarkColor"),
            ("Checkbox.Focus.Thin.Selected", "CheckBox.icon.focusedSelectedBorderColor"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();

        let mut checkbox_duplicate_colors: HashMap<String, String> = HashMap::new();
        for (a, b) in [
            ("Checkbox.Background.Default.Dark", "Checkbox.Background.Selected.Dark"),
            ("Checkbox.Border.Default.Dark", "Checkbox.Border.Selected.Dark"),
            ("Checkbox.Focus.Thin.Default.Dark", "Checkbox.Focus.Thin.Selected.Dark"),
        ] {
            checkbox_duplicate_colors.insert(a.to_string(), b.to_string());
            checkbox_duplicate_colors.insert(b.to_string(), a.to_string());
        }

        Tables { excludes_starts_with, ui_key_mapping, ui_key_copying, ui_key_inverse_mapping, checkbox_key_mapping, checkbox_duplicate_colors }
    })
}
