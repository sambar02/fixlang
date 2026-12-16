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