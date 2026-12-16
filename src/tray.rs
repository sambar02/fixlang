use crate::loader::LayoutRegistry;
use crate::models::AppConfig;
use std::collections::HashMap;
use tray_icon::menu::{CheckMenuItem, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Debug, Clone)]
pub enum TrayAction {
    OpenDashboard,
    SelectLanguage(String),
    ToggleAutoSwitch,
    ToggleOnlineTranslit,
    ToggleNotifications,
    ToggleSmartPopup,
    ToggleStartup,
    OpenConfig,
    ReloadConfig,
    ToggleSuspend,
    Exit,
}

pub struct TrayController {
    tray_icon: TrayIcon,
    open_dashboard_item: MenuItem,
    lang_items: HashMap<String, CheckMenuItem>,
    lang_id_to_code: HashMap<MenuId, String>,
    auto_switch_item: CheckMenuItem,
    online_item: CheckMenuItem,
    notif_item: CheckMenuItem,
    smart_popup_item: CheckMenuItem,
    startup_item: CheckMenuItem,
    open_config_item: MenuItem,
    reload_config_item: MenuItem,
    suspend_item: CheckMenuItem,
    exit_item: MenuItem,
}

impl TrayController {
    pub fn new(
        registry: &LayoutRegistry,
        cfg: &AppConfig,
        startup_enabled: bool,
    ) -> Result<Self, String> {
        let menu = Menu::new();

        let open_dashboard_item = MenuItem::new("Open Dashboard", true, None);

        // 1. Active Language submenu (all 11 languages)
        let lang_submenu = Submenu::new("Active Language", true);
        let mut lang_items = HashMap::new();
        let mut lang_id_to_code = HashMap::new();

        for layout in registry.all_sorted() {
            let is_active = layout.code == cfg.active_language;
            let item = CheckMenuItem::new(&layout.name, true, is_active, None);
            lang_submenu
                .append(&item)
                .map_err(|e| format!("Failed to add language item: {e}"))?;
            lang_id_to_code.insert(item.id().clone(), layout.code.clone());
            lang_items.insert(layout.code.clone(), item);
        }

        // 2. Settings & Config submenu (quick toggles + advanced config.json)
        let settings_submenu = Submenu::new("Settings & Config", true);

        let auto_switch_item = CheckMenuItem::new(
            "Auto-Switch Windows Keyboard",
            true,
            cfg.auto_switch_language,
            None,
        );
        let online_item = CheckMenuItem::new(
            "Online Transliteration (Google)",
            true,
            cfg.online_translit,
            None,
        );
        let notif_item = CheckMenuItem::new(
            "Show Status Tooltips",
            true,
            cfg.show_notifications,
            None,
        );
        let smart_popup_item = CheckMenuItem::new(
            "Smart Suggestion Popup",
            true,
            cfg.smart_popup,
            None,
        );
        let startup_item = CheckMenuItem::new(
            "Launch at Windows Startup",
            true,
            startup_enabled,
            None,
        );
        let open_config_item = MenuItem::new("Open config.json (Advanced)", true, None);
        let reload_config_item = MenuItem::new("Reload Config", true, None);

        settings_submenu.append(&auto_switch_item).map_err(|e| e.to_string())?;
        settings_submenu.append(&online_item).map_err(|e| e.to_string())?;
        settings_submenu.append(&notif_item).map_err(|e| e.to_string())?;
        settings_submenu.append(&smart_popup_item).map_err(|e| e.to_string())?;
        settings_submenu.append(&startup_item).map_err(|e| e.to_string())?;
        settings_submenu
            .append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        settings_submenu.append(&open_config_item).map_err(|e| e.to_string())?;
        settings_submenu.append(&reload_config_item).map_err(|e| e.to_string())?;

        // 3. Shortcuts Guide submenu (read-only overview of active hotkeys)
        let shortcuts_submenu = Submenu::new("Shortcuts Guide", true);
        let hk_items = [
            format!("Fix Text (Smart):  {}", cfg.hotkeys.layout_smart),
            format!("Fix Last Word:  {}", cfg.hotkeys.layout_last_word),
            format!("Fix Selection Only:  {}", cfg.hotkeys.layout_selection),
            format!("Transliterate (Smart):  {}", cfg.hotkeys.translit_smart),
            format!("Transliterate Selection:  {}", cfg.hotkeys.translit_selection),
        ];
        for label in hk_items {
            let info_item = MenuItem::new(&label, false, None);
            shortcuts_submenu.append(&info_item).map_err(|e| e.to_string())?;
        }

        // 4. Execution control
        let suspend_item = CheckMenuItem::new("Pause Hotkeys", true, false, None);
        let exit_item = MenuItem::new("Exit FixLang", true, None);

        // Final clean menu layout
        menu.append(&open_dashboard_item).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator()).map_err(|e| e.to_string())?;
        menu.append(&lang_submenu).map_err(|e| e.to_string())?;
        menu.append(&settings_submenu).map_err(|e| e.to_string())?;
        menu.append(&shortcuts_submenu).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&suspend_item).map_err(|e| e.to_string())?;
        menu.append(&exit_item).map_err(|e| e.to_string())?;

        let icon = build_default_icon()?;
        let tooltip = format!("FixLang - Active: {}", cfg.active_language.to_uppercase());

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(&tooltip)
            .with_icon(icon)
            .build()
            .map_err(|e| format!("Failed to create tray icon: {e}"))?;

        Ok(Self {
            tray_icon,
            open_dashboard_item,
            lang_items,
            lang_id_to_code,
            auto_switch_item,
            online_item,
            notif_item,
            smart_popup_item,
            startup_item,
            open_config_item,
            reload_config_item,
            suspend_item,
            exit_item,
        })
    }

    pub fn resolve_action(&self, id: &MenuId) -> Option<TrayAction> {
        if id == self.open_dashboard_item.id() {
            return Some(TrayAction::OpenDashboard);
        }
        if let Some(code) = self.lang_id_to_code.get(id) {
            return Some(TrayAction::SelectLanguage(code.clone()));
        }
        if id == self.auto_switch_item.id() {
            return Some(TrayAction::ToggleAutoSwitch);
        }
        if id == self.online_item.id() {
            return Some(TrayAction::ToggleOnlineTranslit);
        }
        if id == self.notif_item.id() {
            return Some(TrayAction::ToggleNotifications);
        }
        if id == self.smart_popup_item.id() {
            return Some(TrayAction::ToggleSmartPopup);
        }
        if id == self.startup_item.id() {
            return Some(TrayAction::ToggleStartup);
        }
        if id == self.open_config_item.id() {
            return Some(TrayAction::OpenConfig);
        }
        if id == self.reload_config_item.id() {
            return Some(TrayAction::ReloadConfig);
        }
        if id == self.suspend_item.id() {
            return Some(TrayAction::ToggleSuspend);
        }
        if id == self.exit_item.id() {
            return Some(TrayAction::Exit);
        }
        None
    }

    pub fn sync_state(&self, cfg: &AppConfig, startup_enabled: bool, suspended: bool) {
        for (code, item) in &self.lang_items {
            item.set_checked(code == &cfg.active_language);
        }
        self.auto_switch_item.set_checked(cfg.auto_switch_language);
        self.online_item.set_checked(cfg.online_translit);
        self.notif_item.set_checked(cfg.show_notifications);
        self.smart_popup_item.set_checked(cfg.smart_popup);
        self.startup_item.set_checked(startup_enabled);
        self.suspend_item.set_checked(suspended);

        let status = if suspended { "PAUSED" } else { "ACTIVE" };
        let tooltip = format!(
            "FixLang [{}] - Lang: {}",
            status,
            cfg.active_language.to_uppercase()
        );
        let _ = self.tray_icon.set_tooltip(Some(&tooltip));
    }

    pub fn set_status_tooltip(&self, message: &str) {
        let _ = self.tray_icon.set_tooltip(Some(message));
    }
}

fn build_default_icon() -> Result<Icon, String> {
    let width = 32u32;
    let height = 32u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];

    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;

            let in_corner = (x < 3 && y < 3)
                || (x >= width - 3 && y < 3)
                || (x < 3 && y >= height - 3)
                || (x >= width - 3 && y >= height - 3);

            if in_corner {
                rgba[idx..idx + 4].copy_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            let is_f_stem = (9..=13).contains(&x) && (7..=25).contains(&y);
            let is_f_top = (9..=23).contains(&x) && (7..=11).contains(&y);
            let is_f_mid = (9..=20).contains(&x) && (14..=18).contains(&y);

            if is_f_stem || is_f_top || is_f_mid {
                rgba[idx..idx + 4].copy_from_slice(&[255, 255, 255, 255]);
            } else {
                rgba[idx..idx + 4].copy_from_slice(&[37, 99, 235, 255]);
            }
        }
    }

    Icon::from_rgba(rgba, width, height).map_err(|e| format!("Failed to build icon: {e}"))
}