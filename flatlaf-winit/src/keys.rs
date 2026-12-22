//! Converts key events of winit to key names used in key strokes (`KeyEvent.VK_*`).

use flatlaf::ui::event::modifiers;
use winit::keyboard::{Key, KeyLocation, ModifiersState, NamedKey};

/// Name of the key (as in `KeyStroke.getKeyStroke(String)`).
/// `key` is the logical key without modifiers.
pub fn key_name(key: &Key, location: KeyLocation) -> Option<String> {
    let numpad = location == KeyLocation::Numpad;
    match key {
        Key::Named(k) => named_key(*k, numpad).map(str::to_string),
        Key::Character(s) => {
            let ch = s.chars().next()?;
            if numpad {
                let n = match ch {
                    '0'..='9' => return Some(format!("NUMPAD{ch}")),
                    '+' => "ADD",
                    '-' => "SUBTRACT",
                    '*' => "MULTIPLY",
                    '/' => "DIVIDE",
                    '.' => "DECIMAL",
                    ',' => "SEPARATOR",
                    '=' => "EQUALS",
                    _ => return None,
                };
                return Some(n.to_string());
            }
            char_key(ch)
        }
        _ => None,
    }
}

fn char_key(ch: char) -> Option<String> {
    let n = match ch {
        'a'..='z' | 'A'..='Z' => return Some(ch.to_ascii_uppercase().to_string()),
        '0'..='9' => return Some(ch.to_string()),
        ' ' => "SPACE",
        ',' => "COMMA",
        '.' => "PERIOD",
        '/' => "SLASH",
        ';' => "SEMICOLON",
        '=' => "EQUALS",
        '[' => "OPEN_BRACKET",
        '\\' => "BACK_SLASH",
        ']' => "CLOSE_BRACKET",
        '-' => "MINUS",
        '+' => "PLUS",
        '`' => "BACK_QUOTE",
        '\'' => "QUOTE",
        '&' => "AMPERSAND",
        '*' => "ASTERISK",
        '"' => "QUOTEDBL",
        '<' => "LESS",
        '>' => "GREATER",
        '{' => "BRACELEFT",
        '}' => "BRACERIGHT",
        '@' => "AT",
        ':' => "COLON",
        '^' => "CIRCUMFLEX",
        '$' => "DOLLAR",
        '€' => "EURO_SIGN",
        '!' => "EXCLAMATION_MARK",
        '¡' => "INVERTED_EXCLAMATION_MARK",
        '(' => "LEFT_PARENTHESIS",
        ')' => "RIGHT_PARENTHESIS",
        '#' => "NUMBER_SIGN",
        '_' => "UNDERSCORE",
        // other letters (e.g. umlauts)
        _ if ch.is_alphanumeric() => return Some(ch.to_uppercase().to_string()),
        _ => return None,
    };
    Some(n.to_string())
}

fn named_key(k: NamedKey, numpad: bool) -> Option<&'static str> {
    use NamedKey as N;
    Some(match k {
        N::Enter => "ENTER",
        N::Tab => "TAB",
        N::Space => "SPACE",
        N::Escape => "ESCAPE",
        N::Backspace => "BACK_SPACE",
        N::Delete => "DELETE",
        N::Insert => "INSERT",
        N::ArrowUp if numpad => "KP_UP",
        N::ArrowDown if numpad => "KP_DOWN",
        N::ArrowLeft if numpad => "KP_LEFT",
        N::ArrowRight if numpad => "KP_RIGHT",
        N::ArrowUp => "UP",
        N::ArrowDown => "DOWN",
        N::ArrowLeft => "LEFT",
        N::ArrowRight => "RIGHT",
        N::Home => "HOME",
        N::End => "END",
        N::PageUp => "PAGE_UP",
        N::PageDown => "PAGE_DOWN",
        N::Clear => "CLEAR",
        N::Alt => "ALT",
        N::AltGraph => "ALT_GRAPH",
        N::Control => "CONTROL",
        N::Shift => "SHIFT",
        N::Meta | N::Super => {
            if cfg!(target_os = "windows") {
                "WINDOWS"
            } else {
                "META"
            }
        }
        N::CapsLock => "CAPS_LOCK",
        N::NumLock => "NUM_LOCK",
        N::ScrollLock => "SCROLL_LOCK",
        N::PrintScreen => "PRINTSCREEN",
        N::Pause => "PAUSE",
        N::ContextMenu => "CONTEXT_MENU",
        N::Copy => "COPY",
        N::Cut => "CUT",
        N::Paste => "PASTE",
        N::Undo => "UNDO",
        N::Again => "AGAIN",
        N::Find => "FIND",
        N::Help => "HELP",
        N::Cancel => "CANCEL",
        N::F1 => "F1",
        N::F2 => "F2",
        N::F3 => "F3",
        N::F4 => "F4",
        N::F5 => "F5",
        N::F6 => "F6",
        N::F7 => "F7",
        N::F8 => "F8",
        N::F9 => "F9",
        N::F10 => "F10",
        N::F11 => "F11",
        N::F12 => "F12",
        N::F13 => "F13",
        N::F14 => "F14",
        N::F15 => "F15",
        N::F16 => "F16",
        N::F17 => "F17",
        N::F18 => "F18",
        N::F19 => "F19",
        N::F20 => "F20",
        N::F21 => "F21",
        N::F22 => "F22",
        N::F23 => "F23",
        N::F24 => "F24",
        _ => return None,
    })
}

/// Modifiers in the form used by FlatLaf.
pub fn modifier_mask(m: ModifiersState) -> u32 {
    let mut r = 0;
    for (set, bit) in [(m.shift_key(), modifiers::SHIFT), (m.control_key(), modifiers::CTRL), (m.alt_key(), modifiers::ALT), (m.super_key(), modifiers::META)] {
        if set {
            r |= bit;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        let ch = |s: &str| Key::Character(s.into());
        assert_eq!(key_name(&ch("a"), KeyLocation::Standard).as_deref(), Some("A"));
        assert_eq!(key_name(&ch("1"), KeyLocation::Numpad).as_deref(), Some("NUMPAD1"));
        assert_eq!(key_name(&ch("/"), KeyLocation::Standard).as_deref(), Some("SLASH"));
        assert_eq!(key_name(&ch("+"), KeyLocation::Numpad).as_deref(), Some("ADD"));
        assert_eq!(key_name(&Key::Named(NamedKey::ArrowUp), KeyLocation::Numpad).as_deref(), Some("KP_UP"));
        assert_eq!(key_name(&Key::Named(NamedKey::Backspace), KeyLocation::Standard).as_deref(), Some("BACK_SPACE"));
        assert_eq!(key_name(&ch("ü"), KeyLocation::Standard).as_deref(), Some("Ü"));
        assert_eq!(modifier_mask(ModifiersState::SHIFT | ModifiersState::ALT), modifiers::SHIFT | modifiers::ALT);
    }
}
