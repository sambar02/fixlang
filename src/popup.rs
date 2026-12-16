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
                    &mut wide,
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