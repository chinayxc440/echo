//! 按键的纯逻辑：虚拟键码规范化、256 位按下状态、白名单快捷键。
//!
//! 隐私红线：这里只判断「是否是一次新的按下」和「是否命中白名单组合」，不保存任何顺序。

pub const MOD_CTRL: u8 = 1;
pub const MOD_SHIFT: u8 = 2;
pub const MOD_ALT: u8 = 4;
pub const MOD_WIN: u8 = 8;

const VK_TAB: u8 = 0x09;
const VK_RETURN: u8 = 0x0D;
const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;
const VK_ESCAPE: u8 = 0x1B;
const VK_SPACE: u8 = 0x20;
const VK_LEFT: u8 = 0x25;
const VK_UP: u8 = 0x26;
const VK_RIGHT: u8 = 0x27;
const VK_DOWN: u8 = 0x28;
const VK_LWIN: u8 = 0x5B;
const VK_RWIN: u8 = 0x5C;
const VK_F4: u8 = 0x73;
const VK_LSHIFT: u8 = 0xA0;
const VK_RSHIFT: u8 = 0xA1;
const VK_LCONTROL: u8 = 0xA2;
const VK_RCONTROL: u8 = 0xA3;
const VK_LMENU: u8 = 0xA4;
const VK_RMENU: u8 = 0xA5;
const VK_OEM_PERIOD: u8 = 0xBE;
const VK_OEM_2: u8 = 0xBF;

const RI_KEY_E0: u16 = 2;
const RI_KEY_E1: u16 = 4;
/// 右 Shift 的扫描码
const SCAN_RSHIFT: u16 = 0x36;

/// 把 Raw Input 的 VKey 规范化：区分左右 Shift / Ctrl / Alt，丢掉 NumLock 关闭时的「假 Shift」等无效键。
pub fn normalize_vk(vkey: u16, make: u16, flags: u16) -> Option<u8> {
    if vkey == 0 || vkey >= 0xFF {
        return None;
    }
    let e0 = flags & RI_KEY_E0 != 0;
    Some(match vkey {
        VK_SHIFT if e0 => return None,
        VK_SHIFT if make == SCAN_RSHIFT => VK_RSHIFT,
        VK_SHIFT => VK_LSHIFT,
        VK_CONTROL if flags & RI_KEY_E1 != 0 => return None,
        VK_CONTROL if e0 => VK_RCONTROL,
        VK_CONTROL => VK_LCONTROL,
        VK_MENU if e0 => VK_RMENU,
        VK_MENU => VK_LMENU,
        v => v as u8,
    })
}

pub fn normalize_ll_vk(vkey: u16, make: u16, e0: bool) -> Option<u8> {
    normalize_vk(vkey, make, if e0 { RI_KEY_E0 } else { 0 })
}

pub fn is_modifier(vk: u8) -> bool {
    matches!(
        vk,
        VK_LSHIFT | VK_RSHIFT | VK_LCONTROL | VK_RCONTROL | VK_LMENU | VK_RMENU | VK_LWIN | VK_RWIN
    )
}

pub fn is_alt_or_shift(vk: u8) -> bool {
    matches!(vk, VK_LSHIFT | VK_RSHIFT | VK_LMENU | VK_RMENU)
}

/// 256 位按下状态。
#[derive(Debug, Clone, Default)]
pub struct KeyState {
    down: [u64; 4],
}

impl KeyState {
    /// 记录按下；返回 `true` 表示这是「从未按下 → 按下」（长按重复返回 `false`）。
    pub fn press(&mut self, vk: u8) -> bool {
        let (i, bit) = (vk as usize / 64, 1u64 << (vk % 64));
        let new = self.down[i] & bit == 0;
        self.down[i] |= bit;
        new
    }

    pub fn release(&mut self, vk: u8) {
        self.down[vk as usize / 64] &= !(1u64 << (vk % 64));
    }

    pub fn is_down(&self, vk: u8) -> bool {
        self.down[vk as usize / 64] & (1u64 << (vk % 64)) != 0
    }

    pub fn clear(&mut self) {
        self.down = [0; 4];
    }

