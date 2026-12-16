use arboard::Clipboard;
use std::mem::size_of;
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_A, VK_C, VK_CONTROL, VK_LMENU, VK_MENU, VK_RMENU, VK_V,
};

/// صبر کوتاه برای رها شدن کلید Alt جهت جلوگیری از تداخل با Ctrl+C / Ctrl+A / Ctrl+V
pub fn wait_for_alt_release() {
    let deadline = Instant::now() + Duration::from_millis(250);
    while Instant::now() < deadline {
        let alt_down = unsafe {
            (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0
                || (GetAsyncKeyState(VK_LMENU.0 as i32) as u16 & 0x8000) != 0
                || (GetAsyncKeyState(VK_RMENU.0 as i32) as u16 & 0x8000) != 0
        };
        if !alt_down {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn make_key_input(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// ارسال ترکیب Ctrl + کلید هدف (مثل Ctrl+C، Ctrl+A، Ctrl+V)
pub fn send_ctrl_combo(vk: VIRTUAL_KEY) {
    let inputs = [
        // اطمینان از آزاد بودن Alt پیش از ارسال ترکیب
        make_key_input(VK_MENU, KEYEVENTF_KEYUP),
        make_key_input(VK_CONTROL, KEYBD_EVENT_FLAGS(0)),
        make_key_input(vk, KEYBD_EVENT_FLAGS(0)),
        make_key_input(vk, KEYEVENTF_KEYUP),
        make_key_input(VK_CONTROL, KEYEVENTF_KEYUP),
    ];

    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

/// انتظار برای پر شدن کلیپ‌بورد پس از ارسال Ctrl+C
fn wait_for_clipboard_text(clipboard: &mut Clipboard, timeout_ms: u64) -> Option<String> {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    while Instant::now() < deadline {
        if let Ok(text) = clipboard.get_text() {
            if !text.is_empty() {
                return Some(text);
            }
        }
        thread::sleep(Duration::from_millis(15));
    }
    None
}

/// دریافت متن از پنجره فعال با ذخیره نسخه پشتیبان کلیپ‌بورد قبلی:
/// - در حالت هوشمند (is_smart = true): اگر متنی انتخاب نشده بود، خودکار Ctrl+A و سپس Ctrl+C می‌زند.
/// - در حالت دستی (is_smart = false): فقط متن انتخاب‌شده را می‌گیرد.
pub fn capture_text(is_smart: bool) -> Result<Option<(String, Option<String>)>, String> {
    wait_for_alt_release();

    let mut clipboard =
        Clipboard::new().map_err(|e| format!("Failed to access clipboard: {e}"))?;
    let previous = clipboard.get_text().ok();

    let _ = clipboard.clear();
    thread::sleep(Duration::from_millis(20));

    // تلاش اول: کپی متن انتخاب‌شده
    send_ctrl_combo(VK_C);
    let first_wait = if is_smart { 140 } else { 250 };
    if let Some(captured) = wait_for_clipboard_text(&mut clipboard, first_wait) {
        return Ok(Some((captured, previous)));
    }

    // تلاش دوم (فقط در حالت هوشمند): انتخاب کل متن با Ctrl+A و کپی مجدد
    if is_smart {
        send_ctrl_combo(VK_A);
        thread::sleep(Duration::from_millis(45));
        send_ctrl_combo(VK_C);

        if let Some(captured) = wait_for_clipboard_text(&mut clipboard, 280) {
            return Ok(Some((captured, previous)));
        }
    }

    // اگر متنی گرفته نشد، کلیپ‌بورد قبلی را بازیابی کن
    if let Some(prev) = previous {
        let _ = clipboard.set_text(prev);
    }

    Ok(None)
}

/// جایگذاری متن اصلاح‌شده با Ctrl+V و بازیابی ایمن کلیپ‌بورد قبلی کاربر

pub fn send_select_last_word() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LEFT, VK_SHIFT};
    let inputs = [
        make_key_input(VK_MENU, KEYEVENTF_KEYUP),
        make_key_input(VK_CONTROL, KEYBD_EVENT_FLAGS(0)),
        make_key_input(VK_SHIFT, KEYBD_EVENT_FLAGS(0)),
        make_key_input(VK_LEFT, KEYBD_EVENT_FLAGS(0)),
        make_key_input(VK_LEFT, KEYEVENTF_KEYUP),
        make_key_input(VK_SHIFT, KEYEVENTF_KEYUP),
        make_key_input(VK_CONTROL, KEYEVENTF_KEYUP),
    ];
    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

pub fn capture_last_word() -> Result<Option<(String, Option<String>)>, String> {
    wait_for_alt_release();

    let mut clipboard =
        Clipboard::new().map_err(|e| format!("Failed to access clipboard: {e}"))?;
    let previous = clipboard.get_text().ok();

    let _ = clipboard.clear();
    thread::sleep(Duration::from_millis(20));

    send_select_last_word();
    thread::sleep(Duration::from_millis(45));
    send_ctrl_combo(VK_C);

    if let Some(captured) = wait_for_clipboard_text(&mut clipboard, 280) {
        return Ok(Some((captured, previous)));
    }

    if let Some(prev) = previous {
        let _ = clipboard.set_text(prev);
    }

    Ok(None)
}
pub fn paste_and_restore(new_text: &str, previous_clipboard: Option<String>) -> Result<(), String> {
    let mut clipboard =
        Clipboard::new().map_err(|e| format!("Failed to access clipboard: {e}"))?;

    clipboard
        .set_text(new_text.to_string())
        .map_err(|e| format!("Failed to write converted text to clipboard: {e}"))?;

    thread::sleep(Duration::from_millis(25));
    send_ctrl_combo(VK_V);

    // صبر کوتاه برای تکمیل Paste توسط برنامه مقصد پیش از بازگرداندن کلیپ‌بورد قبلی
    thread::sleep(Duration::from_millis(140));

    if let Some(prev) = previous_clipboard {
        let _ = clipboard.set_text(prev);
    }

    Ok(())
}


/// Erase `erase_count` characters behind the caret using Backspace, then type `replacement`
/// directly via KEYEVENTF_UNICODE (never touches the clipboard, works in any keyboard layout).
pub fn replace_typed_word(erase_count: usize, replacement: &str) -> Result<(), String> {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        KEYBDINPUT, KEYEVENTF_UNICODE, VIRTUAL_KEY, VK_BACK,
    };

    let utf16: Vec<u16> = replacement.encode_utf16().collect();
    let mut inputs = Vec::with_capacity((erase_count + utf16.len()) * 2);

    for _ in 0..erase_count {
        inputs.push(make_key_input(VK_BACK, KEYBD_EVENT_FLAGS(0)));
        inputs.push(make_key_input(VK_BACK, KEYEVENTF_KEYUP));
    }

    for code_unit in utf16 {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: code_unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: code_unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }

    if !inputs.is_empty() {
        unsafe {
            SendInput(&inputs, size_of::<INPUT>() as i32);
        }
    }

    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clipboard_backup_and_restore() {
        let mut clipboard = Clipboard::new().expect("Clipboard should open on Windows");
        let original = clipboard.get_text().ok();

        let marker = "FixLang_Test_Clipboard_123";
        clipboard
            .set_text(marker.to_string())
            .expect("Should set test clipboard text");
        let read_back = clipboard
            .get_text()
            .expect("Should read back test clipboard text");
        assert_eq!(read_back, marker);

        // بازیابی کلیپ‌بورد قبلی کاربر
        if let Some(prev) = original {
            let _ = clipboard.set_text(prev);
        } else {
            let _ = clipboard.clear();
        }
    }
}