#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Character,
    Modifier,
    Special,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub label: String,
    pub kind: KeyKind,
}

impl Key {
    pub fn new(label: impl Into<String>, kind: KeyKind) -> Self {
        Self {
            label: label.into(),
            kind,
        }
    }

    pub fn character(label: impl Into<String>) -> Self {
        Self::new(label, KeyKind::Character)
    }
}

/// Single-character glyph for codes whose word label is a punctuation name.
/// `None` for keys that have no representative glyph, which keep their word label.
pub fn glyph_for(code: &str) -> Option<&'static str> {
    Some(match code {
        "BackQuote" | "Backquote" | "KEY_GRAVE" | "Grave" => "`",
        "Minus" | "KEY_MINUS" => "-",
        "Equal" | "Equals" | "KEY_EQUAL" => "=",
        "LeftBracket" | "KEY_LEFTBRACE" => "[",
        "RightBracket" | "KEY_RIGHTBRACE" => "]",
        "SemiColon" | "Semicolon" | "KEY_SEMICOLON" => ";",
        "Quote" | "KEY_APOSTROPHE" => "'",
        "BackSlash" | "Backslash" | "KEY_BACKSLASH" => "\\",
        "IntlBackslash" | "KEY_102ND" => "\\",
        "Comma" | "KEY_COMMA" => ",",
        "Dot" | "Period" | "KEY_DOT" => ".",
        "Slash" | "KEY_SLASH" => "/",
        "Kp0" | "KEY_KP0" => "0",
        "Kp1" | "KEY_KP1" => "1",
        "Kp2" | "KEY_KP2" => "2",
        "Kp3" | "KEY_KP3" => "3",
        "Kp4" | "KEY_KP4" => "4",
        "Kp5" | "KEY_KP5" => "5",
        "Kp6" | "KEY_KP6" => "6",
        "Kp7" | "KEY_KP7" => "7",
        "Kp8" | "KEY_KP8" => "8",
        "Kp9" | "KEY_KP9" => "9",
        "KpPlus" | "KEY_KPPLUS" => "+",
        "KpMinus" | "KEY_KPMINUS" => "-",
        "KpMultiply" | "KEY_KPASTERISK" => "*",
        "KpDivide" | "KEY_KPSLASH" => "/",
        "KpDecimal" | "KEY_KPDOT" => ".",
        "KpComma" | "KEY_KPCOMMA" => ",",
        _ => return None,
    })
}

/// US-layout symbol typed while Shift is held. `None` for keys with no
/// shifted form, which keep their normal label in a chord.
pub fn shifted_glyph(code: &str) -> Option<&'static str> {
    Some(match code {
        "Digit1" | "KEY_1" | "Num1" | "1" => "!",
        "Digit2" | "KEY_2" | "Num2" | "2" => "@",
        "Digit3" | "KEY_3" | "Num3" | "3" => "#",
        "Digit4" | "KEY_4" | "Num4" | "4" => "$",
        "Digit5" | "KEY_5" | "Num5" | "5" => "%",
        "Digit6" | "KEY_6" | "Num6" | "6" => "^",
        "Digit7" | "KEY_7" | "Num7" | "7" => "&",
        "Digit8" | "KEY_8" | "Num8" | "8" => "*",
        "Digit9" | "KEY_9" | "Num9" | "9" => "(",
        "Digit0" | "KEY_0" | "Num0" | "0" => ")",
        "BackQuote" | "Backquote" | "KEY_GRAVE" | "Grave" => "~",
        "Minus" | "KEY_MINUS" => "_",
        "Equal" | "Equals" | "KEY_EQUAL" => "+",
        "LeftBracket" | "KEY_LEFTBRACE" => "{",
        "RightBracket" | "KEY_RIGHTBRACE" => "}",
        "BackSlash" | "Backslash" | "KEY_BACKSLASH" => "|",
        "SemiColon" | "Semicolon" | "KEY_SEMICOLON" => ":",
        "Quote" | "KEY_APOSTROPHE" => "\"",
        "Comma" | "KEY_COMMA" => "<",
        "Dot" | "Period" | "KEY_DOT" => ">",
        "Slash" | "KEY_SLASH" => "?",
        "KeyA" | "KEY_A" | "A" => "A",
        "KeyB" | "KEY_B" | "B" => "B",
        "KeyC" | "KEY_C" | "C" => "C",
        "KeyD" | "KEY_D" | "D" => "D",
        "KeyE" | "KEY_E" | "E" => "E",
        "KeyF" | "KEY_F" | "F" => "F",
        "KeyG" | "KEY_G" | "G" => "G",
        "KeyH" | "KEY_H" | "H" => "H",
        "KeyI" | "KEY_I" | "I" => "I",
        "KeyJ" | "KEY_J" | "J" => "J",
        "KeyK" | "KEY_K" | "K" => "K",
        "KeyL" | "KEY_L" | "L" => "L",
        "KeyM" | "KEY_M" | "M" => "M",
        "KeyN" | "KEY_N" | "N" => "N",
        "KeyO" | "KEY_O" | "O" => "O",
        "KeyP" | "KEY_P" | "P" => "P",
        "KeyQ" | "KEY_Q" | "Q" => "Q",
        "KeyR" | "KEY_R" | "R" => "R",
        "KeyS" | "KEY_S" | "S" => "S",
        "KeyT" | "KEY_T" | "T" => "T",
        "KeyU" | "KEY_U" | "U" => "U",
        "KeyV" | "KEY_V" | "V" => "V",
        "KeyW" | "KEY_W" | "W" => "W",
        "KeyX" | "KEY_X" | "X" => "X",
        "KeyY" | "KEY_Y" | "Y" => "Y",
        "KeyZ" | "KEY_Z" | "Z" => "Z",
        _ => return None,
    })
}

