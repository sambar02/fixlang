#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod config;
mod converter;
mod loader;
mod models;
mod popup;
mod translit;
mod tray;
mod ui;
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
use ui::{DashboardEvent, DashboardWindow};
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
    unsafe {
        let _ = windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
    }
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

    let dashboard = DashboardWindow::new(&registry, &cfg, startup_enabled).ok();
    if let Some(ref d) = dashboard {
        d.show(&cfg, startup_enabled, suspended);
    }
    ui::apply_windows_menu_theme(&cfg.theme);
    let popup = SuggestionPopup::new(ui::resolve_is_dark(&cfg.theme)).ok();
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
                        TrayAction::OpenDashboard => {
                            if let Some(ref d) = dashboard {
                                d.show(&cfg, startup_enabled, suspended);
                            }
                        }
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
                        let current_klid = win_lang::get_active_window_klid();
                        let already_on_target = current_klid.as_deref().map_or(false, |k| {
                            k.eq_ignore_ascii_case(&layout.klid)
                                || layout.variants.iter().any(|v| k.eq_ignore_ascii_case(&v.klid))
                        });
                        if already_on_target {
                            continue;
                        }
                        let caps_on = win_lang::is_caps_lock_on();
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

        
            // 5. Dashboard Window Events
            if let Some(ref d) = dashboard {
                while let Some(dev) = d.try_recv_event() {
                    match dev {
                        DashboardEvent::OpenConfigFile => {
                            let _ = config::open_config_in_editor();
                        }
                        DashboardEvent::OpenWebDemo => {
                            let local_demo = std::path::Path::new("web/index.html");
                            let target = if local_demo.exists() {
                                local_demo
                                    .canonicalize()
                                    .map(|p| p.to_string_lossy().into_owned())
                                    .unwrap_or_else(|_| "web\\index.html".to_string())
                            } else {
                                "https://github.com/sambar02/FixLang".to_string()
                            };
                            let _ = std::process::Command::new("cmd")
                                .args(["/C", "start", "", &target])
                                .spawn();
                        }
                        DashboardEvent::ChangeTheme(mode) => {
                            cfg.theme = mode;
                            let _ = config::save_config(&cfg);
                            ui::apply_windows_menu_theme(&cfg.theme);
                            if let Some(ref p) = popup {
                                p.set_dark_mode(ui::resolve_is_dark(&cfg.theme));
                            }
                            d.sync_from_config(&cfg, startup_enabled, suspended);
                            d.set_status("Theme updated!");
                        }
                        DashboardEvent::ApplySettings {
                            active_language,
                            variant_id,
                            auto_switch_language,
                            online_translit,
                            show_notifications,
                            smart_popup,
                            run_at_startup,
                            theme,
                        } => {
                            cfg.theme = theme;
                            cfg.active_language = active_language.clone();
                            if let Some(vid) = variant_id {
                                cfg.active_variants.insert(active_language, vid);
                            } else {
                                cfg.active_variants.remove(&active_language);
                            }
                            cfg.auto_switch_language = auto_switch_language;
                            cfg.online_translit = online_translit;
                            cfg.show_notifications = show_notifications;
                            cfg.smart_popup = smart_popup;

                            if run_at_startup != startup_enabled {
                                if config::set_run_at_startup(run_at_startup).is_ok() {
                                    startup_enabled = run_at_startup;
                                    cfg.run_at_startup = run_at_startup;
                                }
                            }

                            let _ = config::save_config(&cfg);
                            sync_watcher(&mut watcher, &cfg, suspended);
                            if !cfg.smart_popup {
                                if let Some(ref p) = popup {
                                    p.hide();
                                }
                            }
                            tray.sync_state(&cfg, startup_enabled, suspended);
                            d.set_status("Settings saved and applied!");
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