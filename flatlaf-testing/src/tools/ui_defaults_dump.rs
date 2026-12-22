//! Dumps all UI defaults of the core themes (port of `UIDefaultsDump`).
//!
//! The dumps have the same format as the dumps of the Java version. Values that have no
//! counterpart in Rust are missing, and the types of some borders and icons are Rust paths.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use flatlaf::defaults::value::LazyValue;
use flatlaf::laf::{action_maps, system_properties};
use flatlaf::laf::themes::*;
use flatlaf::laf::LookAndFeel;
use flatlaf::ui::border::{Border, CompoundBorder, EmptyBorder, FlatEmptyBorder, FlatLineBorder, FlatMatteBorder, LineBorder};
use flatlaf::ui::component::Kind;
use flatlaf::ui_manager as uim;
use flatlaf::util::color_functions::{java_round, luma, mix};
use flatlaf::util::hsl::HslColor;
use flatlaf::defaults::properties::Properties;
use flatlaf::util::system_info::{self, Platform};
use flatlaf::{Color, Component, FlatLaf, UIDefaults, Value};

use super::ui_defaults_keys::is_localized;
use super::{ij_themes, key_prefix, write_file};
use crate::test_laf::FlatTestLaf;

const DERIVED_COLOR_KEYS: &str = include_str!("../../../flatlaf-extras/resources/DerivedColorKeys.properties");

/// Makes the UI defaults independent of the computer.
/// Uses the same fonts as the dumps of the Java version.
pub fn prepare(platform: Platform) {
    system_info::set_platform_override(Some(platform));
    std::env::set_var("FLATLAF_NO_SYSTEM_FONTS", "1");
    for f in ["Liberation Mono", "Segoe UI", "Segoe UI Light", "Segoe UI Semibold", "Helvetica Neue", "Consolas", "Menlo", "Monaco", "Liberation Sans", "Ubuntu Medium", "Ubuntu Light", "HelveticaNeue-Medium", "HelveticaNeue-Thin"] {
        flatlaf::fonts::add_virtual_family(f);
    }
    // upstream Linux dumps were created on GNOME with "Liberation Sans 11" (11pt = 15px at 96dpi)
    if platform == Platform::Linux {
        system_info::set_desktop_override(Some(system_info::Desktop::Gnome));
        std::env::set_var("FLATLAF_GTK_FONT_NAME", "Liberation Sans 11");
    }
    // dumps contain unscaled values
    system_properties::set(system_properties::UI_SCALE, "1x");
    flatlaf_swingx::install();
    flatlaf_jide_oss::install();
    flatlaf::laf::resources::set_locale(Some("en"));
    flatlaf::util::ui_scale::reset_for_tests();
}

/// Writes the UI defaults of the core themes on all platforms.
/// Only differences to Windows are written for the other platforms.
pub fn dump_core_themes(dir: &Path) -> Result<Vec<PathBuf>, String> {
    FlatTestLaf::install_addons();
    let mut files = Vec::new();
    let mut write = |name: String, content: String| {
        let file = dir.join(name + ".txt");
        files.push(file.clone());
        write_file(&file, &content)
    };
    let version = env!("CARGO_PKG_VERSION");

    prepare(Platform::Windows);
    let mut windows: BTreeMap<String, String> = BTreeMap::new();
    for laf in [FlatLightLaf::new(), FlatDarkLaf::new(), FlatIntelliJLaf::new(), FlatDarculaLaf::new(), FlatMacLightLaf::new(), FlatMacDarkLaf::new(), FlatTestLaf::new()] {
        let name = simple_name(&laf);
        let text = dump_laf(laf);
        let content = match name.as_str() {
            "FlatIntelliJLaf" => diff(&windows["FlatLightLaf"], &text),
            "FlatDarculaLaf" => diff(&windows["FlatDarkLaf"], &text),
            _ => text.clone(),
        };
        write(format!("{name}_{version}"), content)?;
        windows.insert(name, text);
    }
    for (platform, suffix) in [(Platform::MacOS, "mac"), (Platform::Linux, "linux")] {
        prepare(platform);
        for laf in [FlatLightLaf::new(), FlatDarkLaf::new()] {
            let name = simple_name(&laf);
            write(format!("{name}_{version}-{suffix}"), diff(&windows[&name], &dump_laf(laf)))?;
        }
    }
    for (platform, suffix) in [(Platform::Windows, ""), (Platform::MacOS, "-mac")] {
        prepare(platform);
        write(format!("FlatLightLaf_InputMap_{version}{suffix}"), dump_input_maps(FlatLightLaf::new()))?;
    }
    prepare(Platform::Windows);
    write(format!("FlatLightLaf_ActionMap_{version}"), dump_action_maps(FlatLightLaf::new()))?;
    system_info::set_platform_override(None);
    Ok(files)
}

