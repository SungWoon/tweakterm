//! The Windows calls that winit has no equivalent for.
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, REG_SZ, RegDeleteKeyW, RegSetKeyValueW};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, LWA_ALPHA, MB_ICONERROR, MB_ICONINFORMATION, MessageBoxW, SW_SHOWNORMAL,
    SetLayeredWindowAttributes, SetWindowLongPtrW, WS_EX_LAYERED,
};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

// The Run dialog looks up "tw" as tw.exe here.
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\tw.exe";

pub fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

pub fn handle(window: &Window) -> HWND {
    match window.window_handle().map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get() as HWND,
        _ => null_mut(),
    }
}

/// `opacity` runs from 0 to 1.
pub fn set_opacity(window: &Window, opacity: f64) {
    let handle = handle(window);
    let layered = WS_EX_LAYERED as isize;
    // SAFETY: the handle belongs to a live window of this thread.
    unsafe {
        let style = GetWindowLongPtrW(handle, GWL_EXSTYLE);
        if opacity < 1.0 {
            SetWindowLongPtrW(handle, GWL_EXSTYLE, style | layered);
            SetLayeredWindowAttributes(handle, 0, (opacity * 255.0).round() as u8, LWA_ALPHA);
        } else if style & layered != 0 {
            SetWindowLongPtrW(handle, GWL_EXSTYLE, style & !layered);
        }
    }
}

/// The app has no console, so messages at startup would otherwise go unseen.
pub fn show_message(message: &str, is_error: bool) {
    let icon = if is_error { MB_ICONERROR } else { MB_ICONINFORMATION };
    // SAFETY: both strings end with a zero and outlive the call.
    unsafe { MessageBoxW(null_mut(), wide(message).as_ptr(), wide("tweakterm").as_ptr(), icon) };
}

/// Opens a web address, a folder or a document with the program Windows has for it.
pub fn open(target: impl AsRef<OsStr>) -> Result<(), String> {
    let target = wide(target);
    // SAFETY: the string ends with a zero and outlives the call.
    let result =
        unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), target.as_ptr(), null(), null(), SW_SHOWNORMAL) };
    if result as usize > 32 { Ok(()) } else { Err(format!("Windows error {}", result as usize)) }
}

fn start_menu_link() -> Result<PathBuf, String> {
    let folder = std::env::var_os("APPDATA").ok_or("APPDATA is not set")?;
    Ok(PathBuf::from(folder).join("Microsoft\\Windows\\Start Menu\\Programs\\tweakterm.lnk"))
}

fn installed_program() -> Result<PathBuf, String> {
    let folder = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(folder).join("Programs\\tweakterm\\tweakterm.exe"))
}

/// Copies the program to a lasting place and makes it start from the Run dialog and the start menu.
pub fn register() -> Result<String, String> {
    let text = |error: std::io::Error| error.to_string();
    let current = std::env::current_exe().map_err(text)?;
    let program = installed_program()?;
    if current != program {
        std::fs::create_dir_all(program.parent().unwrap_or(&program)).map_err(text)?;
        // A running program cannot be overwritten, but it can be renamed.
        let old = program.with_extension("old");
        let _ = std::fs::remove_file(&old);
        if program.exists() {
            std::fs::rename(&program, &old).map_err(text)?;
        }
        std::fs::copy(&current, &program).map_err(text)?;
        let _ = std::fs::remove_file(&old);
    }
    let link = start_menu_link()?;
    // Values go in as variables, so that no path can be read as part of the script.
    let script = "$link = (New-Object -ComObject WScript.Shell).CreateShortcut($env:TW_LINK); \
        $link.TargetPath = $env:TW_PROGRAM; $link.Arguments = ''; $link.WorkingDirectory = $env:USERPROFILE; \
        $link.IconLocation = \"$env:TW_PROGRAM,0\"; $link.Description = 'tweakterm'; $link.Save()";
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("TW_LINK", &link)
        .env("TW_PROGRAM", &program)
        .output()
        .map_err(text)?;
    if !output.status.success() || !link.exists() {
        return Err(format!("could not write {}: {}", link.display(), String::from_utf8_lossy(&output.stderr)));
    }
    let value = wide(&program);
    // SAFETY: the strings end with a zero and outlive the call, and the size is given in bytes.
    let result = unsafe {
        let size = size_of_val(value.as_slice()) as u32;
        RegSetKeyValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), null(), REG_SZ, value.as_ptr().cast(), size)
    };
    if result != 0 {
        return Err(format!("could not register tw: Windows error {result}"));
    }
    Ok(format!("Win+R에 tw를 입력하거나 시작 메뉴에서 tweakterm을 찾아 열 수 있습니다.\n\n{}", program.display()))
}

pub fn unregister() -> Result<String, String> {
    let link = start_menu_link()?;
    if link.exists() {
        std::fs::remove_file(&link).map_err(|error| error.to_string())?;
    }
    // SAFETY: the string ends with a zero and outlives the call.
    unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr()) };
    Ok(format!("등록을 지웠습니다. 프로그램 파일은 남아 있습니다.\n\n{}", installed_program()?.display()))
}