pub fn is_shift_code(code: &str) -> bool {
    matches!(
        code,
        "Shift"
            | "ShiftLeft"
            | "ShiftRight"
            | "Shift_L"
            | "Shift_R"
            | "KEY_LEFTSHIFT"
            | "KEY_RIGHTSHIFT"
    )
}

fn word_label(code: &str) -> String {
    let bare = code.strip_prefix("KEY_").unwrap_or(code);
    match bare {
        "Space" | "SPACE" => "␣".to_owned(),
        "Return" | "ENTER" => "↵".to_owned(),
        "Backspace" | "BackSpace" | "BACKSPACE" => "⌫".to_owned(),
        "Escape" | "ESC" => "Esc".to_owned(),
        "Tab" | "TAB" => "⇥".to_owned(),
        "Delete" | "DELETE" => "Del".to_owned(),
        "LeftArrow" => "←".to_owned(),
        "RightArrow" => "→".to_owned(),
        "UpArrow" => "↑".to_owned(),
        "DownArrow" => "↓".to_owned(),
        "ControlLeft" | "ControlRight" | "Control_L" | "Control_R" | "LEFTCTRL" | "RIGHTCTRL" => {
            "Ctrl".to_owned()
        }
        "ShiftLeft" | "ShiftRight" | "Shift_L" | "Shift_R" | "LEFTSHIFT" | "RIGHTSHIFT" => {
            "Shift".to_owned()
        }
        "Alt" | "Alt_L" | "Alt_R" | "LEFTALT" | "RIGHTALT" => "Alt".to_owned(),
        "AltGr" => "Super".to_owned(),
        "Unknown(100)" => "AltGr".to_owned(),
        "MetaLeft" | "MetaRight" | "Super_L" | "Super_R" | "LEFTMETA" | "RIGHTMETA"
        | "LEFTSUPER" | "RIGHTSUPER" => "Super".to_owned(),
        "CapsLock" | "Caps_Lock" | "CAPSLOCK" => "Caps".to_owned(),
        _ if bare.starts_with("Num") && bare.len() == 4 && bare.as_bytes()[3].is_ascii_digit() => {
            bare[3..].to_owned()
        }
        _ if bare.starts_with("Key") && bare.len() == 4 => bare[3..].to_owned(),
        _ => bare.to_owned(),
    }
}

fn kind_for(label: &str) -> KeyKind {
    match label {
        "Ctrl" | "Shift" | "Alt" | "AltGr" | "Super" | "Caps" => KeyKind::Modifier,
        "␣" | "↵" | "⌫" | "Esc" | "⇥" | "Del" | "←" | "→" | "↑" | "↓" => {
            KeyKind::Special
        }
        _ => KeyKind::Character,
    }
}

/// Maps a wire code to its label. With `descriptive` set, punctuation keeps its
/// word label; otherwise keys with a single-character glyph show that glyph.
pub fn from_code_named(code: &str, descriptive: bool) -> Key {
    let word = word_label(code);
    let label = if descriptive {
        word.clone()
    } else {
        glyph_for(code).map(str::to_owned).unwrap_or(word.clone())
    };
    Key::new(label, kind_for(&word))
}

pub fn from_code(code: &str) -> Key {
    from_code_named(code, false)
}

/// Whether a wire label represents the Space key, which closes a combo when
/// `separate_by_space` is enabled.
pub fn is_space_label(label: &str) -> bool {
    label == "␣" || label == "Space" || label == " "
}

