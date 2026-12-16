$ErrorActionPreference = "Stop"
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
$root = Get-Location

# 1. Add Win32_Graphics_Gdi & Win32_System_LibraryLoader to root Cargo.toml
$cargoPath = Join-Path $root "Cargo.toml"
$cargoTxt = [IO.File]::ReadAllText($cargoPath)
if ($cargoTxt -notmatch 'Win32_Graphics_Gdi') {
    $cargoTxt = $cargoTxt -replace '"Win32_System_Registry",', "`"Win32_System_Registry`",`r`n    `"Win32_Graphics_Gdi`",`r`n    `"Win32_System_LibraryLoader`","
    [IO.File]::WriteAllText($cargoPath, $cargoTxt, $utf8NoBom)
    Write-Host "[OK] Added GDI & LibraryLoader Win32 features to Cargo.toml" -ForegroundColor Green
}

# 2. Add smart_popup: bool (default true) to crates/fixlang-core/src/models.rs
$modelsPath = Join-Path $root "crates\fixlang-core\src\models.rs"
$modelsTxt = [IO.File]::ReadAllText($modelsPath)
if ($modelsTxt -notmatch 'pub smart_popup: bool') {
    $modelsTxt = $modelsTxt -replace 'pub struct AppConfig \{', "fn default_true() -> bool {`r`n    true`r`n}`r`n`r`npub struct AppConfig {"
    $modelsTxt = $modelsTxt -replace 'pub run_at_startup: bool,', "pub run_at_startup: bool,`r`n    #[serde(default = `"default_true`")]`r`n    pub smart_popup: bool,"
    $modelsTxt = $modelsTxt -replace 'run_at_startup: false,', "run_at_startup: false,`r`n            smart_popup: true,"
    [IO.File]::WriteAllText($modelsPath, $modelsTxt, $utf8NoBom)
    Write-Host "[OK] Added smart_popup to AppConfig" -ForegroundColor Green
}

# 3. Create src/popup.rs (non-activating floating Win32 suggestion pill)
$popupCode = @'
use std::sync::{mpsc, Mutex, OnceLock};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateFontW, CreateRoundRectRgn, CreateSolidBrush, DeleteObject,
    DrawTextW, EndPaint, FillRect, InvalidateRect, SelectObject, SetBkMode, SetTextColor,
    SetWindowRgn, DT_CENTER, DT_SINGLELINE, DT_VCENTER, HGDIOBJ, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetCursorPos, GetForegroundWindow, GetGUIThreadInfo,
    GetWindowThreadProcessId, KillTimer, LoadCursorW, RegisterClassW, SetTimer, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GUITHREADINFO, HWND_TOPMOST, IDC_HAND, SWP_NOACTIVATE,
    SWP_SHOWWINDOW, SW_HIDE, WM_LBUTTONDOWN, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const POPUP_TIMER_ID: usize = 9001;
const POPUP_TIMEOUT_MS: u32 = 2800;

#[derive(Debug, Clone)]
pub struct PopupSuggestion {
    pub original: String,
    pub suggested: String,
    pub trailing_char: char,
}

struct PopupSharedState {
    label: String,
    suggestion: Option<PopupSuggestion>,
    click_tx: mpsc::Sender<PopupSuggestion>,
}

static POPUP_STATE: OnceLock<Mutex<PopupSharedState>> = OnceLock::new();

pub struct SuggestionPopup {
    hwnd: HWND,
    click_rx: mpsc::Receiver<PopupSuggestion>,
}

impl SuggestionPopup {
    pub fn new() -> Result<Self, String> {
        let (click_tx, click_rx) = mpsc::channel();
        let _ = POPUP_STATE.set(Mutex::new(PopupSharedState {
            label: String::new(),
            suggestion: None,
            click_tx,
        }));

        let class_name: Vec<u16> = "FixLangPopupClass\0".encode_utf16().collect();

        unsafe {
            let hmod = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
            let hinstance = HINSTANCE(hmod.0);
            let cursor = LoadCursorW(None, IDC_HAND).unwrap_or_default();

            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(popup_wnd_proc),
                hInstance: hinstance,
                hCursor: cursor,
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                PCWSTR(class_name.as_ptr()),
                PCWSTR::null(),
                WS_POPUP,
                0,
                0,
                160,
                34,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW: {e}"))?;

            Ok(Self { hwnd, click_rx })
        }
    }

    pub fn show(&self, suggestion: PopupSuggestion) {
        let display = format!("\u{26A1} {}", suggestion.suggested);
        let char_len = display.chars().count() as i32;
        let width = (char_len * 11 + 36).clamp(110, 320);
        let height = 34;

        if let Some(lock) = POPUP_STATE.get() {
            if let Ok(mut state) = lock.lock() {
                state.label = display;
                state.suggestion = Some(suggestion);
            }
        }

        let (x, y) = get_caret_or_cursor_position();

        unsafe {
            let rgn = CreateRoundRectRgn(0, 0, width + 1, height + 1, 12, 12);
            let _ = SetWindowRgn(self.hwnd, rgn, true);

            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(self.hwnd, None, true);
            let _ = KillTimer(self.hwnd, POPUP_TIMER_ID);
            let _ = SetTimer(self.hwnd, POPUP_TIMER_ID, POPUP_TIMEOUT_MS, None);
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, POPUP_TIMER_ID);
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn try_recv_click(&self) -> Option<PopupSuggestion> {
        self.click_rx.try_recv().ok()
    }
}

fn get_caret_or_cursor_position() -> (i32, i32) {
    unsafe {
        let fg = GetForegroundWindow();
        if !fg.0.is_null() {
            let tid = GetWindowThreadProcessId(fg, None);
            let mut info = GUITHREADINFO {
                cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
                ..Default::default()
            };
            if GetGUIThreadInfo(tid, &mut info).is_ok() && !info.hwndCaret.0.is_null() {
                let mut pt = POINT {
                    x: info.rcCaret.left,
                    y: info.rcCaret.bottom + 6,
                };
                if ClientToScreen(info.hwndCaret, &mut pt).as_bool() && (pt.x != 0 || pt.y != 0) {
                    return (pt.x.max(10), pt.y.max(10));
                }
            }
        }

        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_ok() {
            return ((pt.x + 12).max(10), (pt.y + 18).max(10));
        }
    }
    (120, 120)
}

unsafe extern "system" fn popup_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            // Deep blue modern badge background (#1E3A8A -> BGR 0x8A3A1E)
            let bg_brush = CreateSolidBrush(COLORREF(0x00EB6325));
            FillRect(hdc, &ps.rcPaint, bg_brush);
            let _ = DeleteObject(HGDIOBJ(bg_brush.0));

            let font_face: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
            let hfont = CreateFontW(
                -16,
                0,
                0,
                0,
                600,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                PCWSTR(font_face.as_ptr()),
            );
            let old_font = SelectObject(hdc, HGDIOBJ(hfont.0));

            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, COLORREF(0x00FFFFFF));

            let text = POPUP_STATE
                .get()
                .and_then(|l| l.lock().ok().map(|s| s.label.clone()))
                .unwrap_or_default();
            let mut wide: Vec<u16> = text.encode_utf16().collect();
            let mut rect: RECT = ps.rcPaint;

            if !wide.is_empty() {
                DrawTextW(
                    hdc,
                    Some(&mut wide),
                    &mut rect,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
            }

            SelectObject(hdc, old_font);
            let _ = DeleteObject(HGDIOBJ(hfont.0));
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let _ = KillTimer(hwnd, POPUP_TIMER_ID);
            let _ = ShowWindow(hwnd, SW_HIDE);
            if let Some(lock) = POPUP_STATE.get() {
                if let Ok(mut state) = lock.lock() {
                    if let Some(sugg) = state.suggestion.take() {
                        let _ = state.click_tx.send(sugg);
                    }
                }
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == POPUP_TIMER_ID {
                let _ = KillTimer(hwnd, POPUP_TIMER_ID);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
'@
[IO.File]::WriteAllText((Join-Path $root "src\popup.rs"), $popupCode, $utf8NoBom)
Write-Host "[OK] Created src/popup.rs" -ForegroundColor Green

# 4. Create src/watcher.rs (lightweight, toggleable WH_KEYBOARD_LL word watcher)
$watcherCode = @'
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_BACK, VK_CONTROL, VK_ESCAPE, VK_LWIN, VK_MENU, VK_OEM_1, VK_OEM_2,
    VK_OEM_3, VK_OEM_4, VK_OEM_5, VK_OEM_6, VK_OEM_7, VK_OEM_COMMA, VK_OEM_PERIOD, VK_RETURN,
    VK_RWIN, VK_SHIFT, VK_SPACE, VK_TAB,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN,
    WM_QUIT, WM_SYSKEYDOWN,
};

#[derive(Debug, Clone)]
pub struct TypedWordEvent {
    pub word: String,
    pub trailing_char: char,
}

struct HookContext {
    buffer: String,
    tx: Option<mpsc::Sender<TypedWordEvent>>,
}

static HOOK_CTX: OnceLock<Mutex<HookContext>> = OnceLock::new();

fn ctx() -> &'static Mutex<HookContext> {
    HOOK_CTX.get_or_init(|| {
        Mutex::new(HookContext {
            buffer: String::with_capacity(32),
            tx: None,
        })
    })
}

pub struct KeyWatcher {
    rx: mpsc::Receiver<TypedWordEvent>,
    tx: mpsc::Sender<TypedWordEvent>,
    thread_id: AtomicU32,
    handle: Option<JoinHandle<()>>,
}

impl KeyWatcher {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            rx,
            tx,
            thread_id: AtomicU32::new(0),
            handle: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.handle.is_some()
    }

    pub fn start(&mut self) {
        if self.handle.is_some() {
            return;
        }
        if let Ok(mut guard) = ctx().lock() {
            guard.buffer.clear();
            guard.tx = Some(self.tx.clone());
        }

        let (tid_tx, tid_rx) = mpsc::channel::<u32>();
        let handle = thread::spawn(move || unsafe {
            let tid = GetCurrentThreadId();
            let _ = tid_tx.send(tid);

            let Ok(hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), None, 0) else {
                return;
            };

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = UnhookWindowsHookEx(hook);
        });

        if let Ok(tid) = tid_rx.recv() {
            self.thread_id.store(tid, Ordering::SeqCst);
        }
        self.handle = Some(handle);
    }

    pub fn stop(&mut self) {
        let tid = self.thread_id.swap(0, Ordering::SeqCst);
        if tid != 0 {
            unsafe {
                let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        if let Ok(mut guard) = ctx().lock() {
            guard.buffer.clear();
            guard.tx = None;
        }
    }

    pub fn try_recv(&self) -> Option<TypedWordEvent> {
        self.rx.try_recv().ok()
    }
}

impl Drop for KeyWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

fn is_key_down(vk: u16) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn vk_to_ascii(vk: u32, shift: bool) -> Option<char> {
    if (0x41..=0x5A).contains(&vk) {
        let base = (vk as u8) as char;
        return Some(if shift { base } else { base.to_ascii_lowercase() });
    }
    if vk == VK_OEM_1.0 as u32 {
        return Some(if shift { ':' } else { ';' });
    }
    if vk == VK_OEM_7.0 as u32 {
        return Some(if shift { '"' } else { '\'' });
    }
    if vk == VK_OEM_4.0 as u32 {
        return Some(if shift { '{' } else { '[' });
    }
    if vk == VK_OEM_6.0 as u32 {
        return Some(if shift { '}' } else { ']' });
    }
    if vk == VK_OEM_COMMA.0 as u32 {
        return Some(if shift { '<' } else { ',' });
    }
    if vk == VK_OEM_PERIOD.0 as u32 {
        return Some(if shift { '>' } else { '.' });
    }
    if vk == VK_OEM_2.0 as u32 {
        return Some(if shift { '?' } else { '/' });
    }
    if vk == VK_OEM_5.0 as u32 {
        return Some(if shift { '|' } else { '\\' });
    }
    if vk == VK_OEM_3.0 as u32 {
        return Some(if shift { '~' } else { '`' });
    }
    None
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && (wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN) {
        let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        // Ignore injected keys (from SendInput)
        if (kb.flags.0 & 0x10) == 0 {
            let ctrl = is_key_down(VK_CONTROL.0);
            let alt = is_key_down(VK_MENU.0);
            let win = is_key_down(VK_LWIN.0) || is_key_down(VK_RWIN.0);

            if let Ok(mut guard) = ctx().lock() {
                if ctrl || alt || win {
                    guard.buffer.clear();
                } else {
                    let vk = kb.vkCode;
                    if vk == VK_BACK.0 as u32 {
                        guard.buffer.pop();
                    } else if vk == VK_SPACE.0 as u32 {
                        if guard.buffer.len() >= 2 {
                            let word = std::mem::take(&mut guard.buffer);
                            if let Some(ref tx) = guard.tx {
                                let _ = tx.send(TypedWordEvent {
                                    word,
                                    trailing_char: ' ',
                                });
                            }
                        } else {
                            guard.buffer.clear();
                        }
                    } else if vk == VK_RETURN.0 as u32
                        || vk == VK_TAB.0 as u32
                        || vk == VK_ESCAPE.0 as u32
                    {
                        guard.buffer.clear();
                    } else {
                        let shift = is_key_down(VK_SHIFT.0);
                        if let Some(ch) = vk_to_ascii(vk, shift) {
                            if guard.buffer.len() < 40 {
                                guard.buffer.push(ch);
                            } else {
                                guard.buffer.clear();
                            }
                        } else if (0x21..=0x28).contains(&vk) {
                            // Arrow keys / Home / End / PageUp / PageDown invalidate word buffer
                            guard.buffer.clear();
                        }
                    }
                }
            }
        }
    }

    CallNextHookEx(None, code, wparam, lparam)
}
'@
[IO.File]::WriteAllText((Join-Path $root "src\watcher.rs"), $watcherCode, $utf8NoBom)
Write-Host "[OK] Created src/watcher.rs" -ForegroundColor Green

