use gpui_kit::Window;
#[cfg(windows)]
use windows::{
    Win32::{
        Foundation::{CloseHandle, HANDLE, HWND},
        Storage::FileSystem::{
            CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
        },
        System::Threading::{CreateEventW, CreateMutexW, SetEvent, WaitForSingleObject},
    },
    core::PCWSTR,
};
#[cfg(windows)]
fn wide(v: &str) -> Vec<u16> {
    v.encode_utf16().chain(Some(0)).collect()
}
#[cfg(windows)]
pub struct Instance {
    mutex: HANDLE,
    activation: HANDLE,
}
#[cfg(windows)]
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.activation);
            let _ = CloseHandle(self.mutex);
        }
    }
}
#[cfg(test)]
pub(crate) fn test_instance() -> Instance {
    #[cfg(windows)]
    unsafe {
        Instance {
            mutex: CreateMutexW(None, false, PCWSTR::null()).unwrap(),
            activation: CreateEventW(None, false, false, PCWSTR::null()).unwrap(),
        }
    }
    #[cfg(not(windows))]
    Instance
}
#[cfg(windows)]
impl Instance {
    pub fn show_requested(&self) -> bool {
        unsafe {
            WaitForSingleObject(self.activation, 0) == windows::Win32::Foundation::WAIT_OBJECT_0
        }
    }
}
#[cfg(windows)]
pub fn single_instance() -> anyhow::Result<Option<Instance>> {
    // Keep the v1 names so old and renamed builds cannot run competing HID workers.
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    unsafe {
        let activation = CreateEventW(
            None,
            false,
            false,
            PCWSTR(wide("Local\\OpenShark.ShowWindow.v1").as_ptr()),
        )?;
        let mutex = match CreateMutexW(None, false, PCWSTR(wide("Local\\OpenShark.v1").as_ptr())) {
            Ok(handle) => handle,
            Err(error) => {
                let _ = CloseHandle(activation);
                return Err(error.into());
            }
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let result = SetEvent(activation);
            let _ = CloseHandle(mutex);
            let _ = CloseHandle(activation);
            result?;
            return Ok(None);
        }
        Ok(Some(Instance { mutex, activation }))
    }
}
#[cfg(not(windows))]
pub struct Instance;
#[cfg(not(windows))]
impl Instance {
    pub fn show_requested(&self) -> bool {
        false
    }
}
#[cfg(not(windows))]
pub fn single_instance() -> anyhow::Result<Option<Instance>> {
    Ok(Some(Instance))
}
#[derive(Clone, Copy, Debug)]
pub struct HidCapabilities {
    pub usage: u16,
    pub page: u16,
    pub input: u16,
    pub output: u16,
    pub feature: u16,
}
#[cfg(windows)]
pub fn capabilities(path: &str) -> anyhow::Result<HidCapabilities> {
    #[repr(C)]
    struct Caps {
        usage: u16,
        page: u16,
        input: u16,
        output: u16,
        feature: u16,
        rest: [u16; 27],
    }
    #[link(name = "hid")]
    unsafe extern "system" {
        fn HidD_GetPreparsedData(
            handle: *mut std::ffi::c_void,
            data: *mut *mut std::ffi::c_void,
        ) -> u8;
        fn HidD_FreePreparsedData(data: *mut std::ffi::c_void) -> u8;
        fn HidP_GetCaps(data: *mut std::ffi::c_void, caps: *mut Caps) -> i32;
    }
    unsafe {
        let h = CreateFileW(
            PCWSTR(wide(path).as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )?;
        let mut data = std::ptr::null_mut();
        let mut caps: Caps = std::mem::zeroed();
        let ok = HidD_GetPreparsedData(h.0, &mut data) != 0;
        let status = if ok { HidP_GetCaps(data, &mut caps) } else { 0 };
        if ok {
            HidD_FreePreparsedData(data);
        }
        let _ = CloseHandle(h);
        if status != 0x00110000 {
            anyhow::bail!("Cannot read HID feature descriptor");
        }
        Ok(HidCapabilities {
            usage: caps.usage,
            page: caps.page,
            input: caps.input,
            output: caps.output,
            feature: caps.feature,
        })
    }
}
#[cfg(not(windows))]
pub fn capabilities(_: &str) -> anyhow::Result<HidCapabilities> {
    anyhow::bail!("Windows HID collection discovery is required")
}
pub fn autorun() -> anyhow::Result<auto_launch::AutoLaunch> {
    autorun_named("AttackShark X11 Windows")
}
fn autorun_named(name: &str) -> anyhow::Result<auto_launch::AutoLaunch> {
    Ok(auto_launch::AutoLaunch::new(
        name,
        &std::env::current_exe()?.to_string_lossy(),
        auto_launch::WindowsEnableMode::CurrentUser,
        &["--minimized"],
    ))
}
pub fn migrate_legacy_autorun() -> anyhow::Result<()> {
    let legacy = autorun_named("OpenShark")?;
    if legacy.is_enabled()? {
        autorun()?.enable()?;
        legacy.disable()?;
    }
    Ok(())
}
pub fn autorun_enabled() -> bool {
    autorun()
        .and_then(|a| a.is_enabled().map_err(Into::into))
        .unwrap_or(false)
}
pub fn set_autorun(value: bool) -> anyhow::Result<()> {
    crate::diagnostics::event("APP", format!("Set Windows startup enabled={value}"));
    let a = autorun()?;
    if value {
        a.enable()?;
    } else {
        a.disable()?;
    }
    Ok(())
}

#[cfg(windows)]
fn native_window(window: &Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(HWND(handle.hwnd.get() as *mut _)),
        _ => None,
    }
}
#[cfg(windows)]
fn post_window_message(hwnd: HWND, message: u32, parameter: usize, position: isize) {
    use windows::Win32::{
        Foundation::{LPARAM, WPARAM},
        UI::WindowsAndMessaging::PostMessageW,
    };
    // A synchronous native state change pumps events while GPUI's App is borrowed.
    let result = unsafe { PostMessageW(Some(hwnd), message, WPARAM(parameter), LPARAM(position)) };
    match result {
        Ok(()) => crate::diagnostics::event(
            "WINDOW",
            format!("queued message={message:04X} parameter={parameter:04X}"),
        ),
        Err(error) => crate::diagnostics::event("ERROR", format!("Window request failed: {error}")),
    }
}
#[cfg(windows)]
fn window_drag(window: &Window, hit: usize) {
    use windows::Win32::{
        Foundation::POINT,
        UI::{
            Input::KeyboardAndMouse::ReleaseCapture,
            WindowsAndMessaging::{GetCursorPos, WM_NCLBUTTONDOWN},
        },
    };
    if let Some(hwnd) = native_window(window) {
        unsafe {
            let mut position = POINT::default();
            if let Err(error) = GetCursorPos(&mut position) {
                crate::diagnostics::event(
                    "ERROR",
                    format!("Window pointer position unavailable: {error}"),
                );
                return;
            }
            let coordinates = ((position.y as u32 & 0xffff) << 16) | (position.x as u32 & 0xffff);
            let _ = ReleaseCapture();
            post_window_message(hwnd, WM_NCLBUTTONDOWN, hit, coordinates as isize);
        }
    }
}
pub fn begin_move(window: &Window) {
    #[cfg(windows)]
    window_drag(window, 2);
    #[cfg(not(windows))]
    window.start_window_move();
}
pub fn begin_resize(window: &Window, hit: usize) {
    #[cfg(windows)]
    window_drag(window, hit);
    #[cfg(not(windows))]
    {
        let _ = (window, hit);
    }
}
pub fn toggle_maximize(window: &Window) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            IsZoomed, SC_MAXIMIZE, SC_RESTORE, WM_SYSCOMMAND,
        };
        if let Some(hwnd) = native_window(window) {
            let command = if unsafe { IsZoomed(hwnd) }.as_bool() {
                SC_RESTORE
            } else {
                SC_MAXIMIZE
            };
            post_window_message(hwnd, WM_SYSCOMMAND, command as usize, 0);
        }
    }
    #[cfg(not(windows))]
    window.zoom_window();
}
pub fn minimize(window: &Window) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{SC_MINIMIZE, WM_SYSCOMMAND};
        if let Some(hwnd) = native_window(window) {
            post_window_message(hwnd, WM_SYSCOMMAND, SC_MINIMIZE as usize, 0);
        }
    }
    #[cfg(not(windows))]
    window.minimize_window();
}