/// Writes UI defaults, colors and properties of all IntelliJ themes.
pub fn dump_intellij_themes(dir: &Path) -> Result<Vec<PathBuf>, String> {
    prepare(Platform::Windows);
    ij_themes::enable_properties_recording();
    let mut files = Vec::new();
    for info in flatlaf_intellij_themes::FLAT_ALL_IJ_THEMES {
        let path = info.class_name.trim_start_matches("com.formdev.flatlaf.intellijthemes.").replace('.', "/");
        let mut write = |folder: &str, suffix: &str, content: String| {
            let file = dir.join(folder).join(format!("{path}{suffix}"));
            files.push(file.clone());
            write_file(&file, &content)
        };
        let text = dump_laf((info.create)());
        write("intellijthemes", &format!("_{}.txt", env!("CARGO_PKG_VERSION")), text)?;
        write("intellijthemes-properties", ".properties", ij_themes::dump_properties().unwrap_or_default())?;
        // append differences to the previous dump
        let mut colors = dump_colors_as_properties();
        let old = std::fs::read_to_string(dir.join("intellijthemes-colors").join(format!("{path}.properties"))).unwrap_or_default();
        if !old.is_empty() {
            let d = diff(&old, &colors);
            if !d.is_empty() {
                colors += "\n\n\n\n#==== Differences ==============================================================\n\n";
                colors += &d;
            }
        }
        write("intellijthemes-colors", ".properties", colors)?;
    }
    system_info::set_platform_override(None);
    Ok(files)
}

fn simple_name(laf: &FlatLaf) -> String {
    laf.class_name().rsplit('.').next().unwrap_or_default().to_string()
}

fn header(laf: &dyn LookAndFeel) -> String {
    let os = match system_info::platform() {
        Platform::Windows => "Windows",
        Platform::MacOS => "macOS",
        Platform::Linux => "Linux",
        _ => "unknown",
    };
    format!("Class  {}\nID     FlatLaf - {}\nName   {}\nRust   {}\nOS     {os}\n", laf.class_name(), laf.name(), laf.name(), env!("CARGO_PKG_VERSION"))
}

/// Installs the look and feel and returns its UI defaults, except input maps, and contrast ratios.
pub fn dump_laf(laf: FlatLaf) -> String {
    dump(laf, false) + &dump_contrast_ratios()
}

/// Installs the look and feel and returns its input maps.
pub fn dump_input_maps(laf: FlatLaf) -> String {
    dump(laf, true)
}

