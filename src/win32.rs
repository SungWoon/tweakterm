//! The few Windows calls that winit has no equivalent for.
use std::ffi::c_void;

use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

const GWL_EXSTYLE: i32 = -20;
const WS_EX_LAYERED: isize = 0x80000;
const LWA_ALPHA: u32 = 2;
const MB_ICONERROR: u32 = 0x10;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindowLongPtrW(window: *mut c_void, index: i32) -> isize;
    fn SetWindowLongPtrW(window: *mut c_void, index: i32, value: isize) -> isize;
    fn SetLayeredWindowAttributes(window: *mut c_void, key: u32, alpha: u8, flags: u32) -> i32;
    fn MessageBoxW(window: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
}

/// `opacity` runs from 0 to 1.
pub fn set_opacity(window: &Window, opacity: f64) {
    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|handle| handle.as_raw()) else { return };
    let handle = handle.hwnd.get() as *mut c_void;
    // SAFETY: the handle belongs to a live window of this thread.
    unsafe {
        let style = GetWindowLongPtrW(handle, GWL_EXSTYLE);
        if opacity >= 1.0 {
            if style & WS_EX_LAYERED != 0 {
                SetWindowLongPtrW(handle, GWL_EXSTYLE, style & !WS_EX_LAYERED);
            }
        } else {
            SetWindowLongPtrW(handle, GWL_EXSTYLE, style | WS_EX_LAYERED);
            SetLayeredWindowAttributes(handle, 0, (opacity * 255.0).round() as u8, LWA_ALPHA);
        }
    }
}

/// The app has no console, so errors at startup would otherwise go unseen.
pub fn show_error(message: &str) {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    // SAFETY: both strings end with a zero and outlive the call.
    unsafe {
        MessageBoxW(std::ptr::null_mut(), wide(message).as_ptr(), wide("tweakterm").as_ptr(), MB_ICONERROR);
    }
}
