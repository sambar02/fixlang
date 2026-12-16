use crate::loader::LayoutRegistry;
use crate::models::{AppConfig, HotkeyConfig};
use raw_window_handle::{HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::num::NonZeroIsize;
use std::sync::mpsc;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    REG_VALUE_TYPE,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetClientRect, GetSystemMetrics, LoadCursorW, RegisterClassW,
    SetForegroundWindow, ShowWindow, CS_HREDRAW, CS_VREDRAW, IDC_ARROW, SM_CXSCREEN, SM_CYSCREEN,
    SW_HIDE, SW_SHOW, WINDOW_EX_STYLE, WM_CLOSE, WNDCLASSW, WS_CAPTION, WS_MINIMIZEBOX,
    WS_OVERLAPPED, WS_SYSMENU,
};
use wry::dpi::{LogicalPosition, PhysicalSize};
use wry::{Rect, WebView, WebViewBuilder};

const DASHBOARD_HTML: &str = include_str!("dashboard.html");

#[derive(Debug, Clone)]
pub enum DashboardEvent {
    ApplySettings {
        active_language: String,
        variant_id: Option<String>,
        auto_switch_language: bool,
        online_translit: bool,
        show_notifications: bool,
        smart_popup: bool,
        run_at_startup: bool,
        theme: String,
    },
    ChangeTheme(String),
    OpenConfigFile,
    OpenWebDemo,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcMessage {
    Apply {
        active_language: String,
        variant_id: Option<String>,
        auto_switch_language: bool,
        online_translit: bool,
        show_notifications: bool,
        smart_popup: bool,
        run_at_startup: bool,
        theme: String,
    },
    ChangeTheme {
        theme: String,
    },
    OpenConfig,
    HideTray,
    OpenWebDemo,
}

#[derive(Serialize)]
struct JsVariant {
    id: Option<String>,
    label: String,
}

#[derive(Serialize)]
struct JsLang {
    code: String,
    label: String,
    variants: Vec<JsVariant>,
}

#[derive(Serialize)]
struct JsState {
    langs: Vec<JsLang>,
    active_language: String,
    active_variant: Option<String>,
    auto_switch_language: bool,
    online_translit: bool,
    show_notifications: bool,
    smart_popup: bool,
    run_at_startup: bool,
    suspended: bool,
    theme: String,
    is_dark: bool,
    hotkeys: HotkeyConfig,
}

struct Win32Handle(HWND);

impl HasWindowHandle for Win32Handle {
    fn window_handle(&self) -> Result<WindowHandle<'_>, raw_window_handle::HandleError> {
        let nz = NonZeroIsize::new(self.0 .0 as isize)
            .ok_or(raw_window_handle::HandleError::Unavailable)?;
        let handle = Win32WindowHandle::new(nz);
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn is_windows_dark_mode() -> bool {
    let subkey = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let val_name = to_wide("AppsUseLightTheme");
    unsafe {
        let mut hkey = HKEY::default();
        let res = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        );
        if res.0 != 0 {
            return true;
        }
        let mut data: u32 = 1;
        let mut size = std::mem::size_of::<u32>() as u32;
        let mut reg_type = REG_VALUE_TYPE(0);
        let q = RegQueryValueExW(
            hkey,
            PCWSTR(val_name.as_ptr()),
            None,
            Some(&mut reg_type),
            Some(&mut data as *mut u32 as *mut u8),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        if q.0 == 0 {
            data == 0
        } else {
            true
        }
    }
}

pub fn resolve_is_dark(theme_mode: &str) -> bool {
    match theme_mode {
        "dark" => true,
        "light" => false,
        _ => is_windows_dark_mode(),
    }
}

/// Apply Dark / Light / System theme to native Windows menus (including System Tray right-click menu!)
pub fn apply_windows_menu_theme(theme_mode: &str) {
    // uxtheme.dll ordinal 135: SetPreferredAppMode(0=Default, 1=AllowDark, 2=ForceDark, 3=ForceLight)
    // uxtheme.dll ordinal 136: FlushMenuThemes()
    let mode_val: i32 = match theme_mode {
        "dark" => 2,
        "light" => 3,
        _ => 1,
    };
    let lib_name = to_wide("uxtheme.dll");
    unsafe {
        if let Ok(hmod) = LoadLibraryW(PCWSTR(lib_name.as_ptr())) {
            if let Some(p_set) = GetProcAddress(hmod, windows::core::PCSTR(135 as *const u8)) {
                let set_preferred: extern "system" fn(i32) -> i32 = std::mem::transmute(p_set);
                let _ = set_preferred(mode_val);
            }
            if let Some(p_flush) = GetProcAddress(hmod, windows::core::PCSTR(136 as *const u8)) {
                let flush: extern "system" fn() = std::mem::transmute(p_flush);
                flush();
            }
        }
    }
}

fn apply_titlebar_theme(hwnd: HWND, is_dark: bool) {
    let dark_val: i32 = if is_dark { 1 } else { 0 };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

pub struct DashboardWindow {
    hwnd: HWND,
    webview: WebView,
    langs: Vec<JsLang>,
    event_rx: mpsc::Receiver<DashboardEvent>,
}

impl DashboardWindow {
    pub fn new(
        registry: &LayoutRegistry,
        cfg: &AppConfig,
        startup_enabled: bool,
    ) -> Result<Self, String> {
        let (event_tx, event_rx) = mpsc::channel();

        let langs: Vec<JsLang> = registry
            .all_sorted()
            .into_iter()
            .map(|l| {
                let mut variants = vec![JsVariant {
                    id: None,
                    label: format!("Default ({})", l.klid),
                }];
                for v in &l.variants {
                    variants.push(JsVariant {
                        id: Some(v.id.clone()),
                        label: format!("{} ({})", v.name, v.klid),
                    });
                }
                JsLang {
                    code: l.code.clone(),
                    label: format!("{} [{}]", l.name, l.code.to_uppercase()),
                    variants,
                }
            })
            .collect();

        let class_name = to_wide("FixLangWebViewDashboard");
        let title = to_wide("FixLang v0.3.0");
        let is_dark = resolve_is_dark(&cfg.theme);

        unsafe {
            let hmod = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
            let hinstance = HINSTANCE(hmod.0);
            let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();

            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(dashboard_wnd_proc),
                hInstance: hinstance,
                hCursor: cursor,
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let sx = GetSystemMetrics(SM_CXSCREEN);
            let sy = GetSystemMetrics(SM_CYSCREEN);
            let base_w = 800;
            let base_h = 560;
            let pos_x = ((sx - base_w) / 2).max(40);
            let pos_y = ((sy - base_h) / 2).max(40);

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                PCWSTR(class_name.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
                pos_x,
                pos_y,
                base_w,
                base_h,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW dashboard: {e}"))?;

            // Scale window nicely for HiDPI displays
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            let scale = dpi / 96.0;
            if scale > 1.05 {
                let sw = (base_w as f32 * scale) as i32;
                let sh = (base_h as f32 * scale) as i32;
                let nx = ((sx - sw) / 2).max(20);
                let ny = ((sy - sh) / 2).max(20);
                let _ = windows::Win32::UI::WindowsAndMessaging::MoveWindow(hwnd, nx, ny, sw, sh, false);
            }

            apply_titlebar_theme(hwnd, is_dark);

            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let cw = (rc.right - rc.left).max(1) as u32;
            let ch = (rc.bottom - rc.top).max(1) as u32;

            let hwnd_raw = hwnd.0 as isize;
            let webview = WebViewBuilder::new()
                .with_html(DASHBOARD_HTML)
                .with_bounds(Rect {
                    position: LogicalPosition::new(0, 0).into(),
                    size: PhysicalSize::new(cw, ch).into(),
                })
                .with_ipc_handler(move |req| {
                    if let Ok(msg) = serde_json::from_str::<IpcMessage>(req.body()) {
                        match msg {
                            IpcMessage::HideTray => {
                                let _ = ShowWindow(HWND(hwnd_raw as *mut c_void), SW_HIDE);
                            }
                            IpcMessage::OpenConfig => {
                                let _ = event_tx.send(DashboardEvent::OpenConfigFile);
                            }
                            IpcMessage::OpenWebDemo => {
                                let _ = event_tx.send(DashboardEvent::OpenWebDemo);
                            }
                            IpcMessage::ChangeTheme { theme } => {
                                let _ = event_tx.send(DashboardEvent::ChangeTheme(theme));
                            }
                            IpcMessage::Apply {
                                active_language,
                                variant_id,
                                auto_switch_language,
                                online_translit,
                                show_notifications,
                                smart_popup,
                                run_at_startup,
                                theme,
                            } => {
                                let _ = event_tx.send(DashboardEvent::ApplySettings {
                                    active_language,
                                    variant_id,
                                    auto_switch_language,
                                    online_translit,
                                    show_notifications,
                                    smart_popup,
                                    run_at_startup,
                                    theme,
                                });
                            }
                        }
                    }
                })
                .build(&Win32Handle(hwnd))
                .map_err(|e| format!("WebView2 init error: {e}"))?;

            let win = Self {
                hwnd,
                webview,
                langs,
                event_rx,
            };
            win.sync_from_config(cfg, startup_enabled, false);
            Ok(win)
        }
    }

    pub fn sync_from_config(&self, cfg: &AppConfig, startup_enabled: bool, suspended: bool) {
        let is_dark = resolve_is_dark(&cfg.theme);
        apply_titlebar_theme(self.hwnd, is_dark);

        let js_state = JsState {
            langs: self
                .langs
                .iter()
                .map(|l| JsLang {
                    code: l.code.clone(),
                    label: l.label.clone(),
                    variants: l
                        .variants
                        .iter()
                        .map(|v| JsVariant {
                            id: v.id.clone(),
                            label: v.label.clone(),
                        })
                        .collect(),
                })
                .collect(),
            active_language: cfg.active_language.clone(),
            active_variant: cfg.active_variants.get(&cfg.active_language).cloned(),
            auto_switch_language: cfg.auto_switch_language,
            online_translit: cfg.online_translit,
            show_notifications: cfg.show_notifications,
            smart_popup: cfg.smart_popup,
            run_at_startup: startup_enabled,
            suspended,
            theme: cfg.theme.clone(),
            is_dark,
            hotkeys: cfg.hotkeys.clone(),
        };

        if let Ok(json) = serde_json::to_string(&js_state) {
            let script = format!("if(window.syncState) window.syncState({json});");
            let _ = self.webview.evaluate_script(&script);
        }
    }

    pub fn show(&self, cfg: &AppConfig, startup_enabled: bool, suspended: bool) {
        self.sync_from_config(cfg, startup_enabled, suspended);
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
        }
    }

    pub fn set_status(&self, msg: &str) {
        if let Ok(json_msg) = serde_json::to_string(msg) {
            let script = format!("if(window.setStatus) window.setStatus({json_msg});");
            let _ = self.webview.evaluate_script(&script);
        }
    }

    pub fn try_recv_event(&self) -> Option<DashboardEvent> {
        self.event_rx.try_recv().ok()
    }
}

unsafe extern "system" fn dashboard_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CLOSE => {
            let _ = ShowWindow(hwnd, SW_HIDE);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}