/// Installs the look and feel and returns the names of the actions of all components.
pub fn dump_action_maps(laf: FlatLaf) -> String {
    let mut s = header(&laf);
    let kinds = [
        ("JButton", Kind::Button), ("JCheckBox", Kind::CheckBox), ("JCheckBoxMenuItem", Kind::CheckBoxMenuItem), ("JColorChooser", Kind::ColorChooser),
        ("JComboBox", Kind::ComboBox), ("JDesktopPane", Kind::DesktopPane), ("JEditorPane", Kind::EditorPane), ("JFileChooser", Kind::FileChooser),
        ("JFormattedTextField", Kind::FormattedTextField), ("JInternalFrame", Kind::InternalFrame), ("JLabel", Kind::Label), ("JList", Kind::List),
        ("JMenu", Kind::Menu), ("JMenuBar", Kind::MenuBar), ("JMenuItem", Kind::MenuItem), ("JOptionPane", Kind::OptionPane), ("JPanel", Kind::Panel),
        ("JPasswordField", Kind::PasswordField), ("JPopupMenu", Kind::PopupMenu), ("JProgressBar", Kind::ProgressBar), ("JRadioButton", Kind::RadioButton),
        ("JRadioButtonMenuItem", Kind::RadioButtonMenuItem), ("JRootPane", Kind::RootPane), ("JScrollBar", Kind::ScrollBar), ("JScrollPane", Kind::ScrollPane),
        ("JSeparator", Kind::Separator), ("JSlider", Kind::Slider), ("JSpinner", Kind::Spinner), ("JSplitPane", Kind::SplitPane), ("JTabbedPane", Kind::TabbedPane),
        ("JTable", Kind::Table), ("JTableHeader", Kind::TableHeader), ("JTextArea", Kind::TextArea), ("JTextField", Kind::TextField), ("JTextPane", Kind::TextPane),
        ("JToggleButton", Kind::ToggleButton), ("JToolBar", Kind::ToolBar), ("JToolTip", Kind::ToolTip), ("JTree", Kind::Tree), ("JViewport", Kind::Viewport),
    ];
    for (name, kind) in kinds {
        let package = if kind == Kind::TableHeader { "javax.swing.table" } else { "javax.swing" };
        s += &format!("\n\n\n#---- {package}.{name} ----\n\n");
        let names = action_maps::action_names(kind);
        if !names.is_empty() {
            s += &format!("{:<2}      actions [UI]", names.len());
            for n in names {
                s += &format!("\n    {n}");
            }
        }
    }
    s
}

fn dump(laf: FlatLaf, input_maps: bool) -> String {
    let mut s = header(&laf);
    uim::reset();
    laf.setup();
    // use a copy because lazy values are resolved when dumping other values
    let defaults: UIDefaults = uim::look_and_feel_defaults();
    let dumper = Dumper { defaults: &defaults, derived_color_keys: Properties::parse(DERIVED_COLOR_KEYS) };
    let mut last_prefix = None;
    let keys: BTreeSet<&String> = defaults.keys().filter(|k| k.contains("InputMap") == input_maps && !k.starts_with("FlatLaf.internal.") && !is_localized(&defaults, k)).collect();
    for key in keys {
        let Some(value) = defaults.get_raw(key) else { continue };
        let prefix = key_prefix(key);
        if last_prefix != Some(prefix) {
            last_prefix = Some(prefix);
            let _ = write!(s, "\n\n#---- {prefix} ----\n\n");
        }
        let _ = writeln!(s, "{key:<30} {}", dumper.value(Some(key), value));
    }
    s
}

struct Dumper<'a> {
    defaults: &'a UIDefaults,
    derived_color_keys: Properties,
}

