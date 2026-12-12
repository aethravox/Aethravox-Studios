use aethravox_core::{
    AexosLinkRequest, AexosProfileDto, AexosSavePrefsRequest, AexosSwitchRequest,
};
use egui::{Color32, Pos2, Rect, Rounding, Stroke, Vec2};
use serde::{Deserialize, Serialize};

use crate::api::{
    spawn_aexos_delete, spawn_aexos_link, spawn_aexos_profiles, spawn_aexos_save_prefs,
    spawn_aexos_switch,
};
use crate::app::{AethravoxApp, Route};
use crate::assets::{
    svg_button, svg_danger_button, svg_image, svg_primary_button, svg_square_button, AppIcon,
};
use crate::theme::{
    avatar_badge, badge_pill, card_frame, danger_button, elevated_frame, primary_button,
    secondary_button, Palette,
};

#[derive(Clone, Debug)]
pub struct AexOsWindow {
    pub id: usize,
    pub title: String,
    pub icon: String,
    pub rect: Rect,
    pub prev_rect: Option<Rect>,
    pub minimized: bool,
    pub maximized: bool,
    pub app_type: AexOsAppType,
    pub z_order: usize,
    pub crashed: bool,
    pub terminal_input: String,
    pub terminal_lines: Vec<String>,
    pub notepad_text: String,
    pub notepad_file: Option<String>,
    pub explorer_path: String,
    pub calc_expr: String,
    pub calc_display: String,
    pub settings_tab: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AexOsAppType {
    Terminal,
    TaskManager,
    Explorer,
    Notepad,
    Calculator,
    Settings,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AexosVfsFile {
    name: String,
    #[serde(default)]
    content: String,
    #[serde(default = "default_created_label")]
    created: String,
}

fn default_created_label() -> String {
    "Nube".to_string()
}

#[derive(Clone, Copy)]
enum SnapSide {
    Left,
    Right,
}

struct AppMeta {
    id: &'static str,
    app_type: AexOsAppType,
    icon: &'static str,
    svg_icon: AppIcon,
    name: &'static str,
    short_name: &'static str,
    default_size: Vec2,
}

const NATIVE_APPS: &[AppMeta] = &[
    AppMeta {
        id: "files",
        app_type: AexOsAppType::Explorer,
        icon: "📁",
        svg_icon: AppIcon::AexosFolder,
        name: "Explorador de Archivos",
        short_name: "Archivos",
        default_size: Vec2::new(540.0, 380.0),
    },
    AppMeta {
        id: "terminal",
        app_type: AexOsAppType::Terminal,
        icon: "💻",
        svg_icon: AppIcon::PlaygroundTerminal,
        name: "Terminal aexsh (Linux)",
        short_name: "Terminal",
        default_size: Vec2::new(560.0, 360.0),
    },
    AppMeta {
        id: "notes",
        app_type: AexOsAppType::Notepad,
        icon: "📝",
        svg_icon: AppIcon::AexosNotes,
        name: "Bloc de Notas",
        short_name: "Notas",
        default_size: Vec2::new(480.0, 360.0),
    },
    AppMeta {
        id: "tasks",
        app_type: AexOsAppType::TaskManager,
        icon: "📊",
        svg_icon: AppIcon::AdminSliders,
        name: "Monitor de Procesos",
        short_name: "Procesos",
        default_size: Vec2::new(500.0, 340.0),
    },
    AppMeta {
        id: "calc",
        app_type: AexOsAppType::Calculator,
        icon: "🧮",
        svg_icon: AppIcon::ZLibsPackage,
        name: "Calculadora",
        short_name: "Calc",
        default_size: Vec2::new(320.0, 380.0),
    },
    AppMeta {
        id: "settings",
        app_type: AexOsAppType::Settings,
        icon: "⚙",
        svg_icon: AppIcon::AexosSettings,
        name: "Ajustes y Perfiles",
        short_name: "Ajustes",
        default_size: Vec2::new(580.0, 420.0),
    },
];

fn app_meta(app_type: AexOsAppType) -> &'static AppMeta {
    NATIVE_APPS
        .iter()
        .find(|m| m.app_type == app_type)
        .unwrap_or(&NATIVE_APPS[0])
}

fn app_from_id(id: &str) -> Option<AexOsAppType> {
    NATIVE_APPS.iter().find(|m| m.id == id).map(|m| m.app_type)
}

fn parse_vfs_files(raw_json: &str) -> Vec<AexosVfsFile> {
    if let Ok(list) = serde_json::from_str::<Vec<AexosVfsFile>>(raw_json) {
        return list;
    }
    if let Ok(names) = serde_json::from_str::<Vec<String>>(raw_json) {
        return names
            .into_iter()
            .map(|name| AexosVfsFile {
                name,
                content: String::new(),
                created: "Local".to_string(),
            })
            .collect();
    }
    Vec::new()
}

fn parse_pinned_apps(raw_json: &str) -> Vec<String> {
    if let Ok(list) = serde_json::from_str::<Vec<String>>(raw_json) {
        if !list.is_empty() {
            return list;
        }
    }
    vec![
        "files".to_string(),
        "terminal".to_string(),
        "notes".to_string(),
        "tasks".to_string(),
        "settings".to_string(),
    ]
}

#[cfg(not(target_arch = "wasm32"))]
fn current_clock_str(_ctx: &egui::Context) -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mins_total = secs / 60;
    let h = (mins_total / 60) % 24;
    let m = mins_total % 60;
    format!("{h:02}:{m:02} UTC")
}

#[cfg(target_arch = "wasm32")]
fn current_clock_str(ctx: &egui::Context) -> String {
    let secs = ctx.input(|i| i.time).max(0.0) as u64;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{m:02}:{s:02}")
}

fn clamp_rect_to_area(rect: Rect, work_area: Rect, min_size: Vec2) -> Rect {
    let max_w = (work_area.width() - 8.0).max(220.0);
    let max_h = (work_area.height() - 8.0).max(160.0);
    let w = rect.width().clamp(min_size.x.min(max_w), max_w);
    let h = rect.height().clamp(min_size.y.min(max_h), max_h);
    let min_x = rect
        .min
        .x
        .clamp(work_area.min.x, (work_area.max.x - w).max(work_area.min.x));
    let min_y = rect
        .min
        .y
        .clamp(work_area.min.y, (work_area.max.y - h).max(work_area.min.y));
    Rect::from_min_size(Pos2::new(min_x, min_y), Vec2::new(w, h))
}

fn paint_wallpaper(painter: &egui::Painter, area: Rect, wp: &str, p: &Palette) {
    let base = match wp {
        "obsidian" | "solid" => {
            if p.is_dark {
                Color32::from_rgb(7, 6, 13)
            } else {
                Color32::from_rgb(236, 239, 245)
            }
        }
        "grid" => {
            if p.is_dark {
                Color32::from_rgb(8, 12, 20)
            } else {
                Color32::from_rgb(235, 241, 248)
            }
        }
        "horizon" => {
            if p.is_dark {
                Color32::from_rgb(10, 9, 24)
            } else {
                Color32::from_rgb(238, 240, 250)
            }
        }
        _ => {
            if p.is_dark {
                Color32::from_rgb(9, 7, 19)
            } else {
                Color32::from_rgb(239, 242, 250)
            }
        }
    };
    painter.rect_filled(area, Rounding::ZERO, base);

    match wp {
        "grid" => {
            let step = 36.0_f32;
            let line_col = p.border_subtle.gamma_multiply(0.65);
            let mut x = area.min.x + step;
            while x < area.max.x {
                painter.line_segment(
                    [Pos2::new(x, area.min.y), Pos2::new(x, area.max.y)],
                    Stroke::new(1.0_f32, line_col),
                );
                x += step;
            }
            let mut y = area.min.y + step;
            while y < area.max.y {
                painter.line_segment(
                    [Pos2::new(area.min.x, y), Pos2::new(area.max.x, y)],
                    Stroke::new(1.0_f32, line_col),
                );
                y += step;
            }
            // Subtle accent corner glow
            for (r, a) in [(220.0_f32, 10u8), (130.0_f32, 14u8)] {
                painter.circle_filled(
                    Pos2::new(area.max.x - 100.0, area.min.y + 80.0),
                    r,
                    Color32::from_rgba_unmultiplied(
                        p.accent_secondary.r(),
                        p.accent_secondary.g(),
                        p.accent_secondary.b(),
                        a,
                    ),
                );
            }
        }
        "horizon" => {
            let cx = area.center().x;
            let by = area.max.y;
            for (rad, alpha, col) in [
                (area.width() * 0.65, 16u8, p.accent_secondary),
                (area.width() * 0.45, 18u8, p.accent_primary),
            ] {
                painter.circle_filled(
                    Pos2::new(cx, by + 60.0),
                    rad,
                    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha),
                );
            }
            // Crisp geometric horizon lines
            for i in 1..=5 {
                let y = area.max.y - 44.0 - (i as f32 * i as f32 * 6.5);
                if y > area.min.y + 20.0 {
                    painter.line_segment(
                        [Pos2::new(area.min.x, y), Pos2::new(area.max.x, y)],
                        Stroke::new(
                            1.0_f32,
                            p.accent_secondary
                                .gamma_multiply(0.18_f32 / (i as f32 * 0.65)),
                        ),
                    );
                }
            }
        }
        "obsidian" | "solid" => {
            // Clean minimal obsidian border accent
            painter.line_segment(
                [
                    Pos2::new(area.min.x, area.min.y),
                    Pos2::new(area.max.x, area.min.y),
                ],
                Stroke::new(1.0_f32, p.border_subtle.gamma_multiply(0.5)),
            );
        }
        _ => {
            // "nebula" — Windows 11 Bloom-inspired ambient nebula
            let tl = Pos2::new(area.min.x + area.width() * 0.16, area.min.y + area.height() * 0.22);
            let br = Pos2::new(area.max.x - area.width() * 0.18, area.max.y - area.height() * 0.26);
            for (r, a) in [(260.0_f32, 9u8), (180.0_f32, 13u8), (110.0_f32, 18u8)] {
                painter.circle_filled(
                    tl,
                    r,
                    Color32::from_rgba_unmultiplied(
                        p.accent_secondary.r(),
                        p.accent_secondary.g(),
                        p.accent_secondary.b(),
                        a,
                    ),
                );
                painter.circle_filled(
                    br,
                    r,
                    Color32::from_rgba_unmultiplied(
                        p.accent_primary.r(),
                        p.accent_primary.g(),
                        p.accent_primary.b(),
                        a,
                    ),
                );
            }
        }
    }
}

