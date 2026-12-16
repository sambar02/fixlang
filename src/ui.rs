use crate::loader::LayoutRegistry;
use crate::models::AppConfig;
use std::ffi::c_void;
use std::sync::{mpsc, Mutex, OnceLock};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontW, CreateSolidBrush, SetBkMode, SetTextColor, HBRUSH, HDC, HFONT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetSystemMetrics, LoadCursorW, RegisterClassW, SendMessageW,
    SetForegroundWindow, SetWindowTextW, ShowWindow, CS_HREDRAW, CS_VREDRAW, HMENU, IDC_ARROW,
    SM_CXSCREEN, SM_CYSCREEN, SW_HIDE, SW_SHOW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE,
    WM_COMMAND, WNDCLASSW, WS_CAPTION, WS_CHILD, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
    WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};

const ID_LANG_COMBO: usize = 101;
const ID_VARIANT_COMBO: usize = 102;
const ID_CHK_AUTOSWITCH: usize = 103;
const ID_CHK_ONLINE: usize = 104;
const ID_CHK_NOTIF: usize = 105;
const ID_CHK_POPUP: usize = 106;
const ID_CHK_STARTUP: usize = 107;
const ID_BTN_SAVE: usize = 108;
const ID_BTN_CONFIG: usize = 109;
const ID_BTN_HIDE: usize = 110;
const ID_LBL_STATUS: usize = 111;

const WM_SETFONT: u32 = 0x0030;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_CTLCOLORBTN: u32 = 0x0135;

const BS_PUSHBUTTON: u32 = 0x0000;
const BS_DEFPUSHBUTTON: u32 = 0x0001;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const BS_GROUPBOX: u32 = 0x0007;

const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;
const BST_CHECKED: usize = 1;
const BST_UNCHECKED: usize = 0;

const CBS_DROPDOWNLIST: u32 = 0x0003;
const CB_ADDSTRING: u32 = 0x0143;
const CB_GETCURSEL: u32 = 0x0147;
const CB_RESETCONTENT: u32 = 0x014B;
const CB_SETCURSEL: u32 = 0x014E;
const CBN_SELCHANGE: u16 = 1;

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
    },
    OpenConfigFile,
}

#[derive(Clone)]
struct LangItem {
    code: String,
    label: String,
    variants: Vec<(Option<String>, String)>,
}

struct DashboardShared {
    langs: Vec<LangItem>,
    hwnd_lang: isize,
    hwnd_variant: isize,
    hwnd_autoswitch: isize,
    hwnd_online: isize,
    hwnd_notif: isize,
    hwnd_popup: isize,
    hwnd_startup: isize,
    hwnd_status: isize,
    bg_brush: isize,
    event_tx: mpsc::Sender<DashboardEvent>,
}

static DASH_STATE: OnceLock<Mutex<DashboardShared>> = OnceLock::new();

