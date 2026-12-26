//! Keys the user chooses for something, such as `Ctrl+Alt+M`.
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// The number Windows has for the key.
    pub key: u16,
}

const NAMED: [(u16, &str); 13] = [
    (0x13, "Pause"),
    (0x20, "Space"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (0x23, "End"),
    (0x24, "Home"),
    (0x25, "Left"),
    (0x26, "Up"),
    (0x27, "Right"),
    (0x28, "Down"),
    (0x2D, "Insert"),
    (0x2E, "Delete"),
    (0x91, "ScrollLock"),
];

fn name(key: u16) -> Option<String> {
    Some(match key {
        0x30..=0x39 | 0x41..=0x5A => (key as u8 as char).to_string(),
        0x60..=0x69 => format!("Num{}", key - 0x60),
        0x70..=0x87 => format!("F{}", key - 0x6F),
        _ => NAMED.iter().find(|n| n.0 == key)?.1.into(),
    })
}

impl Shortcut {
    /// Only what nobody presses while writing, and what no program lives on, like Ctrl+C or Alt+F4.
    pub fn new(ctrl: bool, alt: bool, shift: bool, key: u16) -> Option<Shortcut> {
        name(key)?;
        let held = ctrl as u8 + alt as u8 + shift as u8;
        let fine = match key {
            // F13 to F24 are on no keyboard; mice and macro pads send them.
            0x7C..=0x87 | 0x13 | 0x91 => true,
            0x73 if alt => false,
            0x70..=0x7B => ctrl || alt,
            // Ctrl+Alt+Del belongs to Windows.
            0x2E if ctrl && alt => false,
            _ => held >= 2,
        };
        fine.then_some(Shortcut { ctrl, alt, shift, key })
    }
    pub fn parse(s: &str) -> Option<Shortcut> {
        let (mut ctrl, mut alt, mut shift, mut key) = (false, false, false, None);
        for part in s.split('+').map(str::trim) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" => ctrl = true,
                "alt" => alt = true,
                "shift" => shift = true,
                _ if key.is_some() => return None,
                p => key = Some((1..256).find(|k| name(*k).is_some_and(|n| n.eq_ignore_ascii_case(p)))?),
            }
        }
        Shortcut::new(ctrl, alt, shift, key?)
    }
}
impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (on, s) in [(self.ctrl, "Ctrl+"), (self.alt, "Alt+"), (self.shift, "Shift+")] {
            if on {
                f.write_str(s)?;
            }
        }
        f.write_str(&name(self.key).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn there_and_back() {
        for s in ["Ctrl+Alt+M", "Ctrl+Shift+F9", "F13", "Pause", "Alt+Shift+Num5", "Ctrl+Alt+Shift+PageUp"] {
            assert_eq!(Shortcut::parse(s).map(|k| k.to_string()).as_deref(), Some(s));
        }
        assert_eq!(Shortcut::parse(" alt + CTRL + m "), Shortcut::parse("Ctrl+Alt+M"));
        assert_eq!(Shortcut::parse("Ctrl+Alt+M").unwrap().key, 0x4D);
    }
    #[test]
    fn what_others_need_is_not_taken() {
        for s in ["M", "Shift+M", "Ctrl+C", "Alt+F4", "Ctrl+Alt+F4", "F5", "Shift+F5", "Ctrl+Alt+Delete", "Ctrl+Alt", "", "+", "Ctrl+Alt+M+N", "Ctrl+Alt+Ü"] {
            assert_eq!(Shortcut::parse(s), None, "{s}");
        }
        // The modifiers alone are not a choice yet.
        assert_eq!(Shortcut::new(true, true, false, 0x11), None);
    }
}