fn spawn_window(
    app: &mut AethravoxApp,
    app_type: AexOsAppType,
    work_area: Rect,
    username: &str,
    notes_text: &str,
    notepad_file: Option<(String, String)>,
) {
    // If single-instance style utility is already open & minimized (except Terminal/Notepad/Explorer where multi-instance is fine, or reuse if no file passed):
    if matches!(
        app_type,
        AexOsAppType::TaskManager | AexOsAppType::Settings | AexOsAppType::Calculator
    ) {
        if let Some(existing) = app
            .aexos_windows
            .iter_mut()
            .find(|w| w.app_type == app_type)
        {
            existing.minimized = false;
            app.aexos_next_pid += 1;
            existing.z_order = app.aexos_next_pid;
            return;
        }
    }

    let meta = app_meta(app_type);
    app.aexos_next_pid += 1;
    let pid = app.aexos_next_pid;

    let max_w = (work_area.width() - 24.0).max(260.0);
    let max_h = (work_area.height() - 24.0).max(200.0);
    let win_w = meta.default_size.x.min(max_w);
    let win_h = meta.default_size.y.min(max_h);

    let offset_x = ((pid as f32) * 26.0) % (work_area.width() - win_w).max(24.0).min(180.0);
    let offset_y = ((pid as f32) * 20.0) % (work_area.height() - win_h).max(20.0).min(120.0);
    let init_rect = clamp_rect_to_area(
        Rect::from_min_size(
            work_area.min + Vec2::new(40.0 + offset_x, 24.0 + offset_y),
            Vec2::new(win_w, win_h),
        ),
        work_area,
        Vec2::new(260.0, 200.0),
    );

    let (title, initial_note_text, initial_note_file) = match (&notepad_file, app_type) {
        (Some((fname, content)), AexOsAppType::Notepad) => (
            format!("Bloc de Notas — {fname}"),
            content.clone(),
            Some(fname.clone()),
        ),
        (_, AexOsAppType::Notepad) => (
            "Bloc de Notas — Perfil".to_string(),
            notes_text.to_string(),
            None,
        ),
        _ => (meta.name.to_string(), String::new(), None),
    };

    let term_banner = vec![
        format!("aexOS Kernel 2.5 LTS [x86_64-aethra-ring3] · Sesión @{username}"),
        "Aislamiento de procesos activo. Escribe 'help' o 'neofetch'.".to_string(),
    ];

    app.aexos_windows.push(AexOsWindow {
        id: pid,
        title,
        icon: meta.icon.to_string(),
        rect: init_rect,
        prev_rect: None,
        minimized: false,
        maximized: false,
        app_type,
        z_order: pid,
        crashed: false,
        terminal_input: String::new(),
        terminal_lines: term_banner,
        notepad_text: initial_note_text,
        notepad_file: initial_note_file,
        explorer_path: format!("/home/{username}/documentos"),
        calc_expr: String::new(),
        calc_display: "0".to_string(),
        settings_tab: 0,
    });
}

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let ctx = ui.ctx().clone();
    let avail = ui.available_size();
    let screen_w = avail.x.max(300.0);
    let screen_h = avail.y.max(260.0);

    // 1. Lock Screen if locked
    if !app.aexos_unlocked {
        show_lock_screen(app, ui, &ctx, p, screen_w, screen_h);
        return;
    }

    // Ensure active profile index exists
    let active_idx_opt = app
        .aexos_profiles
        .iter()
        .position(|pr| pr.user_id == app.aexos_active_user_id)
        .or_else(|| {
            if app.aexos_profiles.is_empty() {
                None
            } else {
                Some(0)
            }
        });

    let profile_snapshot: AexosProfileDto = if let Some(idx) = active_idx_opt {
        app.aexos_profiles[idx].clone()
    } else {
        let fallback_name = app
            .hub
            .as_ref()
            .map(|h| h.user.username.clone())
            .unwrap_or_else(|| "aethravox".to_string());
        AexosProfileDto {
            user_id: 0,
            is_primary: true,
            username: fallback_name.clone(),
            display_name: fallback_name,
            role_display: "Usuario".to_string(),
            can_admin: false,
            wallpaper: app.aexos_wallpaper.clone(),
            show_desktop_icons: true,
            pinned_apps_json: "[\"files\",\"terminal\",\"notes\",\"tasks\",\"settings\"]".into(),
            files_json: "[]".into(),
            notes_text: String::new(),
        }
    };

    let profiles_snapshot = app.aexos_profiles.clone();
    let active_uid = profile_snapshot.user_id;
    let active_wp = if profile_snapshot.wallpaper.is_empty() {
        app.aexos_wallpaper.clone()
    } else {
        profile_snapshot.wallpaper.clone()
    };
    app.aexos_wallpaper = active_wp.clone();

    let vfs_files = parse_vfs_files(&profile_snapshot.files_json);
    let pinned_apps = parse_pinned_apps(&profile_snapshot.pinned_apps_json);

    let desktop_resp = ui.allocate_space(Vec2::new(screen_w, screen_h));
    let area = desktop_resp.1;
    let taskbar_h = 46.0_f32;
    let work_area = Rect::from_min_size(
        area.min,
        Vec2::new(area.width(), (area.height() - taskbar_h).max(160.0)),
    );

    // Paint desktop wallpaper
    let painter = ui.painter_at(area);
    paint_wallpaper(&painter, area, &active_wp, p);

    // Initialize default desktop session on first unlock
    if app.aexos_windows.is_empty() {
        let intro_opened_id: egui::Id = egui::Id::new(("aexos_boot_done", active_uid));
        let already_booted = ctx.data(|d| d.get_temp::<bool>(intro_opened_id).unwrap_or(false));
        if !already_booted {
            ctx.data_mut(|d| d.insert_temp(intro_opened_id, true));
            spawn_window(
                app,
                AexOsAppType::Terminal,
                work_area,
                &profile_snapshot.username,
                &profile_snapshot.notes_text,
                None,
            );
        }
    }

    // Subtle HUD watermark bottom-right of work_area
    painter.text(
        Pos2::new(work_area.max.x - 16.0, work_area.max.y - 26.0),
        egui::Align2::RIGHT_BOTTOM,
        format!(
            "aexOS 2.5 LTS · @{} · {} procesos",
            profile_snapshot.username,
            app.aexos_windows.len()
        ),
        egui::FontId::proportional(11.5),
        p.text_muted.gamma_multiply(0.55),
    );

    // Error banner toast on desktop if backend returned error
    if let Some(err_msg) = app.aexos_error.clone() {
        let banner_rect = Rect::from_min_size(
            Pos2::new(work_area.center().x - 180.0, work_area.min.y + 10.0),
            Vec2::new(360.0_f32.min(work_area.width() - 24.0), 34.0),
        );
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(banner_rect), |ui| {
            egui::Frame::none()
                .fill(p.danger.gamma_multiply(0.18))
                .stroke(Stroke::new(1.0_f32, p.danger.gamma_multiply(0.6)))
                .rounding(Rounding::same(8.0_f32))
                .inner_margin(egui::Margin::symmetric(10.0_f32, 6.0_f32))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(err_msg).small().color(p.danger));
                        if ui.small_button("✕").clicked() {
                            app.aexos_error = None;
                        }
                    });
                });
        });
    }

    // Action collectors
    let mut open_app: Option<AexOsAppType> = None;
    let mut open_notepad_file: Option<(String, String)> = None;
    let mut close_win_id: Option<usize> = None;
    let mut focus_win_id: Option<usize> = None;
    let mut minimize_win_id: Option<usize> = None;
    let mut toggle_max_id: Option<usize> = None;
    let mut snap_win: Option<(usize, SnapSide)> = None;
    let mut crash_win_id: Option<usize> = None;
    let mut restart_win_id: Option<usize> = None;
    let mut drag_delta: Option<(usize, Vec2)> = None;
    let mut resize_delta: Option<(usize, Vec2)> = None;
    let mut term_command: Option<(usize, String)> = None;
    let mut vfs_add_file: Option<(String, String)> = None;
    let mut vfs_delete_idx: Option<usize> = None;
    let mut vfs_update_file: Option<(String, String)> = None;
    let mut save_profile_notes: Option<String> = None;
    let mut set_wallpaper: Option<String> = None;
    let mut toggle_desktop_icons = false;
    let mut toggle_pin_id: Option<String> = None;
    let mut save_prefs_now = false;
    let mut refresh_profiles = false;
    let mut switch_req: Option<AexosSwitchRequest> = None;
    let mut link_req: Option<AexosLinkRequest> = None;
    let mut delete_profile_id: Option<i64> = None;
    let mut nav_target: Option<Route> = None;
    let mut lock_session = false;

    // 2. Desktop Shortcuts (Windows-style vertical columns on the left)
    if profile_snapshot.show_desktop_icons {
        let cols_w = if work_area.width() < 520.0 {
            work_area.width() - 24.0
        } else {
            210.0
        };
        let icons_rect = Rect::from_min_size(
            work_area.min + Vec2::new(16.0, 16.0),
            Vec2::new(cols_w.max(110.0), (work_area.height() - 32.0).max(90.0)),
        );
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(icons_rect), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 12.0);
                for meta in NATIVE_APPS {
                    let is_open = app
                        .aexos_windows
                        .iter()
                        .any(|w| w.app_type == meta.app_type);
                    let resp = egui::Frame::none()
                        .fill(p.bg_surface.gamma_multiply(0.80))
                        .stroke(Stroke::new(
                            1.0_f32,
                            if is_open {
                                p.accent_primary.gamma_multiply(0.75)
                            } else {
                                p.border_subtle.gamma_multiply(0.85)
                            },
                        ))
                        .rounding(Rounding::same(10.0_f32))
                        .inner_margin(egui::Margin::symmetric(6.0_f32, 8.0_f32))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(72.0, 56.0));
                            ui.vertical_centered(|ui| {
                                ui.add(svg_image(
                                    meta.svg_icon,
                                    24.0,
                                    if is_open {
                                        p.accent_primary
                                    } else {
                                        p.text_primary
                                    },
                                ));
                                ui.add_space(4.0);
                                let dot = if is_open { " ●" } else { "" };
                                ui.label(
                                    egui::RichText::new(format!("{}{}", meta.short_name, dot))
                                        .size(11.5)
                                        .color(p.text_primary),
                                );
                            });
                        })
                        .response
                        .interact(egui::Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        open_app = Some(meta.app_type);
                        app.aexos_start_menu = false;
                    }
                }
            });
        });
    }

    // 3. Render Sandboxed Windows (sorted bottom-to-top by z_order)
    let max_z = app
        .aexos_windows
        .iter()
        .filter(|w| !w.minimized)
        .map(|w| w.z_order)
        .max()
        .unwrap_or(1);

    let win_summaries: Vec<(usize, String, String, bool, bool)> = app
        .aexos_windows
        .iter()
        .map(|w| (w.id, w.title.clone(), w.icon.clone(), w.minimized, w.crashed))
        .collect();

    let mut order_indices: Vec<usize> = (0..app.aexos_windows.len()).collect();
    order_indices.sort_by_key(|&i| app.aexos_windows[i].z_order);

    let mut clicked_topmost_win_id: Option<usize> = None;

    for &win_idx in &order_indices {
        let win = &mut app.aexos_windows[win_idx];
        if win.minimized {
            continue;
        }

        // Clamp non-maximized rect inside work_area so resizing viewport never loses windows
        if !win.maximized {
            win.rect = clamp_rect_to_area(win.rect, work_area, Vec2::new(260.0, 200.0));
        }

        let win_rect = if win.maximized {
            work_area
        } else {
            win.rect
        };

        let is_active = win.z_order == max_z;
        let border_col = if win.crashed {
            p.danger
        } else if is_active {
            p.accent_primary
        } else {
            p.border_strong
        };

        let ptr_pressed_inside = !app.aexos_start_menu
            && ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|pos| win_rect.contains(pos))
            });
        if ptr_pressed_inside {
            clicked_topmost_win_id = Some(win.id);
        }

        let area_ret = egui::Area::new(egui::Id::new(("aexos_win_area", win.id)))
            .fixed_pos(win_rect.min)
            .order(egui::Order::Middle)
            .show(ui.ctx(), |ui| {
                egui::Frame::none()
                    .fill(p.bg_surface.gamma_multiply(0.97))
                    .stroke(Stroke::new(
                        if is_active { 1.6_f32 } else { 1.0_f32 },
                        border_col,
                    ))
                    .rounding(Rounding::same(if win.maximized { 0.0_f32 } else { 12.0_f32 }))
                    .shadow(crate::theme::surface_shadow(p))
                    .inner_margin(egui::Margin::same(0.0_f32))
                    .show(ui, |ui| {
                        ui.set_min_size(win_rect.size());
                        ui.set_max_size(win_rect.size());

                        // Titlebar
                        let title_h = 36.0_f32;
                        let (_, title_rect) =
                            ui.allocate_space(Vec2::new(win_rect.width(), title_h));

                        ui.painter().rect_filled(
                            title_rect,
                            if win.maximized {
                                Rounding::ZERO
                            } else {
                                Rounding {
                                    nw: 12.0,
                                    ne: 12.0,
                                    sw: 0.0,
                                    se: 0.0,
                                }
                            },
                            if is_active { p.bg_elevated } else { p.bg_base },
                        );
                        ui.painter().line_segment(
                            [
                                Pos2::new(title_rect.min.x, title_rect.max.y),
                                Pos2::new(title_rect.max.x, title_rect.max.y),
                            ],
                            Stroke::new(1.0_f32, p.border_subtle),
                        );

                        // Window control buttons on the right
                        let btn_w = 26.0_f32;
                        let btn_h = 24.0_f32;
                        let mut x_off = title_rect.max.x - 8.0;
                        let y_pos = title_rect.min.y + 6.0;

                        // Close
                        let close_rect = Rect::from_min_size(
                            Pos2::new(x_off - btn_w, y_pos),
                            Vec2::new(btn_w, btn_h),
                        );
                        let close_resp = ui.interact(
                            close_rect,
                            egui::Id::new(("win_close", win.id)),
                            egui::Sense::click(),
                        );
                        if close_resp.hovered() {
                            ui.painter().rect_filled(
                                close_rect,
                                Rounding::same(6.0_f32),
                                p.danger.gamma_multiply(0.24),
                            );
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        ui.painter().text(
                            close_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "✕",
                            egui::FontId::proportional(11.5),
                            p.danger,
                        );
                        if close_resp.clicked() {
                            close_win_id = Some(win.id);
                        }
                        x_off -= btn_w + 3.0;

                        // Maximize / Restore
                        let max_rect = Rect::from_min_size(
                            Pos2::new(x_off - btn_w, y_pos),
                            Vec2::new(btn_w, btn_h),
                        );
                        let max_resp = ui.interact(
                            max_rect,
                            egui::Id::new(("win_max", win.id)),
                            egui::Sense::click(),
                        );
                        if max_resp.hovered() {
                            ui.painter().rect_filled(
                                max_rect,
                                Rounding::same(6.0_f32),
                                p.bg_surface,
                            );
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        ui.painter().text(
                            max_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            if win.maximized { "🗗" } else { "🗖" },
                            egui::FontId::proportional(11.5),
                            p.text_secondary,
                        );
                        if max_resp.on_hover_text("Maximizar / Restaurar").clicked() {
                            toggle_max_id = Some(win.id);
                        }
                        x_off -= btn_w + 3.0;

                        // Snap Right & Snap Left (only when screen wide enough)
                        if work_area.width() >= 560.0 {
                            let sr_rect = Rect::from_min_size(
                                Pos2::new(x_off - btn_w, y_pos),
                                Vec2::new(btn_w, btn_h),
                            );
                            let sr_resp = ui.interact(
                                sr_rect,
                                egui::Id::new(("win_snap_r", win.id)),
                                egui::Sense::click(),
                            );
                            if sr_resp.hovered() {
                                ui.painter().rect_filled(
                                    sr_rect,
                                    Rounding::same(6.0_f32),
                                    p.bg_surface,
                                );
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            ui.painter().text(
                                sr_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "◨",
                                egui::FontId::proportional(12.0),
                                p.text_secondary,
                            );
                            if sr_resp.on_hover_text("Acoplar derecha").clicked() {
                                snap_win = Some((win.id, SnapSide::Right));
                            }
                            x_off -= btn_w + 3.0;

                            let sl_rect = Rect::from_min_size(
                                Pos2::new(x_off - btn_w, y_pos),
                                Vec2::new(btn_w, btn_h),
                            );
                            let sl_resp = ui.interact(
                                sl_rect,
                                egui::Id::new(("win_snap_l", win.id)),
                                egui::Sense::click(),
                            );
                            if sl_resp.hovered() {
                                ui.painter().rect_filled(
                                    sl_rect,
                                    Rounding::same(6.0_f32),
                                    p.bg_surface,
                                );
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            ui.painter().text(
                                sl_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "◧",
                                egui::FontId::proportional(12.0),
                                p.text_secondary,
                            );
                            if sl_resp.on_hover_text("Acoplar izquierda").clicked() {
                                snap_win = Some((win.id, SnapSide::Left));
                            }
                            x_off -= btn_w + 3.0;
                        }

                        // Minimize
                        let min_rect = Rect::from_min_size(
                            Pos2::new(x_off - btn_w, y_pos),
                            Vec2::new(btn_w, btn_h),
                        );
                        let min_resp = ui.interact(
                            min_rect,
                            egui::Id::new(("win_min", win.id)),
                            egui::Sense::click(),
                        );
                        if min_resp.hovered() {
                            ui.painter().rect_filled(
                                min_rect,
                                Rounding::same(6.0_f32),
                                p.bg_surface,
                            );
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        ui.painter().text(
                            min_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "—",
                            egui::FontId::proportional(11.5),
                            p.text_secondary,
                        );
                        if min_resp.on_hover_text("Minimizar").clicked() {
                            minimize_win_id = Some(win.id);
                        }
                        x_off -= btn_w + 4.0;

                        // Sandbox crash test button
                        let crash_rect = Rect::from_min_size(
                            Pos2::new(x_off - btn_w, y_pos),
                            Vec2::new(btn_w, btn_h),
                        );
                        let crash_resp = ui.interact(
                            crash_rect,
                            egui::Id::new(("win_crash", win.id)),
                            egui::Sense::click(),
                        );
                        if crash_resp.hovered() {
                            ui.painter().rect_filled(
                                crash_rect,
                                Rounding::same(6.0_f32),
                                p.warning.gamma_multiply(0.22),
                            );
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        ui.painter().text(
                            crash_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "💥",
                            egui::FontId::proportional(11.0),
                            p.warning,
                        );
                        if crash_resp
                            .on_hover_text("Probar aislamiento sandbox (simular fallo)")
                            .clicked()
                        {
                            crash_win_id = Some(win.id);
                        }
                        x_off -= btn_w + 6.0;

                        // Titlebar drag area (left of control buttons)
                        let drag_w = (x_off - title_rect.min.x).max(40.0);
                        let drag_rect = Rect::from_min_size(
                            title_rect.min,
                            Vec2::new(drag_w, title_rect.height()),
                        );
                        ui.painter().text(
                            title_rect.min + Vec2::new(12.0, 9.0),
                            egui::Align2::LEFT_TOP,
                            format!("{}  {}  (PID {})", win.icon, win.title, win.id),
                            egui::FontId::proportional(12.5),
                            if is_active {
                                p.text_primary
                            } else {
                                p.text_secondary
                            },
                        );
                        let drag_resp = ui.interact(
                            drag_rect,
                            egui::Id::new(("win_drag", win.id)),
                            egui::Sense::click_and_drag(),
                        );
                        if drag_resp.dragged() {
                            drag_delta = Some((win.id, drag_resp.drag_delta()));
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        } else if drag_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                        }
                        if drag_resp.double_clicked() {
                            toggle_max_id = Some(win.id);
                        }
                        if drag_resp.clicked() || drag_resp.drag_started() {
                            focus_win_id = Some(win.id);
                        }

                        // Window Body
                        let body_rect = Rect::from_min_max(
                            Pos2::new(win_rect.min.x, title_rect.max.y),
                            win_rect.max,
                        );
                        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                            egui::Frame::none()
                                .inner_margin(egui::Margin::same(12.0_f32))
                                .show(ui, |ui| {
                                    if win.crashed {
                                        ui.vertical_centered(|ui| {
                                            ui.add_space(24.0);
                                            ui.heading(
                                                egui::RichText::new(
                                                    "💥 Proceso aislado (Crash Sandbox)",
                                                )
                                                .color(p.danger),
                                            );
                                            ui.add_space(6.0);
                                            ui.label(
                                                egui::RichText::new(
                                                    "Este proceso falló en Ring-3, pero el kernel aexOS y tus demás ventanas siguen intactas.",
                                                )
                                                .small()
                                                .color(p.text_muted),
                                            );
                                            ui.add_space(16.0);
                                            if primary_button(ui, p, "↻ Reiniciar Proceso")
                                                .clicked()
                                            {
                                                restart_win_id = Some(win.id);
                                            }
                                        });
                                        return;
                                    }

                                    let body_h = (body_rect.height() - 24.0).max(120.0);

                                    match win.app_type {
                                        AexOsAppType::Terminal => {
                                            let scroll_h = (body_h - 42.0).max(70.0);
                                            egui::Frame::none()
                                                .fill(if p.is_dark {
                                                    Color32::from_rgb(5, 7, 13)
                                                } else {
                                                    p.bg_base
                                                })
                                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                                .rounding(Rounding::same(8.0_f32))
                                                .inner_margin(egui::Margin::same(8.0_f32))
                                                .show(ui, |ui| {
                                                    egui::ScrollArea::vertical()
                                                        .id_salt(("term_scroll", win.id))
                                                        .max_height(scroll_h - 14.0)
                                                        .auto_shrink([false, false])
                                                        .stick_to_bottom(true)
                                                        .show(ui, |ui| {
                                                            for line in &win.terminal_lines {
                                                                ui.label(
                                                                    egui::RichText::new(line)
                                                                        .family(
                                                                            egui::FontFamily::Monospace,
                                                                        )
                                                                        .size(12.0)
                                                                        .color(p.text_primary),
                                                                );
                                                            }
                                                        });
                                                });
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}@aexos:~$",
                                                        profile_snapshot.username
                                                    ))
                                                    .family(egui::FontFamily::Monospace)
                                                    .strong()
                                                    .color(p.accent_primary),
                                                );
                                                let inp_w = (ui.available_width() - 82.0).max(80.0);
                                                let resp = ui.add(
                                                    egui::TextEdit::singleline(
                                                        &mut win.terminal_input,
                                                    )
                                                    .font(egui::TextStyle::Monospace)
                                                    .desired_width(inp_w)
                                                    .hint_text("help, ls, neofetch..."),
                                                );
                                                let entered = resp.lost_focus()
                                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                                if ui.button("Ejecutar").clicked() || entered {
                                                    let cmd = win.terminal_input.clone();
                                                    win.terminal_input.clear();
                                                    term_command = Some((win.id, cmd));
                                                    resp.request_focus();
                                                }
                                            });
                                        }
                                        AexOsAppType::TaskManager => {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.heading("📊 Monitor de Procesos");
                                                badge_pill(
                                                    ui,
                                                    &format!("@{} · Ring-3", profile_snapshot.username),
                                                    p.accent_secondary.gamma_multiply(0.16),
                                                    p.accent_secondary,
                                                );
                                            });
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Kernel aexOS 2.5 LTS · {} procesos en espacio de usuario aislado",
                                                    win_summaries.len()
                                                ))
                                                .small()
                                                .color(p.text_muted),
                                            );
                                            ui.add_space(8.0);
                                            egui::ScrollArea::vertical()
                                                .id_salt(("tm_scroll", win.id))
                                                .max_height((body_h - 68.0).max(80.0))
                                                .show(ui, |ui| {
                                                    for (pid, title, ico, is_min, is_crash) in
                                                        &win_summaries
                                                    {
                                                        elevated_frame(p).show(ui, |ui| {
                                                            ui.horizontal_wrapped(|ui| {
                                                                ui.label(
                                                                    egui::RichText::new(format!(
                                                                        "PID {pid}  {ico} {title}"
                                                                    ))
                                                                    .strong(),
                                                                );
                                                                let (st_txt, st_col) = if *is_crash {
                                                                    ("CRASHED", p.danger)
                                                                } else if *is_min {
                                                                    ("SUSPENDIDO", p.warning)
                                                                } else {
                                                                    ("ACTIVO", p.success)
                                                                };
                                                                badge_pill(
                                                                    ui,
                                                                    st_txt,
                                                                    st_col.gamma_multiply(0.16),
                                                                    st_col,
                                                                );
                                                                if ui.small_button("Enfocar").clicked()
                                                                {
                                                                    focus_win_id = Some(*pid);
                                                                }
                                                                if ui.small_button("💥").clicked() {
                                                                    crash_win_id = Some(*pid);
                                                                }
                                                                if ui
                                                                    .small_button(
                                                                        egui::RichText::new("Kill")
                                                                            .color(p.danger),
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    close_win_id = Some(*pid);
                                                                }
                                                            });
                                                        });
                                                        ui.add_space(4.0);
                                                    }
                                                });
                                        }
                                        AexOsAppType::Explorer => {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "📁 {}",
                                                        win.explorer_path
                                                    ))
                                                    .strong()
                                                    .color(p.accent_secondary),
                                                );
                                                if ui
                                                    .selectable_label(
                                                        !win.explorer_path.starts_with("/sys"),
                                                        "Mis Documentos",
                                                    )
                                                    .clicked()
                                                {
                                                    win.explorer_path = format!(
                                                        "/home/{}/documentos",
                                                        profile_snapshot.username
                                                    );
                                                }
                                                if ui
                                                    .selectable_label(
                                                        win.explorer_path.starts_with("/sys"),
                                                        "/sys/kernel",
                                                    )
                                                    .clicked()
                                                {
                                                    win.explorer_path = "/sys/kernel".to_string();
                                                }
                                            });
                                            ui.separator();

                                            if win.explorer_path.starts_with("/sys") {
                                                ui.label(
                                                    egui::RichText::new(
                                                        "Archivos virtuales del kernel (solo lectura):",
                                                    )
                                                    .small()
                                                    .color(p.text_muted),
                                                );
                                                ui.add_space(6.0);
                                                for (fname, fdesc) in [
                                                    (
                                                        "kernel.version",
                                                        "aexOS 2.5.0-aethra-sandbox (x86_64/arm64)",
                                                    ),
                                                    (
                                                        "security.ring",
                                                        "Ring-3 user-space process isolation enabled",
                                                    ),
                                                    (
                                                        "auth.provider",
                                                        "Aethravox Studios Real Account Linker",
                                                    ),
                                                ] {
                                                    elevated_frame(p).show(ui, |ui| {
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.label(
                                                                egui::RichText::new(format!(
                                                                    "⚙ {fname}"
                                                                ))
                                                                .strong(),
                                                            );
                                                            ui.label(
                                                                egui::RichText::new(fdesc)
                                                                    .small()
                                                                    .color(p.text_muted),
                                                            );
                                                        });
                                                    });
                                                    ui.add_space(4.0);
                                                }
                                            } else {
                                                ui.horizontal(|ui| {
                                                    let w = (ui.available_width() - 96.0).max(100.0);
                                                    let fname_resp = ui.add(
                                                        egui::TextEdit::singleline(
                                                            &mut app.aexos_new_file_name,
                                                        )
                                                        .desired_width(w)
                                                        .hint_text("nuevo_archivo.txt"),
                                                    );
                                                    let fname_enter = fname_resp.lost_focus()
                                                        && ui.input(|i| {
                                                            i.key_pressed(egui::Key::Enter)
                                                        });
                                                    if (primary_button(ui, p, "+ Crear").clicked()
                                                        || fname_enter)
                                                        && !app
                                                            .aexos_new_file_name
                                                            .trim()
                                                            .is_empty()
                                                    {
                                                        vfs_add_file = Some((
                                                            app.aexos_new_file_name
                                                                .trim()
                                                                .to_string(),
                                                            String::new(),
                                                        ));
                                                        app.aexos_new_file_name.clear();
                                                    }
                                                });
                                                ui.add_space(6.0);
                                                egui::ScrollArea::vertical()
                                                    .id_salt(("exp_scroll", win.id))
                                                    .max_height((body_h - 86.0).max(80.0))
                                                    .show(ui, |ui| {
                                                        if vfs_files.is_empty() {
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    "Carpeta vacía en la nube de este perfil.",
                                                                )
                                                                .small()
                                                                .color(p.text_muted),
                                                            );
                                                        } else {
                                                            for (i, f) in
                                                                vfs_files.iter().enumerate()
                                                            {
                                                                elevated_frame(p).show(ui, |ui| {
                                                                    ui.horizontal_wrapped(|ui| {
                                                                        ui.label(
                                                                            egui::RichText::new(
                                                                                format!(
                                                                                    "📄 {}",
                                                                                    f.name
                                                                                ),
                                                                            )
                                                                            .strong(),
                                                                        );
                                                                        ui.label(
                                                                            egui::RichText::new(
                                                                                format!(
                                                                                    "· {}",
                                                                                    f.created
                                                                                ),
                                                                            )
                                                                            .small()
                                                                            .color(p.text_muted),
                                                                        );
                                                                        if ui
                                                                            .small_button("Editar")
                                                                            .clicked()
                                                                        {
                                                                            open_notepad_file =
                                                                                Some((
                                                                                    f.name.clone(),
                                                                                    f.content
                                                                                        .clone(),
                                                                                ));
                                                                        }
                                                                        if ui
                                                                            .small_button(
                                                                                egui::RichText::new(
                                                                                    "Eliminar",
                                                                                )
                                                                                .color(p.danger),
                                                                            )
                                                                            .clicked()
                                                                        {
                                                                            vfs_delete_idx =
                                                                                Some(i);
                                                                        }
                                                                    });
                                                                });
                                                                ui.add_space(4.0);
                                                            }
                                                        }
                                                    });
                                            }
                                        }
                                        AexOsAppType::Notepad => {
                                            ui.horizontal_wrapped(|ui| {
                                                let target_lbl = win
                                                    .notepad_file
                                                    .as_deref()
                                                    .unwrap_or("Notas rápidas del perfil");
                                                ui.label(
                                                    egui::RichText::new(format!("📝 {target_lbl}"))
                                                        .strong(),
                                                );
                                                if primary_button(ui, p, "💾 Guardar en Nube")
                                                    .clicked()
                                                {
                                                    if let Some(fname) = win.notepad_file.clone() {
                                                        vfs_update_file =
                                                            Some((fname, win.notepad_text.clone()));
                                                    } else {
                                                        save_profile_notes =
                                                            Some(win.notepad_text.clone());
                                                    }
                                                }
                                                if win.notepad_file.is_some()
                                                    && secondary_button(ui, p, "Ver Notas Perfil")
                                                        .clicked()
                                                {
                                                    win.notepad_file = None;
                                                    win.notepad_text =
                                                        profile_snapshot.notes_text.clone();
                                                    win.title =
                                                        "Bloc de Notas — Perfil".to_string();
                                                }
                                            });
                                            ui.add_space(6.0);
                                            egui::ScrollArea::vertical()
                                                .id_salt(("note_scroll", win.id))
                                                .max_height((body_h - 50.0).max(80.0))
                                                .show(ui, |ui| {
                                                    ui.add(
                                                        egui::TextEdit::multiline(
                                                            &mut win.notepad_text,
                                                        )
                                                        .desired_width(f32::INFINITY)
                                                        .desired_rows(12)
                                                        .hint_text(
                                                            "Escribe notas seguras sincronizadas con tu cuenta...",
                                                        ),
                                                    );
                                                });
                                        }
                                        AexOsAppType::Calculator => {
                                            elevated_frame(p).show(ui, |ui| {
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        ui.label(
                                                            egui::RichText::new(&win.calc_display)
                                                                .family(
                                                                    egui::FontFamily::Monospace,
                                                                )
                                                                .size(22.0)
                                                                .strong()
                                                                .color(p.text_primary),
                                                        );
                                                    },
                                                );
                                                if !win.calc_expr.is_empty() {
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            ui.label(
                                                                egui::RichText::new(&win.calc_expr)
                                                                    .family(
                                                                        egui::FontFamily::Monospace,
                                                                    )
                                                                    .small()
                                                                    .color(p.text_muted),
                                                            );
                                                        },
                                                    );
                                                }
                                            });
                                            ui.add_space(8.0);
                                            let keys = [
                                                ["C", "(", ")", "/"],
                                                ["7", "8", "9", "*"],
                                                ["4", "5", "6", "-"],
                                                ["1", "2", "3", "+"],
                                                ["0", ".", "⌫", "="],
                                            ];
                                            let col_w = ((ui.available_width() - 18.0) / 4.0)
                                                .max(42.0);
                                            for row in keys {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing =
                                                        Vec2::new(6.0, 6.0);
                                                    for k in row {
                                                        let is_eq = k == "=";
                                                        let is_op =
                                                            matches!(k, "/" | "*" | "-" | "+" | "C" | "⌫");
                                                        let btn = egui::Button::new(
                                                            egui::RichText::new(k)
                                                                .family(
                                                                    egui::FontFamily::Monospace,
                                                                )
                                                                .size(15.0)
                                                                .strong()
                                                                .color(if is_eq {
                                                                    crate::theme::contrast_fg(
                                                                        p.accent_primary,
                                                                    )
                                                                } else if is_op {
                                                                    p.accent_secondary
                                                                } else {
                                                                    p.text_primary
                                                                }),
                                                        )
                                                        .fill(if is_eq {
                                                            p.accent_primary
                                                        } else {
                                                            p.bg_elevated
                                                        })
                                                        .rounding(Rounding::same(8.0_f32))
                                                        .min_size(Vec2::new(col_w, 38.0));
                                                        if ui.add(btn).clicked() {
                                                            match k {
                                                                "C" => {
                                                                    win.calc_expr.clear();
                                                                    win.calc_display =
                                                                        "0".to_string();
                                                                }
                                                                "⌫" => {
                                                                    win.calc_expr.pop();
                                                                    win.calc_display =
                                                                        if win.calc_expr.is_empty()
                                                                        {
                                                                            "0".to_string()
                                                                        } else {
                                                                            win.calc_expr.clone()
                                                                        };
                                                                }
                                                                "=" => {
                                                                    match eval_calc_expr(
                                                                        &win.calc_expr,
                                                                    ) {
                                                                        Ok(v) => {
                                                                            let fmt = format_calc_result(v);
                                                                            win.calc_display =
                                                                                fmt.clone();
                                                                            win.calc_expr = fmt;
                                                                        }
                                                                        Err(err) => {
                                                                            win.calc_display =
                                                                                err.to_string();
                                                                        }
                                                                    }
                                                                }
                                                                other => {
                                                                    win.calc_expr.push_str(other);
                                                                    win.calc_display =
                                                                        win.calc_expr.clone();
                                                                }
                                                            }
                                                        }
                                                    }
                                                });
                                                ui.add_space(4.0);
                                            }
                                        }
                                        AexOsAppType::Settings => {
                                            ui.horizontal_wrapped(|ui| {
                                                for (ti, tlbl) in [
                                                    (0usize, "🎨 Escritorio"),
                                                    (1usize, "👥 Perfiles (Cuentas)"),
                                                    (2usize, "🛡 Sistema"),
                                                ] {
                                                    if ui
                                                        .selectable_label(
                                                            win.settings_tab == ti,
                                                            tlbl,
                                                        )
                                                        .clicked()
                                                    {
                                                        win.settings_tab = ti;
                                                    }
                                                }
                                            });
                                            ui.separator();
                                            egui::ScrollArea::vertical()
                                                .id_salt(("set_scroll", win.id))
                                                .max_height((body_h - 48.0).max(90.0))
                                                .show(ui, |ui| {
                                                    match win.settings_tab {
                                                        0 => {
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    "Fondo de escritorio",
                                                                )
                                                                .strong(),
                                                            );
                                                            ui.horizontal_wrapped(|ui| {
                                                                for (id, lbl) in [
                                                                    ("nebula", "Nebula"),
                                                                    ("grid", "Retícula Linux"),
                                                                    ("horizon", "Horizonte"),
                                                                    ("obsidian", "Obsidiana"),
                                                                ] {
                                                                    if ui
                                                                        .selectable_label(
                                                                            active_wp == id,
                                                                            lbl,
                                                                        )
                                                                        .clicked()
                                                                    {
                                                                        set_wallpaper =
                                                                            Some(id.to_string());
                                                                    }
                                                                }
                                                            });
                                                            ui.add_space(8.0);
                                                            let icons_lbl = if profile_snapshot
                                                                .show_desktop_icons
                                                            {
                                                                "☑ Iconos visibles en escritorio"
                                                            } else {
                                                                "☐ Iconos ocultos en escritorio"
                                                            };
                                                            if ui.button(icons_lbl).clicked() {
                                                                toggle_desktop_icons = true;
                                                            }
                                                            ui.add_space(10.0);
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    "Apps fijadas en barra de tareas",
                                                                )
                                                                .strong(),
                                                            );
                                                            ui.horizontal_wrapped(|ui| {
                                                                for meta in NATIVE_APPS {
                                                                    let is_pinned = pinned_apps
                                                                        .iter()
                                                                        .any(|x| x == meta.id);
                                                                    if ui
                                                                        .selectable_label(
                                                                            is_pinned,
                                                                            format!(
                                                                                "{} {}",
                                                                                meta.icon,
                                                                                meta.short_name
                                                                            ),
                                                                        )
                                                                        .clicked()
                                                                    {
                                                                        toggle_pin_id = Some(
                                                                            meta.id.to_string(),
                                                                        );
                                                                    }
                                                                }
                                                            });
                                                            ui.add_space(10.0);
                                                            if primary_button(
                                                                ui,
                                                                p,
                                                                "💾 Guardar entorno en nube",
                                                            )
                                                            .clicked()
                                                            {
                                                                save_prefs_now = true;
                                                            }
                                                        }
                                                        1 => {
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    "¿Qué son los perfiles aquí?",
                                                                )
                                                                .strong()
                                                                .color(p.accent_secondary),
                                                            );
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    "Cada perfil es una cuenta real de Aethravox Studios. Al vincular otra cuenta, no se guarda su contraseña: solo su vínculo y su propio escritorio aislado (archivos, notas y fondo).",
                                                                )
                                                                .small()
                                                                .color(p.text_muted),
                                                            );
                                                            ui.add_space(8.0);
                                                            ui.horizontal_wrapped(|ui| {
                                                                if secondary_button(
                                                                    ui,
                                                                    p,
                                                                    "↻ Actualizar perfiles",
                                                                )
                                                                .clicked()
                                                                {
                                                                    refresh_profiles = true;
                                                                }
                                                                if primary_button(
                                                                    ui,
                                                                    p,
                                                                    "+ Vincular cuenta real",
                                                                )
                                                                .clicked()
                                                                {
                                                                    app.aexos_link_open =
                                                                        !app.aexos_link_open;
                                                                }
                                                            });

                                                            if app.aexos_link_open {
                                                                ui.add_space(6.0);
                                                                elevated_frame(p).show(ui, |ui| {
                                                                    ui.horizontal_wrapped(|ui| {
                                                                        ui.add(
                                                                            egui::TextEdit::singleline(
                                                                                &mut app
                                                                                    .aexos_link_user,
                                                                            )
                                                                            .desired_width(150.0)
                                                                            .hint_text(
                                                                                "Usuario o correo",
                                                                            ),
                                                                        );
                                                                        ui.add(
                                                                            egui::TextEdit::singleline(
                                                                                &mut app
                                                                                    .aexos_link_pass,
                                                                            )
                                                                            .password(true)
                                                                            .desired_width(150.0)
                                                                            .hint_text("Contraseña"),
                                                                        );
                                                                        if primary_button(
                                                                            ui,
                                                                            p,
                                                                            "Vincular",
                                                                        )
                                                                        .clicked()
                                                                            && !app
                                                                                .aexos_link_user
                                                                                .trim()
                                                                                .is_empty()
                                                                        {
                                                                            link_req = Some(
                                                                                AexosLinkRequest {
                                                                                    username: app
                                                                                        .aexos_link_user
                                                                                        .trim()
                                                                                        .to_string(
                                                                                        ),
                                                                                    password: app
                                                                                        .aexos_link_pass
                                                                                        .clone(),
                                                                                },
                                                                            );
                                                                            app.aexos_link_user
                                                                                .clear();
                                                                            app.aexos_link_pass
                                                                                .clear();
                                                                            app.aexos_link_open =
                                                                                false;
                                                                        }
                                                                    });
                                                                });
                                                            }

                                                            if let Some(target_id) =
                                                                app.aexos_switch_target
                                                            {
                                                                ui.add_space(6.0);
                                                                elevated_frame(p).show(ui, |ui| {
                                                                    ui.horizontal_wrapped(|ui| {
                                                                        ui.label("Contraseña:");
                                                                        ui.add(
                                                                            egui::TextEdit::singleline(
                                                                                &mut app
                                                                                    .aexos_switch_pass,
                                                                            )
                                                                            .password(true)
                                                                            .desired_width(150.0)
                                                                            .hint_text("Contraseña…"),
                                                                        );
                                                                        if primary_button(
                                                                            ui,
                                                                            p,
                                                                            "Verificar",
                                                                        )
                                                                        .clicked()
                                                                        {
                                                                            switch_req = Some(
                                                                                AexosSwitchRequest {
                                                                                    user_id:
                                                                                        target_id,
                                                                                    password: Some(
                                                                                        app.aexos_switch_pass
                                                                                            .clone(),
                                                                                    ),
                                                                                },
                                                                            );
                                                                        }
                                                                        if ui
                                                                            .button("Cancelar")
                                                                            .clicked()
                                                                        {
                                                                            app.aexos_switch_target =
                                                                                None;
                                                                            app.aexos_switch_pass
                                                                                .clear();
                                                                        }
                                                                    });
                                                                });
                                                            }

                                                            ui.add_space(8.0);
                                                            for pr in &profiles_snapshot {
                                                                elevated_frame(p).show(ui, |ui| {
                                                                    ui.horizontal_wrapped(|ui| {
                                                                        avatar_badge(
                                                                            ui,
                                                                            &pr.display_name,
                                                                            p.accent_primary,
                                                                            28.0,
                                                                            p,
                                                                        );
                                                                        ui.label(
                                                                            egui::RichText::new(
                                                                                &pr.display_name,
                                                                            )
                                                                            .strong(),
                                                                        );
                                                                        ui.label(
                                                                            egui::RichText::new(
                                                                                format!(
                                                                                    "@{} · {}",
                                                                                    pr.username,
                                                                                    pr.role_display
                                                                                ),
                                                                            )
                                                                            .small()
                                                                            .color(p.text_muted),
                                                                        );
                                                                        if pr.is_primary {
                                                                            badge_pill(
                                                                                ui,
                                                                                "Principal",
                                                                                p.accent_secondary
                                                                                    .gamma_multiply(
                                                                                        0.16,
                                                                                    ),
                                                                                p.accent_secondary,
                                                                            );
                                                                        }
                                                                        if pr.user_id == active_uid
                                                                        {
                                                                            badge_pill(
                                                                                ui,
                                                                                "Activo",
                                                                                p.success
                                                                                    .gamma_multiply(
                                                                                        0.18,
                                                                                    ),
                                                                                p.success,
                                                                            );
                                                                        } else if ui
                                                                            .button("Cambiar")
                                                                            .clicked()
                                                                        {
                                                                            if pr.is_primary {
                                                                                switch_req = Some(
                                                                                    AexosSwitchRequest {
                                                                                        user_id: pr
                                                                                            .user_id,
                                                                                        password:
                                                                                            None,
                                                                                    },
                                                                                );
                                                                            } else {
                                                                                app.aexos_switch_target = Some(pr.user_id);
                                                                                app.aexos_switch_pass.clear();
                                                                            }
                                                                        }
                                                                        if !pr.is_primary
                                                                            && ui
                                                                                .button(
                                                                                    egui::RichText::new("Desvincular")
                                                                                        .color(p.danger),
                                                                                )
                                                                                .clicked()
                                                                        {
                                                                            delete_profile_id =
                                                                                Some(pr.user_id);
                                                                        }
                                                                    });
                                                                });
                                                                ui.add_space(4.0);
                                                            }
                                                        }
                                                        _ => {
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    "aexOS Kernel 2.5 LTS (Hybrid Win/Linux Shell)",
                                                                )
                                                                .strong(),
                                                            );
                                                            ui.add_space(4.0);
                                                            ui.label(format!(
                                                                "Cuenta activa: {} (@{})",
                                                                profile_snapshot.display_name,
                                                                profile_snapshot.username
                                                            ));
                                                            ui.label(format!(
                                                                "Rol real: {} · Admin: {}",
                                                                profile_snapshot.role_display,
                                                                if profile_snapshot.can_admin {
                                                                    "Sí"
                                                                } else {
                                                                    "No"
                                                                }
                                                            ));
                                                            ui.label(format!(
                                                                "Modo de conexión: {}",
                                                                if app.offline_mode
                                                                    || app.token.is_none()
                                                                {
                                                                    "Preview Local (Offline)"
                                                                } else {
                                                                    "Conectado a Aethravox Cloud"
                                                                }
                                                            ));
                                                            ui.add_space(10.0);
                                                            if danger_button(
                                                                ui,
                                                                p,
                                                                "🔒 Bloquear sesión",
                                                            )
                                                            .clicked()
                                                            {
                                                                lock_session = true;
                                                            }
                                                        }
                                                    }
                                                });
                                        }
                                    }
                                });
                        });

                        // Bottom-right resize grip when not maximized
                        if !win.maximized {
                            let grip_rect = Rect::from_min_size(
                                Pos2::new(win_rect.max.x - 16.0, win_rect.max.y - 16.0),
                                Vec2::splat(16.0),
                            );
                            let grip_resp = ui.interact(
                                grip_rect,
                                egui::Id::new(("win_resize", win.id)),
                                egui::Sense::drag(),
                            );
                            if grip_resp.hovered() || grip_resp.dragged() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                            }
                            if grip_resp.dragged() {
                                resize_delta = Some((win.id, grip_resp.drag_delta()));
                            }
                            let gp = ui.painter();
                            let gc = p.text_muted.gamma_multiply(0.75);
                            gp.line_segment(
                                [
                                    Pos2::new(grip_rect.max.x - 11.0, grip_rect.max.y - 3.0),
                                    Pos2::new(grip_rect.max.x - 3.0, grip_rect.max.y - 11.0),
                                ],
                                Stroke::new(1.2_f32, gc),
                            );
                            gp.line_segment(
                                [
                                    Pos2::new(grip_rect.max.x - 6.5, grip_rect.max.y - 3.0),
                                    Pos2::new(grip_rect.max.x - 3.0, grip_rect.max.y - 6.5),
                                ],
                                Stroke::new(1.2_f32, gc),
                            );
                        }
                    });
            });

        if ptr_pressed_inside || focus_win_id == Some(win.id) {
            ui.ctx().move_to_top(area_ret.response.layer_id);
        }
    }

    if let Some(id) = clicked_topmost_win_id {
        if focus_win_id.is_none() {
            focus_win_id = Some(id);
        }
    }

    // 4. Taskbar (Windows 11 + Linux Panel Hybrid)
    let taskbar_rect = Rect::from_min_size(
        Pos2::new(area.min.x, area.max.y - taskbar_h),
        Vec2::new(area.width(), taskbar_h),
    );
    let taskbar_resp = ui.allocate_rect(taskbar_rect, egui::Sense::hover());
    painter.rect_filled(
        taskbar_resp.rect,
        Rounding::ZERO,
        p.bg_base.gamma_multiply(0.95),
    );
    painter.line_segment(
        [
            taskbar_resp.rect.min,
            Pos2::new(taskbar_resp.rect.max.x, taskbar_resp.rect.min.y),
        ],
        Stroke::new(1.0_f32, p.border_strong),
    );

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(taskbar_rect), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
            ui.add_space(10.0);

            let start_btn = egui::Button::new(
                egui::RichText::new("❖ Inicio")
                    .strong()
                    .color(if app.aexos_start_menu {
                        crate::theme::contrast_fg(p.accent_primary)
                    } else {
                        p.text_primary
                    }),
            )
            .fill(if app.aexos_start_menu {
                p.accent_primary
            } else {
                p.bg_elevated
            })
            .stroke(Stroke::new(1.0_f32, p.border_strong))
            .rounding(Rounding::same(8.0_f32))
            .min_size(Vec2::new(76.0, 32.0));
            let s_resp = ui.add(start_btn);
            if s_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if s_resp.clicked() {
                app.aexos_start_menu = !app.aexos_start_menu;
            }

            ui.separator();

            // Pinned quick-launch apps + Open windows
            for pin_id in &pinned_apps {
                if let Some(meta) = NATIVE_APPS.iter().find(|m| m.id == pin_id) {
                    let existing = app
                        .aexos_windows
                        .iter()
                        .find(|w| w.app_type == meta.app_type);
                    let is_open = existing.is_some();
                    let is_focused = existing
                        .is_some_and(|w| !w.minimized && w.z_order == max_z);

                    let resp = if screen_w > 640.0 {
                        svg_button(ui, p, meta.svg_icon, meta.short_name)
                    } else {
                        svg_square_button(ui, p, meta.svg_icon, is_focused, meta.name)
                    };
                    if is_open {
                        let ind_col = if is_focused {
                            p.accent_primary
                        } else {
                            p.accent_secondary
                        };
                        let r = resp.rect;
                        ui.painter().line_segment(
                            [
                                Pos2::new(r.center().x - 8.0, r.max.y - 2.0),
                                Pos2::new(r.center().x + 8.0, r.max.y - 2.0),
                            ],
                            Stroke::new(2.0_f32, ind_col),
                        );
                    }
                    if resp.on_hover_text(meta.name).clicked() {
                        if let Some(w) = app
                            .aexos_windows
                            .iter_mut()
                            .find(|w| w.app_type == meta.app_type)
                        {
                            if w.minimized {
                                w.minimized = false;
                                app.aexos_next_pid += 1;
                                w.z_order = app.aexos_next_pid;
                            } else if w.z_order == max_z {
                                w.minimized = true;
                            } else {
                                app.aexos_next_pid += 1;
                                w.z_order = app.aexos_next_pid;
                            }
                        } else {
                            open_app = Some(meta.app_type);
                        }
                    }
                }
            }

            // Extra open windows that aren't pinned
            for w in &mut app.aexos_windows {
                let meta = app_meta(w.app_type);
                if pinned_apps.iter().any(|pid| pid == meta.id) {
                    continue;
                }
                if svg_button(ui, p, meta.svg_icon, meta.short_name).clicked() {
                    w.minimized = !w.minimized;
                    if !w.minimized {
                        app.aexos_next_pid += 1;
                        w.z_order = app.aexos_next_pid;
                    }
                }
            }

            // System Tray (Right)
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(current_clock_str(&ctx))
                        .small()
                        .family(egui::FontFamily::Monospace)
                        .color(p.text_muted),
                );
                if svg_square_button(
                    ui,
                    p,
                    AppIcon::ShellLock,
                    false,
                    "Bloquear sesión / Cambiar perfil",
                )
                .clicked()
                {
                    lock_session = true;
                }
                if !app.offline_mode
                    && app.token.is_some()
                    && svg_square_button(
                        ui,
                        p,
                        AppIcon::CanvasSave,
                        false,
                        "Sincronizar escritorio en la nube",
                    )
                    .clicked()
                {
                    save_prefs_now = true;
                }
                if screen_w > 540.0
                    && svg_button(
                        ui,
                        p,
                        AppIcon::ShellUser,
                        &format!("@{}", profile_snapshot.username),
                    )
                    .on_hover_text("Abrir ajustes de perfiles")
                    .clicked()
                {
                    open_app = Some(AexOsAppType::Settings);
                }
            });
        });
    });

    // 5. Start Menu Popover (Windows 11 + Linux Launcher)
    if app.aexos_start_menu {
        let menu_w = 340.0_f32.min(work_area.width() - 20.0);
        let menu_h = 370.0_f32.min(work_area.height() - 16.0);
        let menu_pos = Pos2::new(
            area.min.x + 12.0,
            (taskbar_rect.min.y - menu_h - 8.0).max(work_area.min.y + 8.0),
        );

        let search_id = egui::Id::new("aexos_start_search_q");
        let mut search_q = ctx.data(|d| d.get_temp::<String>(search_id).unwrap_or_default());

        egui::Area::new(egui::Id::new("aexos_start_menu_popover"))
            .fixed_pos(menu_pos)
            .order(egui::Order::Foreground)
            .show(&ctx, |ui| {
                elevated_frame(p)
                    .fill(p.bg_surface.gamma_multiply(0.98))
                    .stroke(Stroke::new(1.2_f32, p.border_strong))
                    .rounding(Rounding::same(14.0_f32))
                    .shadow(crate::theme::surface_shadow(p))
                    .show(ui, |ui| {
                        ui.set_width(menu_w);
                        ui.set_max_height(menu_h);

                        ui.horizontal(|ui| {
                            ui.heading("❖ aexOS");
                            badge_pill(
                                ui,
                                "Win/Linux Shell",
                                p.accent_secondary.gamma_multiply(0.16),
                                p.accent_secondary,
                            );
                        });
                        ui.add_space(4.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut search_q)
                                .desired_width(f32::INFINITY)
                                .hint_text("🔍 Buscar aplicación o herramienta..."),
                        );
                        ui.add_space(6.0);

                        let q_low = search_q.trim().to_ascii_lowercase();
                        egui::ScrollArea::vertical()
                            .id_salt("aexos_start_scroll")
                            .max_height((menu_h - 135.0).max(120.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("Sistema aexOS (Sandbox)")
                                        .small()
                                        .strong()
                                        .color(p.text_muted),
                                );
                                for meta in NATIVE_APPS {
                                    if !q_low.is_empty()
                                        && !meta.name.to_ascii_lowercase().contains(&q_low)
                                        && !meta.id.contains(&q_low)
                                    {
                                        continue;
                                    }
                                    ui.horizontal(|ui| {
                                        if svg_button(ui, p, meta.svg_icon, meta.name).clicked() {
                                            open_app = Some(meta.app_type);
                                            app.aexos_start_menu = false;
                                        }
                                        let is_pin = pinned_apps.iter().any(|x| x == meta.id);
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if svg_square_button(
                                                    ui,
                                                    p,
                                                    if is_pin {
                                                        AppIcon::ArisPin
                                                    } else {
                                                        AppIcon::ShellPlus
                                                    },
                                                    is_pin,
                                                    if is_pin {
                                                        "Desfijar de barra"
                                                    } else {
                                                        "Fijar en barra"
                                                    },
                                                )
                                                .clicked()
                                                {
                                                    toggle_pin_id = Some(meta.id.to_string());
                                                }
                                            },
                                        );
                                    });
                                }

                                ui.add_space(8.0);
                                ui.label(
                                    egui::RichText::new("Apps de Aethravox Studios")
                                        .small()
                                        .strong()
                                        .color(p.text_muted),
                                );
                                let studio_apps: &[(AppIcon, &str, Route)] = &[
                                    (AppIcon::ArisSparkle, "Aris IA", Route::Aris),
                                    (AppIcon::ChatBubble, "Mensajería", Route::Chat),
                                    (AppIcon::CanvasBoard, "Neon Canvas", Route::NeonCanvas),
                                    (AppIcon::DocsFile, "Documentos", Route::Docs),
                                    (AppIcon::AexTubeLogo, "aexTube", Route::AexTube),
                                    (AppIcon::PlaygroundCode, "Playground", Route::Playground),
                                ];
                                for (ico, lbl, rt) in studio_apps {
                                    if !q_low.is_empty()
                                        && !lbl.to_ascii_lowercase().contains(&q_low)
                                    {
                                        continue;
                                    }
                                    if svg_button(ui, p, *ico, lbl).clicked() {
                                        nav_target = Some(*rt);
                                        app.aexos_start_menu = false;
                                    }
                                }
                            });

                        ui.separator();
                        ui.horizontal(|ui| {
                            avatar_badge(
                                ui,
                                &profile_snapshot.display_name,
                                p.accent_primary,
                                26.0,
                                p,
                            );
                            ui.label(
                                egui::RichText::new(format!("@{}", profile_snapshot.username))
                                    .strong(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if svg_danger_button(ui, p, AppIcon::ShellLock, "Bloquear")
                                        .clicked()
                                    {
                                        lock_session = true;
                                        app.aexos_start_menu = false;
                                    }
                                },
                            );
                        });
                    });
            });

        ctx.data_mut(|d| d.insert_temp(search_id, search_q));
    }

    // 6. Apply collected actions safely
    if let Some(id) = focus_win_id {
        app.aexos_next_pid += 1;
        let new_z = app.aexos_next_pid;
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            w.z_order = new_z;
            w.minimized = false;
        }
    }
    if let Some((id, delta)) = drag_delta {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            if w.maximized {
                w.maximized = false;
                if let Some(prev) = w.prev_rect {
                    w.rect = prev;
                }
            }
            w.rect = clamp_rect_to_area(w.rect.translate(delta), work_area, Vec2::new(260.0, 200.0));
        }
    }
    if let Some((id, delta)) = resize_delta {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            let new_size = Vec2::new(
                (w.rect.width() + delta.x).max(280.0),
                (w.rect.height() + delta.y).max(200.0),
            );
            w.rect = clamp_rect_to_area(
                Rect::from_min_size(w.rect.min, new_size),
                work_area,
                Vec2::new(280.0, 200.0),
            );
        }
    }
    if let Some(id) = toggle_max_id {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            if !w.maximized {
                w.prev_rect = Some(w.rect);
                w.maximized = true;
            } else {
                w.maximized = false;
                if let Some(prev) = w.prev_rect {
                    w.rect = clamp_rect_to_area(prev, work_area, Vec2::new(260.0, 200.0));
                }
            }
        }
    }
    if let Some((id, side)) = snap_win {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            if !w.maximized {
                w.prev_rect = Some(w.rect);
            }
            w.maximized = false;
            let half_w = (work_area.width() * 0.5).max(260.0);
            w.rect = match side {
                SnapSide::Left => {
                    Rect::from_min_size(work_area.min, Vec2::new(half_w, work_area.height()))
                }
                SnapSide::Right => Rect::from_min_size(
                    Pos2::new(work_area.min.x + half_w, work_area.min.y),
                    Vec2::new((work_area.width() - half_w).max(260.0), work_area.height()),
                ),
            };
        }
    }
    if let Some(id) = minimize_win_id {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            w.minimized = true;
        }
    }
    if let Some(id) = crash_win_id {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            w.crashed = true;
        }
    }
    if let Some(id) = restart_win_id {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            w.crashed = false;
            w.terminal_lines
                .push("Proceso reiniciado limpiamente por el kernel aexOS.".to_string());
        }
    }
    if let Some(id) = close_win_id {
        app.aexos_windows.retain(|w| w.id != id);
    }

    // Track whether profile prefs should be synced to cloud
    let mut should_sync_prefs = save_prefs_now;

    if let Some((wid, cmd)) = term_command {
        let mut files = parse_vfs_files(&profile_snapshot.files_json);
        let mut files_changed = false;
        let wins_count = app.aexos_windows.len();
        let ps_lines: Vec<String> = app
            .aexos_windows
            .iter()
            .map(|w| {
                format!(
                    "  PID {:<3} {:<10} {}",
                    w.id,
                    if w.crashed { "CRASHED" } else { "RUNNING" },
                    w.title
                )
            })
            .collect();

        let clean = cmd.trim();
        let mut parts = clean.splitn(2, char::is_whitespace);
        let verb = parts.next().unwrap_or("");
        let arg = parts.next().unwrap_or("").trim();

        let mut out_lines: Vec<String> = Vec::new();
        let mut set_crashed = false;
        let mut should_clear = false;
        let mut close_self = false;

        match verb {
            "" => {}
            "help" => {
                out_lines.push("Comandos: help, neofetch, whoami, id, uname, ls, cat <f>, touch <f>, rm <f>, echo <txt> > <f>, open <app>, ps, kill <pid>, date, clear, lock, crash, exit".to_string());
            }
            "whoami" => out_lines.push(format!("@{}", profile_snapshot.username)),
            "id" => out_lines.push(format!(
                "uid={}({}) rol={} admin={} ring=3(sandbox)",
                profile_snapshot.user_id,
                profile_snapshot.username,
                profile_snapshot.role_display,
                profile_snapshot.can_admin
            )),
            "uname" => out_lines.push(
                "aexOS 2.5.0-aethra-sandbox x86_64/arm64 GNU/Linux (Hybrid Win/Linux Shell)"
                    .to_string(),
            ),
            "date" => out_lines.push(current_clock_str(&ctx)),
            "ls" => {
                if files.is_empty() {
                    out_lines.push("(carpeta vacía)".to_string());
                } else {
                    out_lines.push(
                        files
                            .iter()
                            .map(|f| f.name.as_str())
                            .collect::<Vec<_>>()
                            .join("   "),
                    );
                }
            }
            "cat" => {
                if arg.is_empty() {
                    out_lines.push("Uso: cat <archivo>".to_string());
                } else if let Some(f) = files.iter().find(|f| f.name == arg) {
                    if f.content.is_empty() {
                        out_lines.push("(archivo vacío)".to_string());
                    } else {
                        for l in f.content.lines() {
                            out_lines.push(l.to_string());
                        }
                    }
                } else {
                    out_lines.push(format!("cat: {arg}: No existe el archivo"));
                }
            }
            "touch" => {
                if arg.is_empty() {
                    out_lines.push("Uso: touch <nombre_archivo>".to_string());
                } else if files.iter().any(|f| f.name == arg) {
                    out_lines.push(format!("touch: {arg} ya existe"));
                } else {
                    files.push(AexosVfsFile {
                        name: arg.to_string(),
                        content: String::new(),
                        created: "Terminal".to_string(),
                    });
                    files_changed = true;
                    out_lines.push(format!("Archivo creado: {arg}"));
                }
            }
            "rm" => {
                if arg.is_empty() {
                    out_lines.push("Uso: rm <archivo>".to_string());
                } else if let Some(pos) = files.iter().position(|f| f.name == arg) {
                    files.remove(pos);
                    files_changed = true;
                    out_lines.push(format!("Eliminado: {arg}"));
                } else {
                    out_lines.push(format!("rm: {arg}: No encontrado"));
                }
            }
            "echo" => {
                if let Some((txt, fname)) = arg.split_once('>') {
                    let fname = fname.trim();
                    let txt = txt.trim().trim_matches('"');
                    if fname.is_empty() {
                        out_lines.push("Uso: echo \"texto\" > archivo.txt".to_string());
                    } else {
                        if let Some(existing) = files.iter_mut().find(|f| f.name == fname) {
                            existing.content = txt.to_string();
                        } else {
                            files.push(AexosVfsFile {
                                name: fname.to_string(),
                                content: txt.to_string(),
                                created: "Terminal".to_string(),
                            });
                        }
                        files_changed = true;
                        out_lines.push(format!("Escrito en {fname}"));
                    }
                } else {
                    out_lines.push(arg.to_string());
                }
            }
            "ps" => {
                out_lines.push(format!(
                    "PID 1   RUNNING    aexos-kernel ({wins_count} procesos)"
                ));
                out_lines.extend(ps_lines);
            }
            "kill" => {
                if let Ok(target_pid) = arg.parse::<usize>() {
                    if target_pid == wid {
                        close_self = true;
                    } else if app.aexos_windows.iter().any(|w| w.id == target_pid) {
                        app.aexos_windows.retain(|w| w.id != target_pid);
                        out_lines.push(format!("Señal SIGKILL enviada a PID {target_pid}"));
                    } else {
                        out_lines.push(format!("kill: PID {target_pid} no encontrado"));
                    }
                } else {
                    out_lines.push("Uso: kill <pid>".to_string());
                }
            }
            "open" => {
                let mapped = match arg {
                    "files" | "explorer" | "archivos" => Some(AexOsAppType::Explorer),
                    "terminal" | "term" => Some(AexOsAppType::Terminal),
                    "notes" | "notepad" | "notas" => Some(AexOsAppType::Notepad),
                    "tasks" | "htop" | "procesos" => Some(AexOsAppType::TaskManager),
                    "calc" | "calculadora" => Some(AexOsAppType::Calculator),
                    "settings" | "ajustes" => Some(AexOsAppType::Settings),
                    _ => app_from_id(arg),
                };
                if let Some(target_app) = mapped {
                    open_app = Some(target_app);
                    out_lines.push(format!("Iniciando {}...", app_meta(target_app).name));
                } else {
                    out_lines.push("Uso: open <files|terminal|notes|tasks|calc|settings>".to_string());
                }
            }
            "neofetch" => {
                out_lines.push(format!("  ___   ___  __  __  @{}@aexos", profile_snapshot.username));
                out_lines.push(" / _ \\ / _ \\ \\ \\/ /  OS: aexOS 2.5 LTS (Win/Linux Hybrid)".to_string());
                out_lines.push("| (_| |  __/  >  <   Kernel: Aethra Ring-3 Sandbox".to_string());
                out_lines.push(format!(" \\__,_|\\___| /_/\\_\\  Wallpaper: {active_wp}"));
                out_lines.push(format!(
                    "                     Rol: {} | Procesos: {wins_count}",
                    profile_snapshot.role_display
                ));
            }
            "clear" => should_clear = true,
            "crash" => {
                set_crashed = true;
                out_lines.push("SIGSEGV simulado en espacio de usuario (Ring-3).".to_string());
            }
            "lock" => lock_session = true,
            "exit" => close_self = true,
            _ => out_lines.push(format!("aexsh: {verb}: orden no encontrada. Escribe 'help'.")),
        }

        if files_changed {
            if let Some(idx) = active_idx_opt {
                app.aexos_profiles[idx].files_json =
                    serde_json::to_string(&files).unwrap_or_else(|_| "[]".into());
                should_sync_prefs = true;
            }
        }

        if close_self {
            app.aexos_windows.retain(|w| w.id != wid);
        } else if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == wid) {
            if should_clear {
                w.terminal_lines.clear();
            } else {
                w.terminal_lines
                    .push(format!("{}@aexos:~$ {clean}", profile_snapshot.username));
                w.terminal_lines.extend(out_lines);
                if set_crashed {
                    w.crashed = true;
                }
            }
        }
    }

    if let Some((name, content)) = vfs_add_file {
        if let Some(idx) = active_idx_opt {
            let mut files = parse_vfs_files(&app.aexos_profiles[idx].files_json);
            if !files.iter().any(|f| f.name == name) {
                files.push(AexosVfsFile {
                    name,
                    content,
                    created: "Ahora".to_string(),
                });
                app.aexos_profiles[idx].files_json =
                    serde_json::to_string(&files).unwrap_or_else(|_| "[]".into());
                should_sync_prefs = true;
            }
        }
    }
    if let Some(del_i) = vfs_delete_idx {
        if let Some(idx) = active_idx_opt {
            let mut files = parse_vfs_files(&app.aexos_profiles[idx].files_json);
            if del_i < files.len() {
                files.remove(del_i);
                app.aexos_profiles[idx].files_json =
                    serde_json::to_string(&files).unwrap_or_else(|_| "[]".into());
                should_sync_prefs = true;
            }
        }
    }
    if let Some((fname, new_content)) = vfs_update_file {
        if let Some(idx) = active_idx_opt {
            let mut files = parse_vfs_files(&app.aexos_profiles[idx].files_json);
            if let Some(f) = files.iter_mut().find(|f| f.name == fname) {
                f.content = new_content;
            } else {
                files.push(AexosVfsFile {
                    name: fname,
                    content: new_content,
                    created: "Ahora".to_string(),
                });
            }
            app.aexos_profiles[idx].files_json =
                serde_json::to_string(&files).unwrap_or_else(|_| "[]".into());
            should_sync_prefs = true;
        }
    }
    if let Some(new_notes) = save_profile_notes {
        if let Some(idx) = active_idx_opt {
            app.aexos_profiles[idx].notes_text = new_notes;
            should_sync_prefs = true;
        }
    }
    if let Some(new_wp) = set_wallpaper {
        app.aexos_wallpaper = new_wp.clone();
        if let Some(idx) = active_idx_opt {
            app.aexos_profiles[idx].wallpaper = new_wp;
            should_sync_prefs = true;
        }
    }
    if toggle_desktop_icons {
        if let Some(idx) = active_idx_opt {
            app.aexos_profiles[idx].show_desktop_icons =
                !app.aexos_profiles[idx].show_desktop_icons;
            should_sync_prefs = true;
        }
    }
    if let Some(pin_id) = toggle_pin_id {
        if let Some(idx) = active_idx_opt {
            let mut pins = parse_pinned_apps(&app.aexos_profiles[idx].pinned_apps_json);
            if let Some(pos) = pins.iter().position(|x| x == &pin_id) {
                pins.remove(pos);
            } else {
                pins.push(pin_id);
            }
            app.aexos_profiles[idx].pinned_apps_json =
                serde_json::to_string(&pins).unwrap_or_else(|_| "[]".into());
            should_sync_prefs = true;
        }
    }

    if let Some((fname, content)) = open_notepad_file {
        spawn_window(
            app,
            AexOsAppType::Notepad,
            work_area,
            &profile_snapshot.username,
            &profile_snapshot.notes_text,
            Some((fname, content)),
        );
    } else if let Some(app_type) = open_app {
        spawn_window(
            app,
            app_type,
            work_area,
            &profile_snapshot.username,
            &profile_snapshot.notes_text,
            None,
        );
    }

    // Backend API actions
    if should_sync_prefs {
        if let Some(idx) = active_idx_opt {
            let cur = app.aexos_profiles[idx].clone();
            if !app.offline_mode && app.token.is_some() && cur.user_id > 0 {
                spawn_aexos_save_prefs(
                    &app.rt,
                    app.tx.clone(),
                    ctx.clone(),
                    app.server_url.clone(),
                    app.token.clone(),
                    AexosSavePrefsRequest {
                        profile_user_id: cur.user_id,
                        wallpaper: cur.wallpaper,
                        show_desktop_icons: cur.show_desktop_icons,
                        pinned_apps_json: cur.pinned_apps_json,
                        files_json: cur.files_json,
                        notes_text: cur.notes_text,
                    },
                );
            } else if save_prefs_now {
                app.status_banner = Some("Entorno guardado en sesión local.".into());
            }
        }
    }
    if refresh_profiles && !app.offline_mode && app.token.is_some() {
        spawn_aexos_profiles(
            &app.rt,
            app.tx.clone(),
            ctx.clone(),
            app.server_url.clone(),
            app.token.clone(),
        );
    }
    if let Some(req) = link_req {
        if !app.offline_mode && app.token.is_some() {
            spawn_aexos_link(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                req,
            );
        } else {
            app.aexos_error =
                Some("Vincular cuentas reales requiere conexión al servidor.".to_string());
        }
    }
    if let Some(req) = switch_req {
        if !app.offline_mode && app.token.is_some() {
            spawn_aexos_switch(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                req,
            );
        } else {
            app.aexos_active_user_id = req.user_id;
            app.aexos_windows.clear();
        }
    }
    if let Some(del_id) = delete_profile_id {
        if !app.offline_mode && app.token.is_some() {
            spawn_aexos_delete(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                del_id,
            );
        }
    }

    if lock_session {
        app.aexos_unlocked = false;
        app.aexos_start_menu = false;
        app.aexos_switch_pass.clear();
        app.aexos_link_pass.clear();
        app.aexos_error = None;
    }
    if let Some(target) = nav_target {
        app.navigate_to(&ctx, target);
    }
}

