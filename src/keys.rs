pub struct Key {
    pub scan: u16,
    pub name: &'static str,
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

const fn key(
    scan: u16,
    name: &'static str,
    label: &'static str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> Key {
    Key {
        scan,
        name,
        label,
        x,
        y,
        w,
        h,
    }
}

// 0x100 represents the extended scan-code prefix. Layout units are key pitches.
#[rustfmt::skip]
pub static KEYS: [Key; 104] = [
    key(0x001, "Esc", "Esc", 0.0, 0.0, 1.0, 1.0),
    key(0x03b, "F1", "F1", 1.75, 0.0, 1.0, 1.0),
    key(0x03c, "F2", "F2", 2.75, 0.0, 1.0, 1.0),
    key(0x03d, "F3", "F3", 3.75, 0.0, 1.0, 1.0),
    key(0x03e, "F4", "F4", 4.75, 0.0, 1.0, 1.0),
    key(0x03f, "F5", "F5", 6.375, 0.0, 1.0, 1.0),
    key(0x040, "F6", "F6", 7.375, 0.0, 1.0, 1.0),
    key(0x041, "F7", "F7", 8.375, 0.0, 1.0, 1.0),
    key(0x042, "F8", "F8", 9.375, 0.0, 1.0, 1.0),
    key(0x043, "F9", "F9", 11.0, 0.0, 1.0, 1.0),
    key(0x044, "F10", "F10", 12.0, 0.0, 1.0, 1.0),
    key(0x057, "F11", "F11", 13.0, 0.0, 1.0, 1.0),
    key(0x058, "F12", "F12", 14.0, 0.0, 1.0, 1.0),
    key(0x137, "PrintScreen", "PrtSc", 15.375, 0.0, 1.0, 1.0),
    key(0x046, "ScrollLock", "ScrLk", 16.375, 0.0, 1.0, 1.0),
    key(0x145, "Pause", "Pause", 17.375, 0.0, 1.0, 1.0),
    key(0x029, "`", "`", 0.0, 1.375, 1.0, 1.0),
    key(0x002, "1", "1", 1.0, 1.375, 1.0, 1.0),
    key(0x003, "2", "2", 2.0, 1.375, 1.0, 1.0),
    key(0x004, "3", "3", 3.0, 1.375, 1.0, 1.0),
    key(0x005, "4", "4", 4.0, 1.375, 1.0, 1.0),
    key(0x006, "5", "5", 5.0, 1.375, 1.0, 1.0),
    key(0x007, "6", "6", 6.0, 1.375, 1.0, 1.0),
    key(0x008, "7", "7", 7.0, 1.375, 1.0, 1.0),
    key(0x009, "8", "8", 8.0, 1.375, 1.0, 1.0),
    key(0x00a, "9", "9", 9.0, 1.375, 1.0, 1.0),
    key(0x00b, "0", "0", 10.0, 1.375, 1.0, 1.0),
    key(0x00c, "-", "-", 11.0, 1.375, 1.0, 1.0),
    key(0x00d, "=", "=", 12.0, 1.375, 1.0, 1.0),
    key(0x00e, "Backspace", "Backspace", 13.0, 1.375, 2.0, 1.0),
    key(0x00f, "Tab", "Tab", 0.0, 2.375, 1.5, 1.0),
    key(0x010, "Q", "Q", 1.5, 2.375, 1.0, 1.0),
    key(0x011, "W", "W", 2.5, 2.375, 1.0, 1.0),
    key(0x012, "E", "E", 3.5, 2.375, 1.0, 1.0),
    key(0x013, "R", "R", 4.5, 2.375, 1.0, 1.0),
    key(0x014, "T", "T", 5.5, 2.375, 1.0, 1.0),
    key(0x015, "Y", "Y", 6.5, 2.375, 1.0, 1.0),
    key(0x016, "U", "U", 7.5, 2.375, 1.0, 1.0),
    key(0x017, "I", "I", 8.5, 2.375, 1.0, 1.0),
    key(0x018, "O", "O", 9.5, 2.375, 1.0, 1.0),
    key(0x019, "P", "P", 10.5, 2.375, 1.0, 1.0),
    key(0x01a, "[", "[", 11.5, 2.375, 1.0, 1.0),
    key(0x01b, "]", "]", 12.5, 2.375, 1.0, 1.0),
    key(0x02b, "\\", "\\", 13.5, 2.375, 1.5, 1.0),
    key(0x03a, "CapsLock", "Caps Lock", 0.0, 3.375, 1.75, 1.0),
    key(0x01e, "A", "A", 1.75, 3.375, 1.0, 1.0),
    key(0x01f, "S", "S", 2.75, 3.375, 1.0, 1.0),
    key(0x020, "D", "D", 3.75, 3.375, 1.0, 1.0),
    key(0x021, "F", "F", 4.75, 3.375, 1.0, 1.0),
    key(0x022, "G", "G", 5.75, 3.375, 1.0, 1.0),
    key(0x023, "H", "H", 6.75, 3.375, 1.0, 1.0),
    key(0x024, "J", "J", 7.75, 3.375, 1.0, 1.0),
    key(0x025, "K", "K", 8.75, 3.375, 1.0, 1.0),
    key(0x026, "L", "L", 9.75, 3.375, 1.0, 1.0),
    key(0x027, ";", ";", 10.75, 3.375, 1.0, 1.0),
    key(0x028, "'", "'", 11.75, 3.375, 1.0, 1.0),
    key(0x01c, "Enter", "Enter", 12.75, 3.375, 2.25, 1.0),
    key(0x02a, "LeftShift", "Shift", 0.0, 4.375, 2.25, 1.0),
    key(0x02c, "Z", "Z", 2.25, 4.375, 1.0, 1.0),
    key(0x02d, "X", "X", 3.25, 4.375, 1.0, 1.0),
    key(0x02e, "C", "C", 4.25, 4.375, 1.0, 1.0),
    key(0x02f, "V", "V", 5.25, 4.375, 1.0, 1.0),
    key(0x030, "B", "B", 6.25, 4.375, 1.0, 1.0),
    key(0x031, "N", "N", 7.25, 4.375, 1.0, 1.0),
    key(0x032, "M", "M", 8.25, 4.375, 1.0, 1.0),
    key(0x033, ",", ",", 9.25, 4.375, 1.0, 1.0),
    key(0x034, ".", ".", 10.25, 4.375, 1.0, 1.0),
    key(0x035, "/", "/", 11.25, 4.375, 1.0, 1.0),
    key(0x036, "RightShift", "Shift", 12.25, 4.375, 2.75, 1.0),
    key(0x01d, "LeftCtrl", "Ctrl", 0.0, 5.375, 1.25, 1.0),
    key(0x15b, "LeftWin", "Win", 1.25, 5.375, 1.25, 1.0),
    key(0x038, "LeftAlt", "Alt", 2.5, 5.375, 1.25, 1.0),
    key(0x039, "Space", "Space", 3.75, 5.375, 6.25, 1.0),
    key(0x138, "RightAlt", "Alt", 10.0, 5.375, 1.25, 1.0),
    key(0x15c, "RightWin", "Win", 11.25, 5.375, 1.25, 1.0),
    key(0x15d, "Menu", "Menu", 12.5, 5.375, 1.25, 1.0),
    key(0x11d, "RightCtrl", "Ctrl", 13.75, 5.375, 1.25, 1.0),
    key(0x152, "Insert", "Ins", 15.375, 1.375, 1.0, 1.0),
    key(0x147, "Home", "Home", 16.375, 1.375, 1.0, 1.0),
    key(0x149, "PageUp", "PgUp", 17.375, 1.375, 1.0, 1.0),
    key(0x153, "Delete", "Del", 15.375, 2.375, 1.0, 1.0),
    key(0x14f, "End", "End", 16.375, 2.375, 1.0, 1.0),
    key(0x151, "PageDown", "PgDn", 17.375, 2.375, 1.0, 1.0),
    key(0x148, "Up", "↑", 16.375, 4.375, 1.0, 1.0),
    key(0x14b, "Left", "←", 15.375, 5.375, 1.0, 1.0),
    key(0x150, "Down", "↓", 16.375, 5.375, 1.0, 1.0),
    key(0x14d, "Right", "→", 17.375, 5.375, 1.0, 1.0),
    key(0x045, "NumLock", "Num", 18.75, 1.375, 1.0, 1.0),
    key(0x135, "NumDivide", "/", 19.75, 1.375, 1.0, 1.0),
    key(0x037, "NumMultiply", "*", 20.75, 1.375, 1.0, 1.0),
    key(0x04a, "NumMinus", "-", 21.75, 1.375, 1.0, 1.0),
    key(0x047, "Num7", "7", 18.75, 2.375, 1.0, 1.0),
    key(0x048, "Num8", "8", 19.75, 2.375, 1.0, 1.0),
    key(0x049, "Num9", "9", 20.75, 2.375, 1.0, 1.0),
    key(0x04e, "NumPlus", "+", 21.75, 2.375, 1.0, 2.0),
    key(0x04b, "Num4", "4", 18.75, 3.375, 1.0, 1.0),
    key(0x04c, "Num5", "5", 19.75, 3.375, 1.0, 1.0),
    key(0x04d, "Num6", "6", 20.75, 3.375, 1.0, 1.0),
    key(0x04f, "Num1", "1", 18.75, 4.375, 1.0, 1.0),
    key(0x050, "Num2", "2", 19.75, 4.375, 1.0, 1.0),
    key(0x051, "Num3", "3", 20.75, 4.375, 1.0, 1.0),
    key(0x11c, "NumEnter", "Enter", 21.75, 4.375, 1.0, 2.0),
    key(0x052, "Num0", "0", 18.75, 5.375, 2.0, 1.0),
    key(0x053, "NumDecimal", ".", 20.75, 5.375, 1.0, 1.0),
];

pub fn physical(code: u16, flags: u16, vk: u16) -> Option<&'static str> {
    // The switcher can report a nonstandard prefix or no scan code for VK_TAB.
    if (vk == 0x09 && matches!(code, 0 | 0x0f)) || (code == 0x0f && vk == 255) {
        return Some("Tab");
    }
    if vk == 255 || code == 255 {
        return None;
    }
    let scan = match vk {
        0x13 => 0x145, // Pause sends an E1 sequence.
        0x90 => 0x45,
        0x2c => 0x137,
        _ if code == 0 || code > 0x7f || flags & 4 != 0 => return None,
        _ if flags & 2 != 0 => code | 0x100,
        _ => code,
    };
    KEYS.iter().find(|k| k.scan == scan).map(|k| k.name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standard_layout_is_unambiguous() {
        for (i, k) in KEYS.iter().enumerate() {
            assert!(KEYS[..i]
                .iter()
                .all(|other| other.scan != k.scan && other.name != k.name));
            assert!(k.x + k.w <= 22.75 && k.y + k.h <= 6.375);
        }
        assert_eq!(physical(0x1d, 2, 0x11), Some("RightCtrl"));
        assert_eq!(physical(0x47, 0, 0x24), Some("Num7"));
        assert_eq!(physical(0x47, 2, 0x24), Some("Home"));
        assert_eq!(physical(0x2a, 2, 0x10), None);
        assert_eq!(physical(0x45, 2, 0x90), Some("NumLock"));
        assert_eq!(physical(0x1d, 4, 0x13), Some("Pause"));
        assert_eq!(physical(0x0f, 0, 0x09), Some("Tab"));
        assert_eq!(physical(0, 1, 0x09), Some("Tab"));
        assert_eq!(physical(0x0f, 2, 0x09), Some("Tab"));
        assert_eq!(physical(0x0f, 0, 255), Some("Tab"));
        assert_eq!(physical(255, 0, 0x09), None);
    }
}