/// Whether a wire label represents the Enter key, which closes a combo when
/// `separate_by_enter` is enabled.
pub fn is_enter_label(label: &str) -> bool {
    label == "↵" || label == "Return" || label == "KEY_ENTER" || label == "Enter"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_codes_to_labels_and_kinds() {
        assert_eq!(from_code("KEY_A").label, "A");
        assert_eq!(from_code("Space").kind, KeyKind::Special);
        assert_eq!(from_code("Shift_L").label, "Shift");
        assert_eq!(from_code("Shift_L").kind, KeyKind::Modifier);
    }

    #[test]
    fn maps_rdev_key_names_to_labels() {
        assert_eq!(from_code("KeyA").label, "A");
        assert_eq!(from_code("Num1").label, "1");
        assert_eq!(from_code("Backspace").label, "⌫");
    }

    #[test]
    fn maps_rdev_modifier_names() {
        assert_eq!(from_code("ControlLeft").label, "Ctrl");
        assert_eq!(from_code("ControlLeft").kind, KeyKind::Modifier);
        assert_eq!(from_code("ShiftRight").label, "Shift");
        assert_eq!(from_code("AltGr").label, "Super");
        assert_eq!(from_code("MetaLeft").label, "Super");
        assert_eq!(from_code("CapsLock").label, "Caps");
    }

    #[test]
    fn maps_right_alt_and_right_super_without_confusing_them() {
        let right_alt = from_code("Unknown(100)");
        assert_eq!(right_alt.label, "AltGr");
        assert_eq!(right_alt.kind, KeyKind::Modifier);

        let right_super = from_code("AltGr");
        assert_eq!(right_super.label, "Super");
        assert_eq!(right_super.kind, KeyKind::Modifier);

        assert_eq!(from_code("Alt_R").label, "Alt");
        assert_eq!(from_code_named("Unknown(100)", true).label, "AltGr");
    }

    #[test]
    fn space_label_helper_accepts_every_wire_form() {
        for label in ["␣", "Space", " "] {
            assert!(is_space_label(label), "{label} was not recognised as Space");
        }
        assert!(!is_space_label("A"));
    }

    #[test]
    fn enter_label_helper_accepts_every_wire_form() {
        for label in ["↵", "Return", "KEY_ENTER", "Enter"] {
            assert!(is_enter_label(label), "{label} was not recognised as Enter");
        }
        assert!(!is_enter_label("A"));
        assert!(!is_enter_label("␣"));
    }

    #[test]
    fn maps_rdev_arrow_names_to_special_labels() {
        assert_eq!(from_code("LeftArrow").label, "←");
        assert_eq!(from_code("RightArrow").kind, KeyKind::Special);
    }

    #[test]
    fn shifted_glyph_covers_digits_punctuation_and_letters() {
        for (code, glyph) in [
            ("Digit1", "!"),
            ("KEY_4", "$"),
            ("7", "&"),
            ("Num1", "!"),
            ("Num2", "@"),
            ("Num3", "#"),
            ("Num4", "$"),
            ("Num5", "%"),
            ("Num6", "^"),
            ("Num7", "&"),
            ("Num8", "*"),
            ("Num9", "("),
            ("Num0", ")"),
            ("BackQuote", "~"),
            ("Minus", "_"),
            ("Equal", "+"),
            ("LeftBracket", "{"),
            ("RightBracket", "}"),
            ("BackSlash", "|"),
            ("SemiColon", ":"),
            ("Quote", "\""),
            ("Comma", "<"),
            ("Dot", ">"),
            ("Slash", "?"),
            ("KeyA", "A"),
            ("KEY_Z", "Z"),
        ] {
            assert_eq!(
                shifted_glyph(code),
                Some(glyph),
                "{code} has no shifted glyph"
            );
        }
        for code in ["ShiftLeft", "KEY_LEFTSHIFT", "Space", "KEY_ENTER", "F1"] {
            assert_eq!(shifted_glyph(code), None, "{code} has no shifted form");
        }
    }

    #[test]
    fn glyph_names_cover_the_full_punctuation_map() {
        for (code, glyph) in [
            ("BackQuote", "`"),
            ("Minus", "-"),
            ("Equal", "="),
            ("LeftBracket", "["),
            ("RightBracket", "]"),
            ("SemiColon", ";"),
            ("Quote", "'"),
            ("BackSlash", "\\"),
            ("IntlBackslash", "\\"),
            ("Comma", ","),
            ("Dot", "."),
            ("Slash", "/"),
            ("Kp7", "7"),
            ("KpPlus", "+"),
        ] {
            assert_eq!(from_code(code).label, glyph, "{code} did not use its glyph");
            assert_eq!(
                from_code_named(code, true).label,
                word_label(code),
                "{code} lost its descriptive label"
            );
        }
    }

    #[test]
    fn non_glyph_keys_keep_word_labels_in_both_modes() {
        for code in ["Return", "Shift_L", "LeftArrow", "F1", "PrintScreen"] {
            assert_eq!(
                from_code_named(code, false).label,
                from_code_named(code, true).label
            );
        }
    }
}