impl Dumper<'_> {
    /// Name of the class that is instantiated.
    fn lazy_class<'a>(&'a self, lazy: &'a LazyValue) -> Option<&'a str> {
        match lazy {
            LazyValue::Instance(p) => Some(&p.class_name),
            LazyValue::UIKey(key) => match self.defaults.get_raw(key.trim_start_matches('?')) {
                Some(Value::Lazy(l)) => self.lazy_class(l),
                _ => None,
            },
            _ => None,
        }
    }

    fn value(&self, key: Option<&str>, value: &Value) -> String {
        match value {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => format!("{f:?}"),
            Value::Str(s) | Value::Class(s) => s.to_string(),
            Value::Char(c @ ' '..='~') => format!("'{c}'"),
            Value::Char(c) => format!("'\\u{:x}'", *c as u32),
            Value::Color(c) => {
                let mut s = String::new();
                if let Some(resolved) = key.and_then(|k| self.resolve_derived_color(k, value)).filter(|r| *r != c.color) {
                    s += &format!("{} / ", color(resolved));
                }
                s += &color(c.color);
                match &c.functions {
                    Some(f) => {
                        s += "    com.formdev.flatlaf.util.DerivedColor [UI]   ";
                        for f in f.iter() {
                            s += &format!(" {f}");
                        }
                    }
                    None => s += "    javax.swing.plaf.ColorUIResource [UI]",
                }
                s
            }
            Value::Font(f) => format!("{} {} {}    javax.swing.plaf.FontUIResource [UI]", f.family(), f.style_name(), f.size()),
            Value::Insets(i) => format!("{},{},{},{}    javax.swing.plaf.InsetsUIResource [UI]", i.top, i.left, i.bottom, i.right),
            Value::Dimension(d) => format!("{},{}    javax.swing.plaf.DimensionUIResource [UI]", d.width, d.height),
            Value::Border(b) => self.border(b, None, ""),
            Value::Icon(i) => format!("{},{}    {}", i.icon_width(), i.icon_height(), type_name(i.type_name(), i.is_ui_resource())),
            Value::GrayFilter(_) => "[unknown type] com.formdev.flatlaf.util.GrayFilter".into(),
            Value::List(l) => {
                let mut s = format!("length={}    [Ljava.lang.Object;", l.len());
                for (i, v) in l.iter().enumerate() {
                    s += &format!("\n    [{i}] {}", self.value(None, v));
                }
                s
            }
            Value::StrMap(m) => {
                let mut s = format!("[lazy] {}    javax.swing.plaf.InputMapUIResource [UI]", m.len());
                // sorted by the text of Java key strokes, e.g. "ctrl pressed A"
                let sort_key = |k: &str| match k.rsplit_once(' ') {
                    _ if k.contains("released ") || k.contains("typed ") => k.to_string(),
                    Some((modifiers, key)) => format!("{modifiers} pressed {key}"),
                    None => format!("pressed {k}"),
                };
                let mut entries: Vec<_> = m.iter().collect();
                entries.sort_by_cached_key(|(k, _)| sort_key(k));
                for (key_stroke, action) in entries {
                    s += &format!("\n    {key_stroke:<20}  {action}");
                }
                s
            }
            Value::Lazy(lazy) => {
                let v = uim::create_lazy_value(lazy);
                let class = self.lazy_class(lazy);
                match (&v, class) {
                    (Value::Border(b), _) => format!("[lazy] {}", self.border(b, class, "")),
                    (Value::Icon(i), Some(class)) => format!("[lazy] {},{}    {class} [UI]", i.icon_width(), i.icon_height()),
                    _ => format!("[lazy] {}", self.value(None, &v)),
                }
            }
            Value::Active(active) => {
                let v = uim::create_active_value(active);
                match v.as_font() {
                    // makes it easier to compare dumps of different platforms
                    Some(f) if key != Some("defaultFont") && uim::get_font("defaultFont").as_ref() == Some(f) => "[active] $defaultFont [UI]".into(),
                    _ => format!("[active] {}", self.value(None, &v)),
                }
            }
            Value::Object(_) => "[unknown type]".into(),
        }
    }

    fn border(&self, border: &Rc<dyn Border>, class: Option<&str>, indent: &str) -> String {
        let b: &dyn Border = &**border;
        let any = b.as_any();
        if let Some(c) = any.downcast_ref::<CompoundBorder>() {
            let sub_indent = format!("{indent}    ");
            let part = |b: Option<Rc<dyn Border>>| b.map_or(format!("{sub_indent}null"), |b| self.border(&b, None, &sub_indent));
            return format!("{indent}javax.swing.plaf.BorderUIResource$CompoundBorderUIResource [UI]\n{}\n{}", part(c.outside_border()), part(c.inside_border()));
        }
        let class = match class {
            Some(c) => format!("{c} [UI]"),
            None if any.is::<FlatEmptyBorder>() => "com.formdev.flatlaf.ui.FlatEmptyBorder [UI]".into(),
            None if any.is::<FlatLineBorder>() => "com.formdev.flatlaf.ui.FlatLineBorder [UI]".into(),
            None if any.is::<FlatMatteBorder>() => "com.formdev.flatlaf.ui.FlatMatteBorder [UI]".into(),
            None if any.is::<EmptyBorder>() => "javax.swing.plaf.BorderUIResource$EmptyBorderUIResource [UI]".into(),
            None => type_name(b.type_name(), b.is_ui_resource()),
        };
        let mut s = indent.to_string();
        if let Some(l) = any.downcast_ref::<LineBorder>() {
            s += &format!("line: {l:?}    ");
        }
        let c = Component::new_raw(if class.starts_with("com.formdev.flatlaf.ui.FlatScrollPaneBorder") { Kind::ScrollPane } else { Kind::Panel });
        let i = b.border_insets(c);
        s += &format!("{},{},{},{}  {}    {class}", i.top, i.left, i.bottom, i.right, b.is_border_opaque());
        if let Some(l) = any.downcast_ref::<FlatLineBorder>() {
            let c = l.line_color().map_or("null".to_string(), |c| self.value(None, &Value::color(c)));
            s += &format!("    lineColor={c}    lineThickness={:.6}", l.line_thickness());
        }
        s
    }

    fn resolve_derived_color(&self, key: &str, value: &Value) -> Option<Color> {
        let color = value.as_ui_color().filter(|c| c.is_derived())?;
        // "null" is used for keys that may be defined as derived colors, but do not derive them at runtime
        let base_key = self.derived_color_keys.get(key).filter(|k| *k != "null")?;
        let base = uim::get(base_key);
        let base_color = self.resolve_derived_color(base_key, &base).or_else(|| base.as_color())?;
        Some(color.derive(base_color))
    }
}

