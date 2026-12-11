use crate::app::AethravoxApp;
use crate::theme::{
    card_frame, danger_button, elevated_frame, primary_button, secondary_button,
    Palette,
};
use egui::{Color32, Pos2, Rect, Rounding, Stroke, Vec2};

#[derive(Clone, Debug)]
pub struct AexOsWindow {
    pub id: usize,
    pub title: String,
    pub icon: String,
    pub rect: Rect,
    pub minimized: bool,
    pub maximized: bool,
    pub app_type: AexOsAppType,
    pub z_order: usize,
    pub crashed: bool,
    pub terminal_input: String,
    pub terminal_lines: Vec<String>,
    pub notepad_text: String,
    pub explorer_path: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AexOsAppType {
    Terminal,
    TaskManager,
    Explorer,
    Notepad,
}

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let avail = ui.available_size();
    let screen_w = avail.x.max(300.0);
    let screen_h = avail.y.max(250.0);

    // 1. Lock Screen / Kernel Login if not unlocked
    if !app.aexos_unlocked {
        show_lock_screen(app, ui, p, screen_w, screen_h);
        return;
    }

    // 2. Desktop Environment (Wallpaper + Icons + Taskbar + Windows)
    let wallpaper_color = match app.aexos_wallpaper.as_str() {
        "obsidian" => Color32::from_rgb(10, 8, 18),
        "aurora" => Color32::from_rgb(8, 20, 26),
        _ => Color32::from_rgb(13, 10, 26), // nebula
    };

    let desktop_resp = ui.allocate_space(Vec2::new(screen_w, screen_h));
    let area = desktop_resp.1;
    let painter = ui.painter_at(area);

    // Initialize aexOS session state if needed
    if app.aexos_windows.is_empty() {
        // Spawn default welcome window
        app.aexos_next_pid += 1;
        app.aexos_windows.push(AexOsWindow {
            id: app.aexos_next_pid,
            title: "Terminal aexOS".to_string(),
            icon: "💻".to_string(),
            rect: Rect::from_min_size(area.min + Vec2::new(60.0, 60.0), Vec2::new(480.0, 320.0)),
            minimized: false,
            maximized: false,
            app_type: AexOsAppType::Terminal,
            z_order: 1,
            crashed: false,
            terminal_input: String::new(),
            terminal_lines: vec![
                "aexOS v2.4 Kernel [x86_64-aethra-sandbox]".to_string(),
                "Escribe 'help' para ver los comandos disponibles.".to_string(),
            ],
            notepad_text: String::new(),
            explorer_path: "/root/documentos".to_string(),
        });
    }

    // Paint Wallpaper Background
    painter.rect_filled(area, Rounding::ZERO, wallpaper_color);
    // Draw subtle grid or branding watermark
    painter.text(
        Pos2::new(area.max.x - 180.0, area.max.y - 45.0),
        egui::Align2::LEFT_TOP,
        "aexOS Kernel v2.4",
        egui::FontId::proportional(13.0),
        p.text_muted.gamma_multiply(0.35),
    );

    let mut open_app: Option<AexOsAppType> = None;
    let mut close_win_id: Option<usize> = None;
    let mut focus_win_id: Option<usize> = None;
    let mut minimize_win_id: Option<usize> = None;
    let mut toggle_max_id: Option<usize> = None;
    let mut crash_win_id: Option<usize> = None;
    let mut term_command: Option<(usize, String)> = None;

