//! Embedded resources: the original FlatLaf properties files and resource bundles.

use crate::defaults::properties::Properties;
use crate::defaults::UIDefaults;

pub const FLATLAF_PROPERTIES: &str = include_str!("../../resources/FlatLaf.properties");
pub const FLAT_LIGHT_LAF_PROPERTIES: &str = include_str!("../../resources/FlatLightLaf.properties");
pub const FLAT_DARK_LAF_PROPERTIES: &str = include_str!("../../resources/FlatDarkLaf.properties");
pub const FLAT_INTELLIJ_LAF_PROPERTIES: &str = include_str!("../../resources/FlatIntelliJLaf.properties");
pub const FLAT_DARCULA_LAF_PROPERTIES: &str = include_str!("../../resources/FlatDarculaLaf.properties");
pub const FLAT_MAC_LIGHT_LAF_PROPERTIES: &str = include_str!("../../resources/themes/FlatMacLightLaf.properties");
pub const FLAT_MAC_DARK_LAF_PROPERTIES: &str = include_str!("../../resources/themes/FlatMacDarkLaf.properties");
pub const INTELLIJ_THEME_LAF_PROPERTIES: &str = include_str!("../../resources/IntelliJTheme$ThemeLaf.properties");

const BUNDLE: &str = include_str!("../../resources/resources/Bundle.properties");
const BUNDLE_DE: &str = include_str!("../../resources/resources/Bundle_de.properties");
const BUNDLE_ES: &str = include_str!("../../resources/resources/Bundle_es.properties");
const BUNDLE_FR: &str = include_str!("../../resources/resources/Bundle_fr.properties");

/// Returns the core properties file for a look and feel class (simple name).
pub fn core_properties(laf_class: &str) -> Option<&'static str> {
    Some(match laf_class {
        "FlatLaf" => FLATLAF_PROPERTIES,
        "FlatLightLaf" => FLAT_LIGHT_LAF_PROPERTIES,
        "FlatDarkLaf" => FLAT_DARK_LAF_PROPERTIES,
        "FlatIntelliJLaf" => FLAT_INTELLIJ_LAF_PROPERTIES,
        "FlatDarculaLaf" => FLAT_DARCULA_LAF_PROPERTIES,
        "FlatMacLightLaf" => FLAT_MAC_LIGHT_LAF_PROPERTIES,
        "FlatMacDarkLaf" => FLAT_MAC_DARK_LAF_PROPERTIES,
        "IntelliJTheme$ThemeLaf" => INTELLIJ_THEME_LAF_PROPERTIES,
        _ => return None,
    })
}

/// Current locale language (from `LANG`/`LC_ALL`, or set with [`set_locale`]).
pub fn locale_language() -> String {
    locale().split('_').next().unwrap_or("en").to_lowercase()
}

/// Current locale with its region if there is one, e.g. `pt_BR`.
pub fn locale() -> String {
    if let Some(l) = LOCALE.read().unwrap().as_ref() {
        return l.replace('-', "_");
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() && v != "C" && v != "POSIX" {
                return v.split(['.', '@']).next().unwrap_or("en").replace('-', "_");
            }
        }
    }
    "en".to_string()
}

static LOCALE: std::sync::RwLock<Option<String>> = std::sync::RwLock::new(None);

/// Sets the locale language (e.g. `"de"` or `"pt_BR"`) used for localized texts.
pub fn set_locale(lang: Option<&str>) {
    *LOCALE.write().unwrap() = lang.map(|s| s.to_string());
}

fn put_bundle(defaults: &mut UIDefaults, text: &str) {
    for (key, value) in Properties::parse(text).iter() {
        if let Some(base) = key.strip_suffix(".textAndMnemonic") {
            let t = value.replace('&', "");
            defaults.put(format!("{}Text", base), t);
            if let Some(i) = value.find('&') {
                if let Some(c) = value[i + 1..].chars().next() {
                    defaults.put(format!("{}Mnemonic", base), (c.to_ascii_uppercase() as u32).to_string());
                }
            }
        } else {
            defaults.put(key.clone(), value.clone());
        }
    }
}

/// Adds FlatLaf localized texts (port of `FlatLaf.initResourceBundle()`).
pub fn init_resource_bundle(defaults: &mut UIDefaults) {
    put_bundle(defaults, BUNDLE);
    let localized = match locale_language().as_str() {
        "de" => Some(BUNDLE_DE),
        "es" => Some(BUNDLE_ES),
        "fr" => Some(BUNDLE_FR),
        _ => None,
    };
    if let Some(l) = localized {
        put_bundle(defaults, l);
    }
}