fn type_name(name: &str, ui_resource: bool) -> String {
    format!("{name}{}", if ui_resource { " [UI]" } else { "" })
}

fn hex(c: Color) -> String {
    if c.is_opaque() {
        format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}  {}%", c.r, c.g, c.b, c.a, java_round(f32::from(c.a) / 2.55))
    }
}

/// Hexadecimal and HSL values.
fn color(c: Color) -> String {
    let hsl = HslColor::from_color(c);
    let (h, s, l) = (java_round(hsl.hue()), java_round(hsl.saturation()), java_round(hsl.luminance()));
    if c.is_opaque() {
        format!("{}  HSL {h:3} {s:3} {l:3}", hex(c))
    } else {
        format!("{}  HSLA {h:3} {s:3} {l:3} {:2}", hex(c), java_round(hsl.alpha() * 100.0))
    }
}

/// Colors of the current look and feel in the format of properties files.
pub fn dump_colors_as_properties() -> String {
    let defaults = uim::look_and_feel_defaults();
    let mut s = String::new();
    let mut last_prefix = None;
    for key in defaults.keys().collect::<BTreeSet<_>>() {
        let Some(c) = uim::get_color(key) else { continue };
        let prefix = key_prefix(key);
        if last_prefix != Some(prefix) {
            last_prefix = Some(prefix);
            let _ = write!(s, "\n\n#---- {prefix} ----\n\n");
        }
        let _ = writeln!(s, "{key:<50} = {}", c.to_hex());
    }
    s
}

//---- contrast ratios ----

