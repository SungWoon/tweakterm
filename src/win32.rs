//! The Windows calls that winit has no equivalent for.
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, HWND};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITORINFO};
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, RegCloseKey, RegDeleteKeyW, RegEnumValueW, RegOpenKeyExW,
    RegSetKeyValueW,
};
use windows_sys::Win32::UI::Controls::Dialogs::{
    CC_ANYCOLOR, CC_FULLOPEN, CC_RGBINIT, CHOOSECOLORW, ChooseColorW, GetOpenFileNameW, OFN_EXPLORER,
    OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OPENFILENAMEW,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, LWA_ALPHA, MB_ICONERROR, MB_ICONINFORMATION, MessageBoxW, SW_SHOWNORMAL,
    SetLayeredWindowAttributes, SetWindowLongPtrW, WS_EX_LAYERED,
};
use winit::monitor::MonitorHandle;
use winit::platform::windows::MonitorHandleExtWindows;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use crate::language::tr;
use crate::place::Area;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
// The Run dialog looks up "tw" as tw.exe here.
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\App Paths\\tw.exe";

const FONTS_KEY: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Fonts";

/// Names and files of the installed fonts, those of the user first.
pub fn installed_fonts() -> Vec<(String, String)> {
    let mut fonts = Vec::new();
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let mut key = null_mut();
        // SAFETY: the name ends with a zero, sizes match their buffers and the key is closed.
        unsafe {
            if RegOpenKeyExW(root, wide(FONTS_KEY).as_ptr(), 0, KEY_READ, &mut key) != 0 {
                continue;
            }
            for index in 0.. {
                let (mut name, mut file) = ([0u16; 512], [0u16; 512]);
                let (mut name_length, mut file_size) = (name.len() as u32, size_of_val(&file) as u32);
                let mut kind = 0;
                let result = RegEnumValueW(
                    key,
                    index,
                    name.as_mut_ptr(),
                    &mut name_length,
                    null(),
                    &mut kind,
                    file.as_mut_ptr().cast(),
                    &mut file_size,
                );
                if result == ERROR_MORE_DATA {
                    continue;
                }
                if result != 0 {
                    break;
                }
                if kind == REG_SZ {
                    let text = |units: &[u16]| String::from_utf16_lossy(units).trim_end_matches('\0').to_owned();
                    fonts.push((text(&name[..name_length as usize]), text(&file[..file_size as usize / 2])));
                }
            }
            RegCloseKey(key);
        }
    }
    fonts
}

pub fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

pub fn handle(window: &Window) -> HWND {
    match window.window_handle().map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get() as HWND,
        _ => null_mut(),
    }
}

/// The part of a screen that the taskbar leaves free.
pub fn work_area(monitor: &MonitorHandle) -> Option<Area> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: the size is set, and a monitor that is gone only makes the call fail.
    let known = unsafe { GetMonitorInfoW(monitor.hmonitor() as _, &mut info) } != 0;
    let work = info.rcWork;
    known.then_some(Area { x: work.left, y: work.top, width: work.right - work.left, height: work.bottom - work.top })
}

/// Hides the window at once, without the animation that Windows shows for it.
pub fn minimize(window: &Window) {
    animate(window, false);
    window.set_minimized(true);
    animate(window, true);
}