    pub fn any_down(&self) -> bool {
        self.down.iter().any(|&w| w != 0)
    }

    pub fn modifiers(&self) -> u8 {
        let mut m = 0;
        if self.is_down(VK_LCONTROL) || self.is_down(VK_RCONTROL) {
            m |= MOD_CTRL;
        }
        if self.is_down(VK_LSHIFT) || self.is_down(VK_RSHIFT) {
            m |= MOD_SHIFT;
        }
        if self.is_down(VK_LMENU) || self.is_down(VK_RMENU) {
            m |= MOD_ALT;
        }
        if self.is_down(VK_LWIN) || self.is_down(VK_RWIN) {
            m |= MOD_WIN;
        }
        m
    }
}

pub struct Shortcut {
    pub mods: u8,
    pub vk: u8,
    pub name: &'static str,
}

const fn sc(mods: u8, vk: u8, name: &'static str) -> Shortcut {
    Shortcut { mods, vk, name }
}

const C: u8 = MOD_CTRL;
const CS: u8 = MOD_CTRL | MOD_SHIFT;
const A: u8 = MOD_ALT;
const W: u8 = MOD_WIN;
const WC: u8 = MOD_WIN | MOD_CTRL;

/// 白名单快捷键（修饰键必须完全一致，例如 Ctrl+Shift+C 不算 Ctrl+C）。
pub const SHORTCUTS: [Shortcut; 54] = [
    sc(C, b'C', "Ctrl+C"),
    sc(C, b'V', "Ctrl+V"),
    sc(C, b'X', "Ctrl+X"),
    sc(C, b'Z', "Ctrl+Z"),
    sc(C, b'Y', "Ctrl+Y"),
    sc(C, b'S', "Ctrl+S"),
    sc(C, b'A', "Ctrl+A"),
    sc(C, b'B', "Ctrl+B"),
    sc(C, b'F', "Ctrl+F"),
    sc(C, b'K', "Ctrl+K"),
    sc(C, b'L', "Ctrl+L"),
    sc(C, b'T', "Ctrl+T"),
    sc(C, b'W', "Ctrl+W"),
    sc(C, b'N', "Ctrl+N"),
    sc(C, b'P', "Ctrl+P"),
    sc(C, b'R', "Ctrl+R"),
    sc(C, VK_TAB, "Ctrl+Tab"),
    sc(C, VK_OEM_2, "Ctrl+/"),
    sc(C, VK_RETURN, "Ctrl+Enter"),
    sc(C, VK_SPACE, "Ctrl+Space"),
    sc(CS, b'C', "Ctrl+Shift+C"),
    sc(CS, b'P', "Ctrl+Shift+P"),
    sc(CS, b'T', "Ctrl+Shift+T"),
    sc(CS, b'Z', "Ctrl+Shift+Z"),
    sc(CS, VK_TAB, "Ctrl+Shift+Tab"),
    sc(CS, VK_ESCAPE, "Ctrl+Shift+Esc"),
    sc(A, VK_TAB, "Alt+Tab"),
    sc(A, VK_F4, "Alt+F4"),
    sc(A, b'A', "Alt+A"),
    sc(A, b'S', "Alt+S"),
    sc(A, b'X', "Alt+X"),
    sc(A, b'1', "Alt+1"),
    sc(A, VK_SPACE, "Alt+Space"),
    sc(A, VK_LEFT, "Alt+Left"),
    sc(A, VK_RIGHT, "Alt+Right"),
    sc(W, b'A', "Win+A"),
    sc(W, b'D', "Win+D"),
    sc(W, b'E', "Win+E"),
    sc(W, b'L', "Win+L"),
    sc(W, b'V', "Win+V"),
    sc(W, b'R', "Win+R"),
    sc(W, b'I', "Win+I"),
    sc(W, VK_TAB, "Win+Tab"),
    sc(W, VK_SPACE, "Win+Space"),
    sc(W, VK_UP, "Win+Up"),
    sc(W, VK_DOWN, "Win+Down"),
    sc(W, VK_LEFT, "Win+Left"),
    sc(W, VK_RIGHT, "Win+Right"),
    sc(W | MOD_SHIFT, b'S', "Win+Shift+S"),
    sc(W, VK_OEM_PERIOD, "Win+."),
    sc(WC, VK_LEFT, "Win+Ctrl+Left"),
    sc(WC, VK_RIGHT, "Win+Ctrl+Right"),
    sc(W | A, VK_TAB, "Win+Alt+Tab"),
    // 纯修饰键组合（由按键抬起判定，vk=0 不走常规 match_shortcut）
    sc(A | MOD_SHIFT, 0, "Alt+Shift"),
];