pub struct DashboardWindow {
    hwnd: HWND,
    event_rx: mpsc::Receiver<DashboardEvent>,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn set_ctrl_font(hwnd: HWND, font: HFONT) {
    unsafe {
        SendMessageW(hwnd, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
    }
}

fn populate_variants_combo(hwnd_variant: HWND, lang: &LangItem, selected_variant: Option<&str>) {
    unsafe {
        SendMessageW(hwnd_variant, CB_RESETCONTENT, WPARAM(0), LPARAM(0));
        let mut sel_idx: usize = 0;
        for (idx, (vid, vlabel)) in lang.variants.iter().enumerate() {
            let wide = to_wide(vlabel);
            SendMessageW(
                hwnd_variant,
                CB_ADDSTRING,
                WPARAM(0),
                LPARAM(wide.as_ptr() as isize),
            );
            if vid.as_deref() == selected_variant {
                sel_idx = idx;
            }
        }
        SendMessageW(hwnd_variant, CB_SETCURSEL, WPARAM(sel_idx), LPARAM(0));
    }
}

impl DashboardWindow {
    pub fn new(
        registry: &LayoutRegistry,
        cfg: &AppConfig,
        startup_enabled: bool,
    ) -> Result<Self, String> {
        let (event_tx, event_rx) = mpsc::channel();

        let langs: Vec<LangItem> = registry
            .all_sorted()
            .into_iter()
            .map(|l| {
                let mut variants = vec![(None, format!("Default ({})", l.klid))];
                for v in &l.variants {
                    variants.push((Some(v.id.clone()), format!("{} ({})", v.name, v.klid)));
                }
                LangItem {
                    code: l.code.clone(),
                    label: format!("{} [{}]", l.name, l.code.to_uppercase()),
                    variants,
                }
            })
            .collect();

        let class_name = to_wide("FixLangDashboardClass");
        let title = to_wide("FixLang v0.3.0 - Dashboard");

        unsafe {
            let hmod = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
            let hinstance = HINSTANCE(hmod.0);
            let cursor = LoadCursorW(None, IDC_ARROW).unwrap_or_default();
            let bg_brush = CreateSolidBrush(COLORREF(0x00F8F9FA));

            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(dashboard_wnd_proc),
                hInstance: hinstance,
                hCursor: cursor,
                hbrBackground: bg_brush,
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let win_w = 560;
            let win_h = 540;
            let sx = GetSystemMetrics(SM_CXSCREEN);
            let sy = GetSystemMetrics(SM_CYSCREEN);
            let pos_x = ((sx - win_w) / 2).max(40);
            let pos_y = ((sy - win_h) / 2).max(40);

            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                PCWSTR(class_name.as_ptr()),
                PCWSTR(title.as_ptr()),
                style,
                pos_x,
                pos_y,
                win_w,
                win_h,
                None,
                None,
                hinstance,
                None,
            )
            .map_err(|e| format!("CreateWindowExW dashboard: {e}"))?;

            let font_face = to_wide("Segoe UI");
            let font_title = CreateFontW(
                -20, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, PCWSTR(font_face.as_ptr()),
            );
            let font_regular = CreateFontW(
                -15, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, PCWSTR(font_face.as_ptr()),
            );
            let font_small = CreateFontW(
                -13, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, PCWSTR(font_face.as_ptr()),
            );

            let make_ctrl = |cls: &str, text: &str, st: u32, x: i32, y: i32, w: i32, h: i32, id: usize| -> Result<HWND, String> {
                let c_w = to_wide(cls);
                let t_w = to_wide(text);
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    PCWSTR(c_w.as_ptr()),
                    PCWSTR(t_w.as_ptr()),
                    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | st),
                    x, y, w, h,
                    hwnd,
                    HMENU(id as *mut c_void),
                    hinstance,
                    None,
                )
                .map_err(|e| format!("CreateWindowExW control '{text}': {e}"))
            };

            // Header
            let lbl_title = make_ctrl("STATIC", "FixLang v0.3.0  |  Smart Keyboard & Transliteration", 0, 20, 14, 510, 28, 0)?;
            set_ctrl_font(lbl_title, font_title);

            let lbl_sub = make_ctrl("STATIC", "Closing this window keeps FixLang active in the Windows System Tray.", 0, 20, 44, 510, 20, 0)?;
            set_ctrl_font(lbl_sub, font_small);

            // Group 1: Language & Keyboard Variant
            let grp1 = make_ctrl("BUTTON", " Language & Keyboard Variant ", BS_GROUPBOX, 18, 72, 508, 102, 0)?;
            set_ctrl_font(grp1, font_regular);

            let lbl_l = make_ctrl("STATIC", "Active Language:", 0, 34, 102, 130, 22, 0)?;
            set_ctrl_font(lbl_l, font_regular);
            let hwnd_lang = make_ctrl("COMBOBOX", "", CBS_DROPDOWNLIST | WS_VSCROLL.0 | WS_TABSTOP.0, 170, 98, 336, 220, ID_LANG_COMBO)?;
            set_ctrl_font(hwnd_lang, font_regular);

            let lbl_v = make_ctrl("STATIC", "Keyboard Variant:", 0, 34, 138, 130, 22, 0)?;
            set_ctrl_font(lbl_v, font_regular);
            let hwnd_variant = make_ctrl("COMBOBOX", "", CBS_DROPDOWNLIST | WS_VSCROLL.0 | WS_TABSTOP.0, 170, 134, 336, 160, ID_VARIANT_COMBO)?;
            set_ctrl_font(hwnd_variant, font_regular);

            // Group 2: Smart Features & Automation
            let grp2 = make_ctrl("BUTTON", " Smart Features & Automation ", BS_GROUPBOX, 18, 184, 508, 148, 0)?;
            set_ctrl_font(grp2, font_regular);

            let hwnd_autoswitch = make_ctrl("BUTTON", "Auto-Switch Windows Keyboard after Smart Fix", BS_AUTOCHECKBOX | WS_TABSTOP.0, 34, 210, 470, 22, ID_CHK_AUTOSWITCH)?;
            set_ctrl_font(hwnd_autoswitch, font_regular);

            let hwnd_online = make_ctrl("BUTTON", "Online Transliteration (Google Input Tools + Offline Fallback)", BS_AUTOCHECKBOX | WS_TABSTOP.0, 34, 234, 470, 22, ID_CHK_ONLINE)?;
            set_ctrl_font(hwnd_online, font_regular);

            let hwnd_notif = make_ctrl("BUTTON", "Show Status Tooltips on Tray Icon", BS_AUTOCHECKBOX | WS_TABSTOP.0, 34, 258, 470, 22, ID_CHK_NOTIF)?;
            set_ctrl_font(hwnd_notif, font_regular);

            let hwnd_popup = make_ctrl("BUTTON", "Smart Suggestion Popup (floating pill next to mistyped words)", BS_AUTOCHECKBOX | WS_TABSTOP.0, 34, 282, 470, 22, ID_CHK_POPUP)?;
            set_ctrl_font(hwnd_popup, font_regular);

            let hwnd_startup = make_ctrl("BUTTON", "Launch FixLang automatically at Windows Startup", BS_AUTOCHECKBOX | WS_TABSTOP.0, 34, 306, 470, 22, ID_CHK_STARTUP)?;
            set_ctrl_font(hwnd_startup, font_regular);

            // Group 3: Shortcuts & Quick Tutorial
            let grp3 = make_ctrl("BUTTON", " Shortcuts & Quick Guide ", BS_GROUPBOX, 18, 342, 508, 108, 0)?;
            set_ctrl_font(grp3, font_regular);

            let guide_text = format!(
                "  {}  : Fix entire line/field (Smart) + switch Windows keyboard\r\n  {}  : Fix ONLY the last typed word\r\n  {}  : Fix selected text only    |    {} / {}  : Transliterate (Finglish/etc.)",
                cfg.hotkeys.layout_smart,
                cfg.hotkeys.layout_last_word,
                cfg.hotkeys.layout_selection,
                cfg.hotkeys.translit_smart,
                cfg.hotkeys.translit_selection
            );
            let lbl_guide = make_ctrl("STATIC", &guide_text, 0, 30, 368, 484, 72, 0)?;
            set_ctrl_font(lbl_guide, font_small);

            // Action Buttons
            let btn_save = make_ctrl("BUTTON", "Save && Apply", BS_DEFPUSHBUTTON | WS_TABSTOP.0, 18, 462, 145, 32, ID_BTN_SAVE)?;
            set_ctrl_font(btn_save, font_regular);

            let btn_cfg = make_ctrl("BUTTON", "Open config.json", BS_PUSHBUTTON | WS_TABSTOP.0, 175, 462, 155, 32, ID_BTN_CONFIG)?;
            set_ctrl_font(btn_cfg, font_regular);

            let btn_hide = make_ctrl("BUTTON", "Hide to Tray", BS_PUSHBUTTON | WS_TABSTOP.0, 386, 462, 140, 32, ID_BTN_HIDE)?;
            set_ctrl_font(btn_hide, font_regular);

            let hwnd_status = make_ctrl("STATIC", "Ready. Right-click the blue F icon in System Tray anytime.", 0, 20, 498, 506, 20, ID_LBL_STATUS)?;
            set_ctrl_font(hwnd_status, font_small);

            // Populate languages combobox
            for l in &langs {
                let w = to_wide(&l.label);
                SendMessageW(hwnd_lang, CB_ADDSTRING, WPARAM(0), LPARAM(w.as_ptr() as isize));
            }

            let _ = DASH_STATE.set(Mutex::new(DashboardShared {
                langs,
                hwnd_lang: hwnd_lang.0 as isize,
                hwnd_variant: hwnd_variant.0 as isize,
                hwnd_autoswitch: hwnd_autoswitch.0 as isize,
                hwnd_online: hwnd_online.0 as isize,
                hwnd_notif: hwnd_notif.0 as isize,
                hwnd_popup: hwnd_popup.0 as isize,
                hwnd_startup: hwnd_startup.0 as isize,
                hwnd_status: hwnd_status.0 as isize,
                bg_brush: bg_brush.0 as isize,
                event_tx,
            }));

            let win = Self { hwnd, event_rx };
            win.sync_from_config(cfg, startup_enabled);
            Ok(win)
        }
    }

    pub fn sync_from_config(&self, cfg: &AppConfig, startup_enabled: bool) {
        let Some(lock) = DASH_STATE.get() else { return; };
        let Ok(st) = lock.lock() else { return; };

        let lang_idx = st
            .langs
            .iter()
            .position(|l| l.code == cfg.active_language)
            .unwrap_or(0);

        unsafe {
            SendMessageW(HWND(st.hwnd_lang as *mut c_void), CB_SETCURSEL, WPARAM(lang_idx), LPARAM(0));
            if let Some(lang) = st.langs.get(lang_idx) {
                let sel_var = cfg.active_variants.get(&lang.code).map(String::as_str);
                populate_variants_combo(HWND(st.hwnd_variant as *mut c_void), lang, sel_var);
            }

            let set_chk = |raw: isize, val: bool| {
                SendMessageW(
                    HWND(raw as *mut c_void),
                    BM_SETCHECK,
                    WPARAM(if val { BST_CHECKED } else { BST_UNCHECKED }),
                    LPARAM(0),
                );
            };
            set_chk(st.hwnd_autoswitch, cfg.auto_switch_language);
            set_chk(st.hwnd_online, cfg.online_translit);
            set_chk(st.hwnd_notif, cfg.show_notifications);
            set_chk(st.hwnd_popup, cfg.smart_popup);
            set_chk(st.hwnd_startup, startup_enabled);
        }
    }

    pub fn show(&self, cfg: &AppConfig, startup_enabled: bool) {
        self.sync_from_config(cfg, startup_enabled);
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetForegroundWindow(self.hwnd);
        }
    }

    pub fn set_status(&self, msg: &str) {
        if let Some(lock) = DASH_STATE.get() {
            if let Ok(st) = lock.lock() {
                let w = to_wide(msg);
                unsafe {
                    let _ = SetWindowTextW(HWND(st.hwnd_status as *mut c_void), PCWSTR(w.as_ptr()));
                }
            }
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
            // Close-to-Tray: hide dashboard instead of exiting FixLang
            let _ = ShowWindow(hwnd, SW_HIDE);
            LRESULT(0)
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let hdc = HDC(wparam.0 as *mut c_void);
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, COLORREF(0x00222222));
            if let Some(lock) = DASH_STATE.get() {
                if let Ok(st) = lock.lock() {
                    return LRESULT(st.bg_brush);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_COMMAND => {
            let ctrl_id = (wparam.0 & 0xFFFF) as usize;
            let notify_code = ((wparam.0 >> 16) & 0xFFFF) as u16;

            if ctrl_id == ID_LANG_COMBO && notify_code == CBN_SELCHANGE {
                if let Some(lock) = DASH_STATE.get() {
                    if let Ok(st) = lock.lock() {
                        let idx = SendMessageW(
                            HWND(st.hwnd_lang as *mut c_void),
                            CB_GETCURSEL,
                            WPARAM(0),
                            LPARAM(0),
                        )
                        .0 as usize;
                        if let Some(lang) = st.langs.get(idx) {
                            populate_variants_combo(HWND(st.hwnd_variant as *mut c_void), lang, None);
                        }
                    }
                }
                return LRESULT(0);
            }

            if ctrl_id == ID_BTN_HIDE {
                let _ = ShowWindow(hwnd, SW_HIDE);
                return LRESULT(0);
            }

            if ctrl_id == ID_BTN_CONFIG {
                if let Some(lock) = DASH_STATE.get() {
                    if let Ok(st) = lock.lock() {
                        let _ = st.event_tx.send(DashboardEvent::OpenConfigFile);
                    }
                }
                return LRESULT(0);
            }

            if ctrl_id == ID_BTN_SAVE {
                if let Some(lock) = DASH_STATE.get() {
                    if let Ok(st) = lock.lock() {
                        let lang_idx = SendMessageW(
                            HWND(st.hwnd_lang as *mut c_void),
                            CB_GETCURSEL,
                            WPARAM(0),
                            LPARAM(0),
                        )
                        .0 as usize;
                        let var_idx = SendMessageW(
                            HWND(st.hwnd_variant as *mut c_void),
                            CB_GETCURSEL,
                            WPARAM(0),
                            LPARAM(0),
                        )
                        .0 as usize;

                        let is_checked = |raw: isize| -> bool {
                            SendMessageW(HWND(raw as *mut c_void), BM_GETCHECK, WPARAM(0), LPARAM(0)).0 as usize
                                == BST_CHECKED
                        };

                        if let Some(lang) = st.langs.get(lang_idx) {
                            let variant_id = lang
                                .variants
                                .get(var_idx)
                                .and_then(|(id, _)| id.clone());
                            let _ = st.event_tx.send(DashboardEvent::ApplySettings {
                                active_language: lang.code.clone(),
                                variant_id,
                                auto_switch_language: is_checked(st.hwnd_autoswitch),
                                online_translit: is_checked(st.hwnd_online),
                                show_notifications: is_checked(st.hwnd_notif),
                                smart_popup: is_checked(st.hwnd_popup),
                                run_at_startup: is_checked(st.hwnd_startup),
                            });
                        }
                    }
                }
                return LRESULT(0);
            }

            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}