# 5. Add replace_typed_word to src/win_input.rs
$winInputPath = Join-Path $root "src\win_input.rs"
$winInputTxt = [IO.File]::ReadAllText($winInputPath)
if ($winInputTxt -notmatch 'pub fn replace_typed_word') {
    $addReplace = @'

/// Erase `erase_count` characters behind the caret using Backspace, then paste `replacement`.
pub fn replace_typed_word(erase_count: usize, replacement: &str) -> Result<(), String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_BACK;

    let mut clipboard =
        Clipboard::new().map_err(|e| format!("Failed to access clipboard: {e}"))?;
    let previous = clipboard.get_text().ok();

    let mut inputs = Vec::with_capacity(erase_count * 2);
    for _ in 0..erase_count {
        inputs.push(make_key_input(VK_BACK, KEYBD_EVENT_FLAGS(0)));
        inputs.push(make_key_input(VK_BACK, KEYEVENTF_KEYUP));
    }

    if !inputs.is_empty() {
        unsafe {
            SendInput(&inputs, size_of::<INPUT>() as i32);
        }
        thread::sleep(Duration::from_millis(35));
    }

    paste_and_restore(replacement, previous)
}
'@
    $winInputTxt = $winInputTxt -replace '#\[cfg\(test\)\]', ($addReplace + "`r`n#[cfg(test)]")
    [IO.File]::WriteAllText($winInputPath, $winInputTxt, $utf8NoBom)
    Write-Host "[OK] Added replace_typed_word to src/win_input.rs" -ForegroundColor Green
}