    // Desktop icons (top left grid)
    ui.allocate_new_ui(
        egui::UiBuilder::new().max_rect(Rect::from_min_size(
            area.min + Vec2::new(20.0, 20.0),
            Vec2::new((area.width() - 40.0).max(120.0), 100.0),
        )),
        |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(14.0, 14.0);
                let shortcuts = &[
                    ("💻", "Terminal", AexOsAppType::Terminal),
                    ("📊", "Task Manager", AexOsAppType::TaskManager),
                    ("📁", "Explorador", AexOsAppType::Explorer),
                    ("📝", "Bloc de Notas", AexOsAppType::Notepad),
                ];
                for (ico, label, app_type) in shortcuts {
                    let btn = egui::Button::new(
                        egui::RichText::new(format!("{ico}\n{label}"))
                            .size(12.0)
                            .color(p.text_primary),
                    )
                    .fill(p.bg_surface.gamma_multiply(0.7))
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .rounding(Rounding::same(10.0))
                    .min_size(Vec2::new(80.0, 68.0));
                    if ui.add(btn).clicked() {
                        open_app = Some(*app_type);
                    }
                }
            });
        },
    );

    // Render Windows (Sandboxed Processes)
    let max_z = app.aexos_windows.iter().map(|w| w.z_order).max().unwrap_or(1);

    // Sort windows by z_order so lower z are drawn first, highest z on top
    let mut sorted_wins = app.aexos_windows.clone();
    sorted_wins.sort_by_key(|w| w.z_order);

    for win in &mut sorted_wins {
        if win.minimized {
            continue;
        }

        let win_rect = if win.maximized {
            Rect::from_min_size(area.min, Vec2::new(area.width(), (area.height() - 48.0).max(120.0)))
        } else {
            win.rect
        };

        let is_active = win.z_order == max_z;
        let border_col = if is_active {
            p.accent_primary
        } else {
            p.border_subtle
        };

        // We use an egui Area / Frame to simulate sandboxed process window
        egui::Area::new(egui::Id::new(format!("area_win_{}", win.id)))
            .fixed_pos(win_rect.min)
            .show(ui.ctx(), |ui| {
                egui::Frame::none()
                    .fill(p.bg_surface)
                    .stroke(Stroke::new(1.5_f32, border_col))
                    .rounding(Rounding::same(12.0))
                    .inner_margin(egui::Margin::same(0.0))
                    .show(ui, |ui| {
                        ui.set_min_size(win_rect.size());
                        ui.set_max_size(win_rect.size());

                        // Window Titlebar
                        let title_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(win_rect.width(), 34.0));
                        let title_resp = ui.allocate_rect(title_rect, egui::Sense::click());
                        ui.painter().rect_filled(
                            title_rect,
                            Rounding { nw: 12.0, ne: 12.0, sw: 0.0, se: 0.0 },
                            p.bg_base,
                        );
                        ui.painter().text(
                            title_rect.min + Vec2::new(12.0, 8.0),
                            egui::Align2::LEFT_TOP,
                            format!("{}  {}", win.icon, win.title),
                            egui::FontId::proportional(13.0),
                            p.text_primary,
                        );

                        // Window control buttons (Minimize, Maximize, Crash test, Close)
                        let btn_w = 26.0;
                        let mut x_off = title_rect.max.x - 10.0;
                        let y_pos = title_rect.min.y + 4.0;

                        // Close button (Red)
                        let close_rect = Rect::from_min_size(Pos2::new(x_off - btn_w, y_pos), Vec2::new(btn_w, 24.0));
                        if ui.allocate_rect(close_rect, egui::Sense::click()).clicked() {
                            close_win_id = Some(win.id);
                        }
                        ui.painter().text(close_rect.center(), egui::Align2::CENTER_CENTER, "✕", egui::FontId::proportional(11.0), p.danger);
                        x_off -= btn_w + 4.0;

                        // Maximize button
                        let max_rect = Rect::from_min_size(Pos2::new(x_off - btn_w, y_pos), Vec2::new(btn_w, 24.0));
                        if ui.allocate_rect(max_rect, egui::Sense::click()).clicked() {
                            toggle_max_id = Some(win.id);
                        }
                        ui.painter().text(max_rect.center(), egui::Align2::CENTER_CENTER, if win.maximized { "🗗" } else { "🗖" }, egui::FontId::proportional(11.0), p.text_secondary);
                        x_off -= btn_w + 4.0;

                        // Minimize button
                        let min_rect = Rect::from_min_size(Pos2::new(x_off - btn_w, y_pos), Vec2::new(btn_w, 24.0));
                        if ui.allocate_rect(min_rect, egui::Sense::click()).clicked() {
                            minimize_win_id = Some(win.id);
                        }
                        ui.painter().text(min_rect.center(), egui::Align2::CENTER_CENTER, "🗕", egui::FontId::proportional(11.0), p.text_secondary);
                        x_off -= btn_w + 6.0;

                        // Sandbox crash test button (Bomb 💥)
                        let crash_rect = Rect::from_min_size(Pos2::new(x_off - btn_w, y_pos), Vec2::new(btn_w, 24.0));
                        if ui.allocate_rect(crash_rect, egui::Sense::click()).on_hover_text("Simular crash de app (Sandbox isolation test)").clicked() {
                            crash_win_id = Some(win.id);
                        }
                        ui.painter().text(crash_rect.center(), egui::Align2::CENTER_CENTER, "💥", egui::FontId::proportional(11.0), p.danger);

                        // Bring to front on click anywhere in window
                        if title_resp.clicked() || ui.rect_contains_pointer(title_rect) {
                            focus_win_id = Some(win.id);
                        }

                        ui.separator();

                        // Window Body (App Sandboxed View)
                        egui::Frame::none()
                            .inner_margin(egui::Margin::same(12.0))
                            .show(ui, |ui| {
                                if win.crashed {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(20.0);
                                        ui.heading(egui::RichText::new("💥 Proceso Crasheado (Sandbox Isolated)").color(p.danger));
                                        ui.add_space(6.0);
                                        ui.label(egui::RichText::new("La aplicación falló pero el kernel y las demás apps siguen seguras.").small().color(p.text_muted));
                                        ui.add_space(14.0);
                                        if primary_button(ui, p, "Reiniciar Proceso").clicked() {
                                            win.crashed = false;
                                            win.terminal_lines.push("Proceso reiniciado por el kernel aexOS.".into());
                                        }
                                    });
                                    return;
                                }

                                match win.app_type {
                                    AexOsAppType::Terminal => {
                                        ui.vertical(|ui| {
                                            let scroll_h = win_rect.height() - 95.0;
                                            egui::ScrollArea::vertical()
                                                .id_salt(format!("term_scroll_{}", win.id))
                                                .max_height(scroll_h)
                                                .stick_to_bottom(true)
                                                .show(ui, |ui| {
                                                    for line in &win.terminal_lines {
                                                        ui.label(egui::RichText::new(line).family(egui::FontFamily::Monospace).size(12.0).color(p.text_primary));
                                                    }
                                                });
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                ui.label(egui::RichText::new("aex:~#").strong().color(p.accent_primary));
                                                let resp = ui.add(
                                                    egui::TextEdit::singleline(&mut win.terminal_input)
                                                        .desired_width(ui.available_width() - 75.0)
                                                        .hint_text("escribe un comando..."),
                                                );
                                                let entered = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                                if ui.button("Ejecutar").clicked() || entered {
                                                    let cmd = win.terminal_input.clone();
                                                    win.terminal_input.clear();
                                                    term_command = Some((win.id, cmd));
                                                    resp.request_focus();
                                                }
                                            });
                                        });
                                    }
                                    AexOsAppType::TaskManager => {
                                        ui.heading("📊 Monitor de Procesos (Kernel Sandbox)");
                                        ui.add_space(6.0);
                                        ui.label(egui::RichText::new("Procesos activos aislados en espacio de usuario.").small().color(p.text_muted));
                                        ui.add_space(8.0);
                                        for w in &app.aexos_windows {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(format!("PID {} — {} ({})", w.id, w.title, if w.crashed { "CRASHED" } else { "RUNNING" }));
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    if ui.small_button("Matar (Kill)").clicked() {
                                                        close_win_id = Some(w.id);
                                                    }
                                                });
                                            });
                                            ui.add_space(4.0);
                                        }
                                    }
                                    AexOsAppType::Explorer => {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(format!("📁 Ruta: {}", win.explorer_path)).strong());
                                        });
                                        ui.separator();
                                        ui.label(egui::RichText::new("• /root/documentos/notas.txt").color(p.text_primary));
                                        ui.label(egui::RichText::new("• /root/documentos/config.json").color(p.text_primary));
                                        ui.label(egui::RichText::new("• /root/sistema/kernel.log").color(p.text_primary));
                                    }
                                    AexOsAppType::Notepad => {
                                        ui.vertical(|ui| {
                                            ui.label(egui::RichText::new("Bloc de Notas Seguro (aexOS Sandbox)").small().color(p.text_muted));
                                            ui.add_space(4.0);
                                            ui.add(
                                                egui::TextEdit::multiline(&mut win.notepad_text)
                                                    .desired_width(f32::INFINITY)
                                                    .desired_rows(12)
                                                    .hint_text("Escribe tus notas seguras aquí..."),
                                            );
                                        });
                                    }
                                }
                            });
                    });
            });

        // Sync back sorted win changes to app.aexos_windows
        if let Some(pos_idx) = app.aexos_windows.iter().position(|w| w.id == win.id) {
            app.aexos_windows[pos_idx] = win.clone();
        }
    }

    // Process actions
    if let Some(id) = focus_win_id {
        app.aexos_next_pid += 1;
        let new_z = app.aexos_next_pid;
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            w.z_order = new_z;
        }
    }
    if let Some(id) = close_win_id {
        app.aexos_windows.retain(|w| w.id != id);
    }
    if let Some(id) = minimize_win_id {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            w.minimized = true;
        }
    }
    if let Some(id) = toggle_max_id {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            w.maximized = !w.maximized;
        }
    }
    if let Some(id) = crash_win_id {
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == id) {
            w.crashed = true;
        }
    }
    if let Some((wid, cmd)) = term_command {
        let total_wins = app.aexos_windows.len();
        let display_name = app
            .profile
            .as_ref()
            .map(|prof| prof.display_name.clone())
            .unwrap_or_else(|| "Administrador".into());
        if let Some(w) = app.aexos_windows.iter_mut().find(|w| w.id == wid) {
            let clean = cmd.trim();
            w.terminal_lines.push(format!("aex:~# {clean}"));
            let response = match clean {
                "help" => "Comandos: help, ps, clear, whoami, uname, date, crash, exit".to_string(),
                "ps" => format!("PID 1: aexOS Kernel (Active)\nTotal procesos en sandbox: {total_wins}"),
                "whoami" => format!("Usuario actual: {display_name} (Kernel Security Ring 3)"),
                "uname" => "aexOS Kernel 2.4.0-aethra-sandbox x86_64 GNU/Linux".to_string(),
                "date" => "Jueves 11 Dic 2026 14:38:00 UTC".to_string(),
                "crash" => {
                    w.crashed = true;
                    "¡Simulando fallo crítico de proceso en espacio de usuario!".to_string()
                },
                "clear" => {
                    w.terminal_lines.clear();
                    "".to_string()
                },
                "exit" => {
                    w.minimized = true;
                    "Ventana minimizada.".to_string()
                },
                "" => "".to_string(),
                _ => format!("comando no encontrado: {clean}. Escribe 'help'."),
            };
            if !response.is_empty() {
                w.terminal_lines.push(response);
            }
        }
    }

    // 3. Taskbar / Dock at bottom of screen
    let taskbar_rect = Rect::from_min_size(Pos2::new(area.min.x, area.max.y - 44.0), Vec2::new(area.width(), 44.0));
    let taskbar_resp = ui.allocate_rect(taskbar_rect, egui::Sense::hover());
    painter.rect_filled(taskbar_resp.rect, Rounding::ZERO, p.bg_base);
    painter.line_segment([taskbar_resp.rect.min, Pos2::new(taskbar_resp.rect.max.x, taskbar_resp.rect.min.y)], Stroke::new(1.0_f32, p.border_subtle));

    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(taskbar_rect), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            ui.add_space(10.0);

            // Start Menu button
            if primary_button(ui, p, "❖ aexOS").clicked() {
                app.aexos_start_menu = !app.aexos_start_menu;
            }

            ui.separator();

            // Taskbar window tabs
            for w in &mut app.aexos_windows {
                let label = format!("{} {}", w.icon, w.title);
                let btn = egui::Button::new(egui::RichText::new(label).small())
                    .fill(if !w.minimized { p.bg_elevated } else { p.bg_surface })
                    .rounding(Rounding::same(6.0));
                if ui.add(btn).clicked() {
                    w.minimized = !w.minimized;
                    app.aexos_next_pid += 1;
                    w.z_order = app.aexos_next_pid;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                if ui.small_button("🔒 Bloquear sesión").clicked() {
                    app.aexos_unlocked = false;
                }
                ui.label(egui::RichText::new("14:38").small().color(p.text_muted));
            });
        });
    });

    // Start Menu popover if open
    if app.aexos_start_menu {
        let menu_rect = Rect::from_min_size(Pos2::new(area.min.x + 10.0, area.max.y - 220.0), Vec2::new(240.0, 170.0));
        egui::Area::new(egui::Id::new("aexos_start_menu_popover"))
            .fixed_pos(menu_rect.min)
            .show(ui.ctx(), |ui| {
                elevated_frame(p).show(ui, |ui| {
                    ui.set_width(220.0);
                    ui.heading("Aplicaciones aexOS");
                    ui.separator();
                    if ui.button("💻  Terminal aexOS").clicked() {
                        open_app = Some(AexOsAppType::Terminal);
                        app.aexos_start_menu = false;
                    }
                    if ui.button("📊  Monitor de Procesos").clicked() {
                        open_app = Some(AexOsAppType::TaskManager);
                        app.aexos_start_menu = false;
                    }
                    if ui.button("📁  Explorador de Archivos").clicked() {
                        open_app = Some(AexOsAppType::Explorer);
                        app.aexos_start_menu = false;
                    }
                    if ui.button("📝  Bloc de Notas").clicked() {
                        open_app = Some(AexOsAppType::Notepad);
                        app.aexos_start_menu = false;
                    }
                    ui.separator();
                    if danger_button(ui, p, "🔒 Bloquear aexOS").clicked() {
                        app.aexos_unlocked = false;
                        app.aexos_start_menu = false;
                    }
                });
            });
    }

    if let Some(app_type) = open_app {
        app.aexos_next_pid += 1;
        let pid = app.aexos_next_pid;
        let (title, icon) = match app_type {
            AexOsAppType::Terminal => ("Terminal aexOS", "💻"),
            AexOsAppType::TaskManager => ("Monitor de Procesos", "📊"),
            AexOsAppType::Explorer => ("Explorador de Archivos", "📁"),
            AexOsAppType::Notepad => ("Bloc de Notas", "📝"),
        };
        app.aexos_windows.push(AexOsWindow {
            id: pid,
            title: title.to_string(),
            icon: icon.to_string(),
            rect: Rect::from_min_size(
                area.min + Vec2::new(100.0 + (pid as f32 * 20.0) % 150.0, 80.0 + (pid as f32 * 15.0) % 100.0),
                Vec2::new(480.0, 320.0),
            ),
            minimized: false,
            maximized: false,
            app_type,
            z_order: pid,
            crashed: false,
            terminal_input: String::new(),
            terminal_lines: vec![format!("Proceso PID {pid} iniciado correctamente en sandbox.")],
            notepad_text: String::new(),
            explorer_path: "/root/documentos".to_string(),
        });
    }
}

