use aethravox_core::{PlaygroundFileDto, PlaygroundGenRequest};

use crate::api::spawn_playground_generate;
use crate::app::AethravoxApp;
use crate::assets::{svg_image, svg_primary_button, AppIcon};
#[allow(unused_imports)]
use crate::pg_workspace::{
    default_rust_files, default_workspace_dir, desktop_compiler_supported, detect_cargo,
    load_files_from_dir, open_folder_in_os, pick_folder_dialog, sanitize_rel_path,
    save_files_to_dir, PlaygroundMode,
};
use crate::theme::{badge_pill, card_frame, elevated_frame, primary_button, secondary_button, Palette};

fn advance_utf8_cursor(src: &str, cur: usize, step: usize) -> usize {
    let mut next = (cur + step).min(src.len());
    while next < src.len() && !src.is_char_boundary(next) {
        next += 1;
    }
    next
}

fn current_project_files(app: &AethravoxApp) -> Vec<PlaygroundFileDto> {
    if app.pg_mode == PlaygroundMode::WebLive {
        let mut out = Vec::new();
        if !app.pg_html.trim().is_empty() {
            out.push(PlaygroundFileDto {
                path: "index.html".into(),
                content: app.pg_html.clone(),
            });
        }
        if !app.pg_css.trim().is_empty() {
            out.push(PlaygroundFileDto {
                path: "styles.css".into(),
                content: app.pg_css.clone(),
            });
        }
        if !app.pg_js.trim().is_empty() {
            out.push(PlaygroundFileDto {
                path: "app.js".into(),
                content: app.pg_js.clone(),
            });
        }
        out
    } else {
        app.pg_files.clone()
    }
}

fn sync_to_granted_folder(app: &mut AethravoxApp, silent: bool) {
    if !app.pg_folder_granted {
        return;
    }
    let files = current_project_files(app);
    match save_files_to_dir(&app.pg_workspace_dir, &files) {
        Ok(n) => {
            if !silent {
                app.status_banner = Some(format!(
                    "📂 {} archivos guardados en {}",
                    n, app.pg_workspace_dir
                ));
            }
        }
        Err(e) => {
            app.pg_error = Some(e);
        }
    }
}