fn animate(window: &Window, wanted: bool) {
    let off = i32::from(!wanted);
    // SAFETY: the value outlives the call and its size is given. A failure only leaves the animation on.
    unsafe {
        let value = (&raw const off).cast();
        DwmSetWindowAttribute(handle(window), DWMWA_TRANSITIONS_FORCEDISABLED as u32, value, size_of_val(&off) as u32);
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

/// Asks for a file. `filter` holds pairs of a label and patterns, each ended by a zero.
pub fn pick_file(owner: isize, filter: &str) -> Option<String> {
    let mut file = vec![0u16; 4096];
    let filter = wide(filter);
    // SAFETY: the buffers outlive the call, their sizes match, and COM is set up for this thread.
    let chosen = unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let mut request: OPENFILENAMEW = std::mem::zeroed();
        request.lStructSize = size_of::<OPENFILENAMEW>() as u32;
        request.hwndOwner = owner as HWND;
        request.lpstrFilter = filter.as_ptr();
        request.lpstrFile = file.as_mut_ptr();
        request.nMaxFile = file.len() as u32;
        request.Flags = OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
        let chosen = GetOpenFileNameW(&mut request) != 0;
        CoUninitialize();
        chosen
    };
    let length = file.iter().position(|unit| *unit == 0).unwrap_or(0);
    chosen.then(|| String::from_utf16_lossy(&file[..length]))
}

/// Asks for a color, starting from the given one.
pub fn pick_color(owner: isize, color: u32) -> Option<u32> {
    // Windows keeps red in the lowest byte.
    let swap = |color: u32| color.swap_bytes() >> 8;
    let mut custom = [0xffffff; 16];
    // SAFETY: the structure and the custom colors outlive the call.
    unsafe {
        let mut request: CHOOSECOLORW = std::mem::zeroed();
        request.lStructSize = size_of::<CHOOSECOLORW>() as u32;
        request.hwndOwner = owner as HWND;
        request.rgbResult = swap(color);
        request.lpCustColors = custom.as_mut_ptr();
        request.Flags = CC_ANYCOLOR | CC_FULLOPEN | CC_RGBINIT;
        (ChooseColorW(&mut request) != 0).then(|| swap(request.rgbResult))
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

/// What makes the app start from the start menu and the Run dialog.
pub struct Registration {
    link: PathBuf,
    program: PathBuf,
    /// Where the Run dialog looks up "tw", in the part of the registry that belongs to the user.
    run_key: String,
}

impl Registration {
    pub fn of_user() -> Result<Self, String> {
        let folder = |name: &str| std::env::var_os(name).map(PathBuf::from).ok_or(format!("{name} is not set"));
        Ok(Self {
            link: folder("APPDATA")?.join("Microsoft\\Windows\\Start Menu\\Programs\\tweakterm.lnk"),
            program: folder("LOCALAPPDATA")?.join("Programs\\tweakterm\\tweakterm.exe"),
            run_key: RUN_KEY.into(),
        })
    }

    /// Copies the running program to a lasting place, so that a build folder can be cleaned.
    pub fn add(&self) -> Result<String, String> {
        let text = |error: std::io::Error| error.to_string();
        let current = std::env::current_exe().map_err(text)?;
        let program = &self.program;
        if current != *program {
            std::fs::create_dir_all(program.parent().unwrap_or(program)).map_err(text)?;
            // A running program cannot be overwritten, but it can be renamed.
            let old = program.with_extension("old");
            let _ = std::fs::remove_file(&old);
            if program.exists() {
                std::fs::rename(program, &old).map_err(text)?;
            }
            std::fs::copy(&current, program).map_err(text)?;
            let _ = std::fs::remove_file(&old);
        }
        // An old link would hand on what this one does not set, such as the taskbar id of the Electron app.
        if self.link.exists() {
            std::fs::remove_file(&self.link).map_err(text)?;
        }
        // Values go in as variables, so that no path can be read as part of the script.
        let script = "$link = (New-Object -ComObject WScript.Shell).CreateShortcut($env:TW_LINK); \
            $link.TargetPath = $env:TW_PROGRAM; $link.Arguments = ''; $link.WorkingDirectory = $env:USERPROFILE; \
            $link.IconLocation = \"$env:TW_PROGRAM,0\"; $link.Description = 'tweakterm'; $link.Save()";
        let output = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("TW_LINK", &self.link)
            .env("TW_PROGRAM", program)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(text)?;
        if !output.status.success() || !self.link.exists() {
            let reason = String::from_utf8_lossy(&output.stderr).into_owned();
            return Err(format!("could not write {}: {reason}", self.link.display()));
        }
        let value = wide(program);
        // SAFETY: the strings end with a zero and outlive the call, and the size is given in bytes.
        let result = unsafe {
            let size = size_of_val(value.as_slice()) as u32;
            let key = wide(&self.run_key);
            RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), null(), REG_SZ, value.as_ptr().cast(), size)
        };
        if result != 0 {
            return Err(format!("could not register tw: Windows error {result}"));
        }
        Ok(format!(
            "{}\n\n{}",
            tr([
                "Registered. Open it by typing tw in Win+R or finding tweakterm in the Start menu.",
                "등록했습니다. Win+R에 tw를 입력하거나 시작 메뉴에서 tweakterm을 찾아 열 수 있습니다."
            ]),
            program.display()
        ))
    }

    pub fn remove(&self) -> Result<String, String> {
        if self.link.exists() {
            std::fs::remove_file(&self.link).map_err(|error| error.to_string())?;
        }
        // SAFETY: the string ends with a zero and outlives the call.
        unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(&self.run_key).as_ptr()) };
        Ok(format!(
            "{}\n\n{}",
            tr(["Unregistered. The program file is still there.", "등록을 지웠습니다. 프로그램 파일은 남아 있습니다."]),
            self.program.display()
        ))
    }
}

#[cfg(test)]
mod tests {
    use windows_sys::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};

    use super::*;

    fn registered(key: &str) -> Option<String> {
        let mut value = [0u16; 512];
        let mut size = size_of_val(&value) as u32;
        // SAFETY: the key ends with a zero and the size matches the buffer.
        let result = unsafe {
            let target = value.as_mut_ptr().cast();
            RegGetValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), null(), RRF_RT_REG_SZ, null_mut(), target, &mut size)
        };
        (result == 0).then(|| String::from_utf16_lossy(&value[..size as usize / 2 - 1]))
    }

    #[test]
    fn the_app_is_registered_and_removed_again() {
        // A folder and a key of the test, so that the registration of the user stays as it is.
        let name = format!("tweakterm test 한글 {}", std::process::id());
        let folder = std::env::temp_dir().join(&name);
        std::fs::create_dir_all(&folder).unwrap();
        let registration = Registration {
            link: folder.join("app.lnk"),
            program: folder.join("bin\\app.exe"),
            run_key: format!("Software\\{name}"),
        };
        let added = registration.add().and_then(|_| registration.add());
        let value = registered(&registration.run_key);
        let copied = registration.program.exists() && registration.link.exists();
        let removed = registration.remove();
        let gone = registered(&registration.run_key).is_none() && !registration.link.exists();
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(added.is_ok() && removed.is_ok(), "{added:?} {removed:?}");
        assert_eq!(value.as_deref(), registration.program.to_str());
        assert!(copied && gone);
    }
}