pub const SHORTCUT_COUNT: usize = SHORTCUTS.len();
pub const ALT_SHIFT_IDX: usize = SHORTCUTS.len() - 1;

/// 命中的白名单下标。
pub fn match_shortcut(mods: u8, vk: u8) -> Option<usize> {
    if mods == 0 || vk == 0 {
        return None;
    }
    SHORTCUTS
        .iter()
        .position(|s| s.vk != 0 && s.mods == mods && s.vk == vk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_is_not_a_new_press() {
        let mut k = KeyState::default();
        assert!(k.press(b'A'));
        assert!(!k.press(b'A'));
        assert!(!k.press(b'A'));
        k.release(b'A');
        assert!(k.press(b'A'));
        assert!(k.press(0xFE));
        assert!(k.any_down());
        k.clear();
        assert!(!k.any_down());
    }

    #[test]
    fn normalizes_left_right_modifiers() {
        assert_eq!(normalize_vk(0x10, 0x2A, 0), Some(VK_LSHIFT));
        assert_eq!(normalize_vk(0x10, 0x36, 0), Some(VK_RSHIFT));
        assert_eq!(normalize_vk(0x10, 0x2A, RI_KEY_E0), None);
        assert_eq!(normalize_vk(0x11, 0x1D, 0), Some(VK_LCONTROL));
        assert_eq!(normalize_vk(0x11, 0x1D, RI_KEY_E0), Some(VK_RCONTROL));
        assert_eq!(normalize_vk(0x11, 0x1D, RI_KEY_E1), None);
        assert_eq!(normalize_vk(0x12, 0x38, RI_KEY_E0), Some(VK_RMENU));
        assert_eq!(normalize_vk(0x41, 0x1E, 0), Some(0x41));
        assert_eq!(normalize_vk(0xFF, 0, 0), None);
        assert_eq!(normalize_vk(0, 0, 0), None);
    }

    #[test]
    fn shortcuts_need_exact_modifiers() {
        let mut k = KeyState::default();
        k.press(VK_LCONTROL);
        assert_eq!(k.modifiers(), MOD_CTRL);
        assert_eq!(
            match_shortcut(k.modifiers(), b'C').map(|i| SHORTCUTS[i].name),
            Some("Ctrl+C")
        );
        k.press(VK_RSHIFT);
        assert_eq!(
            match_shortcut(k.modifiers(), b'C').map(|i| SHORTCUTS[i].name),
            Some("Ctrl+Shift+C")
        );
        assert_eq!(match_shortcut(k.modifiers(), b'A'), None);
        assert_eq!(
            match_shortcut(k.modifiers(), VK_ESCAPE).map(|i| SHORTCUTS[i].name),
            Some("Ctrl+Shift+Esc")
        );
        assert_eq!(match_shortcut(0, b'C'), None);
        assert!(is_modifier(VK_LWIN) && !is_modifier(b'C'));
        // 名字不重复
        for (i, a) in SHORTCUTS.iter().enumerate() {
            assert!(SHORTCUTS[i + 1..].iter().all(|b| b.name != a.name));
        }
        assert_eq!(SHORTCUTS[ALT_SHIFT_IDX].name, "Alt+Shift");
        assert_eq!(match_shortcut(MOD_ALT | MOD_SHIFT, 0), None);
        assert_eq!(
            match_shortcut(MOD_WIN | MOD_ALT, VK_TAB).map(|i| SHORTCUTS[i].name),
            Some("Win+Alt+Tab")
        );
    }
}