fn mark_stream_edited(app: &mut AethravoxApp, key: &str) {
    app.pg_stream_follow_tab = false;
    if !app.pg_stream_user_edited.iter().any(|k| k == key) {
        app.pg_stream_user_edited.push(key.to_string());
    }
}

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let ctx = ui.ctx().clone();
    let mut generate = false;
    let mut fix_errors_payload: Option<String> = None;

    if desktop_compiler_supported() && !app.pg_cargo_checked {
        app.pg_cargo_checked = true;
        app.pg_cargo_status = detect_cargo();
    }

    // Escritura progresiva NO bloqueante (cambia pestaña SOLO al iniciar cada archivo si el usuario no cambió)
    if app.pg_stream_stage > 0 {
        match app.pg_stream_stage {
            1 => {
                if app.pg_stream_cursor == 0 && app.pg_stream_follow_tab {
                    app.pg_tab = 0;
                }
                if app.pg_stream_user_edited.iter().any(|k| k == "html") || app.pg_stream_html.is_empty() {
                    app.pg_stream_stage = 2;
                    app.pg_stream_cursor = 0;
                } else {
                    let step = (app.pg_stream_html.len() / 80).clamp(10, 32);
                    let next = advance_utf8_cursor(&app.pg_stream_html, app.pg_stream_cursor, step);
                    app.pg_html = app.pg_stream_html[..next].to_string();
                    app.pg_stream_cursor = next;
                    if next >= app.pg_stream_html.len() {
                        app.pg_stream_stage = 2;
                        app.pg_stream_cursor = 0;
                    }
                }
            }
            2 => {
                if app.pg_stream_cursor == 0 && app.pg_stream_follow_tab {
                    app.pg_tab = 1;
                }
                if app.pg_stream_user_edited.iter().any(|k| k == "css") || app.pg_stream_css.is_empty() {
                    app.pg_stream_stage = 3;
                    app.pg_stream_cursor = 0;
                } else {
                    let step = (app.pg_stream_css.len() / 80).clamp(10, 32);
                    let next = advance_utf8_cursor(&app.pg_stream_css, app.pg_stream_cursor, step);
                    app.pg_css = app.pg_stream_css[..next].to_string();
                    app.pg_stream_cursor = next;
                    if next >= app.pg_stream_css.len() {
                        app.pg_stream_stage = 3;
                        app.pg_stream_cursor = 0;
                    }
                }
            }
            3 => {
                if app.pg_stream_cursor == 0 && app.pg_stream_follow_tab {
                    app.pg_tab = 2;
                }
                if app.pg_stream_user_edited.iter().any(|k| k == "js") || app.pg_stream_js.is_empty() {
                    app.pg_stream_stage = 0;
                    app.pg_stream_cursor = 0;
                    if app.pg_auto_save_folder {
                        sync_to_granted_folder(app, true);
                    }
                } else {
                    let step = (app.pg_stream_js.len() / 80).clamp(10, 32);
                    let next = advance_utf8_cursor(&app.pg_stream_js, app.pg_stream_cursor, step);
                    app.pg_js = app.pg_stream_js[..next].to_string();
                    app.pg_stream_cursor = next;
                    if next >= app.pg_stream_js.len() {
                        app.pg_stream_stage = 0;
                        app.pg_stream_cursor = 0;
                        if app.pg_auto_save_folder {
                            sync_to_granted_folder(app, true);
                        }
                    }
                }
            }
            10 => {
                if app.pg_stream_file_idx >= app.pg_stream_files.len() {
                    app.pg_stream_stage = 0;
                    app.pg_stream_cursor = 0;
                    if app.pg_auto_save_folder {
                        sync_to_granted_folder(app, false);
                    }
                } else {
                    let idx = app.pg_stream_file_idx;
                    let target_path = app.pg_stream_files[idx].path.clone();
                    if app.pg_stream_cursor == 0 && app.pg_stream_follow_tab {
                        if let Some(pos) = app.pg_files.iter().position(|f| f.path == target_path) {
                            app.pg_active_file = pos;
                        }
                    }
                    let user_edited = app.pg_stream_user_edited.iter().any(|k| k == &target_path);
                    let target_len = app.pg_stream_files[idx].content.len();
                    if user_edited || target_len == 0 {
                        app.pg_stream_file_idx += 1;
                        app.pg_stream_cursor = 0;
                        if app.pg_stream_file_idx >= app.pg_stream_files.len() {
                            app.pg_stream_stage = 0;
                            if app.pg_auto_save_folder {
                                sync_to_granted_folder(app, false);
                            }
                        }
                    } else {
                        let step = (target_len / 75).clamp(12, 38);
                        let next = advance_utf8_cursor(
                            &app.pg_stream_files[idx].content,
                            app.pg_stream_cursor,
                            step,
                        );
                        if let Some(dest) = app.pg_files.iter_mut().find(|f| f.path == target_path) {
                            dest.content = app.pg_stream_files[idx].content[..next].to_string();
                        }
                        app.pg_stream_cursor = next;
                        if next >= target_len {
                            app.pg_stream_file_idx += 1;
                            app.pg_stream_cursor = 0;
                            if app.pg_stream_file_idx >= app.pg_stream_files.len() {
                                app.pg_stream_stage = 0;
                                app.pg_stream_cursor = 0;
                                if app.pg_auto_save_folder {
                                    sync_to_granted_folder(app, false);
                                }
                            }
                        }
                    }
                }
            }
            _ => {
                app.pg_stream_stage = 0;
                app.pg_stream_cursor = 0;
            }
        }
        if app.pg_stream_stage > 0 {
            ctx.request_repaint();
        }
    }

    // Cabecera y selector de modo
    card_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add(svg_image(AppIcon::PlaygroundCode, 22.0, p.accent_primary));
            ui.heading("Playground");
            for mode in [
                PlaygroundMode::WebLive,
                PlaygroundMode::RustProject,
                PlaygroundMode::MultiFile,
            ] {
                if ui
                    .selectable_label(app.pg_mode == mode, mode.label())
                    .clicked()
                {
                    app.pg_mode = mode;
                    app.pg_stream_follow_tab = false;
                    app.pg_error = None;
                }
            }

            if app.pg_mode == PlaygroundMode::WebLive {
                if secondary_button(ui, p, "Plantilla Neón").clicked() {
                    app.pg_stream_stage = 0;
                    app.pg_html = "<div class=\"card\">\n  <h1>Aethravox Lab</h1>\n  <p>Prototipo rápido en vivo.</p>\n  <button id=\"btn\">Pulsar</button>\n</div>".into();
                    app.pg_css = "body { background:#06030c; color:#f8f8fc; font-family:sans-serif; display:grid; place-items:center; min-height:100vh; }\n.card { padding:24px 32px; border:1px solid #e0a308; border-radius:14px; background:#0d0818; text-align:center; }\nbutton { background:#e0a308; color:#0c0a12; border:none; padding:10px 18px; border-radius:8px; font-weight:bold; cursor:pointer; }".into();
                    app.pg_js = "document.getElementById('btn').onclick = () => alert('¡Hola desde Playground!');".into();
                }
                if secondary_button(ui, p, "Copiar HTML").clicked() {
                    let full_doc = format!(
                        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>{}</style></head><body>{}<script>{}</script></body></html>",
                        app.pg_css, app.pg_html, app.pg_js
                    );
                    ctx.copy_text(full_doc);
                    app.status_banner = Some("HTML completo copiado al portapapeles.".into());
                }
                if svg_primary_button(ui, p, AppIcon::PlaygroundRun, "Vista previa en vivo")
                    .clicked()
                {
                    let full_doc = format!(
                        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>{}</style></head><body>{}<script>{}</script></body></html>",
                        app.pg_css, app.pg_html, app.pg_js
                    );
                    #[cfg(target_arch = "wasm32")]
                    {
                        crate::wasm_embed::open_srcdoc("Playground", &full_doc);
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let encoded = encode_data_url(&full_doc);
                        ctx.open_url(egui::OpenUrl::new_tab(encoded));
                    }
                }
            } else {
                if secondary_button(ui, p, "Plantilla Rust base").clicked() {
                    app.pg_stream_stage = 0;
                    app.pg_files = default_rust_files();
                    app.pg_active_file = 1;
                }
                if let Some(cur) = app.pg_files.get(app.pg_active_file) {
                    if secondary_button(ui, p, "📋 Copiar archivo").clicked() {
                        ctx.copy_text(cur.content.clone());
                        app.status_banner = Some(format!("{} copiado.", cur.path));
                    }
                }
            }
        });

        // Carpeta con permiso explícito para Aris (PC / Android)
        #[cfg(not(target_arch = "wasm32"))]
        {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if app.pg_folder_granted {
                    badge_pill(
                        ui,
                        "📂 Carpeta autorizada",
                        p.success.gamma_multiply(0.16),
                        p.success,
                    );
                } else {
                    badge_pill(
                        ui,
                        "🔒 Sin permiso de carpeta",
                        p.accent_secondary.gamma_multiply(0.16),
                        p.accent_secondary,
                    );
                }

                if app.pg_workspace_dir.trim().is_empty() {
                    app.pg_workspace_dir = default_workspace_dir();
                }

                ui.add(
                    egui::TextEdit::singleline(&mut app.pg_workspace_dir)
                        .desired_width((ui.available_width() - 420.0).max(160.0))
                        .hint_text("Ruta de la carpeta del proyecto…"),
                );

                if desktop_compiler_supported() && secondary_button(ui, p, "📂 Elegir carpeta").clicked() {
                    if let Some(picked) = pick_folder_dialog(&app.pg_workspace_dir) {
                        app.pg_workspace_dir = picked;
                        app.pg_folder_granted = true;
                        sync_to_granted_folder(app, false);
                    }
                }

                let grant_label = if app.pg_folder_granted {
                    "💾 Guardar en carpeta"
                } else {
                    "✔ Dar permiso y guardar aquí"
                };
                if primary_button(ui, p, grant_label).clicked() {
                    app.pg_folder_granted = true;
                    sync_to_granted_folder(app, false);
                }

                if secondary_button(ui, p, "📥 Cargar").clicked() {
                    match load_files_from_dir(&app.pg_workspace_dir) {
                        Ok(loaded) => {
                            app.pg_folder_granted = true;
                            if loaded.iter().any(|f| f.path == "Cargo.toml" || f.path.ends_with(".rs")) {
                                app.pg_mode = PlaygroundMode::RustProject;
                            } else {
                                app.pg_mode = PlaygroundMode::MultiFile;
                            }
                            app.pg_files = loaded;
                            app.pg_active_file = 0;
                            app.pg_error = None;
                            app.status_banner = Some("Proyecto cargado desde la carpeta.".into());
                        }
                        Err(e) => {
                            app.pg_error = Some(e);
                        }
                    }
                }

                if desktop_compiler_supported() && secondary_button(ui, p, "📁 Abrir").clicked() {
                    open_folder_in_os(&app.pg_workspace_dir);
                }

                ui.checkbox(&mut app.pg_auto_save_folder, "Auto-guardar al generar");
            });
        }
    });

    ui.add_space(8.0);

    // Barra copiloto Aris
    elevated_frame(p).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("Aris Copilot:").strong().color(p.accent_primary));
            let hint = match app.pg_mode {
                PlaygroundMode::WebLive => "Describe qué quieres generar en HTML/CSS/JS…",
                PlaygroundMode::RustProject => "Describe tu proyecto Rust multi-archivo (Cargo.toml + src/)…",
                PlaygroundMode::MultiFile => "Describe cualquier proyecto multi-archivo…",
            };
            let enter = ui
                .add(
                    egui::TextEdit::singleline(&mut app.pg_prompt)
                        .margin(egui::Margin::symmetric(10.0, 7.0))
                        .desired_width((ui.available_width() - 250.0).max(120.0))
                        .hint_text(hint),
                )
                .lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter));

            let btn_txt = if app.pg_busy {
                "Generando…"
            } else {
                "Generar con Aris"
            };
            if (primary_button(ui, p, btn_txt).clicked() || enter) && !app.pg_busy {
                generate = true;
            }
            if app.pg_stream_stage > 0 {
                if secondary_button(ui, p, "⏹ Detener").clicked() {
                    app.pg_stream_stage = 0;
                    app.pg_stream_cursor = 0;
                }
                if secondary_button(ui, p, "✔ Completar").clicked() {
                    if app.pg_stream_stage == 10 {
                        for tf in &app.pg_stream_files {
                            if app.pg_stream_user_edited.iter().any(|k| k == &tf.path) {
                                continue;
                            }
                            if let Some(ex) = app.pg_files.iter_mut().find(|f| f.path == tf.path) {
                                ex.content = tf.content.clone();
                            } else {
                                app.pg_files.push(tf.clone());
                            }
                        }
                    } else {
                        if !app.pg_stream_user_edited.iter().any(|k| k == "html") {
                            app.pg_html = app.pg_stream_html.clone();
                        }
                        if !app.pg_stream_user_edited.iter().any(|k| k == "css") {
                            app.pg_css = app.pg_stream_css.clone();
                        }
                        if !app.pg_stream_user_edited.iter().any(|k| k == "js") {
                            app.pg_js = app.pg_stream_js.clone();
                        }
                    }
                    app.pg_stream_stage = 0;
                    app.pg_stream_cursor = 0;
                    if app.pg_auto_save_folder {
                        sync_to_granted_folder(app, false);
                    }
                }
            }
        });

        if app.pg_busy {
            ui.label(
                egui::RichText::new("Aris está generando tu código… puedes seguir creando o editando archivos libremente.")
                    .small()
                    .italics()
                    .color(p.accent_primary),
            );
        } else if app.pg_stream_stage > 0 {
            let label = if app.pg_stream_stage == 10 {
                app.pg_stream_files
                    .get(app.pg_stream_file_idx)
                    .map(|f| f.path.as_str())
                    .unwrap_or("archivo")
                    .to_string()
            } else {
                match app.pg_stream_stage {
                    1 => "HTML".into(),
                    2 => "CSS".into(),
                    _ => "JavaScript".into(),
                }
            };
            ui.label(
                egui::RichText::new(format!("Aris está escribiendo {label} en tiempo real (los archivos siguen editables)…"))
                    .small()
                    .italics()
                    .color(p.accent_primary),
            );
        } else if !app.pg_note.is_empty() {
            ui.label(egui::RichText::new(&app.pg_note).small().color(p.success));
        }
        if let Some(err) = &app.pg_error {
            ui.label(egui::RichText::new(err).small().color(p.danger));
        }
    });

    ui.add_space(8.0);

    // Editor
    if app.pg_mode == PlaygroundMode::WebLive {
        ui.horizontal_wrapped(|ui| {
            for (idx, label) in [(0usize, "HTML"), (1, "CSS"), (2, "JavaScript")] {
                if ui.selectable_label(app.pg_tab == idx, label).clicked() {
                    app.pg_tab = idx;
                    app.pg_stream_follow_tab = false;
                }
            }
            if secondary_button(ui, p, "+ Añadir más archivos").clicked() {
                app.pg_files = vec![
                    PlaygroundFileDto { path: "index.html".into(), content: app.pg_html.clone() },
                    PlaygroundFileDto { path: "styles.css".into(), content: app.pg_css.clone() },
                    PlaygroundFileDto { path: "app.js".into(), content: app.pg_js.clone() },
                ];
                app.pg_active_file = 0;
                app.pg_mode = PlaygroundMode::MultiFile;
                app.pg_stream_stage = 0;
            }
        });
        ui.separator();

        let code_h = (ui.available_height() - 16.0).max(220.0);
        egui::ScrollArea::vertical()
            .id_salt("pg_editor_web")
            .auto_shrink([false, false])
            .max_height(code_h)
            .show(ui, |ui| {
                let (key, target) = match app.pg_tab {
                    0 => ("html", &mut app.pg_html),
                    1 => ("css", &mut app.pg_css),
                    _ => ("js", &mut app.pg_js),
                };
                if ui
                    .add(
                        egui::TextEdit::multiline(target)
                            .code_editor()
                            .desired_width(f32::INFINITY)
                            .desired_rows(22),
                    )
                    .changed()
                {
                    mark_stream_edited(app, key);
                }
            });
    } else {
        // Barra clara para crear / renombrar / borrar archivos
        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Archivos:").strong());
                ui.add(
                    egui::TextEdit::singleline(&mut app.pg_new_file_name)
                        .desired_width(170.0)
                        .hint_text("src/modulo.rs o index.html"),
                );
                if primary_button(ui, p, "+ Crear archivo").clicked() {
                    if let Some(clean) = sanitize_rel_path(&app.pg_new_file_name) {
                        mark_stream_edited(app, &clean);
                        if let Some(pos) = app.pg_files.iter().position(|f| f.path == clean) {
                            app.pg_active_file = pos;
                        } else {
                            app.pg_files.push(PlaygroundFileDto {
                                path: clean,
                                content: String::new(),
                            });
                            app.pg_active_file = app.pg_files.len() - 1;
                        }
                        app.pg_new_file_name.clear();
                    }
                }
                if secondary_button(ui, p, "✎ Renombrar").clicked() {
                    if let Some(cur) = app.pg_files.get(app.pg_active_file) {
                        app.pg_rename_buf = cur.path.clone();
                        app.pg_rename_open = !app.pg_rename_open;
                    }
                }
                if app.pg_files.len() > 1 && secondary_button(ui, p, "🗑 Borrar archivo").clicked() {
                    let removed_path = app.pg_files[app.pg_active_file].path.clone();
                    mark_stream_edited(app, &removed_path);
                    app.pg_files.remove(app.pg_active_file);
                    if app.pg_active_file >= app.pg_files.len() {
                        app.pg_active_file = app.pg_files.len().saturating_sub(1);
                    }
                    app.pg_rename_open = false;
                }
            });

            if app.pg_rename_open {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("Nuevo nombre:").small());
                    ui.add(egui::TextEdit::singleline(&mut app.pg_rename_buf).desired_width(220.0));
                    if primary_button(ui, p, "✔ Aplicar").clicked() {
                        if let Some(clean) = sanitize_rel_path(&app.pg_rename_buf) {
                            let dup = app
                                .pg_files
                                .iter()
                                .enumerate()
                                .any(|(i, f)| i != app.pg_active_file && f.path == clean);
                            if !dup {
                                if let Some(cur) = app.pg_files.get_mut(app.pg_active_file) {
                                    let old_p = cur.path.clone();
                                    cur.path = clean.clone();
                                    mark_stream_edited(app, &old_p);
                                    mark_stream_edited(app, &clean);
                                }
                                app.pg_rename_open = false;
                            } else {
                                app.pg_error = Some("Ya existe un archivo con esa ruta.".into());
                            }
                        }
                    }
                    if secondary_button(ui, p, "Cancelar").clicked() {
                        app.pg_rename_open = false;
                    }
                });
            }

            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let mut remove_idx: Option<usize> = None;
                let total_files = app.pg_files.len();
                for (idx, file) in app.pg_files.iter().enumerate() {
                    if ui
                        .selectable_label(app.pg_active_file == idx, &file.path)
                        .clicked()
                    {
                        app.pg_active_file = idx;
                        app.pg_stream_follow_tab = false;
                        app.pg_rename_open = false;
                    }
                    if total_files > 1 && ui.small_button("×").clicked() {
                        remove_idx = Some(idx);
                    }
                }
                if let Some(idx) = remove_idx {
                    let rp = app.pg_files[idx].path.clone();
                    mark_stream_edited(app, &rp);
                    app.pg_files.remove(idx);
                    if app.pg_active_file >= app.pg_files.len() {
                        app.pg_active_file = app.pg_files.len().saturating_sub(1);
                    }
                }
            });
        });
        ui.add_space(6.0);

        let show_console = desktop_compiler_supported();
        let editor_h = if show_console {
            (ui.available_height() * 0.50).max(170.0)
        } else {
            (ui.available_height() - 130.0).max(190.0)
        };

        egui::ScrollArea::vertical()
            .id_salt("pg_editor_multi")
            .auto_shrink([false, false])
            .max_height(editor_h)
            .show(ui, |ui| {
                if let Some(file) = app.pg_files.get_mut(app.pg_active_file) {
                    let edited_path = file.path.clone();
                    if ui
                        .add(
                            egui::TextEdit::multiline(&mut file.content)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(15),
                        )
                        .changed()
                    {
                        mark_stream_edited(app, &edited_path);
                    }
                }
            });

        // Consola de Compilación Local (PC Desktop)
        if show_console {
            ui.add_space(8.0);
            card_frame(p).show(ui, |ui| {
                let running = app.pg_runner.is_running();
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("⚙ Compilador Rust Local").strong());
                    if app.pg_cargo_status.available {
                        badge_pill(
                            ui,
                            &app.pg_cargo_status.version,
                            p.success.gamma_multiply(0.16),
                            p.success,
                        );
                    } else {
                        badge_pill(
                            ui,
                            "Rust no detectado",
                            p.danger.gamma_multiply(0.16),
                            p.danger,
                        );
                        if !running && primary_button(ui, p, "⬇ Instalar Rustup").clicked() {
                            app.pg_runner.install_rustup(ctx.clone());
                        }
                        if secondary_button(ui, p, "🔄 Detectar Cargo").clicked() {
                            app.pg_cargo_status = detect_cargo();
                        }
                    }

                    if app.pg_cargo_status.available && !running {
                        for (label, cmd) in [
                            ("⚙ Check", "check"),
                            ("🔨 Build", "build"),
                            ("▶ Run", "run"),
                        ] {
                            if primary_button(ui, p, label).clicked() {
                                app.pg_folder_granted = true;
                                sync_to_granted_folder(app, true);
                                app.pg_runner.run_cargo(
                                    ctx.clone(),
                                    app.pg_cargo_status.cargo_bin.clone(),
                                    app.pg_workspace_dir.clone(),
                                    cmd,
                                );
                            }
                        }
                    }
                    if running && secondary_button(ui, p, "⏹ Detener").clicked() {
                        app.pg_runner.stop();
                    }
                    if secondary_button(ui, p, "🧹 Limpiar").clicked() {
                        app.pg_runner.clear();
                    }
                    if let Some(code) = app.pg_runner.last_exit_code() {
                        if code != 0 && !running && !app.pg_busy {
                            if primary_button(ui, p, "🔧 Aris: Corregir errores").clicked() {
                                fix_errors_payload = Some(app.pg_runner.log_text());
                            }
                        }
                    }
                });

                ui.add_space(6.0);
                let mut log_text = app.pg_runner.log_text();
                if log_text.is_empty() {
                    log_text = "Listo. Pulsa Check, Build o Run para compilar con tu propia PC.".into();
                }
                egui::ScrollArea::vertical()
                    .id_salt("pg_cargo_console")
                    .stick_to_bottom(true)
                    .max_height(150.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut log_text)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .interactive(false),
                        );
                    });
            });
        } else {
            // Android / Móvil: guardado local directo + extra opcional Termux sin estorbar
            #[cfg(target_os = "android")]
            card_frame(p).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new("📱 Almacenamiento local listo.")
                            .small()
                            .color(p.text_muted),
                    );
                    if secondary_button(ui, p, "Compilar con Termux (opcional)").clicked() {
                        app.pg_show_termux_help = !app.pg_show_termux_help;
                    }
                });
                if app.pg_show_termux_help {
                    ui.add_space(4.0);
                    let cmd = format!("cd \"{}\" && cargo run", app.pg_workspace_dir);
                    ui.label(
                        egui::RichText::new(
                            "Opcional: si tienes Termux con `pkg install rust`, copia este comando tras guardar el proyecto:"
                        )
                        .small(),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.code(&cmd);
                        if secondary_button(ui, p, "📋 Copiar comando").clicked() {
                            ctx.copy_text(cmd);
                            app.status_banner = Some("Comando para Termux copiado.".into());
                        }
                    });
                }
            });
        }
    }

    if let Some(errs) = fix_errors_payload {
        if !app.offline_mode && app.token.is_some() {
            app.pg_busy = true;
            app.pg_error = None;
            app.pg_stream_stage = 0;
            spawn_playground_generate(
                &app.rt,
                app.tx.clone(),
                ctx,
                app.server_url.clone(),
                app.token.clone(),
                PlaygroundGenRequest {
                    prompt: if app.pg_prompt.trim().is_empty() {
                        "Corrige los errores de compilación actuales.".into()
                    } else {
                        app.pg_prompt.trim().to_string()
                    },
                    mode: app.pg_mode.as_api_str().into(),
                    current_html: app.pg_html.clone(),
                    current_css: app.pg_css.clone(),
                    current_js: app.pg_js.clone(),
                    files: app.pg_files.clone(),
                    compiler_errors: errs,
                },
            );
        } else {
            app.pg_error = Some("Conéctate al servidor para que Aris corrija los errores.".into());
        }
        return;
    }

    if generate && !app.pg_prompt.trim().is_empty() {
        let prompt = app.pg_prompt.trim().to_string();
        if app.offline_mode || app.token.is_none() {
            app.pg_stream_follow_tab = true;
            app.pg_stream_user_edited.clear();
            if app.pg_mode == PlaygroundMode::WebLive {
                app.pg_html.clear();
                app.pg_css.clear();
                app.pg_js.clear();
                app.pg_stream_html = format!(
                    "<div class=\"demo\">\n  <h2>{}</h2>\n  <p>Generado con Aris en vivo. Conecta el servidor para generación completa.</p>\n</div>",
                    prompt
                );
                app.pg_stream_css = "body { background:#06030c; color:#f8f8fc; font-family:sans-serif; padding:32px; }\n.demo { padding:20px; border:1px solid #e0a308; border-radius:12px; background:#0d0818; }".into();
                app.pg_stream_js = "console.log('Aris Playground listo');".into();
                app.pg_stream_stage = 1;
                app.pg_stream_cursor = 0;
                app.pg_tab = 0;
            } else {
                let mut demo = default_rust_files();
                if let Some(m) = demo.iter_mut().find(|f| f.path == "src/app.rs") {
                    m.content = format!(
                        "pub fn run() {{\n    println!(\"Proyecto: {}\");\n}}\n",
                        prompt.replace('"', "'")
                    );
                }
                app.pg_files = demo
                    .iter()
                    .map(|f| PlaygroundFileDto {
                        path: f.path.clone(),
                        content: String::new(),
                    })
                    .collect();
                app.pg_stream_files = demo;
                app.pg_stream_file_idx = 0;
                app.pg_stream_cursor = 0;
                app.pg_stream_stage = 10;
                app.pg_active_file = 0;
            }
            app.pg_note = "Plantilla generada · Aris".into();
            ctx.request_repaint();
        } else {
            app.pg_busy = true;
            app.pg_error = None;
            app.pg_stream_stage = 0;
            spawn_playground_generate(
                &app.rt,
                app.tx.clone(),
                ctx,
                app.server_url.clone(),
                app.token.clone(),
                PlaygroundGenRequest {
                    prompt,
                    mode: app.pg_mode.as_api_str().into(),
                    current_html: app.pg_html.clone(),
                    current_css: app.pg_css.clone(),
                    current_js: app.pg_js.clone(),
                    files: if app.pg_mode == PlaygroundMode::WebLive {
                        Vec::new()
                    } else {
                        app.pg_files.clone()
                    },
                    compiler_errors: String::new(),
                },
            );
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn encode_data_url(html: &str) -> String {
    let mut out = String::from("data:text/html;charset=utf-8,");
    for b in html.as_bytes() {
        let safe = matches!(
            b,
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~'
        );
        if safe {
            out.push(*b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}