fn dump_contrast_ratios() -> String {
    let mut s = String::from("\n\n#-------- Contrast Ratios --------\n\n# WCAG 2 Contrast Requirements: minimum 4.5; enhanced 7.0\n# https://webaim.org/articles/contrast/#sc143\n\n");

    let defaults = uim::look_and_feel_defaults();
    let mut fg2bg: BTreeMap<String, String> =
        defaults.keys().filter(|k| k.ends_with("ackground")).map(|k| (k.replace("Background", "Foreground").replace("background", "foreground"), k.clone())).collect();

    // special cases
    for key in [
        "Button.disabledForeground",
        "ToggleButton.disabledForeground",
        "ProgressBar.foreground",
        "ScrollBar.foreground",
        "ScrollBar.hoverButtonForeground",
        "ScrollBar.pressedButtonForeground",
        "ScrollPane.foreground",
        "Separator.foreground",
        "Slider.foreground",
        "SplitPane.foreground",
        "TextArea.disabledForeground",
        "TextPane.disabledForeground",
        "EditorPane.disabledForeground",
        "TextField.disabledForeground",
        "FormattedTextField.disabledForeground",
        "PasswordField.disabledForeground",
        "ToolBar.dockingForeground",
        "ToolBar.floatingForeground",
        "ToolBar.foreground",
        "ToolBar.hoverButtonGroupForeground",
        "Viewport.foreground",
        "InternalFrame.closeHoverForeground",
        "InternalFrame.closePressedForeground",
        "TabbedPane.closeHoverForeground",
        "TabbedPane.closePressedForeground",
        "TitlePane.closeHoverForeground",
        "TitlePane.closePressedForeground",
    ] {
        fg2bg.remove(key);
    }
    for (fg, bg) in [
        ("Button.disabledText", "Button.disabledBackground"),
        ("ToggleButton.disabledText", "ToggleButton.disabledBackground"),
        ("CheckBox.foreground", "Panel.background"),
        ("CheckBox.disabledText", "Panel.background"),
        ("Label.foreground", "Panel.background"),
        ("Label.disabledForeground", "Panel.background"),
        ("ProgressBar.selectionForeground", "ProgressBar.foreground"),
        ("ProgressBar.selectionBackground", "ProgressBar.background"),
        ("RadioButton.foreground", "Panel.background"),
        ("RadioButton.disabledText", "Panel.background"),
        ("TextArea.inactiveForeground", "TextArea.disabledBackground"),
        ("TextPane.inactiveForeground", "TextPane.disabledBackground"),
        ("EditorPane.inactiveForeground", "EditorPane.disabledBackground"),
        ("TextField.inactiveForeground", "TextField.disabledBackground"),
        ("FormattedTextField.inactiveForeground", "FormattedTextField.disabledBackground"),
        ("PasswordField.inactiveForeground", "PasswordField.disabledBackground"),
    ] {
        fg2bg.insert(fg.to_string(), bg.to_string());
    }

    // sort by last part of the key
    let split = |key: &str| key.rsplit_once('.').map_or((key.to_string(), String::new()), |(p, k)| (k.to_string(), p.to_string()));
    let mut entries: Vec<(&String, &String)> = fg2bg.iter().collect();
    entries.sort_by_cached_key(|(k, _)| split(k));
    let mut last_subkey = String::new();
    for (fg, bg) in entries {
        let Some(line) = contrast_ratio(fg, bg) else { continue };
        let (subkey, _) = split(fg);
        if subkey != last_subkey {
            let _ = write!(s, "\n#-- {subkey} --\n");
            last_subkey = subkey;
        }
        s += &line;
    }

    s += "\n#-- non-text --\n";
    for (fg, bg) in [
        ("CheckBoxMenuItem.icon.checkmarkColor", "Panel.background"),
        ("CheckBoxMenuItem.icon.disabledCheckmarkColor", "Panel.background"),
        ("Menu.icon.arrowColor", "Panel.background"),
        ("Menu.icon.disabledArrowColor", "Panel.background"),
        ("ProgressBar.background", "Panel.background"),
        ("ProgressBar.foreground", "Panel.background"),
        ("Separator.foreground", "Separator.background"),
        ("Slider.disabledTrackColor", "Panel.background"),
        ("Slider.trackColor", "Panel.background"),
        ("Slider.trackValueColor", "Panel.background"),
        ("TabbedPane.contentAreaColor", "Panel.background"),
        ("ToolBar.separatorColor", "ToolBar.background"),
    ] {
        s += &contrast_ratio(fg, bg).unwrap_or_default();
    }
    s
}

fn contrast_ratio(fg_key: &str, bg_key: &str) -> Option<String> {
    let background = uim::get_color(bg_key)?;
    let color = uim::get_color(fg_key)?;
    let foreground = if color.is_opaque() { color } else { mix(Color { a: 255, ..color }, background, f32::from(color.a) / 255.0) };

    let (l1, l2) = (luma(background), luma(foreground));
    let ratio = (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05);
    let rating = match ratio {
        r if r < 1.95 => "  !!!!!!",
        r if r < 2.95 => "  !!!!!",
        r if r < 3.95 => "  !!!!",
        r if r < 4.95 => "  !!!",
        r if r < 5.95 => "  !!",
        r if r < 6.95 => "  !",
        _ => "",
    };
    let rgb = |c: Color| hex(Color { a: 255, ..c });
    let translucent = if color.is_opaque() { String::new() } else { format!("    {}", hex(color)) };
    Some(format!("{fg_key:<50}  {}  {}    {ratio:4.1}{rating}{translucent}\n", rgb(foreground), rgb(background)))
}

