use std::ffi::c_void;
use std::sync::{mpsc, Mutex, OnceLock};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateFontW, CreatePen, CreateSolidBrush, DeleteObject, DrawTextW,
    EndPaint, FillRect, InvalidateRect, Rectangle, SelectObject, SetBkMode, SetTextColor,
    DT_CENTER, DT_SINGLELINE, DT_VCENTER, HGDIOBJ, PAINTSTRUCT, PS_SOLID, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetCursorPos, GetForegroundWindow, GetGUIThreadInfo,
    GetWindowThreadProcessId, KillTimer, LoadCursorW, RegisterClassW, SetTimer, SetWindowPos,
    ShowWindow, CS_HREDRAW, CS_VREDRAW, GUITHREADINFO, HWND_TOPMOST, IDC_HAND, SWP_NOACTIVATE,
    SWP_SHOWWINDOW, SW_HIDE, WM_LBUTTONDOWN, WM_PAINT, WM_TIMER, WNDCLASSW, WNDCLASS_STYLES,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const POPUP_TIMER_ID: usize = 9001;
const POPUP_TIMEOUT_MS: u32 = 3000;
const CS_DROPSHADOW_FLAG: u32 = 0x00020000;
const DWMWCP_ROUND: u32 = 2;

#[derive(Debug, Clone)]
pub struct PopupSuggestion {
    pub original: String,
    pub suggested: String,
    pub trailing_char: char,
}

struct PopupSharedState {
    label: String,
    is_dark: bool,
    suggestion: Option<PopupSuggestion>,
    click_tx: mpsc::Sender<PopupSuggestion>,
}

static POPUP_STATE: OnceLock<Mutex<PopupSharedState>> = OnceLock::new();

pub struct SuggestionPopup {
    hwnd: HWND,
    click_rx: mpsc::Receiver<PopupSuggestion>,
}

impl SuggestionPopup {
    pub fn new(is_dark: bool) -> Result<Self, String> {
        let (click_tx, click_rx) = mpsc::channel();
        let _ = POPUP_STATE.set(Mutex::new(PopupSharedState {
            label: String::new(),
            is_dark,
            suggestion: None,
            click_tx,
        }));

        let class_name: Vec<u16> = "FixLangPopupClassV4\0".encode_utf16().collect();

        unsafe {
            let hmod = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
            let hinstance = HINSTANCE(hmod.0);
            let cursor = LoadCursorW(None, IDC_HAND).unwrap_or_default();

            let wc = WNDCLASSW {
                style: WNDCLASS_STYLES(CS_HREDRAW.0 | CS_VREDRAW.0 | CS_DROPSHADOW_FLAG),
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
                140,
                38,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW: {e}"))?;

            // Enable native Windows 11 anti-aliased rounded corners + soft DWM shadow
            let corner_pref: u32 = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &corner_pref as *const u32 as *const c_void,
                std::mem::size_of::<u32>() as u32,
            );

            Ok(Self { hwnd, click_rx })
        }
    }

    pub fn set_dark_mode(&self, is_dark: bool) {
        if let Some(lock) = POPUP_STATE.get() {
            if let Ok(mut st) = lock.lock() {
                st.is_dark = is_dark;
            }
        }
    }

    pub fn show(&self, suggestion: PopupSuggestion) {
        let display = format!("\u{26A1} {}", suggestion.suggested);
        let char_len = display.chars().count() as f32;

        let dpi = unsafe { GetDpiForWindow(self.hwnd).max(96) as f32 };
        let scale = dpi / 96.0;
        let width = ((char_len * 10.5 + 42.0).clamp(112.0, 320.0) * scale) as i32;
        let height = (38.0 * scale) as i32;

        if let Some(lock) = POPUP_STATE.get() {
            if let Ok(mut state) = lock.lock() {
                state.label = display;
                state.suggestion = Some(suggestion);
            }
        }

        let (x, y) = get_caret_or_cursor_position();

        unsafe {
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
                    y: info.rcCaret.bottom + 8,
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

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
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
            let rc = ps.rcPaint;
            let w = rc.right - rc.left;
            let h = (rc.bottom - rc.top).max(1);
            let dpi = GetDpiForWindow(hwnd).max(96) as f32;
            let scale = dpi / 96.0;

            let (text, is_dark) = POPUP_STATE
                .get()
                .and_then(|l| l.lock().ok().map(|s| (s.label.clone(), s.is_dark)))
                .unwrap_or_default();

            let (bg_col, border_col, txt_col) = if is_dark {
                (rgb(20, 29, 48), rgb(51, 65, 85), rgb(248, 250, 252))
            } else {
                (rgb(255, 255, 255), rgb(218, 224, 234), rgb(15, 23, 42))
            };

            let bg_brush = CreateSolidBrush(bg_col);
            let border_pen = CreatePen(PS_SOLID, 1, border_col);
            let old_brush = SelectObject(hdc, HGDIOBJ(bg_brush.0));
            let old_pen = SelectObject(hdc, HGDIOBJ(border_pen.0));
            let _ = Rectangle(hdc, 0, 0, w, h);
            SelectObject(hdc, old_brush);
            SelectObject(hdc, old_pen);
            let _ = DeleteObject(HGDIOBJ(bg_brush.0));
            let _ = DeleteObject(HGDIOBJ(border_pen.0));

            // Left vertical accent gradient stripe: Royal Blue (#2563EB) -> Warm Orange (#F97316)
            let stripe_w = (5.0 * scale).round() as i32;
            for y in 0..h {
                let t = y as f32 / (h - 1).max(1) as f32;
                let r = (37.0 + (249.0 - 37.0) * t) as u8;
                let g = (99.0 + (115.0 - 99.0) * t) as u8;
                let b = (235.0 + (22.0 - 235.0) * t) as u8;
                let stripe_brush = CreateSolidBrush(rgb(r, g, b));
                let band = RECT {
                    left: 0,
                    top: y,
                    right: stripe_w,
                    bottom: y + 1,
                };
                FillRect(hdc, &band, stripe_brush);
                let _ = DeleteObject(HGDIOBJ(stripe_brush.0));
            }

            let font_px = (-16.0 * scale).round() as i32;
            let font_face: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
            let hfont = CreateFontW(
                font_px,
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
            SetTextColor(hdc, txt_col);

            let mut wide: Vec<u16> = text.encode_utf16().collect();
            let mut text_rect = RECT {
                left: stripe_w + (6.0 * scale) as i32,
                top: 0,
                right: w - (6.0 * scale) as i32,
                bottom: h,
            };

            if !wide.is_empty() {
                DrawTextW(
                    hdc,
                    &mut wide,
                    &mut text_rect,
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