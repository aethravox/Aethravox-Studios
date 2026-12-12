use aethravox_core::VideoDto;
use egui::{load::Bytes, Color32, Pos2, Rect, Rounding, Stroke, Vec2};

use crate::api::{
    spawn_aextube_upload_bytes, spawn_aextube_upload_path, spawn_delete_video, spawn_fetch_videos,
    spawn_react_video, spawn_subscribe_channel, spawn_view_video, AsyncRt,
};
use crate::app::AethravoxApp;
use crate::assets::{
    ensure_remote_image, paint_svg, svg_button, svg_danger_button, svg_image, svg_primary_button,
    AppIcon, RemoteImageStatus,
};
use crate::theme::{badge_pill, card_frame, elevated_frame, segmented_tab, Palette};

#[allow(dead_code)]
enum UploadAction {
    Bytes {
        title: String,
        description: String,
        is_short: bool,
        filename: String,
        bytes: Vec<u8>,
    },
    Path {
        title: String,
        description: String,
        is_short: bool,
        path: String,
    },
}

fn format_video_size(bytes: i64) -> String {
    if bytes <= 0 {
        return "MP4".to_string();
    }
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1.0 {
        format!("{mb:.1} MB")
    } else {
        format!("{} KB", (bytes / 1024).max(1))
    }
}

