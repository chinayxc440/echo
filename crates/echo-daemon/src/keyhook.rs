//! 低级键盘钩子（`WH_KEYBOARD_LL`）：仅用于补全 Raw Input 会被 Windows 壳层吞掉的系统/组合快捷键
//! （如 `Alt+Tab`、`Win+*`、`Alt+Shift`）。
//!
//! 回调里只做极轻的 `PostMessageW`，绝不阻塞或重入，也不保存任何输入内容。

use std::sync::atomic::{AtomicPtr, Ordering};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_UP, PostMessageW,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYUP, WM_SYSKEYUP,
};

/// 低级键盘事件通知（wParam = vk | (scan << 16)，lParam = is_up | (e0 << 1)）。
pub const WM_APP_LL_KEY: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 2;

static TARGET: AtomicPtr<core::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());

pub struct KeyHook(HHOOK);

impl KeyHook {
    pub fn install(target: HWND) -> Option<KeyHook> {
        TARGET.store(target, Ordering::Relaxed);
        let h = unsafe {
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_ll_key), std::ptr::null_mut(), 0)
        };
        (!h.is_null()).then_some(KeyHook(h))
    }
}

impl Drop for KeyHook {
    fn drop(&mut self) {
        unsafe { UnhookWindowsHookEx(self.0) };
    }
}

unsafe extern "system" fn on_ll_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && lp != 0 {
        let target = TARGET.load(Ordering::Relaxed);
        if !target.is_null() {
            let kb = unsafe { &*(lp as *const KBDLLHOOKSTRUCT) };
            let msg = wp as u32;
            let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP || (kb.flags & LLKHF_UP) != 0;
            let e0 = (kb.flags & LLKHF_EXTENDED) != 0;
            let packed_wp =
                (kb.vkCode as usize & 0xFFFF) | ((kb.scanCode as usize & 0xFFFF) << 16);
            let packed_lp = (is_up as isize) | ((e0 as isize) << 1);
            unsafe { PostMessageW(target, WM_APP_LL_KEY, packed_wp, packed_lp) };
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wp, lp) }
}