/// English texts of Swing's basic resource bundle that are used by components.
const BASIC_BUNDLE: &str = r#"
OptionPane.yesButton.textAndMnemonic=&Yes
OptionPane.noButton.textAndMnemonic=&No
OptionPane.okButton.textAndMnemonic=OK
OptionPane.cancelButton.textAndMnemonic=Cancel
OptionPane.title.textAndMnemonic=Select an Option
OptionPane.inputDialog.titleAndMnemonic=Input
OptionPane.messageDialog.titleAndMnemonic=Message
OptionPane.inputDialogTitle=Input
OptionPane.messageDialogTitle=Message
OptionPane.titleText=Select an Option
FileChooser.lookInLabel.textAndMnemonic=Look &In:
FileChooser.saveInLabel.textAndMnemonic=Save In:
FileChooser.fileNameLabel.textAndMnemonic=File &Name:
FileChooser.folderNameLabel.textAndMnemonic=Folder &name:
FileChooser.filesOfTypeLabel.textAndMnemonic=Files of &Type:
FileChooser.upFolder.textAndMnemonic=Up One Level
FileChooser.homeFolder.textAndMnemonic=Home
FileChooser.newFolder.textAndMnemonic=Create New Folder
FileChooser.listView.textAndMnemonic=List
FileChooser.detailsView.textAndMnemonic=Details
FileChooser.fileNameHeader.textAndMnemonic=Name
FileChooser.fileSizeHeader.textAndMnemonic=Size
FileChooser.fileTypeHeader.textAndMnemonic=Type
FileChooser.fileDateHeader.textAndMnemonic=Modified
FileChooser.saveButton.textAndMnemonic=Save
FileChooser.openButton.textAndMnemonic=Open
FileChooser.cancelButton.textAndMnemonic=Cancel
FileChooser.updateButton.textAndMnemonic=Update
FileChooser.helpButton.textAndMnemonic=Help
FileChooser.directoryOpenButton.textAndMnemonic=Open
FileChooser.acceptAllFileFilter.textAndMnemonic=All Files
FileChooser.newFolderError.textAndMnemonic=Error creating new folder
FileChooser.cancelButtonToolTip.textAndMnemonic=Abort file chooser dialog
FileChooser.openDialogTitle.textAndMnemonic=Open
FileChooser.saveDialogTitle.textAndMnemonic=Save
ColorChooser.preview.textAndMnemonic=Preview
ColorChooser.ok.textAndMnemonic=OK
ColorChooser.cancel.textAndMnemonic=Cancel
ColorChooser.reset.textAndMnemonic=&Reset
ColorChooser.sample.textAndMnemonic=Sample Text  Sample Text
ColorChooser.swatches.textAndMnemonic=&Swatches
ColorChooser.swatchesRecent.textAndMnemonic=Recent:
ColorChooser.hsv.textAndMnemonic=&HSV
ColorChooser.hsl.textAndMnemonic=HS&L
ColorChooser.rgb.textAndMnemonic=R&GB
ColorChooser.cmyk.textAndMnemonic=C&MYK
ColorChooser.rgbRed.textAndMnemonic=Re&d
ColorChooser.rgbGreen.textAndMnemonic=Gree&n
ColorChooser.rgbBlue.textAndMnemonic=&Blue
ColorChooser.rgbHexCode.textAndMnemonic=&Color Code
ColorChooser.rgbAlpha.textAndMnemonic=Alpha
ColorChooser.hsvHue.textAndMnemonic=Hue
ColorChooser.hsvSaturation.textAndMnemonic=Saturation
ColorChooser.hsvValue.textAndMnemonic=Value
ColorChooser.hsvTransparency.textAndMnemonic=Transparency
ColorChooser.hslHue.textAndMnemonic=Hue
ColorChooser.hslSaturation.textAndMnemonic=Saturation
ColorChooser.hslLightness.textAndMnemonic=Lightness
ColorChooser.hslTransparency.textAndMnemonic=Transparency
ColorChooser.cmykCyan.textAndMnemonic=Cyan
ColorChooser.cmykMagenta.textAndMnemonic=Magenta
ColorChooser.cmykYellow.textAndMnemonic=Yellow
ColorChooser.cmykBlack.textAndMnemonic=Black
ColorChooser.cmykAlpha.textAndMnemonic=Alpha
InternalFrameTitlePane.restoreButton.textAndMnemonic=&Restore
InternalFrameTitlePane.moveButton.textAndMnemonic=&Move
InternalFrameTitlePane.sizeButton.textAndMnemonic=&Size
InternalFrameTitlePane.minimizeButton.textAndMnemonic=Mi&nimize
InternalFrameTitlePane.maximizeButton.textAndMnemonic=Ma&ximize
InternalFrameTitlePane.closeButton.textAndMnemonic=&Close
InternalFrame.restoreButtonToolTip=Restore
InternalFrame.maximizeButtonToolTip=Maximize
InternalFrame.iconButtonToolTip=Minimize
InternalFrame.closeButtonToolTip=Close
ProgressMonitor.progress.textAndMnemonic=Progress...
AbstractUndoableEdit.undo.textAndMnemonic=Undo
AbstractUndoableEdit.redo.textAndMnemonic=Redo
FormView.submitButton.textAndMnemonic=Submit Query
FormView.resetButton.textAndMnemonic=Reset
"#;

/// Adds texts of Swing's basic resource bundle.
pub fn init_basic_resource_bundle(defaults: &mut UIDefaults) {
    put_bundle(defaults, BASIC_BUNDLE);
}