fn video_format_tag(v: &VideoDto) -> &'static str {
    let m = v.mime_type.to_ascii_lowercase();
    let p = v.file_path.to_ascii_lowercase();
    if m.contains("webm") || p.ends_with(".webm") {
        "WEBM"
    } else if m.contains("quicktime") || p.ends_with(".mov") {
        "MOV"
    } else if m.contains("ogg") || p.ends_with(".ogv") {
        "OGV"
    } else {
        "MP4"
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_video_stage(
    rt: &AsyncRt,
    server_url: &str,
    token: Option<&str>,
    offline_mode: bool,
    ui: &mut egui::Ui,
    p: &Palette,
    v: &VideoDto,
    stage_size: Vec2,
    rounding: f32,
    large_play: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(stage_size, egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let stage_bg = if p.is_dark {
        Color32::from_rgb(10, 7, 18)
    } else {
        Color32::from_rgb(20, 18, 32)
    };
    ui.painter().rect_filled(rect, Rounding::same(rounding), stage_bg);

    let thumb_path = format!("/api/v1/aextube/videos/{}/thumb", v.id);
    let has_thumb = if !offline_mode && token.is_some() && v.id > 0 {
        match ensure_remote_image(
            ui.ctx(),
            rt,
            server_url,
            token,
            &thumb_path,
        ) {
            RemoteImageStatus::Ready { uri, bytes } => {
                egui::Image::from_bytes(uri, Bytes::Shared(bytes))
                    .fit_to_exact_size(rect.size())
                    .rounding(Rounding::same(rounding))
                    .paint_at(ui, rect);
                true
            }
            RemoteImageStatus::Loading => {
                let sp_rect = Rect::from_center_size(rect.center(), Vec2::splat(22.0));
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(sp_rect), |ui| {
                    ui.spinner();
                });
                false
            }
            RemoteImageStatus::Failed | RemoteImageStatus::Empty => false,
        }
    } else {
        false
    };

    if !has_thumb {
        // Fondo estilizado tipo preview de vídeo cuando no hay miniatura extraída todavía
        ui.painter().circle_filled(
            rect.center(),
            (rect.height() * 0.42).min(64.0),
            p.accent_primary.gamma_multiply(0.10),
        );
        ui.painter().circle_filled(
            Pos2::new(rect.max.x - rect.width() * 0.18, rect.min.y + rect.height() * 0.28),
            (rect.height() * 0.24).min(38.0),
            p.accent_secondary.gamma_multiply(0.09),
        );
        // Franja de película sutil superior/inferior
        let bar_col = Color32::from_rgba_unmultiplied(255, 255, 255, 16);
        ui.painter().line_segment(
            [
                Pos2::new(rect.min.x + 12.0, rect.min.y + 10.0),
                Pos2::new(rect.max.x - 12.0, rect.min.y + 10.0),
            ],
            Stroke::new(1.0_f32, bar_col),
        );
        ui.painter().line_segment(
            [
                Pos2::new(rect.min.x + 12.0, rect.max.y - 10.0),
                Pos2::new(rect.max.x - 12.0, rect.max.y - 10.0),
            ],
            Stroke::new(1.0_f32, bar_col),
        );
    }

    // Sombra inferior para legibilidad de badges
    let shade_h = (rect.height() * 0.30).min(46.0);
    let shade_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, rect.max.y - shade_h),
        rect.max,
    );
    ui.painter().rect_filled(
        shade_rect,
        Rounding {
            nw: 0.0,
            ne: 0.0,
            sw: rounding,
            se: rounding,
        },
        Color32::from_rgba_unmultiplied(6, 4, 14, 155),
    );

    // Botón central Play
    let play_r = if large_play {
        26.0_f32
    } else if resp.hovered() {
        21.0_f32
    } else {
        19.0_f32
    };
    ui.painter().circle_filled(
        rect.center(),
        play_r,
        if resp.hovered() {
            p.accent_primary
        } else {
            Color32::from_rgba_unmultiplied(12, 9, 24, 210)
        },
    );
    ui.painter().circle_stroke(
        rect.center(),
        play_r,
        Stroke::new(
            1.5_f32,
            if resp.hovered() {
                p.accent_primary
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 95)
            },
        ),
    );
    let ico_sz = if large_play { 20.0 } else { 15.0 };
    let ico_rect = Rect::from_center_size(
        Pos2::new(rect.center().x + 1.5, rect.center().y),
        Vec2::splat(ico_sz),
    );
    paint_svg(
        ui,
        ico_rect,
        AppIcon::AexTubePlay,
        if resp.hovered() {
            crate::theme::contrast_fg(p.accent_primary)
        } else {
            Color32::WHITE
        },
    );

    // Badge SHORT (arriba derecha)
    if v.is_short {
        let badge_r = Rect::from_min_size(
            Pos2::new(rect.max.x - 58.0, rect.min.y + 8.0),
            Vec2::new(50.0, 18.0),
        );
        ui.painter().rect_filled(badge_r, Rounding::same(9.0), p.accent_primary);
        ui.painter().text(
            badge_r.center(),
            egui::Align2::CENTER_CENTER,
            "SHORT",
            egui::FontId::proportional(9.5),
            crate::theme::contrast_fg(p.accent_primary),
        );
    }

    // Badge formato/tamaño (abajo derecha)
    let tag = format!("{} · {}", video_format_tag(v), format_video_size(v.size_bytes));
    let tag_w = (tag.chars().count() as f32 * 6.4 + 12.0).clamp(58.0, 128.0);
    let tag_r = Rect::from_min_size(
        Pos2::new(rect.max.x - tag_w - 8.0, rect.max.y - 24.0),
        Vec2::new(tag_w, 17.0),
    );
    ui.painter().rect_filled(
        tag_r,
        Rounding::same(5.0),
        Color32::from_rgba_unmultiplied(0, 0, 0, 185),
    );
    ui.painter().text(
        tag_r.center(),
        egui::Align2::CENTER_CENTER,
        tag,
        egui::FontId::monospace(10.0),
        Color32::from_rgb(235, 235, 245),
    );

    // Borde exterior hover
    ui.painter().rect_stroke(
        rect,
        Rounding::same(rounding),
        Stroke::new(
            if resp.hovered() { 1.4_f32 } else { 1.0_f32 },
            if resp.hovered() {
                p.accent_primary
            } else {
                p.border_subtle
            },
        ),
    );

    resp
}

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let ctx = ui.ctx().clone();
    let mut refresh = false;
    let mut react_action: Option<(i64, &'static str)> = None;
    let mut subscribe_author: Option<String> = None;
    let mut delete_id: Option<i64> = None;
    let mut select_video_id: Option<i64> = None;
    let mut close_player = false;
    let mut watch_video: Option<(i64, String, String, String)> = None;
    let mut upload_action: Option<UploadAction> = None;

    if app.aextube_upload_open {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(f) = dropped.into_iter().next() {
            if let Some(bytes) = f.bytes {
                let name = if f.name.is_empty() {
                    "video.mp4".to_string()
                } else {
                    f.name.clone()
                };
                if app.aextube_up_title.trim().is_empty() {
                    if let Some(stem) = name.rsplit_once('.').map(|(s, _)| s) {
                        app.aextube_up_title = stem.replace(['_', '-'], " ");
                    }
                }
                app.aextube_up_dropped_name = Some(name);
                app.aextube_up_dropped_bytes = Some(bytes.to_vec());
            } else if let Some(path) = f.path {
                let p_str = path.display().to_string();
                if app.aextube_up_title.trim().is_empty() {
                    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                        app.aextube_up_title = stem.replace(['_', '-'], " ");
                    }
                }
                app.aextube_up_path = p_str;
                app.aextube_up_dropped_name = None;
                app.aextube_up_dropped_bytes = None;
            }
        }
    }

    let my_id = app.hub.as_ref().map(|h| h.user.id).unwrap_or(0);
    let is_admin = app
        .hub
        .as_ref()
        .map(|h| h.user.can_access_admin)
        .unwrap_or(false);

    if let Some(active_id) = app.aextube_active_video_id {
        if !app.videos.iter().any(|v| v.id == active_id) {
            app.aextube_active_video_id = None;
        }
    }
    let rt_ref = &app.rt;
    let srv_ref = app.server_url.clone();
    let tok_ref = app.token.clone();
    let is_offline = app.offline_mode;

    egui::ScrollArea::vertical()
        .id_salt("aextube_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Cabecera y pestañas
            card_frame(p).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(svg_image(AppIcon::AexTubeLogo, 24.0, p.accent_primary));
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("aexTube").strong().size(18.0));
                        ui.label(
                            egui::RichText::new("Clips, directos grabados y Shorts de la comunidad")
                                .small()
                                .color(p.text_muted),
                        );
                    });
                });
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for (key, label) in [
                        ("all", "Explorar"),
                        ("videos", "Vídeos"),
                        ("shorts", "Shorts"),
                        ("subs", "Suscripciones"),
                    ] {
                        if segmented_tab(ui, p, app.aextube_filter == key, label).clicked() {
                            app.aextube_filter = key.to_string();
                        }
                    }
                    let (up_ico, up_lbl) = if app.aextube_upload_open {
                        (AppIcon::ShellClose, "Cerrar subida")
                    } else {
                        (AppIcon::DocsUpload, "Subir vídeo")
                    };
                    if svg_button(ui, p, up_ico, up_lbl).clicked() {
                        app.aextube_upload_open = !app.aextube_upload_open;
                    }
                    if svg_button(ui, p, AppIcon::ShellRefresh, "Actualizar").clicked() {
                        refresh = true;
                    }
                });
                ui.add_space(8.0);
                ui.add(
                    egui::TextEdit::singleline(&mut app.aextube_search)
                        .margin(egui::Margin::symmetric(10.0, 7.0))
                        .desired_width(ui.available_width().min(420.0))
                        .hint_text("Buscar vídeos o creadores…"),
                );
            });

            // Caja de subida
            if app.aextube_upload_open {
                ui.add_space(8.0);
                elevated_frame(p).show(ui, |ui| {
                    ui.label(egui::RichText::new("Subir nuevo vídeo a aexTube").strong());
                    ui.add_space(6.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut app.aextube_up_title)
                            .margin(egui::Margin::symmetric(10.0, 7.0))
                            .desired_width(ui.available_width().min(480.0))
                            .hint_text("Título del vídeo…"),
                    );
                    ui.add(
                        egui::TextEdit::multiline(&mut app.aextube_up_desc)
                            .desired_rows(2)
                            .desired_width(ui.available_width().min(480.0))
                            .hint_text("Descripción (opcional)…"),
                    );
                    ui.checkbox(&mut app.aextube_up_is_short, "Es un Short");

                    ui.label(
                        egui::RichText::new(
                            "Arrastra aquí un archivo .mp4 / .webm / .mov / .ogv (máx. 20 MB)",
                        )
                        .small()
                        .color(p.accent_secondary),
                    );

                    if let Some(name) = app.aextube_up_dropped_name.clone() {
                        let mb = app
                            .aextube_up_dropped_bytes
                            .as_ref()
                            .map(|b| b.len() as f64 / (1024.0 * 1024.0))
                            .unwrap_or(0.0);
                        ui.horizontal_wrapped(|ui| {
                            badge_pill(
                                ui,
                                &format!("📎 {name} ({mb:.2} MB)"),
                                p.success.gamma_multiply(0.18),
                                p.success,
                            );
                            if ui.small_button("Quitar").clicked() {
                                app.aextube_up_dropped_name = None;
                                app.aextube_up_dropped_bytes = None;
                            }
                        });
                    } else {
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            ui.add(
                                egui::TextEdit::singleline(&mut app.aextube_up_path)
                                    .margin(egui::Margin::symmetric(10.0, 7.0))
                                    .desired_width(ui.available_width().min(480.0))
                                    .hint_text("O escribe/pega la ruta local del vídeo…"),
                            );
                        }
                    }

                    ui.add_space(4.0);
                    let pub_lbl = if app.aextube_up_busy {
                        "Subiendo…"
                    } else {
                        "Publicar"
                    };
                    if svg_primary_button(ui, p, AppIcon::DocsUpload, pub_lbl).clicked()
                        && !app.aextube_up_busy
                    {
                        let title = app.aextube_up_title.trim().to_string();
                        if title.is_empty() {
                            app.aextube_error = Some("El título es obligatorio.".into());
                        } else if app.offline_mode || app.token.is_none() {
                            app.aextube_error = Some(
                                "Inicia sesión conectado al servidor para publicar vídeos.".into(),
                            );
                        } else if let (Some(fname), Some(bytes)) = (
                            app.aextube_up_dropped_name.clone(),
                            app.aextube_up_dropped_bytes.clone(),
                        ) {
                            upload_action = Some(UploadAction::Bytes {
                                title,
                                description: app.aextube_up_desc.trim().to_string(),
                                is_short: app.aextube_up_is_short,
                                filename: fname,
                                bytes,
                            });
                        } else if !app.aextube_up_path.trim().is_empty() {
                            upload_action = Some(UploadAction::Path {
                                title,
                                description: app.aextube_up_desc.trim().to_string(),
                                is_short: app.aextube_up_is_short,
                                path: app.aextube_up_path.trim().to_string(),
                            });
                        } else {
                            app.aextube_error = Some(
                                "Arrastra un archivo de vídeo o indica la ruta local.".into(),
                            );
                        }
                    }
                });
            }

            if let Some(err) = &app.aextube_error {
                ui.add_space(6.0);
                ui.label(egui::RichText::new(err).small().color(p.danger));
            }

            // Reproductor / Previsualizador principal (cuando hay vídeo seleccionado)
            if let Some(active_id) = app.aextube_active_video_id {
                if let Some(v) = app.videos.iter().find(|x| x.id == active_id).cloned() {
                    ui.add_space(10.0);
                    elevated_frame(p).show(ui, |ui| {
                        let stage_w = (ui.available_width()).clamp(220.0, 860.0);
                        let stage_h = (stage_w * (9.0 / 16.0)).clamp(170.0, 390.0);
                        let stage_resp = paint_video_stage(
                            rt_ref,
                            &srv_ref,
                            tok_ref.as_deref(),
                            is_offline,
                            ui,
                            p,
                            &v,
                            Vec2::new(stage_w, stage_h),
                            12.0_f32,
                            true,
                        );
                        if stage_resp
                            .on_hover_text("Clic para reproducir vídeo")
                            .clicked()
                        {
                            watch_video =
                                Some((v.id, v.title.clone(), v.author.clone(), v.file_path.clone()));
                        }

                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            if v.is_short {
                                badge_pill(
                                    ui,
                                    "SHORT",
                                    p.accent_primary.gamma_multiply(0.18),
                                    p.accent_primary,
                                );
                            }
                            ui.label(egui::RichText::new(&v.title).strong().size(17.5));
                        });
                        ui.label(
                            egui::RichText::new(format!(
                                "Por {} · {} suscriptores · {} vistas · {}",
                                v.author, v.channel_subscribers, v.views, v.created_at
                            ))
                            .small()
                            .color(p.text_muted),
                        );
                        if !v.description.is_empty() {
                            ui.add_space(4.0);
                            ui.label(egui::RichText::new(&v.description).small());
                        }
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if svg_primary_button(ui, p, AppIcon::AexTubePlay, "Reproducir vídeo")
                                .clicked()
                            {
                                watch_video = Some((
                                    v.id,
                                    v.title.clone(),
                                    v.author.clone(),
                                    v.file_path.clone(),
                                ));
                            }
                            let liked = v.user_reaction.as_deref() == Some("like");
                            let disliked = v.user_reaction.as_deref() == Some("dislike");
                            if svg_button(
                                ui,
                                p,
                                AppIcon::AexTubeThumbsUp,
                                &if liked {
                                    format!("{} ✓", v.likes)
                                } else {
                                    format!("{}", v.likes)
                                },
                            )
                            .clicked()
                            {
                                react_action = Some((v.id, "like"));
                            }
                            if svg_button(
                                ui,
                                p,
                                AppIcon::AexTubeThumbsDown,
                                &if disliked {
                                    format!("{} ✓", v.dislikes)
                                } else {
                                    format!("{}", v.dislikes)
                                },
                            )
                            .clicked()
                            {
                                react_action = Some((v.id, "dislike"));
                            }
                            let (sub_ico, sub_label) = if v.subscribed {
                                (AppIcon::ShellCheck, "Suscrito")
                            } else {
                                (AppIcon::AexTubeBell, "Suscribirse")
                            };
                            if svg_button(ui, p, sub_ico, sub_label).clicked() {
                                subscribe_author = Some(v.author.clone());
                            }
                            if (v.user_id == my_id || is_admin)
                                && svg_danger_button(ui, p, AppIcon::ShellTrash, "Eliminar")
                                    .clicked()
                            {
                                delete_id = Some(v.id);
                            }
                            if svg_button(ui, p, AppIcon::ShellClose, "Cerrar").clicked() {
                                close_player = true;
                            }
                        });
                    });
                }
            }

            // Grid de vídeos
            ui.add_space(10.0);
            let q = app.aextube_search.trim().to_ascii_lowercase();
            let list: Vec<_> = app
                .videos
                .iter()
                .filter(|v| match app.aextube_filter.as_str() {
                    "videos" => !v.is_short,
                    "shorts" => v.is_short,
                    "subs" => v.subscribed,
                    _ => true,
                })
                .filter(|v| {
                    q.is_empty()
                        || v.title.to_ascii_lowercase().contains(&q)
                        || v.author.to_ascii_lowercase().contains(&q)
                        || v.description.to_ascii_lowercase().contains(&q)
                })
                .cloned()
                .collect();

            if list.is_empty() {
                card_frame(p).show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("No hay vídeos publicados en esta categoría todavía.")
                            .color(p.text_muted),
                    );
                });
                return;
            }

            let avail_w = ui.available_width().max(240.0);
            let cols = if app.aextube_filter == "shorts" {
                if avail_w >= 860.0 {
                    4
                } else if avail_w >= 580.0 {
                    3
                } else if avail_w >= 380.0 {
                    2
                } else {
                    1
                }
            } else if avail_w >= 880.0 {
                3
            } else if avail_w >= 540.0 {
                2
            } else {
                1
            };
            let gap = 14.0_f32;
            let card_w = ((avail_w - gap * (cols as f32 - 1.0)) / cols as f32).max(170.0);
            let is_shorts_grid = app.aextube_filter == "shorts";

            for row in list.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for v in row {
                        let is_selected = app.aextube_active_video_id == Some(v.id);
                        let card_inner_w = (card_w - 20.0).max(140.0);
                        let thumb_h = if is_shorts_grid {
                            (card_inner_w * 1.32).clamp(160.0, 290.0)
                        } else {
                            (card_inner_w * (9.0 / 16.0)).clamp(108.0, 190.0)
                        };

                        egui::Frame::none()
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(
                                if is_selected { 1.5_f32 } else { 1.0_f32 },
                                if is_selected {
                                    p.accent_primary
                                } else {
                                    p.border_subtle
                                },
                            ))
                            .rounding(Rounding::same(12.0_f32))
                            .inner_margin(egui::Margin::same(10.0))
                            .show(ui, |ui| {
                                ui.set_width(card_inner_w);
                                ui.vertical(|ui| {
                                    let thumb_resp = paint_video_stage(
                                        rt_ref,
                                        &srv_ref,
                                        tok_ref.as_deref(),
                                        is_offline,
                                        ui,
                                        p,
                                        v,
                                        Vec2::new(card_inner_w, thumb_h),
                                        8.0_f32,
                                        false,
                                    );
                                    if thumb_resp.double_clicked() {
                                        watch_video = Some((
                                            v.id,
                                            v.title.clone(),
                                            v.author.clone(),
                                            v.file_path.clone(),
                                        ));
                                    } else if thumb_resp
                                        .on_hover_text("Clic para abrir reproductor / Doble clic para reproducir")
                                        .clicked()
                                    {
                                        select_video_id = Some(v.id);
                                    }

                                    ui.add_space(6.0);
                                    let title_btn = ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&v.title)
                                                .strong()
                                                .size(14.5)
                                                .color(if is_selected {
                                                    p.accent_primary
                                                } else {
                                                    p.text_primary
                                                }),
                                        )
                                        .truncate()
                                        .sense(egui::Sense::click()),
                                    );
                                    if title_btn.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if title_btn.clicked() {
                                        select_video_id = Some(v.id);
                                    }

                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} · {} 👍 · {} vistas",
                                            v.author, v.likes, v.views
                                        ))
                                        .small()
                                        .color(p.text_muted),
                                    );
                                });
                            });
                    }
                });
                ui.add_space(gap);
            }
        });

    if close_player {
        app.aextube_active_video_id = None;
    }
    if let Some(vid) = select_video_id {
        let already = app.aextube_active_video_id == Some(vid);
        app.aextube_active_video_id = Some(vid);
        if !already && !app.offline_mode {
            spawn_view_video(&app.rt, app.server_url.clone(), app.token.clone(), vid);
        }
    }

    if let Some(act) = upload_action {
        app.aextube_up_busy = true;
        app.aextube_error = None;
        match act {
            UploadAction::Bytes {
                title,
                description,
                is_short,
                filename,
                bytes,
            } => {
                spawn_aextube_upload_bytes(
                    &app.rt,
                    app.tx.clone(),
                    ctx.clone(),
                    app.server_url.clone(),
                    app.token.clone(),
                    title,
                    description,
                    is_short,
                    filename,
                    String::new(),
                    bytes,
                );
            }
            UploadAction::Path {
                title,
                description,
                is_short,
                path,
            } => {
                spawn_aextube_upload_path(
                    &app.rt,
                    app.tx.clone(),
                    ctx.clone(),
                    app.server_url.clone(),
                    app.token.clone(),
                    title,
                    description,
                    is_short,
                    path,
                );
            }
        }
    }
    if refresh && !app.offline_mode {
        spawn_fetch_videos(
            &app.rt,
            app.tx.clone(),
            ctx.clone(),
            app.server_url.clone(),
            app.token.clone(),
        );
    }
    if let Some((vid, kind)) = react_action {
        if !app.offline_mode && app.token.is_some() {
            spawn_react_video(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                vid,
                kind,
            );
        }
    }
    if let Some(author) = subscribe_author {
        if !app.offline_mode && app.token.is_some() {
            spawn_subscribe_channel(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                author,
            );
        }
    }
    if let Some(vid) = delete_id {
        if !app.offline_mode && app.token.is_some() {
            spawn_delete_video(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                vid,
            );
        }
    }
    if let Some((vid, title, author, path)) = watch_video {
        let base = app.server_url.trim_end_matches('/');
        let url = if path.starts_with("http") {
            path
        } else {
            format!("{base}{path}")
        };
        if !app.offline_mode {
            spawn_view_video(&app.rt, app.server_url.clone(), app.token.clone(), vid);
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::wasm_embed::open_video(&title, &author, &url);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&title, &author);
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
    }
}
