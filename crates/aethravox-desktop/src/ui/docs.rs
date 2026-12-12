use crate::api::{spawn_docs_delete, spawn_fetch_doc_text, spawn_fetch_docs};
use crate::app::AethravoxApp;
use crate::assets::{
    remote_image_preview, svg_button, svg_danger_button, svg_image, svg_primary_button, AppIcon,
};
use crate::theme::{badge_pill, card_frame, elevated_frame, Palette};

fn is_text_previewable(file_name: &str, file_type: &str) -> bool {
    let ext = file_name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let ft = file_type.to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "txt" | "md" | "markdown" | "json" | "csv" | "tsv" | "xml" | "yaml" | "yml" | "toml"
            | "ini" | "log" | "html" | "htm" | "css" | "js" | "ts" | "rs" | "py" | "zen"
            | "c" | "cpp" | "h" | "hpp" | "sh" | "sql"
    ) || matches!(ft.as_str(), "txt" | "md" | "json" | "csv" | "code")
}

fn is_image_previewable(file_name: &str, file_type: &str) -> bool {
    let ext = file_name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let ft = file_type.to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg"
    ) || matches!(ft.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "img" | "image")
}

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let ctx = ui.ctx().clone();
    let mut refresh = false;
    let mut delete_doc_id: Option<i64> = None;
    let mut fetch_text_doc: Option<(i64, String, String)> = None;
    let mut open_lightbox: Option<(String, String)> = None;
    let is_admin = app
        .hub
        .as_ref()
        .map(|h| h.user.can_access_admin)
        .unwrap_or(false);

    egui::ScrollArea::vertical().id_salt("docs_scroll").show(ui, |ui| {
        card_frame(p).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(svg_image(AppIcon::DocsFile, 22.0, p.accent_primary));
                ui.heading("Documentos de Aethravox");
                ui.add(
                    egui::TextEdit::singleline(&mut app.docs_search)
                        .desired_width(ui.available_width().min(240.0))
                        .hint_text("Buscar documento…"),
                );
                if svg_button(ui, p, AppIcon::ShellRefresh, "Actualizar").clicked() {
                    refresh = true;
                }
            });
        });

        if let Some(err) = &app.docs_error {
            ui.add_space(6.0);
            ui.label(egui::RichText::new(err).small().color(p.danger));
        }

        ui.add_space(10.0);
        let q = app.docs_search.trim().to_lowercase();
        let filtered: Vec<_> = app
            .docs
            .iter()
            .filter(|d| {
                q.is_empty()
                    || d.title.to_lowercase().contains(&q)
                    || d.description.to_lowercase().contains(&q)
                    || d.file_name.to_lowercase().contains(&q)
            })
            .cloned()
            .collect();

        if filtered.is_empty() {
            card_frame(p).show(ui, |ui| {
                ui.label(
                    egui::RichText::new("No hay documentos que coincidan con tu búsqueda.")
                        .color(p.text_muted),
                );
            });
            return;
        }

        let base = app.server_url.trim_end_matches('/').to_string();
        for d in filtered {
            let is_img = is_image_previewable(&d.file_name, &d.file_type);
            let raw_url = format!("{base}/docs/{}/raw", d.id);
            elevated_frame(p).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if is_img && !app.offline_mode {
                        let thumb = remote_image_preview(
                            ui,
                            &app.rt,
                            &app.server_url,
                            app.token.as_deref(),
                            &raw_url,
                            egui::vec2(64.0, 64.0),
                            8.0_f32,
                            p,
                        );
                        if thumb.is_some_and(|r| r.clicked()) {
                            open_lightbox = Some((d.title.clone(), raw_url.clone()));
                        }
                    } else {
                        let icon = if d.file_type.eq_ignore_ascii_case("md")
                            || d.file_name.to_ascii_lowercase().ends_with(".md")
                        {
                            AppIcon::DocsMarkdown
                        } else {
                            AppIcon::DocsFile
                        };
                        ui.add(svg_image(icon, 26.0, p.accent_primary));
                    }

                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new(&d.title).strong().size(15.5));
                            badge_pill(
                                ui,
                                &d.file_type.to_uppercase(),
                                p.accent_secondary.gamma_multiply(0.16),
                                p.accent_secondary,
                            );
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} · {} · {} descargas",
                                    d.size, d.created_at, d.downloaded
                                ))
                                .small()
                                .color(p.text_muted),
                            );
                        });
                        if !d.description.is_empty() {
                            ui.label(egui::RichText::new(&d.description).small().color(p.text_muted));
                        }
                        ui.label(
                            egui::RichText::new(&d.file_name)
                                .small()
                                .color(p.text_muted),
                        );
                    });
                    if d.has_preview && svg_button(ui, p, AppIcon::DocsEye, "Vista previa").clicked() {
                        if is_img {
                            open_lightbox = Some((d.title.clone(), raw_url.clone()));
                        } else if is_text_previewable(&d.file_name, &d.file_type) && !app.offline_mode
                        {
                            fetch_text_doc = Some((d.id, d.title.clone(), d.file_name.clone()));
                        } else {
                            let ft = d.file_type.to_ascii_lowercase();
                            let url = if ft == "docx" || ft == "pptx" || ft == "doc" || ft == "ppt" {
                                format!("{base}/docs/{}/preview", d.id)
                            } else {
                                raw_url.clone()
                            };
                            #[cfg(target_arch = "wasm32")]
                            {
                                crate::wasm_embed::open_iframe(&d.title, &url);
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            }
                        }
                    }
                    if svg_primary_button(ui, p, AppIcon::DocsDownload, "Descargar").clicked() {
                        let url = format!("{base}/docs/{}/download", d.id);
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    }
                    if is_admin
                        && svg_danger_button(ui, p, AppIcon::ShellTrash, "Eliminar").clicked()
                    {
                        delete_doc_id = Some(d.id);
                    }
                });
            });
            ui.add_space(6.0);
        }
    });

    if let Some((title, url)) = open_lightbox {
        app.image_lightbox_modal = Some((title, url));
    }

    if let Some((doc_id, title, fname, content)) = app.doc_preview_modal.clone() {
        let mut open = true;
        let base = app.server_url.trim_end_matches('/').to_string();
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([680.0, 480.0])
            .show(&ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if !fname.is_empty() {
                        ui.label(egui::RichText::new(&fname).small().color(p.text_muted));
                    }
                    if svg_button(ui, p, AppIcon::DocsFile, "Copiar texto").clicked() {
                        ctx.copy_text(content.clone());
                        app.status_banner = Some("Contenido copiado al portapapeles.".into());
                    }
                    if svg_primary_button(ui, p, AppIcon::DocsDownload, "Descargar").clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(format!("{base}/docs/{doc_id}/download")));
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("doc_preview_scroll")
                    .max_height(380.0)
                    .show(ui, |ui| {
                        let mut text_buf = content.clone();
                        ui.add(
                            egui::TextEdit::multiline(&mut text_buf)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .interactive(false),
                        );
                    });
            });
        if !open {
            app.doc_preview_modal = None;
        }
    }

    if let Some((doc_id, title, fname)) = fetch_text_doc {
        app.doc_preview_modal = Some((doc_id, title.clone(), fname, "Cargando documento…".into()));
        spawn_fetch_doc_text(
            &app.rt,
            app.tx.clone(),
            ctx.clone(),
            app.server_url.clone(),
            app.token.clone(),
            doc_id,
            title,
        );
    }

    if refresh && !app.offline_mode {
        spawn_fetch_docs(
            &app.rt,
            app.tx.clone(),
            ctx.clone(),
            app.server_url.clone(),
            app.token.clone(),
        );
    }
    if let Some(doc_id) = delete_doc_id {
        if app.offline_mode || app.token.is_none() {
            app.docs.retain(|d| d.id != doc_id);
        } else {
            spawn_docs_delete(
                &app.rt,
                app.tx.clone(),
                ctx,
                app.server_url.clone(),
                app.token.clone(),
                doc_id,
            );
        }
    }
}