fn show_lock_screen(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    p: &Palette,
    w: f32,
    h: f32,
) {
    let resp = ui.allocate_space(Vec2::new(w, h));
    let area = resp.1;
    let painter = ui.painter_at(area);

    // Selected target profile for login
    let selected_uid = app
        .aexos_switch_target
        .filter(|id| app.aexos_profiles.iter().any(|pr| pr.user_id == *id))
        .or_else(|| {
            app.aexos_profiles
                .iter()
                .find(|pr| pr.user_id == app.aexos_active_user_id)
                .map(|pr| pr.user_id)
        })
        .or_else(|| app.aexos_profiles.first().map(|pr| pr.user_id))
        .unwrap_or(0);

    let selected_profile = app
        .aexos_profiles
        .iter()
        .find(|pr| pr.user_id == selected_uid)
        .cloned();

    let lock_wp = selected_profile
        .as_ref()
        .map(|pr| pr.wallpaper.as_str())
        .unwrap_or("nebula");
    paint_wallpaper(&painter, area, lock_wp, p);
    // Subtle dark scrim for lock screen legibility
    painter.rect_filled(
        area,
        Rounding::ZERO,
        Color32::from_black_alpha(if p.is_dark { 115 } else { 40 }),
    );

    let mut refresh = false;
    let mut unlock_direct: Option<i64> = None;
    let mut switch_req: Option<AexosSwitchRequest> = None;
    let mut link_req: Option<AexosLinkRequest> = None;

    // Top status bar
    let top_rect = Rect::from_min_size(area.min, Vec2::new(area.width(), 38.0));
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(top_rect), |ui| {
        ui.horizontal_centered(|ui| {
            ui.add_space(14.0);
            ui.label(
                egui::RichText::new("❖ aexOS Kernel 2.5 LTS · GDM/Win11 Security")
                    .small()
                    .color(p.text_secondary),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(14.0);
                ui.label(
                    egui::RichText::new(current_clock_str(ctx))
                        .small()
                        .family(egui::FontFamily::Monospace)
                        .color(p.text_secondary),
                );
                if !app.offline_mode
                    && app.token.is_some()
                    && ui.small_button("↻ Perfiles").clicked()
                {
                    refresh = true;
                }
            });
        });
    });

    let card_w = (area.width() - 32.0).clamp(280.0, 460.0);
    let card_h = (area.height() - 72.0).clamp(300.0, 480.0);
    let card_rect = Rect::from_center_size(area.center() + Vec2::new(0.0, 10.0), Vec2::new(card_w, card_h));

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(card_rect), |ui| {
        card_frame(p)
            .fill(p.bg_surface.gamma_multiply(0.96))
            .stroke(Stroke::new(1.2_f32, p.border_strong))
            .rounding(Rounding::same(16.0_f32))
            .shadow(crate::theme::surface_shadow(p))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("aexos_lock_scroll")
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(4.0);
                            ui.heading(
                                egui::RichText::new("❖ aexOS")
                                    .size(24.0)
                                    .strong()
                                    .color(p.accent_primary),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Perfiles vinculados a cuentas reales de Aethravox Studios",
                                )
                                .small()
                                .color(p.text_muted),
                            );
                            ui.add_space(12.0);
                        });

                        // Profile selector
                        if !app.aexos_profiles.is_empty() {
                            ui.label(
                                egui::RichText::new("Selecciona un perfil:")
                                    .small()
                                    .strong()
                                    .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                            let profiles_clone = app.aexos_profiles.clone();
                            for pr in profiles_clone {
                                let is_sel = pr.user_id == selected_uid;
                                elevated_frame(p)
                                    .fill(if is_sel {
                                        p.accent_primary.gamma_multiply(0.14)
                                    } else {
                                        p.bg_elevated
                                    })
                                    .stroke(Stroke::new(
                                        if is_sel { 1.4_f32 } else { 1.0_f32 },
                                        if is_sel {
                                            p.accent_primary
                                        } else {
                                            p.border_subtle
                                        },
                                    ))
                                    .show(ui, |ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            avatar_badge(
                                                ui,
                                                &pr.display_name,
                                                p.accent_primary,
                                                30.0,
                                                p,
                                            );
                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(&pr.display_name)
                                                            .strong(),
                                                    );
                                                    badge_pill(
                                                        ui,
                                                        if pr.is_primary {
                                                            "Principal"
                                                        } else {
                                                            "Vinculada"
                                                        },
                                                        p.accent_secondary.gamma_multiply(0.16),
                                                        p.accent_secondary,
                                                    );
                                                });
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "@{} · {}",
                                                        pr.username, pr.role_display
                                                    ))
                                                    .small()
                                                    .color(p.text_muted),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .selectable_label(
                                                            is_sel,
                                                            if is_sel {
                                                                "Seleccionado"
                                                            } else {
                                                                "Elegir"
                                                            },
                                                        )
                                                        .clicked()
                                                    {
                                                        app.aexos_switch_target = Some(pr.user_id);
                                                        app.aexos_switch_pass.clear();
                                                        app.aexos_error = None;
                                                    }
                                                },
                                            );
                                        });
                                    });
                                ui.add_space(5.0);
                            }
                        }

                        ui.add_space(6.0);

                        if let Some(err) = &app.aexos_error {
                            ui.label(egui::RichText::new(err).small().color(p.danger));
                            ui.add_space(6.0);
                        }

                        if let Some(sel) = &selected_profile {
                            let is_online = !app.offline_mode && app.token.is_some();
                            ui.vertical_centered(|ui| {
                                if !is_online {
                                    ui.label(
                                        egui::RichText::new(
                                            "Modo Preview Local — sin servidor conectado.",
                                        )
                                        .small()
                                        .color(p.text_muted),
                                    );
                                    ui.add_space(8.0);
                                    if svg_primary_button(
                                        ui,
                                        p,
                                        AppIcon::ShellLock,
                                        &format!("Iniciar como @{}", sel.username),
                                    )
                                    .clicked()
                                    {
                                        unlock_direct = Some(sel.user_id);
                                    }
                                } else if sel.is_primary {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Cuenta principal autenticada (@{}).",
                                            sel.username
                                        ))
                                        .small()
                                        .color(p.success),
                                    );
                                    ui.add_space(8.0);
                                    if svg_primary_button(
                                        ui,
                                        p,
                                        AppIcon::ShellLock,
                                        &format!("Entrar como @{}", sel.username),
                                    )
                                    .clicked()
                                    {
                                        switch_req = Some(AexosSwitchRequest {
                                            user_id: sel.user_id,
                                            password: None,
                                        });
                                    }
                                } else {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Verifica la contraseña real de @{}",
                                            sel.username
                                        ))
                                        .small()
                                        .color(p.text_secondary),
                                    );
                                    ui.add_space(6.0);
                                    let pw_resp = ui.add(
                                        egui::TextEdit::singleline(&mut app.aexos_switch_pass)
                                            .password(true)
                                            .desired_width(260.0)
                                            .hint_text("Contraseña de Aethravox Studios"),
                                    );
                                    let entered = pw_resp.lost_focus()
                                        && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                    ui.add_space(8.0);
                                    if svg_primary_button(
                                        ui,
                                        p,
                                        AppIcon::ShellLock,
                                        "Verificar y Entrar",
                                    )
                                    .clicked()
                                        || entered
                                    {
                                        switch_req = Some(AexosSwitchRequest {
                                            user_id: sel.user_id,
                                            password: Some(app.aexos_switch_pass.clone()),
                                        });
                                    }
                                }
                            });
                        }

                        ui.add_space(10.0);
                        ui.separator();
                        ui.vertical_centered(|ui| {
                            if secondary_button(
                                ui,
                                p,
                                if app.aexos_link_open {
                                    "Cerrar formulario de vinculación"
                                } else {
                                    "+ Vincular otra cuenta real"
                                },
                            )
                            .clicked()
                            {
                                app.aexos_link_open = !app.aexos_link_open;
                            }
                        });

                        if app.aexos_link_open {
                            ui.add_space(8.0);
                            elevated_frame(p).show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(
                                        "Solo se guarda la referencia del usuario (jamás su contraseña).",
                                    )
                                    .small()
                                    .color(p.text_muted),
                                );
                                ui.add_space(4.0);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.aexos_link_user)
                                        .desired_width(f32::INFINITY)
                                        .hint_text("Usuario o correo de Aethravox"),
                                );
                                ui.add_space(4.0);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.aexos_link_pass)
                                        .password(true)
                                        .desired_width(f32::INFINITY)
                                        .hint_text("Contraseña de esa cuenta"),
                                );
                                ui.add_space(6.0);
                                if primary_button(ui, p, "Verificar y Vincular").clicked()
                                    && !app.aexos_link_user.trim().is_empty()
                                {
                                    link_req = Some(AexosLinkRequest {
                                        username: app.aexos_link_user.trim().to_string(),
                                        password: app.aexos_link_pass.clone(),
                                    });
                                    app.aexos_link_user.clear();
                                    app.aexos_link_pass.clear();
                                    app.aexos_link_open = false;
                                }
                            });
                        }
                    });
            });
    });

    if refresh && !app.offline_mode && app.token.is_some() {
        spawn_aexos_profiles(
            &app.rt,
            app.tx.clone(),
            ctx.clone(),
            app.server_url.clone(),
            app.token.clone(),
        );
    }
    if let Some(uid) = unlock_direct {
        app.aexos_active_user_id = uid;
        app.aexos_unlocked = true;
        app.aexos_start_menu = false;
        app.aexos_error = None;
        app.aexos_windows.clear();
        if let Some(pr) = app.aexos_profiles.iter().find(|p| p.user_id == uid) {
            app.aexos_wallpaper = pr.wallpaper.clone();
        }
    }
    if let Some(req) = switch_req {
        if !app.offline_mode && app.token.is_some() {
            spawn_aexos_switch(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                req,
            );
        }
    }
    if let Some(req) = link_req {
        if !app.offline_mode && app.token.is_some() {
            spawn_aexos_link(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                req,
            );
        } else {
            app.aexos_error =
                Some("Vincular cuentas reales requiere conexión al servidor.".to_string());
        }
    }
}