//---- differences ----

/// Text of the values, including the lines below them.
fn parse(text: &str) -> BTreeMap<String, String> {
    let mut entries: BTreeMap<String, String> = BTreeMap::new();
    let mut last_key: Option<String> = None;
    let mut in_contrast_ratios = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            last_key = None;
            in_contrast_ratios |= trimmed.contains("#-------- Contrast Ratios --------");
        } else if trimmed.starts_with("- ") || trimmed.starts_with("+ ") {
            // differences that were appended to a dump
        } else if line.starts_with(' ') {
            if let Some(v) = last_key.as_ref().and_then(|k| entries.get_mut(k)) {
                *v += &format!("\n{line}");
            }
        } else if let Some(i) = line.find(' ') {
            let key = format!("{}{}", if in_contrast_ratios { "contrast ratio: " } else { "" }, &line[..i]);
            entries.insert(key.clone(), line[i..].to_string());
            last_key = Some(key);
        }
    }
    entries
}

/// Differences of two dumps. Removed lines start with `-`, added lines with `+`.
pub fn diff(text1: &str, text2: &str) -> String {
    let (mut d1, mut d2) = (parse(text1), parse(text2));
    let mut s = String::new();

    // header
    for key in ["Class", "ID", "Name", "Java", "Rust", "OS"] {
        let (v1, v2) = (d1.remove(key), d2.remove(key));
        if v1 != v2 {
            append_diff(&mut s, key, v1.as_deref(), v2.as_deref());
            s.push('\n');
        }
    }

    let keys: BTreeSet<&String> = d1.keys().chain(d2.keys()).collect();
    // prefix of the previous key and whether the key was removed and added
    let mut previous: Option<(&str, bool, bool)> = None;
    for key in keys {
        let (v1, v2) = (d1.get(key), d2.get(key));
        if v1 == v2 {
            continue;
        }
        let prefix = key_prefix(key);
        let current = (prefix, v1.is_some(), v2.is_some());
        if !prefix.is_empty() {
            match previous {
                Some(p) if p.0 == prefix => {
                    // append empty line only if necessary
                    let one_line = (current.1 != current.2) && p == current;
                    if !one_line {
                        s.push('\n');
                    }
                }
                p => {
                    if p.is_some() {
                        s += "\n\n";
                    }
                    let _ = write!(s, "#---- {prefix} ----\n\n");
                }
            }
        }
        append_diff(&mut s, key, v1.map(String::as_str), v2.map(String::as_str));
        if prefix.is_empty() {
            s.push('\n');
        }
        previous = Some(current);
    }
    s
}

fn append_diff(s: &mut String, key: &str, v1: Option<&str>, v2: Option<&str>) {
    if let Some(v) = v1 {
        let _ = writeln!(s, "- {key}{v}");
    }
    if let Some(v) = v2 {
        let _ = writeln!(s, "+ {key}{v}");
    }
}

#[test]
fn differences() {
    let a = "Class  A\nOS     x\n\n\n#---- Button ----\n\nButton.arc 1\nButton.b 2\nButton.c 3\nButton.list length=1\n    [0] a\n";
    let b = "Class  B\nOS     x\n\n\n#---- Button ----\n\nButton.arc 2\nButton.list length=1\n    [0] b\nLabel.x 1\n";
    let expected = "- Class  A\n+ Class  B\n\n#---- Button ----\n\n- Button.arc 1\n+ Button.arc 2\n\n- Button.b 2\n- Button.c 3\n\n- Button.list length=1\n    [0] a\n+ Button.list length=1\n    [0] b\n\n\n#---- Label ----\n\n+ Label.x 1\n";
    assert_eq!(diff(a, b), expected);
    assert_eq!(diff(a, a), "");
}