# 6. Update src/tray.rs to add Smart Suggestion Popup toggle
$trayPath = Join-Path $root "src\tray.rs"
$trayTxt = [IO.File]::ReadAllText($trayPath)
if ($trayTxt -notmatch 'ToggleSmartPopup') {
    $trayTxt = $trayTxt -replace 'ToggleNotifications,', "ToggleNotifications,`r`n    ToggleSmartPopup,"
    $trayTxt = $trayTxt -replace 'notif_item: CheckMenuItem,', "notif_item: CheckMenuItem,`r`n    smart_popup_item: CheckMenuItem,"
    $trayTxt = $trayTxt -replace 'let startup_item = CheckMenuItem::new\(', "let smart_popup_item = CheckMenuItem::new(`r`n            `"Smart Suggestion Popup`",`r`n            true,`r`n            cfg.smart_popup,`r`n            None,`r`n        );`r`n        let startup_item = CheckMenuItem::new("
    $trayTxt = $trayTxt -replace 'settings_submenu\.append\(&notif_item\)\.map_err\(\|e\| e\.to_string\(\)\)\?;', "settings_submenu.append(&notif_item).map_err(|e| e.to_string())?;`r`n        settings_submenu.append(&smart_popup_item).map_err(|e| e.to_string())?;"
    $trayTxt = $trayTxt -replace 'notif_item,\r?\n            startup_item,', "notif_item,`r`n            smart_popup_item,`r`n            startup_item,"
    $trayTxt = $trayTxt -replace 'return Some\(TrayAction::ToggleNotifications\);\r?\n        \}', "return Some(TrayAction::ToggleNotifications);`r`n        }`r`n        if id == self.smart_popup_item.id() {`r`n            return Some(TrayAction::ToggleSmartPopup);`r`n        }"
    $trayTxt = $trayTxt -replace 'self\.notif_item\.set_checked\(cfg\.show_notifications\);', "self.notif_item.set_checked(cfg.show_notifications);`r`n        self.smart_popup_item.set_checked(cfg.smart_popup);"
    [IO.File]::WriteAllText($trayPath, $trayTxt, $utf8NoBom)
    Write-Host "[OK] Added Smart Suggestion Popup toggle to src/tray.rs" -ForegroundColor Green
}

# 7. Update src/main.rs to wire popup + watcher + resolved variants
$mainCode = @'
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod config;
mod converter;
mod loader;
mod models;
mod popup;
mod translit;
mod tray;
mod watcher;
mod win_input;
mod win_lang;

use fixlang_core::detector::analyze_word;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use loader::LayoutRegistry;
use models::{AppConfig, ConversionDirection, ConversionMode};
use popup::{PopupSuggestion, SuggestionPopup};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tray::{TrayAction, TrayController};
use tray_icon::menu::MenuEvent;
use watcher::KeyWatcher;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, PostQuitMessage, SetTimer, TranslateMessage, MSG,
};

struct SingleInstanceGuard(HANDLE);

impl SingleInstanceGuard {
    fn acquire(name: &str) -> Result<Self, String> {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let handle = CreateMutexW(None, false, PCWSTR(wide.as_ptr()))
                .map_err(|e| format!("CreateMutexW failed: {e}"))?;

            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                return Err("FixLang is already running.".to_string());
            }

            Ok(Self(handle))
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

fn parse_hotkey(spec: &str) -> Result<HotKey, String> {
    let mut modifiers = Modifiers::empty();
    let mut key_code: Option<Code> = None;

    for raw_part in spec.split('+') {
        let part = raw_part.trim().to_ascii_lowercase();
        match part.as_str() {
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            "win" | "super" | "meta" => modifiers |= Modifiers::SUPER,
            other => {
                key_code = parse_key_code(other);
                if key_code.is_none() {
                    return Err(format!("Unsupported key '{raw_part}' in hotkey '{spec}'"));
                }
            }
        }
    }

    let code = key_code.ok_or_else(|| format!("No main key found in hotkey '{spec}'"))?;
    let mods = if modifiers.is_empty() {
        None
    } else {
        Some(modifiers)
    };
    Ok(HotKey::new(mods, code))
}

fn parse_key_code(key: &str) -> Option<Code> {
    match key {
        "a" => Some(Code::KeyA),
        "b" => Some(Code::KeyB),
        "c" => Some(Code::KeyC),
        "d" => Some(Code::KeyD),
        "e" => Some(Code::KeyE),
        "f" => Some(Code::KeyF),
        "g" => Some(Code::KeyG),
        "h" => Some(Code::KeyH),
        "i" => Some(Code::KeyI),
        "j" => Some(Code::KeyJ),
        "k" => Some(Code::KeyK),
        "l" => Some(Code::KeyL),
        "m" => Some(Code::KeyM),
        "n" => Some(Code::KeyN),
        "o" => Some(Code::KeyO),
        "p" => Some(Code::KeyP),
        "q" => Some(Code::KeyQ),
        "r" => Some(Code::KeyR),
        "s" => Some(Code::KeyS),
        "t" => Some(Code::KeyT),
        "u" => Some(Code::KeyU),
        "v" => Some(Code::KeyV),
        "w" => Some(Code::KeyW),
        "x" => Some(Code::KeyX),
        "y" => Some(Code::KeyY),
        "z" => Some(Code::KeyZ),
        "f1" => Some(Code::F1),
        "f2" => Some(Code::F2),
        "f3" => Some(Code::F3),
        "f4" => Some(Code::F4),
        "f5" => Some(Code::F5),
        "f6" => Some(Code::F6),
        "f7" => Some(Code::F7),
        "f8" => Some(Code::F8),
        "f9" => Some(Code::F9),
        "f10" => Some(Code::F10),
        "f11" => Some(Code::F11),
        "f12" => Some(Code::F12),
        "space" => Some(Code::Space),
        _ => None,
    }
}

fn register_all_hotkeys(
    manager: &GlobalHotKeyManager,
    cfg: &AppConfig,
) -> Result<(Vec<HotKey>, HashMap<u32, ConversionMode>), String> {
    let pairs = [
        (&cfg.hotkeys.layout_smart, ConversionMode::LayoutSmart),
        (&cfg.hotkeys.layout_selection, ConversionMode::LayoutSelection),
        (&cfg.hotkeys.layout_last_word, ConversionMode::LayoutLastWord),
        (&cfg.hotkeys.translit_smart, ConversionMode::TranslitSmart),
        (&cfg.hotkeys.translit_selection, ConversionMode::TranslitSelection),
    ];

    let mut registered = Vec::with_capacity(5);
    let mut map = HashMap::new();

    for (spec, mode) in pairs {
        let hk = parse_hotkey(spec)?;
        manager
            .register(hk)
            .map_err(|e| format!("Failed to register hotkey '{spec}': {e}"))?;
        map.insert(hk.id(), mode);
        registered.push(hk);
    }

    Ok((registered, map))
}

fn handle_conversion(
    mode: ConversionMode,
    registry: &LayoutRegistry,
    cfg: &AppConfig,
    tray: &TrayController,
) {
    let variant_id = cfg
        .active_variants
        .get(&cfg.active_language)
        .map(String::as_str);
    let Some(layout) = registry.get_resolved(&cfg.active_language, variant_id) else {
        eprintln!("Active language '{}' not found.", cfg.active_language);
        return;
    };

    let captured = match if mode.is_last_word() {
        win_input::capture_last_word()
    } else {
        win_input::capture_text(mode.is_smart())
    } {
        Ok(Some(data)) => data,
        Ok(None) => return,
        Err(e) => {
            eprintln!("Capture error: {e}");
            return;
        }
    };

    let (original_text, prev_clipboard) = captured;
    let caps_on = win_lang::is_caps_lock_on();
    let current_klid = win_lang::get_active_window_klid();

    let (converted, direction, status_tag) = if mode.is_translit() {
        let (res, dir, used_online) =
            translit::transliterate(&original_text, &layout, cfg.online_translit);
        let tag = if used_online {
            "Translit (Online)"
        } else {
            "Translit (Offline)"
        };
        (res, dir, tag)
    } else {
        let (res, dir) =
            converter::convert_layout(&original_text, &layout, caps_on, current_klid.as_deref());
        (res, dir, "Layout Fixed")
    };

    if let Err(e) = win_input::paste_and_restore(&converted, prev_clipboard) {
        eprintln!("Paste error: {e}");
        return;
    }

    if mode.is_smart() && cfg.auto_switch_language {
        let target_klid = match direction {
            ConversionDirection::ToTarget => layout.klid.as_str(),
            ConversionDirection::ToEnglish => win_lang::EN_US_KLID,
        };
        if let Err(e) = win_lang::set_active_window_language(target_klid) {
            eprintln!("Language switch warning: {e}");
        }
    }

    if cfg.show_notifications {
        let target_label = match direction {
            ConversionDirection::ToTarget => layout.code.to_uppercase(),
            ConversionDirection::ToEnglish => "EN".to_string(),
        };
        tray.set_status_tooltip(&format!("FixLang - {status_tag} -> {target_label}"));
    }
}

fn sync_watcher(watcher: &mut KeyWatcher, cfg: &AppConfig, suspended: bool) {
    let should_run = cfg.smart_popup && !suspended;
    if should_run && !watcher.is_running() {
        watcher.start();
    } else if !should_run && watcher.is_running() {
        watcher.stop();
    }
}

fn main() {
    let _instance_guard = match SingleInstanceGuard::acquire("Global\\FixLang_SingleInstance_Mutex")
    {
        Ok(guard) => guard,
        Err(msg) => {
            eprintln!("{msg}");
            return;
        }
    };

    let registry = match LayoutRegistry::load_all() {
        Ok(reg) => reg,
        Err(e) => {
            eprintln!("Fatal layout load error: {e}");
            return;
        }
    };

    let mut cfg = match config::load_config(&registry) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Fatal config error: {e}");
            return;
        }
    };

    let mut startup_enabled = config::is_run_at_startup_enabled();
    let mut suspended = false;

    let manager = match GlobalHotKeyManager::new() {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize GlobalHotKeyManager: {e}");
            return;
        }
    };

    let (mut registered_hotkeys, mut hotkey_map) = match register_all_hotkeys(&manager, &cfg) {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };

    let tray = match TrayController::new(&registry, &cfg, startup_enabled) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Tray error: {e}");
            return;
        }
    };

    let popup = SuggestionPopup::new().ok();
    let mut watcher = KeyWatcher::new();
    sync_watcher(&mut watcher, &cfg, suspended);

    let busy = Arc::new(AtomicBool::new(false));
    let hotkey_rx = GlobalHotKeyEvent::receiver();
    let menu_rx = MenuEvent::receiver();

    unsafe {
        let timer_id = SetTimer(None, 0, 20, None);
        let mut msg = MSG::default();

        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);

            // 1. Tray Menu Events
            while let Ok(menu_event) = menu_rx.try_recv() {
                if let Some(action) = tray.resolve_action(&menu_event.id) {
                    match action {
                        TrayAction::SelectLanguage(code) => {
                            cfg.active_language = code;
                            let _ = config::save_config(&cfg);
                            tray.sync_state(&cfg, startup_enabled, suspended);
                        }
                        TrayAction::ToggleAutoSwitch => {
                            cfg.auto_switch_language = !cfg.auto_switch_language;
                            let _ = config::save_config(&cfg);
                            tray.sync_state(&cfg, startup_enabled, suspended);
                        }
                        TrayAction::ToggleOnlineTranslit => {
                            cfg.online_translit = !cfg.online_translit;
                            let _ = config::save_config(&cfg);
                            tray.sync_state(&cfg, startup_enabled, suspended);
                        }
                        TrayAction::ToggleNotifications => {
                            cfg.show_notifications = !cfg.show_notifications;
                            let _ = config::save_config(&cfg);
                            tray.sync_state(&cfg, startup_enabled, suspended);
                        }
                        TrayAction::ToggleSmartPopup => {
                            cfg.smart_popup = !cfg.smart_popup;
                            let _ = config::save_config(&cfg);
                            sync_watcher(&mut watcher, &cfg, suspended);
                            if !cfg.smart_popup {
                                if let Some(ref p) = popup {
                                    p.hide();
                                }
                            }
                            tray.sync_state(&cfg, startup_enabled, suspended);
                        }
                        TrayAction::ToggleStartup => {
                            let next = !startup_enabled;
                            if config::set_run_at_startup(next).is_ok() {
                                startup_enabled = next;
                                cfg.run_at_startup = next;
                                let _ = config::save_config(&cfg);
                            }
                            tray.sync_state(&cfg, startup_enabled, suspended);
                        }
                        TrayAction::OpenConfig => {
                            let _ = config::open_config_in_editor();
                        }
                        TrayAction::ReloadConfig => {
                            if let Ok(reloaded) = config::load_config(&registry) {
                                if !suspended {
                                    let _ = manager.unregister_all(&registered_hotkeys);
                                }
                                if let Ok((new_hks, new_map)) =
                                    register_all_hotkeys(&manager, &reloaded)
                                {
                                    registered_hotkeys = new_hks;
                                    hotkey_map = new_map;
                                    suspended = false;
                                }
                                cfg = reloaded;
                                startup_enabled = config::is_run_at_startup_enabled();
                                sync_watcher(&mut watcher, &cfg, suspended);
                                tray.sync_state(&cfg, startup_enabled, suspended);
                            }
                        }
                        TrayAction::ToggleSuspend => {
                            suspended = !suspended;
                            if suspended {
                                let _ = manager.unregister_all(&registered_hotkeys);
                                if let Some(ref p) = popup {
                                    p.hide();
                                }
                            } else if let Ok((new_hks, new_map)) =
                                register_all_hotkeys(&manager, &cfg)
                            {
                                registered_hotkeys = new_hks;
                                hotkey_map = new_map;
                            }
                            sync_watcher(&mut watcher, &cfg, suspended);
                            tray.sync_state(&cfg, startup_enabled, suspended);
                        }
                        TrayAction::Exit => {
                            watcher.stop();
                            PostQuitMessage(0);
                        }
                    }
                }
            }

            // 2. Global Hotkey Events
            while let Ok(event) = hotkey_rx.try_recv() {
                if !suspended && event.state == HotKeyState::Pressed {
                    if let Some(&mode) = hotkey_map.get(&event.id) {
                        if !busy.swap(true, Ordering::SeqCst) {
                            if let Some(ref p) = popup {
                                p.hide();
                            }
                            handle_conversion(mode, &registry, &cfg, &tray);
                            busy.store(false, Ordering::SeqCst);
                        }
                    }
                }
            }

            // 3. Smart Suggestion Watcher Events
            while let Some(ev) = watcher.try_recv() {
                if cfg.smart_popup && !suspended && !busy.load(Ordering::SeqCst) {
                    let variant_id = cfg
                        .active_variants
                        .get(&cfg.active_language)
                        .map(String::as_str);
                    if let Some(layout) = registry.get_resolved(&cfg.active_language, variant_id) {
                        let caps_on = win_lang::is_caps_lock_on();
                        let current_klid = win_lang::get_active_window_klid();
                        let analysis =
                            analyze_word(&ev.word, &layout, caps_on, current_klid.as_deref());
                        if analysis.is_suspicious {
                            if let Some(ref p) = popup {
                                p.show(PopupSuggestion {
                                    original: ev.word,
                                    suggested: analysis.suggested,
                                    trailing_char: ev.trailing_char,
                                });
                            }
                        }
                    }
                }
            }

            // 4. Smart Suggestion Popup Click Events
            if let Some(ref p) = popup {
                while let Some(sugg) = p.try_recv_click() {
                    if !busy.swap(true, Ordering::SeqCst) {
                        let erase_count = sugg.original.chars().count() + 1;
                        let replacement = format!("{}{}", sugg.suggested, sugg.trailing_char);
                        if win_input::replace_typed_word(erase_count, &replacement).is_ok() {
                            if cfg.auto_switch_language {
                                let variant_id = cfg
                                    .active_variants
                                    .get(&cfg.active_language)
                                    .map(String::as_str);
                                if let Some(layout) =
                                    registry.get_resolved(&cfg.active_language, variant_id)
                                {
                                    let _ = win_lang::set_active_window_language(&layout.klid);
                                }
                            }
                            if cfg.show_notifications {
                                tray.set_status_tooltip(&format!(
                                    "FixLang - Smart Fixed -> {}",
                                    sugg.suggested
                                ));
                            }
                        }
                        busy.store(false, Ordering::SeqCst);
                    }
                }
            }
        }

        if timer_id != 0 {
            let _ = KillTimer(None, timer_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_default_hotkeys() {
        assert!(parse_hotkey("Alt+Q").is_ok());
        assert!(parse_hotkey("Shift+Alt+Q").is_ok());
        assert!(parse_hotkey("Ctrl+Alt+Q").is_ok());
        assert!(parse_hotkey("Alt+W").is_ok());
        assert!(parse_hotkey("Ctrl+Alt+W").is_ok());
        assert!(parse_hotkey("Invalid+Key999").is_err());
    }
}
'@
[IO.File]::WriteAllText((Join-Path $root "src\main.rs"), $mainCode, $utf8NoBom)
Write-Host "[OK] Updated src/main.rs with Smart Popup & Watcher" -ForegroundColor Green

Write-Host "Running cargo test across workspace..." -ForegroundColor Cyan
cargo test