// ===================== Pure-Rust Safe Calculator Evaluator =====================

fn format_calc_result(v: f64) -> String {
    if !v.is_finite() {
        return "Error".to_string();
    }
    let rounded = (v * 100_000_000.0).round() / 100_000_000.0;
    if (rounded.fract()).abs() < 1e-9 {
        format!("{}", rounded as i64)
    } else {
        let s = format!("{rounded:.8}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn eval_calc_expr(expr: &str) -> Result<f64, &'static str> {
    let bytes = expr.as_bytes();
    let mut pos = 0usize;
    let val = parse_expr(bytes, &mut pos)?;
    skip_ws(bytes, &mut pos);
    if pos < bytes.len() {
        return Err("Sintaxis inválida");
    }
    if !val.is_finite() {
        return Err("Error matemático");
    }
    Ok(val)
}

fn skip_ws(b: &[u8], pos: &mut usize) {
    while *pos < b.len() && b[*pos].is_ascii_whitespace() {
        *pos += 1;
    }
}

fn parse_expr(b: &[u8], pos: &mut usize) -> Result<f64, &'static str> {
    let mut left = parse_term(b, pos)?;
    loop {
        skip_ws(b, pos);
        if *pos >= b.len() {
            break;
        }
        match b[*pos] {
            b'+' => {
                *pos += 1;
                left += parse_term(b, pos)?;
            }
            b'-' => {
                *pos += 1;
                left -= parse_term(b, pos)?;
            }
            _ => break,
        }
    }
    Ok(left)
}

fn parse_term(b: &[u8], pos: &mut usize) -> Result<f64, &'static str> {
    let mut left = parse_factor(b, pos)?;
    loop {
        skip_ws(b, pos);
        if *pos >= b.len() {
            break;
        }
        match b[*pos] {
            b'*' => {
                *pos += 1;
                left *= parse_factor(b, pos)?;
            }
            b'/' => {
                *pos += 1;
                let rhs = parse_factor(b, pos)?;
                if rhs.abs() < 1e-12 {
                    return Err("División por cero");
                }
                left /= rhs;
            }
            b'%' => {
                *pos += 1;
                let rhs = parse_factor(b, pos)?;
                if rhs.abs() < 1e-12 {
                    return Err("Módulo por cero");
                }
                left %= rhs;
            }
            _ => break,
        }
    }
    Ok(left)
}

