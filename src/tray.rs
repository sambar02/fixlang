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

        // 2. Settings & Config submenu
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

        // 3. Shortcuts Guide submenu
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

        menu.append(&open_dashboard_item).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&lang_submenu).map_err(|e| e.to_string())?;
        menu.append(&settings_submenu).map_err(|e| e.to_string())?;
        menu.append(&shortcuts_submenu).map_err(|e| e.to_string())?;
        menu.append(&PredefinedMenuItem::separator())
            .map_err(|e| e.to_string())?;
        menu.append(&suspend_item).map_err(|e| e.to_string())?;
        menu.append(&exit_item).map_err(|e| e.to_string())?;

        let icon = build_tray_icon(false)?;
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

        if let Ok(icon) = build_tray_icon(suspended) {
            let _ = self.tray_icon.set_icon(Some(icon));
        }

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

fn sdf_rounded_box(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - bx + r;
    let qy = py.abs() - by + r;
    let out_dist = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    let in_dist = qx.max(qy).min(0.0);
    out_dist + in_dist - r
}

fn sample_model1_pixel(nx: f32, ny: f32, paused: bool) -> [f32; 4] {
    // Model 1: Rounded keycap frame + blue/orange circular swap arrows + smiling eyes
    let outer_d = sdf_rounded_box(nx, ny, 0.94, 0.94, 0.28);
    if outer_d > 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    let bg = if paused {
        [30.0, 34.0, 42.0]
    } else {
        [11.0, 18.0, 36.0]
    };
    let blue = if paused {
        [135.0, 145.0, 160.0]
    } else {
        [37.0, 99.0, 235.0]
    };
    let orange = if paused {
        [170.0, 178.0, 190.0]
    } else {
        [249.0, 115.0, 22.0]
    };
    let white = if paused {
        [215.0, 220.0, 228.0]
    } else {
        [255.0, 255.0, 255.0]
    };

    let mut color = bg;

    // 1. Keycap border frame
    let inner_d = sdf_rounded_box(nx, ny, 0.77, 0.77, 0.19);
    if inner_d > 0.0 {
        color = blue;
        return [color[0], color[1], color[2], 255.0];
    }

    // 2. Circular swap arrows (blue upper-left arc, orange lower-right arc)
    let r = (nx * nx + ny * ny).sqrt();
    let angle = ny.atan2(nx); // -PI..PI, 0 is right, -PI/2 is top, PI/2 is bottom
    let on_ring = (r - 0.52).abs() <= 0.095;

    // Blue arc: from ~125 deg (bottom-left) clockwise through left & top to ~-75 deg (near top)
    let in_blue_arc = angle <= -1.25 || angle >= 2.15;
    // Orange arc: from ~-55 deg (top-right) clockwise through right & bottom to ~105 deg (near bottom)
    let in_orange_arc = angle >= -0.95 && angle <= 1.85;

    if on_ring && in_blue_arc {
        color = blue;
    } else if on_ring && in_orange_arc {
        color = orange;
    }

    // Blue arrowhead at top pointing right-downward
    let b_tip_x = 0.06;
    let b_tip_y = -0.52;
    if nx >= -0.18 && nx <= b_tip_x && (ny - b_tip_y).abs() <= (b_tip_x - nx) * 0.95 {
        color = blue;
    }

    // Orange arrowhead at bottom pointing left-upward
    let o_tip_x = -0.06;
    let o_tip_y = 0.52;
    if nx >= o_tip_x && nx <= 0.18 && (ny - o_tip_y).abs() <= (nx - o_tip_x) * 0.95 {
        color = orange;
    }

    // 3. Friendly smiling face inside: two rounded-square eyes + smile arc
    let eye_l = sdf_rounded_box(nx + 0.17, ny + 0.07, 0.09, 0.09, 0.03);
    let eye_r = sdf_rounded_box(nx - 0.17, ny + 0.07, 0.09, 0.09, 0.03);
    if eye_l <= 0.0 || eye_r <= 0.0 {
        color = white;
    }

    // Smile arc centered at (0.0, 0.03), radius 0.21, bottom curve
    let sx = nx;
    let sy = ny - 0.03;
    let sr = (sx * sx + sy * sy).sqrt();
    let sa = sy.atan2(sx);
    if (sr - 0.21).abs() <= 0.048 && sa >= 0.52 && sa <= 2.62 {
        color = white;
    }

    [color[0], color[1], color[2], 255.0]
}

fn build_tray_icon(paused: bool) -> Result<Icon, String> {
    let size = 32u32;
    let ss = 4u32; // 4x4 supersampling for crisp anti-aliasing
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0f32; 4];
            for sy in 0..ss {
                for sx in 0..ss {
                    let fx = (x as f32 + (sx as f32 + 0.5) / ss as f32) / size as f32 * 2.0 - 1.0;
                    let fy = (y as f32 + (sy as f32 + 0.5) / ss as f32) / size as f32 * 2.0 - 1.0;
                    let p = sample_model1_pixel(fx, fy, paused);
                    acc[0] += p[0] * (p[3] / 255.0);
                    acc[1] += p[1] * (p[3] / 255.0);
                    acc[2] += p[2] * (p[3] / 255.0);
                    acc[3] += p[3];
                }
            }
            let samples = (ss * ss) as f32;
            let a = (acc[3] / samples).clamp(0.0, 255.0);
            let idx = ((y * size + x) * 4) as usize;
            if a > 0.5 {
                let norm = acc[3] / 255.0;
                rgba[idx] = (acc[0] / norm).clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = (acc[1] / norm).clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = (acc[2] / norm).clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = a as u8;
            } else {
                rgba[idx..idx + 4].copy_from_slice(&[0, 0, 0, 0]);
            }
        }
    }

    Icon::from_rgba(rgba, size, size).map_err(|e| format!("Failed to build icon: {e}"))
}