fn show_lock_screen(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette, w: f32, h: f32) {
    let resp = ui.allocate_space(Vec2::new(w, h));
    ui.painter_at(resp.1).rect_filled(resp.1, Rounding::ZERO, Color32::from_rgb(8, 6, 15));

    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(Rect::from_center_size(resp.1.center(), Vec2::new(360.0, 320.0))),
        |ui| {
        card_frame(p).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.heading(egui::RichText::new("❖ aexOS Kernel").size(24.0).strong().color(p.accent_primary));
                ui.add_space(4.0);
                ui.label(egui::RichText::new("Sistema Operativo Virtual Seguro (Sandbox)").small().color(p.text_muted));
                ui.add_space(20.0);

                let display_name = app.profile.as_ref().map(|x| x.display_name.clone()).unwrap_or_else(|| "Administrador".into());
                ui.label(egui::RichText::new(format!("Bienvenido, {display_name}")).strong().size(15.0));
                ui.add_space(10.0);

                ui.add(
                    egui::TextEdit::singleline(&mut app.aexos_switch_pass)
                        .password(true)
                        .desired_width(240.0)
                        .hint_text("Contraseña de sesión aexOS"),
                );
                ui.add_space(14.0);

                if primary_button(ui, p, "🔓 Iniciar Sesión en aexOS").clicked() {
                    app.aexos_unlocked = true;
                    app.aexos_start_menu = false;
                }
                ui.add_space(6.0);
                if secondary_button(ui, p, "Entrar como Invitado / Demo").clicked() {
                    app.aexos_unlocked = true;
                    app.aexos_start_menu = false;
                }
            });
        });
    });
}