pub fn activate(window: &Window) {
    // GPUI queues native activation and restores only minimized windows, preserving maximization.
    window.activate_window();
}

pub fn is_minimized(window: &Window) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::IsIconic;
        native_window(window).is_some_and(|hwnd| unsafe { IsIconic(hwnd) }.as_bool())
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        false
    }
}

/// Bounds in GPUI logical pixels, clamped to the clicked monitor's work area.
pub(crate) fn popup_pointer_down() -> bool {
    #[cfg(all(windows, not(test)))]
    unsafe {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON,
        };
        return GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0
            || GetAsyncKeyState(VK_RBUTTON.0 as i32) < 0;
    }
    #[cfg(any(not(windows), test))]
    false
}

pub fn tray_popup_bounds(cx: &gpui_kit::App) -> (gpui_kit::Bounds<gpui_kit::Pixels>, f32, bool) {
    use gpui_kit::{Bounds, point, px, size};
    #[cfg(windows)]
    unsafe {
        use windows::Win32::{
            Foundation::POINT,
            Graphics::Gdi::{
                GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
            },
            UI::{
                HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
                WindowsAndMessaging::GetCursorPos,
            },
        };
        let mut cursor = POINT::default();
        if GetCursorPos(&mut cursor).is_ok() {
            let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                let (mut dx, mut dy) = (96, 96);
                let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
                let scale = dx.max(96) as f32 / 96.;
                let r = info.rcWork;
                let (left, top, right, bottom) = (
                    r.left as f32 / scale,
                    r.top as f32 / scale,
                    r.right as f32 / scale,
                    r.bottom as f32 / scale,
                );
                let (mx, my) = (cursor.x as f32 / scale, cursor.y as f32 / scale);
                let (width, height) = (
                    400f32.min(right - left - 16.),
                    450f32.min(bottom - top - 16.),
                );
                let x = (mx - 300.).clamp(left + 8., (right - width - 8.).max(left + 8.));
                let below = my > top + height + 12.;
                let y = if below {
                    (my - height - 10.).min(bottom - height - 8.)
                } else {
                    my + 14.
                }
                .clamp(top + 8., (bottom - height - 8.).max(top + 8.));
                return (
                    Bounds::new(point(px(x), px(y)), size(px(width), px(height))),
                    (mx - x).clamp(24., width - 24.),
                    below,
                );
            }
        }
    }
    let bounds = Bounds::centered(None, size(px(400.), px(450.)), cx);
    (bounds, 300., true)
}

