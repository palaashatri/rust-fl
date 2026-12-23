//! Applies a new value to each styling property of all components, borders and icons
//! and gets it back (port of `TestFlatStyleableValue`).

use flatlaf::defaults::value::Value;
use flatlaf::laf::client_properties::STYLE;
use flatlaf::laf::system_properties;
use flatlaf::ui::styling;
use flatlaf::util::font::Font;
use flatlaf::util::geom::{Dimension, Insets};
use flatlaf::Color;
use flatlaf_testing::styleable_infos::{styleables, Styleable};

/// Values that differ from the default; as value and in a style.
fn new_value(key: &str, java_type: &str, n: i32, old: &Value) -> Option<(Value, String)> {
    Some(match java_type {
        "boolean" | "java.lang.Boolean" => {
            let v = old.as_bool() != Some(true);
            (v.into(), v.to_string())
        }
        "int" if key == "tabIconPlacement" => ("top".into(), "top".into()),
        "int" | "java.lang.Integer" => (n.into(), n.to_string()),
        "float" => {
            let v = (n % 100) as f32 / 100.0;
            (v.into(), v.to_string())
        }
        "java.awt.Color" => (Color::from_argb(0xff000000 | (n * 1357) as u32 & 0xffffff).into(), format!("#{:06x}", (n * 1357) & 0xffffff)),
        "java.awt.Insets" => (Insets::new(n, n + 1, n + 2, n + 3).into(), format!("{},{},{},{}", n, n + 1, n + 2, n + 3)),
        "java.awt.Dimension" => (Dimension::new(n, n + 1).into(), format!("{},{}", n, n + 1)),
        "java.awt.Font" => (Font::new("Monospaced", Font::ITALIC, 12.0).into(), "italic 12 monospaced".into()),
        "java.lang.String" => {
            let v = match key.rsplit('.').next().unwrap() {
                "arrowType" => "triangle",
                "buttonStyle" => "none",
                "buttonType" => "help",
                "oneTouchButtonsPlacement" => "center",
                "outline" => "error",
                "scrollButtonsPlacement" => "trailing",
                "scrollButtonsPolicy" => "asNeeded",
                "sortIconPosition" => "top",
                "style" => "plain",
                "tabAlignment" => "leading",
                "tabAreaAlignment" => "trailing",
                "tabRotation" => "auto",
                "tabType" => "card",
                "tabWidthMode" => "equal",
                "tabsPopupPolicy" => "never",
                _ => "Some text",
            };
            (v.into(), v.into())
        }
        // icons are compared by identity
        "javax.swing.Icon" => return None,
        _ => panic!("{key} {java_type}"),
    })
}

#[test]
fn styleable_values() {
    system_properties::set(system_properties::UI_SCALE, "1x");
    flatlaf_swingx::install();
    flatlaf::laf::themes::FlatLightLaf::setup();
    let (mut n, mut errors) = (100, Vec::new());
    for (name, s) in styleables() {
        for (key, java_type) in s.infos() {
            n += 1;
            let old = s.value(&key).unwrap_or(Value::Null);
            let applied = if java_type == "javax.swing.Icon" {
                let Styleable::Component(c) = s else { panic!("{name}") };
                styling::apply_style(c, &format!("{key}: com.formdev.flatlaf.icons.FlatClearIcon").into()).map(|_| s.value(&key).is_some_and(|v| v.as_icon().is_some()))
            } else {
                let (value, text) = new_value(&key, java_type, n, &old).unwrap();
                if value == old {
                    errors.push(format!("{name} {key}: new value is same as old value {old:?}"));
                }
                match &s {
                    Styleable::Component(c) => styling::apply_style(*c, &format!("{key}: {text}").into()),
                    Styleable::Border(b) => b.apply_style_property(&key, &value).map(|_| ()),
                    Styleable::Icon(i) => i.apply_style_property(&key, &value).map(|_| ()),
                }
                .map(|_| s.value(&key) == Some(value))
            };
            match applied {
                Err(e) => errors.push(format!("{name} {key}: {e}")),
                Ok(false) => errors.push(format!("{name} {key}: {old:?} -> {:?}", s.value(&key))),
                Ok(true) => {}
            }
            // removing the style restores the old value
            if let Styleable::Component(c) = s {
                c.put_client_property(STYLE, "foreground: #123456");
                c.put_client_property(STYLE, Value::Null);
                let restored = s.value(&key).unwrap_or(Value::Null);
                // the popup menu border has no own border color initially, but its line color becomes the old value
                if restored != old && !(name == "JPopupMenu" && key == "borderColor") {
                    errors.push(format!("{name} {key}: {old:?} restored to {restored:?}"));
                }
            }
        }
    }
    assert!(errors.is_empty(), "\n{}", errors.join("\n"));
}