fn parse_factor(b: &[u8], pos: &mut usize) -> Result<f64, &'static str> {
    skip_ws(b, pos);
    if *pos >= b.len() {
        return Err("Expresión incompleta");
    }
    match b[*pos] {
        b'+' => {
            *pos += 1;
            parse_factor(b, pos)
        }
        b'-' => {
            *pos += 1;
            Ok(-parse_factor(b, pos)?)
        }
        b'(' => {
            *pos += 1;
            let val = parse_expr(b, pos)?;
            skip_ws(b, pos);
            if *pos >= b.len() || b[*pos] != b')' {
                return Err("Falta ')'");
            }
            *pos += 1;
            Ok(val)
        }
        c if c.is_ascii_digit() || c == b'.' => {
            let start = *pos;
            let mut seen_dot = false;
            while *pos < b.len() {
                let ch = b[*pos];
                if ch.is_ascii_digit() {
                    *pos += 1;
                } else if ch == b'.' && !seen_dot {
                    seen_dot = true;
                    *pos += 1;
                } else {
                    break;
                }
            }
            let slice = std::str::from_utf8(&b[start..*pos]).map_err(|_| "Número inválido")?;
            slice.parse::<f64>().map_err(|_| "Número inválido")
        }
        _ => Err("Carácter inválido"),
    }
}