/// Windows 11's rectangular DWM frame must not surround our transparent popup.
pub fn remove_popup_frame(window: &Window, caret: f32, caret_below: bool) {
    #[cfg(windows)]
    if let Some(hwnd) = native_window(window) {
        use windows::Win32::Graphics::Dwm::{
            DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DwmSetWindowAttribute,
        };
        unsafe {
            let no_border: u32 = 0xfffffffe;
            let no_native_rounding: u32 = 1;
            // Older Windows versions may not expose these cosmetic attributes.
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR, &no_border as *const _ as _, 4);
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &no_native_rounding as *const _ as _,
                4,
            );
        }
        // Clip the native surface too: transparent corners must not retain a square frame.
        use windows::Win32::{
            Foundation::{POINT, RECT},
            Graphics::Gdi::{
                CombineRgn, CreatePolygonRgn, CreateRoundRectRgn, DeleteObject, RGN_OR,
                SetWindowRgn, WINDING,
            },
            UI::WindowsAndMessaging::GetClientRect,
        };
        unsafe {
            let mut bounds = RECT::default();
            if GetClientRect(hwnd, &mut bounds).is_err() {
                return;
            }
            let scale = window.scale_factor();
            let pad = (14. * scale).round() as i32;
            let radius = (54. * scale).round() as i32;
            let top = if caret_below { 0 } else { pad };
            let bottom = bounds.bottom - if caret_below { pad } else { 0 };
            let region = CreateRoundRectRgn(0, top, bounds.right, bottom, radius, radius);
            if region.0.is_null() {
                crate::diagnostics::event("ERROR", "Popup shape allocation failed");
                return;
            }
            if caret_below {
                let x = (caret * scale).round() as i32;
                let arrow = CreatePolygonRgn(
                    &[
                        POINT {
                            x: x - pad,
                            y: bottom - 1,
                        },
                        POINT {
                            x,
                            y: bounds.bottom,
                        },
                        POINT {
                            x: x + pad,
                            y: bottom - 1,
                        },
                    ],
                    WINDING,
                );
                if !arrow.0.is_null() {
                    let combined = CombineRgn(Some(region), Some(region), Some(arrow), RGN_OR);
                    let _ = DeleteObject(arrow.into());
                    if combined.0 == 0 {
                        let _ = DeleteObject(region.into());
                        crate::diagnostics::event("ERROR", "Popup caret region failed");
                        return;
                    }
                }
            }
            // Windows owns the region after a successful SetWindowRgn.
            if SetWindowRgn(hwnd, Some(region), true) == 0 {
                let _ = DeleteObject(region.into());
                crate::diagnostics::event("ERROR", "Popup native shape failed");
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (window, caret, caret_below);
}
pub fn main_window_bounds(cx: &gpui_kit::App) -> gpui_kit::Bounds<gpui_kit::Pixels> {
    use gpui_kit::{Bounds, point, px, size};
    if let Some(display) = cx.primary_display() {
        let area = display.visible_bounds();
        let width = px(1360.).min(area.size.width - px(32.));
        let height = px(768.).min(area.size.height - px(32.));
        Bounds::new(
            point(
                area.origin.x + (area.size.width - width) / 2.,
                area.origin.y + (area.size.height - height) / 2.,
            ),
            size(width, height),
        )
    } else {
        Bounds::centered(None, size(px(1280.), px(760.)), cx)
    }
}

pub fn main_window_min_size(cx: &gpui_kit::App) -> gpui_kit::Size<gpui_kit::Pixels> {
    use gpui_kit::{px, size};
    let bounds = main_window_bounds(cx);
    size(
        px(960.).min(bounds.size.width),
        px(640.).min(bounds.size.height),
    )
}
