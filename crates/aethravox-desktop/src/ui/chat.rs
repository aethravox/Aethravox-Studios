use aethravox_core::{
    ChatGroupManageDto, CreateGroupRankRequest, CreateGroupRequest, UpdateGroupInfoRequest,
};
use egui::{Rounding, Stroke};

use crate::api::{
    spawn_chat_bulk_delete, spawn_chat_group_add_member, spawn_chat_group_assign_rank,
    spawn_chat_group_create_rank, spawn_chat_group_delete_rank, spawn_chat_group_image_bytes,
    spawn_chat_group_image_path, spawn_chat_group_leave, spawn_chat_group_manage,
    spawn_chat_group_remove_member, spawn_chat_group_transfer, spawn_chat_group_update_info,
    spawn_chat_message_info, spawn_chat_upload_media_bytes, spawn_chat_upload_media_path,
    spawn_create_group, spawn_delete_message, spawn_edit_message, spawn_fetch_public_profile,
    spawn_start_dm, AsyncRt,
};
use crate::app::AethravoxApp;
use crate::assets::{
    is_image_filename_or_mime, local_image_preview, remote_image_preview, svg_button,
    svg_danger_button, svg_image, svg_primary_button, svg_square_button, AppIcon,
};
use crate::theme::{
    avatar_badge, badge_pill, contrast_fg, danger_button, elevated_frame, paint_ambient_glow,
    parse_hex_color, primary_button, secondary_button, segmented_tab, Palette,
};

enum GroupAction {
    FetchManage(i64),
    UpdateInfo {
        conv_id: i64,
        req: UpdateGroupInfoRequest,
    },
    AddMember {
        conv_id: i64,
        username: String,
    },
    RemoveMember {
        conv_id: i64,
        user_id: i64,
    },
    AssignRank {
        conv_id: i64,
        user_id: i64,
        rank_id: i64,
    },
    CreateRank {
        conv_id: i64,
        req: CreateGroupRankRequest,
    },
    DeleteRank {
        conv_id: i64,
        rank_id: i64,
    },
    TransferOwner {
        conv_id: i64,
        new_owner_id: i64,
    },
    LeaveGroup(i64),
}

#[allow(dead_code)]
enum ChatMediaAction {
    UploadBytes {
        conv_id: i64,
        is_image: bool,
        filename: String,
        bytes: Vec<u8>,
    },
    UploadPath {
        conv_id: i64,
        is_image: bool,
        path: String,
    },
    GroupImageBytes {
        conv_id: i64,
        filename: String,
        bytes: Vec<u8>,
    },
    GroupImagePath {
        conv_id: i64,
        path: String,
    },
}

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let ctx = ui.ctx().clone();
    let mut clicked_conv: Option<i64> = None;
    let mut send_requested = false;
    let mut start_dm: Option<String> = None;
    let mut create_group: Option<CreateGroupRequest> = None;
    let mut edit_msg: Option<(i64, String)> = None;
    let mut delete_msg: Option<i64> = None;
    let mut info_msg: Option<i64> = None;
    let mut bulk_delete_ids: Option<Vec<i64>> = None;
    let mut group_action: Option<GroupAction> = None;
    let mut media_action: Option<ChatMediaAction> = None;
    let mut view_profile_user: Option<String> = None;
    let mut open_media_url: Option<String> = None;
    let mut open_lightbox: Option<(String, String)> = None;
    let mut start_call_mode: Option<(i64, String, &'static str)> = None;
    let mut hangup_call = false;

    if app.active_conv_id != 0 {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(f) = dropped.into_iter().next() {
            if app.chat_group_panel {
                if let Some(bytes) = f.bytes {
                    let name = if f.name.is_empty() {
                        "grupo.png".to_string()
                    } else {
                        f.name.clone()
                    };
                    app.chat_group_img_dropped_name = Some(name);
                    app.chat_group_img_dropped_bytes = Some(bytes.to_vec());
                } else if let Some(path) = f.path {
                    app.chat_group_img_path = path.display().to_string();
                    app.chat_group_img_dropped_name = None;
                    app.chat_group_img_dropped_bytes = None;
                }
            } else {
                let mime = f.mime.clone();
                if let Some(bytes) = f.bytes {
                    let looks_img = is_image_filename_or_mime(&f.name, &mime)
                        || bytes.starts_with(b"\x89PNG\r\n\x1a\n")
                        || bytes.starts_with(&[0xFF, 0xD8, 0xFF])
                        || bytes.starts_with(b"GIF8")
                        || (bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP");
                    app.chat_attach_is_image = looks_img;
                    let name = if f.name.is_empty() {
                        if looks_img {
                            "imagen.png".to_string()
                        } else {
                            "archivo.bin".to_string()
                        }
                    } else {
                        f.name.clone()
                    };
                    app.chat_attach_dropped_name = Some(name);
                    app.chat_attach_dropped_bytes = Some(bytes.to_vec());
                    app.chat_attach_open = true;
                } else if let Some(path) = f.path {
                    let path_str = path.display().to_string();
                    app.chat_attach_is_image = is_image_filename_or_mime(&path_str, &mime);
                    app.chat_attach_path = path_str;
                    app.chat_attach_dropped_name = None;
                    app.chat_attach_dropped_bytes = None;
                    app.chat_attach_open = true;
                }
            }
        }
    }

    let mobile = app.is_mobile_layout(&ctx);
    let avail = ui.available_size();
    let shell_w = avail.x.max(280.0);
    let shell_h = avail.y.max(260.0);

    egui::Frame::none()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(14.0))
        .inner_margin(egui::Margin::same(0.0))
        .show(ui, |ui| {
            ui.set_min_size(egui::vec2(shell_w, shell_h));
            ui.set_max_width(shell_w);
            ui.set_max_height(shell_h);

            if mobile {
                if !app.mobile_detail_open {
                    show_conv_list(
                        app,
                        ui,
                        p,
                        shell_w,
                        shell_h,
                        true,
                        &mut clicked_conv,
                        &mut start_dm,
                        &mut create_group,
                    );
                } else {
                    show_chat_pane(
                        app,
                        ui,
                        p,
                        shell_w,
                        shell_h,
                        true,
                        &mut send_requested,
                        &mut edit_msg,
                        &mut delete_msg,
                        &mut info_msg,
                        &mut bulk_delete_ids,
                        &mut group_action,
                        &mut media_action,
                        &mut view_profile_user,
                        &mut open_media_url,
                        &mut open_lightbox,
                        &mut start_call_mode,
                        &mut hangup_call,
                    );
                }
            } else {
                let left_w = (shell_w * 0.29).clamp(245.0, 300.0);
                let right_w = (shell_w - left_w).max(260.0);
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.horizontal(|ui| {
                    let rail_resp = ui
                        .allocate_ui_with_layout(
                            egui::vec2(left_w, shell_h),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                show_conv_list(
                                    app,
                                    ui,
                                    p,
                                    left_w,
                                    shell_h,
                                    false,
                                    &mut clicked_conv,
                                    &mut start_dm,
                                    &mut create_group,
                                );
                            },
                        )
                        .response;

                    let div_x = rail_resp.rect.max.x;
                    ui.painter().line_segment(
                        [
                            egui::pos2(div_x, rail_resp.rect.min.y),
                            egui::pos2(div_x, rail_resp.rect.max.y),
                        ],
                        Stroke::new(1.0_f32, p.border_subtle),
                    );

                    ui.allocate_ui_with_layout(
                        egui::vec2(right_w, shell_h),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            show_chat_pane(
                                app,
                                ui,
                                p,
                                right_w,
                                shell_h,
                                false,
                                &mut send_requested,
                                &mut edit_msg,
                                &mut delete_msg,
                                &mut info_msg,
                                &mut bulk_delete_ids,
                                &mut group_action,
                                &mut media_action,
                                &mut view_profile_user,
                                &mut open_media_url,
                                &mut open_lightbox,
                                &mut start_call_mode,
                                &mut hangup_call,
                            );
                        },
                    );
                });
            }
        });

    if let Some((title, url)) = open_lightbox {
        app.image_lightbox_modal = Some((title, url));
    }
    if let Some(url) = open_media_url {
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }
    if let Some((cid, pname, mode)) = start_call_mode {
        app.launch_webrtc_call(&ctx, cid, &pname, mode, "caller", None);
    }
    if hangup_call {
        app.hangup_active_call();
    }
    if let Some(id) = clicked_conv {
        app.mobile_detail_open = true;
        app.chat_open_conversation(&ctx, id);
    }
    if send_requested {
        app.chat_send_draft(&ctx);
    }
    if let Some((msg_id, new_body)) = edit_msg {
        if app.offline_mode || app.token.is_none() {
            if let Some(m) = app.chat_messages.iter_mut().find(|m| m.id == msg_id) {
                m.content = format!("{new_body} (editado)");
            }
        } else {
            spawn_edit_message(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                app.active_conv_id,
                msg_id,
                new_body,
            );
        }
    }
    if let Some(msg_id) = delete_msg {
        if app.offline_mode || app.token.is_none() {
            if let Some(m) = app.chat_messages.iter_mut().find(|m| m.id == msg_id) {
                m.content = "🚫 Mensaje eliminado".to_string();
            }
        } else {
            spawn_delete_message(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                app.active_conv_id,
                msg_id,
            );
        }
    }
    if let Some(msg_id) = info_msg {
        if app.offline_mode || app.token.is_none() {
            app.status_banner =
                Some("Información detallada de mensajes disponible en modo conectado.".into());
        } else {
            spawn_chat_message_info(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                msg_id,
            );
        }
    }
    if let Some(ids) = bulk_delete_ids {
        if app.offline_mode || app.token.is_none() {
            for m in &mut app.chat_messages {
                if ids.contains(&m.id) {
                    m.content = "🚫 Mensaje eliminado".to_string();
                }
            }
            app.chat_select_mode = false;
            app.chat_selected_ids.clear();
        } else {
            spawn_chat_bulk_delete(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                ids,
            );
        }
    }
    if let Some(username) = start_dm {
        if !app.offline_mode && app.token.is_some() {
            spawn_start_dm(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                username,
            );
        }
    }
    if let Some(req) = create_group {
        if !app.offline_mode && app.token.is_some() {
            spawn_create_group(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                req,
            );
        }
    }
    if let Some(username) = view_profile_user {
        if app.offline_mode || app.token.is_none() {
            app.status_banner = Some("Conecta al servidor para ver perfiles públicos.".into());
        } else {
            spawn_fetch_public_profile(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                username,
            );
        }
    }
    if let Some(act) = media_action {
        if app.offline_mode || app.token.is_none() {
            app.status_banner =
                Some("La subida de archivos e imágenes requiere conexión con el servidor.".into());
        } else {
            match act {
                ChatMediaAction::UploadBytes {
                    conv_id,
                    is_image,
                    filename,
                    bytes,
                } => {
                    app.chat_attach_busy = true;
                    spawn_chat_upload_media_bytes(
                        &app.rt,
                        app.tx.clone(),
                        ctx.clone(),
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        is_image,
                        filename,
                        String::new(),
                        bytes,
                    );
                }
                ChatMediaAction::UploadPath {
                    conv_id,
                    is_image,
                    path,
                } => {
                    app.chat_attach_busy = true;
                    spawn_chat_upload_media_path(
                        &app.rt,
                        app.tx.clone(),
                        ctx.clone(),
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        is_image,
                        path,
                    );
                }
                ChatMediaAction::GroupImageBytes {
                    conv_id,
                    filename,
                    bytes,
                } => {
                    spawn_chat_group_image_bytes(
                        &app.rt,
                        app.tx.clone(),
                        ctx.clone(),
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        filename,
                        String::new(),
                        bytes,
                    );
                }
                ChatMediaAction::GroupImagePath { conv_id, path } => {
                    spawn_chat_group_image_path(
                        &app.rt,
                        app.tx.clone(),
                        ctx.clone(),
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        path,
                    );
                }
            }
        }
    }
    if let Some(act) = group_action {
        if app.offline_mode || app.token.is_none() {
            app.status_banner =
                Some("Gestión completa de grupos disponible en modo conectado.".into());
        } else {
            match act {
                GroupAction::FetchManage(cid) => {
                    spawn_chat_group_manage(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        cid,
                    );
                }
                GroupAction::UpdateInfo { conv_id, req } => {
                    spawn_chat_group_update_info(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        req,
                    );
                }
                GroupAction::AddMember { conv_id, username } => {
                    spawn_chat_group_add_member(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        username,
                    );
                }
                GroupAction::RemoveMember { conv_id, user_id } => {
                    spawn_chat_group_remove_member(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        user_id,
                    );
                }
                GroupAction::AssignRank {
                    conv_id,
                    user_id,
                    rank_id,
                } => {
                    spawn_chat_group_assign_rank(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        user_id,
                        rank_id,
                    );
                }
                GroupAction::CreateRank { conv_id, req } => {
                    spawn_chat_group_create_rank(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        req,
                    );
                }
                GroupAction::DeleteRank { conv_id, rank_id } => {
                    spawn_chat_group_delete_rank(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        rank_id,
                    );
                }
                GroupAction::TransferOwner {
                    conv_id,
                    new_owner_id,
                } => {
                    spawn_chat_group_transfer(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        conv_id,
                        new_owner_id,
                    );
                }
                GroupAction::LeaveGroup(cid) => {
                    spawn_chat_group_leave(
                        &app.rt,
                        app.tx.clone(),
                        ctx,
                        app.server_url.clone(),
                        app.token.clone(),
                        cid,
                    );
                }
            }
        }
    }
}

fn resolve_media_url(server_url: &str, raw_url: &str) -> String {
    let trimmed = raw_url.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else if trimmed.starts_with('/') {
        format!("{}{}", server_url.trim_end_matches('/'), trimmed)
    } else {
        format!("{}/{}", server_url.trim_end_matches('/'), trimmed)
    }
}

fn is_media_message(content: &str) -> bool {
    content.starts_with("[IMG]")
        || content.starts_with("[IMAGE]")
        || content.starts_with("[VOICE]")
        || content.starts_with("[FILE]")
}

fn render_message_content(
    ui: &mut egui::Ui,
    rt: &AsyncRt,
    p: &Palette,
    server_url: &str,
    token: Option<&str>,
    content: &str,
    open_media_url: &mut Option<String>,
    open_lightbox: &mut Option<(String, String)>,
) {
    if let Some(url) = content
        .strip_prefix("[IMG]")
        .or_else(|| content.strip_prefix("[IMAGE]"))
    {
        let resolved = resolve_media_url(server_url, url);
        let img_resp = remote_image_preview(
            ui,
            rt,
            server_url,
            token,
            &resolved,
            egui::vec2(260.0, 210.0),
            10.0_f32,
            p,
        );
        if let Some(resp) = img_resp {
            if resp.hovered() {
                ui.painter().rect_stroke(
                    resp.rect,
                    Rounding::same(10.0_f32),
                    Stroke::new(1.5_f32, p.accent_primary.gamma_multiply(0.85)),
                );
            }
            if resp.on_hover_text("Clic para ampliar").clicked() {
                *open_lightbox = Some(("Imagen en chat".to_string(), resolved));
            }
        }
    } else if let Some(rest) = content.strip_prefix("[VOICE]") {
        let (url, dur) = rest.rsplit_once(':').unwrap_or((rest, ""));
        egui::Frame::none()
            .fill(p.bg_base)
            .stroke(Stroke::new(1.0_f32, p.border_subtle))
            .rounding(Rounding::same(10.0))
            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(svg_image(AppIcon::ChatMic, 16.0, p.accent_primary));
                    let lbl = if dur.trim().is_empty() {
                        "Nota de voz".to_string()
                    } else {
                        format!("Nota de voz ({}s)", dur.trim())
                    };
                    ui.label(egui::RichText::new(lbl).strong().small());
                    if svg_button(ui, p, AppIcon::AexTubePlay, "Escuchar").clicked() {
                        *open_media_url = Some(resolve_media_url(server_url, url));
                    }
                });
            });
    } else if let Some(rest) = content.strip_prefix("[FILE]") {
        let parts: Vec<&str> = rest.splitn(4, ':').collect();
        let url = parts.first().copied().unwrap_or(rest);
        let mime = parts.get(2).copied().unwrap_or("");
        let name = parts
            .get(1)
            .copied()
            .filter(|s| !s.is_empty())
            .unwrap_or("Archivo");
        let size_label = parts
            .get(3)
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|b| {
                if b >= 1024 * 1024 {
                    format!(" ({:.1} MB)", b as f64 / (1024.0 * 1024.0))
                } else {
                    format!(" ({} KB)", (b / 1024).max(1))
                }
            })
            .unwrap_or_default();
        let resolved = resolve_media_url(server_url, url);
        if is_image_filename_or_mime(name, mime) || is_image_filename_or_mime(url, mime) {
            if let Some(resp) = remote_image_preview(
                ui,
                rt,
                server_url,
                token,
                &resolved,
                egui::vec2(240.0, 180.0),
                10.0_f32,
                p,
            ) {
                if resp
                    .on_hover_text(format!("{name}{size_label} · Clic para ampliar"))
                    .clicked()
                {
                    *open_lightbox = Some((name.to_string(), resolved.clone()));
                }
            }
        }
        egui::Frame::none()
            .fill(p.bg_base)
            .stroke(Stroke::new(1.0_f32, p.border_subtle))
            .rounding(Rounding::same(10.0))
            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(svg_image(AppIcon::DocsFile, 16.0, p.accent_secondary));
                    ui.label(egui::RichText::new(format!("{name}{size_label}")).strong().small());
                    if svg_button(ui, p, AppIcon::DocsDownload, "Descargar").clicked() {
                        *open_media_url = Some(resolved);
                    }
                });
            });
    } else {
        ui.label(content);
    }
}

#[allow(clippy::too_many_arguments)]
fn show_conv_list(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    width: f32,
    height: f32,
    mobile: bool,
    clicked_conv: &mut Option<i64>,
    start_dm: &mut Option<String>,
    create_group: &mut Option<CreateGroupRequest>,
) {
    let rounding = if mobile {
        Rounding::same(14.0)
    } else {
        Rounding {
            nw: 14.0,
            ne: 0.0,
            sw: 14.0,
            se: 0.0,
        }
    };

    egui::Frame::none()
        .fill(p.bg_base)
        .rounding(rounding)
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_min_size(egui::vec2((width - 28.0).max(160.0), (height - 28.0).max(180.0)));
            ui.set_max_width((width - 28.0).max(160.0));
            ui.set_max_height((height - 28.0).max(180.0));
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);

            ui.horizontal(|ui| {
                let (ico_r, _) =
                    ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    ico_r,
                    Rounding::same(7.0),
                    p.accent_primary.gamma_multiply(0.14),
                );
                ui.put(ico_r.shrink(5.0), svg_image(AppIcon::ChatBubble, 16.0, p.accent_primary));
                ui.label(egui::RichText::new("Mensajes").heading().strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let clicked = if app.chat_new_panel {
                        svg_button(ui, p, AppIcon::ShellClose, "Cerrar").clicked()
                    } else {
                        svg_primary_button(ui, p, AppIcon::ShellPlus, "Nuevo").clicked()
                    };
                    if clicked {
                        app.chat_new_panel = !app.chat_new_panel;
                    }
                });
            });

            if app.chat_new_panel {
                elevated_frame(p).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    ui.label(egui::RichText::new("Mensaje directo").strong().small());
                    ui.horizontal(|ui| {
                        let dm_w = (ui.available_width() - 68.0).max(90.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut app.chat_dm_username)
                                .margin(egui::Margin::symmetric(8.0, 6.0))
                                .desired_width(dm_w)
                                .hint_text("@usuario"),
                        );
                        if secondary_button(ui, p, "Abrir").clicked()
                            && !app.chat_dm_username.trim().is_empty()
                        {
                            *start_dm = Some(app.chat_dm_username.trim().to_string());
                            app.chat_dm_username.clear();
                            app.chat_new_panel = false;
                        }
                    });
                    ui.separator();
                    ui.label(egui::RichText::new("Nuevo grupo").strong().small());
                    ui.add(
                        egui::TextEdit::singleline(&mut app.chat_group_name)
                            .margin(egui::Margin::symmetric(8.0, 6.0))
                            .desired_width(f32::INFINITY)
                            .hint_text("Nombre del grupo"),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut app.chat_group_desc)
                            .margin(egui::Margin::symmetric(8.0, 6.0))
                            .desired_width(f32::INFINITY)
                            .hint_text("Descripción (opcional)"),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut app.chat_group_members)
                            .margin(egui::Margin::symmetric(8.0, 6.0))
                            .desired_width(f32::INFINITY)
                            .hint_text("Miembros: user1, user2"),
                    );
                    if primary_button(ui, p, "Crear grupo").clicked()
                        && !app.chat_group_name.trim().is_empty()
                    {
                        let members = app
                            .chat_group_members
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        *create_group = Some(CreateGroupRequest {
                            name: app.chat_group_name.trim().to_string(),
                            description: Some(app.chat_group_desc.trim().to_string()),
                            members,
                        });
                        app.chat_group_name.clear();
                        app.chat_group_desc.clear();
                        app.chat_group_members.clear();
                        app.chat_new_panel = false;
                    }
                });
            }

            let sep_y = ui.cursor().min.y;
            let sep_x0 = ui.cursor().min.x;
            ui.painter().line_segment(
                [
                    egui::pos2(sep_x0, sep_y),
                    egui::pos2(sep_x0 + ui.available_width(), sep_y),
                ],
                Stroke::new(1.0_f32, p.border_subtle),
            );
            ui.add_space(4.0);

            egui::ScrollArea::vertical()
                .id_salt("chat_convs")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.conversations.is_empty() {
                        ui.add_space(16.0);
                        egui::Frame::none()
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(egui::Margin::same(12.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(
                                        "No tienes conversaciones todavía. Pulsa \"+ Nuevo\" para abrir un chat o grupo.",
                                    )
                                    .small()
                                    .color(p.text_muted),
                                );
                            });
                        return;
                    }

                    for c in &app.conversations {
                        let active = c.id == app.active_conv_id;
                        let frame_resp = egui::Frame::none()
                            .fill(if active { p.bg_surface } else { p.bg_base })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if active {
                                    p.accent_primary.gamma_multiply(0.75)
                                } else {
                                    egui::Color32::TRANSPARENT
                                },
                            ))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 9.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let av_c = if c.is_group {
                                        p.accent_secondary
                                    } else {
                                        p.accent_primary
                                    };
                                    avatar_badge(ui, &c.title, av_c, 36.0, p);
                                    ui.add_space(4.0);
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if c.unread_count > 0 {
                                                    badge_pill(
                                                        ui,
                                                        &c.unread_count.to_string(),
                                                        p.accent_primary,
                                                        contrast_fg(p.accent_primary),
                                                    );
                                                }
                                                ui.with_layout(
                                                    egui::Layout::left_to_right(egui::Align::Center),
                                                    |ui| {
                                                        ui.add(
                                                            egui::Label::new(
                                                                egui::RichText::new(&c.title)
                                                                    .strong()
                                                                    .color(p.text_primary),
                                                            )
                                                            .truncate(),
                                                        );
                                                    },
                                                );
                                            },
                                        );
                                        let preview = if c.last_message.trim().is_empty() {
                                            if c.is_group {
                                                "Grupo creado"
                                            } else {
                                                "Sin mensajes aún"
                                            }
                                        } else {
                                            c.last_message.as_str()
                                        };
                                        ui.add(
                                            egui::Label::new(
                                                egui::RichText::new(preview)
                                                    .small()
                                                    .color(p.text_muted),
                                            )
                                            .truncate(),
                                        );
                                    });
                                });
                            });

                        let resp = frame_resp.response.interact(egui::Sense::click());
                        if active {
                            let r = resp.rect;
                            let bar = egui::Rect::from_min_size(
                                egui::pos2(r.min.x + 2.0, r.min.y + 8.0),
                                egui::vec2(3.0, (r.height() - 16.0).max(8.0)),
                            );
                            ui.painter().rect_filled(bar, Rounding::same(2.0), p.accent_primary);
                        } else if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            ui.painter().rect_stroke(
                                resp.rect,
                                Rounding::same(10.0),
                                Stroke::new(1.0_f32, p.border_subtle),
                            );
                        }
                        if resp.clicked() {
                            *clicked_conv = Some(c.id);
                        }
                        ui.add_space(4.0);
                    }
                });
        });
}

#[allow(clippy::too_many_arguments)]
fn show_chat_pane(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    width: f32,
    height: f32,
    show_back: bool,
    send_requested: &mut bool,
    edit_msg: &mut Option<(i64, String)>,
    delete_msg: &mut Option<i64>,
    info_msg: &mut Option<i64>,
    bulk_delete_ids: &mut Option<Vec<i64>>,
    group_action: &mut Option<GroupAction>,
    media_action: &mut Option<ChatMediaAction>,
    view_profile_user: &mut Option<String>,
    open_media_url: &mut Option<String>,
    open_lightbox: &mut Option<(String, String)>,
    start_call_mode: &mut Option<(i64, String, &'static str)>,
    hangup_call: &mut bool,
) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, height),
        egui::Layout::top_down(egui::Align::LEFT),
        |ui| {
            ui.set_min_size(egui::vec2(width, height));
            ui.set_max_width(width);
            ui.set_max_height(height);
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

            if app.active_conv_id == 0 {
                ui.add_space((height * 0.24).max(32.0));
                ui.vertical_centered(|ui| {
                    let (hero_r, _) =
                        ui.allocate_exact_size(egui::vec2(58.0, 58.0), egui::Sense::hover());
                    paint_ambient_glow(ui.painter(), hero_r.center(), 36.0, p.accent_primary);
                    ui.painter()
                        .rect_filled(hero_r, Rounding::same(15.0), p.bg_elevated);
                    ui.painter().rect_stroke(
                        hero_r,
                        Rounding::same(15.0),
                        Stroke::new(1.2_f32, p.accent_primary.gamma_multiply(0.5)),
                    );
                    ui.put(
                        hero_r.shrink(13.0),
                        svg_image(AppIcon::ChatBubble, 32.0, p.accent_primary),
                    );
                    ui.add_space(14.0);
                    ui.label(
                        egui::RichText::new("Selecciona una conversación")
                            .heading()
                            .strong(),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(
                            "Elige un chat directo o grupo a la izquierda, o inicia uno nuevo.",
                        )
                        .color(p.text_secondary),
                    );
                    ui.add_space(14.0);
                    if svg_primary_button(ui, p, AppIcon::ShellPlus, "Nueva conversación").clicked() {
                        app.chat_new_panel = true;
                        if show_back {
                            app.mobile_detail_open = false;
                        }
                    }
                });
                return;
            }

            let active_conv = app
                .conversations
                .iter()
                .find(|c| c.id == app.active_conv_id)
                .cloned();
            let active_title = active_conv
                .as_ref()
                .map(|c| c.title.clone())
                .unwrap_or_else(|| "Conversación".to_string());
            let is_group = active_conv.as_ref().map(|c| c.is_group).unwrap_or(false);

            // 1) Top bar
            let hdr_resp = egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(20.0, 12.0))
                .show(ui, |ui| {
                    ui.set_width((width - 40.0).max(120.0));
                    ui.spacing_mut().item_spacing = egui::vec2(10.0, 6.0);
                    ui.horizontal_wrapped(|ui| {
                        if show_back && svg_button(ui, p, AppIcon::ShellBack, "Chats").clicked() {
                            app.mobile_detail_open = false;
                        }
                        avatar_badge(
                            ui,
                            &active_title,
                            if is_group {
                                p.accent_secondary
                            } else {
                                p.accent_primary
                            },
                            34.0,
                            p,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(&active_title).strong().size(15.5));
                                if is_group {
                                    badge_pill(
                                        ui,
                                        "Grupo",
                                        p.accent_secondary.gamma_multiply(0.16),
                                        p.accent_secondary,
                                    );
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.label(
                                    egui::RichText::new(if is_group {
                                        "Chat grupal"
                                    } else {
                                        "Mensaje directo"
                                    })
                                    .small()
                                    .color(p.text_muted),
                                );
                                if !app.offline_mode {
                                    let (dot_lbl, dot_col) = if app.chat_ws_connected {
                                        ("● En vivo", p.success)
                                    } else {
                                        ("○ Sincronizando…", p.text_muted)
                                    };
                                    ui.label(egui::RichText::new(dot_lbl).small().color(dot_col));
                                }
                            });
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if is_group {
                                let grp_lbl = if app.chat_group_panel {
                                    "Volver al chat"
                                } else {
                                    "Gestión"
                                };
                                let clicked = if app.chat_group_panel {
                                    primary_button(ui, p, grp_lbl).clicked()
                                } else {
                                    secondary_button(ui, p, grp_lbl).clicked()
                                };
                                if clicked {
                                    app.chat_group_panel = !app.chat_group_panel;
                                    if app.chat_group_panel {
                                        *group_action =
                                            Some(GroupAction::FetchManage(app.active_conv_id));
                                    }
                                }
                            }
                            if !(is_group && app.chat_group_panel) {
                                if app.chat_select_mode && !app.chat_selected_ids.is_empty() {
                                    if danger_button(
                                        ui,
                                        p,
                                        &format!("Borrar ({})", app.chat_selected_ids.len()),
                                    )
                                    .clicked()
                                    {
                                        *bulk_delete_ids = Some(app.chat_selected_ids.clone());
                                    }
                                }
                                let sel_lbl = if app.chat_select_mode {
                                    "Cancelar"
                                } else {
                                    "Seleccionar"
                                };
                                if secondary_button(ui, p, sel_lbl).clicked() {
                                    app.chat_select_mode = !app.chat_select_mode;
                                    if !app.chat_select_mode {
                                        app.chat_selected_ids.clear();
                                    }
                                }
                                if !is_group && !app.offline_mode {
                                    if svg_square_button(
                                        ui,
                                        p,
                                        AppIcon::ChatScreen,
                                        false,
                                        "Llamada compartiendo pantalla",
                                    )
                                    .clicked()
                                    {
                                        *start_call_mode = Some((
                                            app.active_conv_id,
                                            active_title.clone(),
                                            "screen",
                                        ));
                                    }
                                    if svg_square_button(
                                        ui,
                                        p,
                                        AppIcon::ChatVideo,
                                        false,
                                        "Videollamada WebRTC",
                                    )
                                    .clicked()
                                    {
                                        *start_call_mode = Some((
                                            app.active_conv_id,
                                            active_title.clone(),
                                            "video",
                                        ));
                                    }
                                    if svg_square_button(
                                        ui,
                                        p,
                                        AppIcon::ChatPhone,
                                        false,
                                        "Llamada de voz WebRTC",
                                    )
                                    .clicked()
                                    {
                                        *start_call_mode = Some((
                                            app.active_conv_id,
                                            active_title.clone(),
                                            "voice",
                                        ));
                                    }
                                }
                            }
                        });
                    });
                })
                .response;

            ui.painter().line_segment(
                [
                    egui::pos2(hdr_resp.rect.min.x, hdr_resp.rect.max.y),
                    egui::pos2(hdr_resp.rect.max.x, hdr_resp.rect.max.y),
                ],
                Stroke::new(1.0_f32, p.border_subtle),
            );

            if let Some(call) = app.active_call.clone() {
                let now_s = ui.ctx().input(|i| i.time);
                let elapsed = call
                    .connected_at
                    .map(|t| {
                        let secs = (now_s - t).max(0.0) as u64;
                        format!("{:02}:{:02}", secs / 60, secs % 60)
                    })
                    .unwrap_or_else(|| call.status.clone());
                let icon = match call.call_type.as_str() {
                    "voice" => AppIcon::ChatPhone,
                    "screen" => AppIcon::ChatScreen,
                    _ => AppIcon::ChatVideo,
                };
                egui::Frame::none()
                    .fill(p.accent_primary.gamma_multiply(0.12))
                    .inner_margin(egui::Margin::symmetric(20.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width((width - 40.0).max(120.0));
                        ui.horizontal_wrapped(|ui| {
                            ui.add(svg_image(icon, 16.0, p.accent_primary));
                            ui.label(
                                egui::RichText::new(format!(
                                    "Llamada con {} · {elapsed}",
                                    call.peer_name
                                ))
                                .strong()
                                .color(p.accent_primary),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if svg_danger_button(ui, p, AppIcon::ChatHangup, "Colgar").clicked()
                                {
                                    *hangup_call = true;
                                }
                            });
                        });
                    });
            }

            if let Some(err) = &app.chat_error {
                egui::Frame::none()
                    .fill(p.danger.gamma_multiply(0.12))
                    .inner_margin(egui::Margin::symmetric(20.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width((width - 40.0).max(120.0));
                        ui.label(egui::RichText::new(err).small().color(p.danger));
                    });
            }

            if is_group && app.chat_group_panel {
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(20.0, 14.0))
                    .show(ui, |ui| {
                        show_group_manage_panel(
                            app,
                            ui,
                            p,
                            group_action,
                            media_action,
                            view_profile_user,
                            open_lightbox,
                        );
                    });
                return;
            }

            let msgs: Vec<_> = app
                .chat_messages
                .iter()
                .filter(|m| m.conversation_id == app.active_conv_id)
                .cloned()
                .collect();

            // 2) Bottom-up workspace: composer pinned at bottom, messages scroll above
            let body_h = ui.available_height().max(120.0);
            ui.allocate_ui_with_layout(
                egui::vec2(width, body_h),
                egui::Layout::bottom_up(egui::Align::LEFT),
                |ui| {
                    ui.set_min_size(egui::vec2(width, body_h));
                    ui.set_max_width(width);
                    ui.set_max_height(body_h);

                    // Composer dock (drawn FIRST at bottom)
                    let comp_resp = egui::Frame::none()
                        .fill(p.bg_base)
                        .rounding(Rounding {
                            nw: 0.0,
                            ne: 0.0,
                            sw: if show_back { 14.0 } else { 0.0 },
                            se: 14.0,
                        })
                        .inner_margin(egui::Margin::symmetric(20.0, 12.0))
                        .show(ui, |ui| {
                            ui.set_width((width - 40.0).max(120.0));
                            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);

                            if app.chat_attach_open {
                                elevated_frame(p).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal_wrapped(|ui| {
                                        if segmented_tab(
                                            ui,
                                            p,
                                            app.chat_attach_is_image,
                                            "Imagen (máx 5 MB)",
                                        )
                                        .clicked()
                                        {
                                            app.chat_attach_is_image = true;
                                        }
                                        if segmented_tab(
                                            ui,
                                            p,
                                            !app.chat_attach_is_image,
                                            "Archivo (máx 20 MB)",
                                        )
                                        .clicked()
                                        {
                                            app.chat_attach_is_image = false;
                                        }
                                        if let Some(name) = app.chat_attach_dropped_name.clone() {
                                            badge_pill(
                                                ui,
                                                &format!("Listo: {name}"),
                                                p.accent_secondary.gamma_multiply(0.20),
                                                p.accent_secondary,
                                            );
                                            if ui.small_button("×").clicked() {
                                                app.chat_attach_dropped_name = None;
                                                app.chat_attach_dropped_bytes = None;
                                            }
                                        }
                                    });
                                    if let (Some(fname), Some(bytes)) = (
                                        app.chat_attach_dropped_name.as_deref(),
                                        app.chat_attach_dropped_bytes.as_deref(),
                                    ) {
                                        if app.chat_attach_is_image || is_image_filename_or_mime(fname, "") {
                                            ui.add_space(4.0);
                                            ui.horizontal(|ui| {
                                                let _ = local_image_preview(
                                                    ui,
                                                    fname,
                                                    bytes,
                                                    egui::vec2(140.0, 96.0),
                                                    8.0_f32,
                                                );
                                                let kb = (bytes.len() / 1024).max(1);
                                                ui.label(
                                                    egui::RichText::new(format!("{fname} · {kb} KB"))
                                                        .small()
                                                        .color(p.text_muted),
                                                );
                                            });
                                        }
                                    } else {
                                        #[cfg(not(target_arch = "wasm32"))]
                                        {
                                            let p_trim = app.chat_attach_path.trim().to_string();
                                            if !p_trim.is_empty() && is_image_filename_or_mime(&p_trim, "") {
                                                if let Ok(meta) = std::fs::metadata(&p_trim) {
                                                    if meta.is_file() && meta.len() > 0 && meta.len() <= 5 * 1024 * 1024 {
                                                        if let Ok(bytes) = std::fs::read(&p_trim) {
                                                            ui.add_space(4.0);
                                                            let fname = std::path::Path::new(&p_trim)
                                                                .file_name()
                                                                .and_then(|s| s.to_str())
                                                                .unwrap_or("imagen.png");
                                                            ui.horizontal(|ui| {
                                                                let _ = local_image_preview(
                                                                    ui,
                                                                    fname,
                                                                    &bytes,
                                                                    egui::vec2(140.0, 96.0),
                                                                    8.0_f32,
                                                                );
                                                                ui.label(
                                                                    egui::RichText::new(format!(
                                                                        "{fname} · {} KB",
                                                                        (bytes.len() / 1024).max(1)
                                                                    ))
                                                                    .small()
                                                                    .color(p.text_muted),
                                                                );
                                                            });
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        #[cfg(not(target_arch = "wasm32"))]
                                        if ui
                                            .add(
                                                egui::TextEdit::singleline(&mut app.chat_attach_path)
                                                    .margin(egui::Margin::symmetric(10.0, 7.0))
                                                    .desired_width((ui.available_width() - 155.0).max(130.0))
                                                    .hint_text("Ruta local o arrastra archivo aquí…"),
                                            )
                                            .changed()
                                        {
                                            let trimmed = app.chat_attach_path.trim();
                                            if !trimmed.is_empty() {
                                                app.chat_attach_is_image =
                                                    is_image_filename_or_mime(trimmed, "");
                                            }
                                        }
                                        #[cfg(target_arch = "wasm32")]
                                        ui.label(
                                            egui::RichText::new(
                                                "Arrastra un archivo a esta ventana para adjuntarlo.",
                                            )
                                            .small()
                                            .color(p.text_muted),
                                        );
                                        let send_lbl = if app.chat_attach_busy {
                                            "Subiendo…"
                                        } else {
                                            "Enviar adjunto"
                                        };
                                        if primary_button(ui, p, send_lbl).clicked()
                                            && !app.chat_attach_busy
                                        {
                                            if let Some(bytes) =
                                                app.chat_attach_dropped_bytes.take()
                                            {
                                                let name = app
                                                    .chat_attach_dropped_name
                                                    .take()
                                                    .unwrap_or_else(|| {
                                                        if app.chat_attach_is_image {
                                                            "imagen.png".to_string()
                                                        } else {
                                                            "archivo.bin".to_string()
                                                        }
                                                    });
                                                *media_action = Some(ChatMediaAction::UploadBytes {
                                                    conv_id: app.active_conv_id,
                                                    is_image: app.chat_attach_is_image,
                                                    filename: name,
                                                    bytes,
                                                });
                                            } else {
                                                #[cfg(not(target_arch = "wasm32"))]
                                                if !app.chat_attach_path.trim().is_empty() {
                                                    *media_action =
                                                        Some(ChatMediaAction::UploadPath {
                                                            conv_id: app.active_conv_id,
                                                            is_image: app.chat_attach_is_image,
                                                            path: app
                                                                .chat_attach_path
                                                                .trim()
                                                                .to_string(),
                                                        });
                                                }
                                            }
                                        }
                                    });
                                });
                            }

                            let now_s = ui.ctx().input(|i| i.time);
                            if let Some((t_conv, t_name, expires)) = app.chat_typing.as_ref() {
                                if *t_conv == app.active_conv_id && now_s < *expires {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "✍️ {t_name} está escribiendo…"
                                        ))
                                        .italics()
                                        .small()
                                        .color(p.accent_secondary),
                                    );
                                }
                            }

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                let (att_ico, att_lbl) = if app.chat_attach_open {
                                    (AppIcon::ShellClose, "Adjunto")
                                } else {
                                    (AppIcon::ChatPaperclip, "Adjuntar")
                                };
                                if svg_button(ui, p, att_ico, att_lbl)
                                    .on_hover_text("Adjuntar imagen o archivo")
                                    .clicked()
                                {
                                    app.chat_attach_open = !app.chat_attach_open;
                                }

                                let input_w = (ui.available_width() - 104.0).max(100.0);
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut app.chat_draft)
                                        .margin(egui::Margin::symmetric(12.0, 9.0))
                                        .desired_width(input_w)
                                        .hint_text("Escribe un mensaje…"),
                                );
                                if resp.changed()
                                    && !app.offline_mode
                                    && app.active_conv_id != 0
                                    && !app.chat_draft.is_empty()
                                {
                                    let due = app
                                        .chat_last_typing_sent
                                        .map(|(cid, ts)| cid != app.active_conv_id || (now_s - ts) >= 2.0)
                                        .unwrap_or(true);
                                    if due {
                                        app.chat_last_typing_sent = Some((app.active_conv_id, now_s));
                                        let _ = crate::notify::send_realtime_json(
                                            serde_json::json!({
                                                "type": "typing",
                                                "conversation_id": app.active_conv_id,
                                            })
                                            .to_string(),
                                        );
                                    }
                                }
                                let enter_pressed = resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));

                                let label = if app.chat_sending {
                                    "Enviando…"
                                } else {
                                    "Enviar"
                                };
                                let clicked = ui
                                    .add_sized(
                                        egui::vec2(92.0, 36.0),
                                        egui::Button::new(
                                            egui::RichText::new(label)
                                                .strong()
                                                .color(contrast_fg(p.accent_primary)),
                                        )
                                        .fill(p.accent_primary)
                                        .stroke(Stroke::NONE)
                                        .rounding(Rounding::same(8.0)),
                                    )
                                    .clicked();

                                if clicked || enter_pressed {
                                    *send_requested = true;
                                    resp.request_focus();
                                }
                            });
                        })
                        .response;

                    ui.painter().line_segment(
                        [
                            egui::pos2(comp_resp.rect.min.x, comp_resp.rect.min.y),
                            egui::pos2(comp_resp.rect.max.x, comp_resp.rect.min.y),
                        ],
                        Stroke::new(1.0_f32, p.border_subtle),
                    );

                    // Messages ScrollArea occupying exact remaining height
                    let scroll_h = ui.available_height().max(80.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, scroll_h),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("chat_msgs")
                                .auto_shrink([false, false])
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    egui::Frame::none()
                                        .inner_margin(egui::Margin::symmetric(22.0, 16.0))
                                        .show(ui, |ui| {
                                            let row_w = (width - 52.0).max(180.0);
                                            ui.set_width(row_w);

                                            if msgs.is_empty() {
                                                ui.add_space((scroll_h * 0.20).max(20.0));
                                                ui.vertical_centered(|ui| {
                                                    ui.label(
                                                        egui::RichText::new("Sin mensajes todavía")
                                                            .heading()
                                                            .strong(),
                                                    );
                                                    ui.add_space(4.0);
                                                    ui.label(
                                                        egui::RichText::new(
                                                            "Escribe un mensaje abajo para iniciar la conversación.",
                                                        )
                                                        .color(p.text_muted),
                                                    );
                                                });
                                                return;
                                            }

                                            let body_font =
                                                egui::TextStyle::Body.resolve(ui.style());
                                            let max_bubble_w =
                                                (row_w * 0.74).clamp(210.0, 600.0);

                                            for m in msgs {
                                                let is_selected =
                                                    app.chat_selected_ids.contains(&m.id);
                                                let is_editing = app.chat_editing_id == Some(m.id);
                                                let is_media = is_media_message(&m.content);

                                                let bg = if is_selected {
                                                    p.danger.gamma_multiply(0.14)
                                                } else if m.is_mine {
                                                    p.accent_primary.gamma_multiply(0.14)
                                                } else {
                                                    p.bg_elevated
                                                };
                                                let border = if is_selected {
                                                    p.danger
                                                } else if m.is_mine {
                                                    p.accent_primary.gamma_multiply(0.36)
                                                } else {
                                                    p.border_subtle
                                                };
                                                let bubble_round = Rounding {
                                                    nw: 15.0,
                                                    ne: 15.0,
                                                    sw: if m.is_mine { 15.0 } else { 4.0 },
                                                    se: if m.is_mine { 4.0 } else { 15.0 },
                                                };

                                                let sender_est =
                                                    (m.sender.chars().count() as f32 * 7.5) + 175.0;
                                                let header_min_w = sender_est.min(max_bubble_w);

                                                let (galley_opt, desired_w) =
                                                    if is_editing {
                                                        (None, max_bubble_w.max(260.0).min(row_w))
                                                    } else if is_media {
                                                        (None, 320.0_f32.min(max_bubble_w))
                                                    } else {
                                                        let g = ui.fonts(|f| {
                                                            f.layout(
                                                                m.content.clone(),
                                                                body_font.clone(),
                                                                p.text_primary,
                                                                (max_bubble_w - 28.0).max(120.0),
                                                            )
                                                        });
                                                        let dw = (g.size().x + 30.0)
                                                            .max(header_min_w)
                                                            .min(max_bubble_w);
                                                        (Some(g), dw)
                                                    };

                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 0.0;
                                                    if m.is_mine {
                                                        ui.add_space(
                                                            (row_w - desired_w).max(0.0),
                                                        );
                                                    }
                                                    egui::Frame::none()
                                                        .fill(bg)
                                                        .stroke(Stroke::new(1.0_f32, border))
                                                        .rounding(bubble_round)
                                                        .inner_margin(egui::Margin::symmetric(
                                                            14.0, 10.0,
                                                        ))
                                                        .show(ui, |ui| {
                                                            let inner_w =
                                                                (desired_w - 28.0).max(80.0);
                                                            ui.vertical(|ui| {
                                                                ui.set_width(inner_w);
                                                                ui.set_max_width(inner_w);
                                                                ui.spacing_mut().item_spacing =
                                                                    egui::vec2(6.0, 5.0);

                                                                ui.horizontal(|ui| {
                                                                    if app.chat_select_mode {
                                                                        let mut checked =
                                                                            is_selected;
                                                                        if ui
                                                                            .checkbox(
                                                                                &mut checked,
                                                                                "",
                                                                            )
                                                                            .changed()
                                                                        {
                                                                            if checked {
                                                                                if !app
                                                                                    .chat_selected_ids
                                                                                    .contains(&m.id)
                                                                                {
                                                                                    app.chat_selected_ids
                                                                                        .push(m.id);
                                                                                }
                                                                            } else {
                                                                                app.chat_selected_ids
                                                                                    .retain(|id| {
                                                                                        *id != m.id
                                                                                    });
                                                                            }
                                                                        }
                                                                    }
                                                                    ui.label(
                                                                        egui::RichText::new(
                                                                            &m.sender,
                                                                        )
                                                                        .strong()
                                                                        .small()
                                                                        .color(if m.is_mine {
                                                                            p.accent_primary
                                                                        } else {
                                                                            p.accent_secondary
                                                                        }),
                                                                    );
                                                                    ui.label(
                                                                        egui::RichText::new(
                                                                            &m.created_at,
                                                                        )
                                                                        .small()
                                                                        .color(p.text_muted),
                                                                    );
                                                                    ui.with_layout(
                                                                        egui::Layout::right_to_left(
                                                                            egui::Align::Center,
                                                                        ),
                                                                        |ui| {
                                                                            let info_r = ui
                                                                                .add(svg_image(
                                                                                    AppIcon::ChatInfo,
                                                                                    13.0,
                                                                                    p.text_muted,
                                                                                ))
                                                                                .interact(egui::Sense::click())
                                                                                .on_hover_text("Info del mensaje");
                                                                            if info_r.hovered() {
                                                                                ui.ctx().set_cursor_icon(
                                                                                    egui::CursorIcon::PointingHand,
                                                                                );
                                                                            }
                                                                            if info_r.clicked() {
                                                                                *info_msg = Some(m.id);
                                                                            }
                                                                            if m.is_mine
                                                                                && m.content
                                                                                    != "🚫 Mensaje eliminado"
                                                                            {
                                                                                let del_r = ui
                                                                                    .add(svg_image(
                                                                                        AppIcon::ShellTrash,
                                                                                        13.0,
                                                                                        p.danger,
                                                                                    ))
                                                                                    .interact(egui::Sense::click())
                                                                                    .on_hover_text("Eliminar mensaje");
                                                                                if del_r.hovered() {
                                                                                    ui.ctx().set_cursor_icon(
                                                                                        egui::CursorIcon::PointingHand,
                                                                                    );
                                                                                }
                                                                                if del_r.clicked() {
                                                                                    *delete_msg = Some(m.id);
                                                                                    if app.chat_editing_id == Some(m.id) {
                                                                                        app.chat_editing_id = None;
                                                                                        app.chat_edit_draft.clear();
                                                                                    }
                                                                                }
                                                                                let edit_r = ui
                                                                                    .add(svg_image(
                                                                                        AppIcon::ShellEdit,
                                                                                        13.0,
                                                                                        p.text_muted,
                                                                                    ))
                                                                                    .interact(egui::Sense::click())
                                                                                    .on_hover_text("Editar mensaje");
                                                                                if edit_r.hovered() {
                                                                                    ui.ctx().set_cursor_icon(
                                                                                        egui::CursorIcon::PointingHand,
                                                                                    );
                                                                                }
                                                                                if edit_r.clicked() {
                                                                                    app.chat_editing_id = Some(m.id);
                                                                                    app.chat_edit_draft = m.content.clone();
                                                                                }
                                                                            }
                                                                        },
                                                                    );
                                                                });

                                                                if is_editing {
                                                                    ui.horizontal_wrapped(|ui| {
                                                                        ui.add(
                                                                            egui::TextEdit::singleline(
                                                                                &mut app.chat_edit_draft,
                                                                            )
                                                                            .margin(egui::Margin::symmetric(8.0, 6.0))
                                                                            .desired_width(
                                                                                (inner_w - 150.0).max(110.0),
                                                                            ),
                                                                        );
                                                                        if primary_button(
                                                                            ui,
                                                                            p,
                                                                            "Guardar",
                                                                        )
                                                                        .clicked()
                                                                            && !app
                                                                                .chat_edit_draft
                                                                                .trim()
                                                                                .is_empty()
                                                                        {
                                                                            *edit_msg = Some((
                                                                                m.id,
                                                                                app.chat_edit_draft
                                                                                    .trim()
                                                                                    .to_string(),
                                                                            ));
                                                                            app.chat_editing_id =
                                                                                None;
                                                                            app.chat_edit_draft
                                                                                .clear();
                                                                        }
                                                                        if secondary_button(
                                                                            ui,
                                                                            p,
                                                                            "Cancelar",
                                                                        )
                                                                        .clicked()
                                                                        {
                                                                            app.chat_editing_id =
                                                                                None;
                                                                            app.chat_edit_draft
                                                                                .clear();
                                                                        }
                                                                    });
                                                                } else if let Some(galley) =
                                                                    galley_opt
                                                                {
                                                                    ui.label(galley);
                                                                } else {
                                                                    render_message_content(
                                                                        ui,
                                                                        &app.rt,
                                                                        p,
                                                                        &app.server_url,
                                                                        app.token.as_deref(),
                                                                        &m.content,
                                                                        open_media_url,
                                                                        open_lightbox,
                                                                    );
                                                                }
                                                            });
                                                        });
                                                });
                                                ui.add_space(10.0);
                                            }
                                        });
                                });
                        },
                    );
                },
            );
        },
    );
}

fn show_group_manage_panel(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    group_action: &mut Option<GroupAction>,
    media_action: &mut Option<ChatMediaAction>,
    view_profile_user: &mut Option<String>,
    open_lightbox: &mut Option<(String, String)>,
) {
    let dto: ChatGroupManageDto = match &app.chat_group_manage {
        Some(d) => d.clone(),
        None => {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(if app.offline_mode || app.token.is_none() {
                    "La gestión de miembros, rangos y ownership requiere conexión con el servidor."
                } else {
                    "Cargando gestión del grupo…"
                })
                .small()
                .color(p.text_muted),
            );
            return;
        }
    };

    egui::ScrollArea::vertical()
        .id_salt("chat_group_manage_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            // Información del grupo
            elevated_frame(p).show(ui, |ui| {
                ui.label(egui::RichText::new("Información del grupo").strong());
                if !dto.image_url.is_empty() {
                    let resolved = resolve_media_url(&app.server_url, &dto.image_url);
                    ui.horizontal_wrapped(|ui| {
                        let thumb = remote_image_preview(
                            ui,
                            &app.rt,
                            &app.server_url,
                            app.token.as_deref(),
                            &resolved,
                            egui::vec2(72.0, 72.0),
                            10.0_f32,
                            p,
                        );
                        if thumb.is_some_and(|r| r.clicked()) {
                            *open_lightbox = Some((dto.name.clone(), resolved.clone()));
                        }
                        if svg_button(ui, p, AppIcon::DocsEye, "Ampliar imagen").clicked() {
                            *open_lightbox = Some((dto.name.clone(), resolved));
                        }
                    });
                }
                if dto.can_edit_group_info {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.chat_group_edit_name)
                            .margin(egui::Margin::symmetric(8.0, 6.0))
                            .desired_width(ui.available_width().min(320.0))
                            .hint_text("Nombre del grupo"),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut app.chat_group_edit_desc)
                            .margin(egui::Margin::symmetric(8.0, 6.0))
                            .desired_width(ui.available_width().min(420.0))
                            .hint_text("Descripción del grupo"),
                    );
                    if primary_button(ui, p, "Guardar info").clicked()
                        && !app.chat_group_edit_name.trim().is_empty()
                    {
                        *group_action = Some(GroupAction::UpdateInfo {
                            conv_id: dto.conversation_id,
                            req: UpdateGroupInfoRequest {
                                name: app.chat_group_edit_name.trim().to_string(),
                                description: Some(app.chat_group_edit_desc.trim().to_string()),
                            },
                        });
                    }

                    ui.separator();
                    ui.label(egui::RichText::new("Imagen del grupo").strong().small());
                    if let Some(name) = app.chat_group_img_dropped_name.clone() {
                        ui.horizontal_wrapped(|ui| {
                            badge_pill(
                                ui,
                                &format!("Lista: {name}"),
                                p.accent_secondary.gamma_multiply(0.20),
                                p.accent_secondary,
                            );
                            if ui.small_button("×").clicked() {
                                app.chat_group_img_dropped_name = None;
                                app.chat_group_img_dropped_bytes = None;
                            }
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        #[cfg(not(target_arch = "wasm32"))]
                        ui.add(
                            egui::TextEdit::singleline(&mut app.chat_group_img_path)
                                .margin(egui::Margin::symmetric(8.0, 6.0))
                                .desired_width(ui.available_width().min(280.0))
                                .hint_text("Ruta de imagen o arrástrala aquí…"),
                        );
                        #[cfg(target_arch = "wasm32")]
                        ui.label(
                            egui::RichText::new("Arrastra una imagen aquí para cambiar el icono.")
                                .small()
                                .color(p.text_muted),
                        );
                        if secondary_button(ui, p, "Cambiar imagen").clicked() {
                            if let Some(bytes) = app.chat_group_img_dropped_bytes.take() {
                                let name = app
                                    .chat_group_img_dropped_name
                                    .take()
                                    .unwrap_or_else(|| "grupo.png".to_string());
                                *media_action = Some(ChatMediaAction::GroupImageBytes {
                                    conv_id: dto.conversation_id,
                                    filename: name,
                                    bytes,
                                });
                            } else {
                                #[cfg(not(target_arch = "wasm32"))]
                                if !app.chat_group_img_path.trim().is_empty() {
                                    *media_action = Some(ChatMediaAction::GroupImagePath {
                                        conv_id: dto.conversation_id,
                                        path: app.chat_group_img_path.trim().to_string(),
                                    });
                                }
                            }
                        }
                    });
                } else {
                    ui.label(egui::RichText::new(&dto.name).strong());
                    if !dto.description.is_empty() {
                        ui.label(
                            egui::RichText::new(&dto.description)
                                .small()
                                .color(p.text_muted),
                        );
                    }
                }
            });

            // Miembros
            elevated_frame(p).show(ui, |ui| {
                ui.label(
                    egui::RichText::new(format!("Miembros ({})", dto.members.len())).strong(),
                );
                if dto.can_add_members {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut app.chat_group_add_user)
                                .margin(egui::Margin::symmetric(8.0, 6.0))
                                .desired_width(ui.available_width().min(220.0))
                                .hint_text("@usuario a añadir"),
                        );
                        if primary_button(ui, p, "+ Añadir").clicked()
                            && !app.chat_group_add_user.trim().is_empty()
                        {
                            *group_action = Some(GroupAction::AddMember {
                                conv_id: dto.conversation_id,
                                username: app.chat_group_add_user.trim().to_string(),
                            });
                            app.chat_group_add_user.clear();
                        }
                    });
                    ui.add_space(4.0);
                }

                for m in &dto.members {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(&m.display).strong().small());
                        ui.label(
                            egui::RichText::new(format!("@{}", m.username))
                                .small()
                                .color(p.text_muted),
                        );
                        if ui
                            .small_button("Perfil")
                            .on_hover_text("Ver perfil público")
                            .clicked()
                        {
                            *view_profile_user = Some(m.username.clone());
                        }
                        let rcol = parse_hex_color(&m.rank_color, p.accent_secondary);
                        badge_pill(ui, &m.rank_name, rcol.gamma_multiply(0.18), rcol);
                        if m.is_owner {
                            badge_pill(
                                ui,
                                "Owner",
                                p.accent_primary.gamma_multiply(0.20),
                                p.accent_primary,
                            );
                        }

                        if dto.can_assign_ranks && !m.is_owner {
                            let mut chosen = m.rank_id;
                            egui::ComboBox::from_id_salt(("grp_rank_cb", m.user_id))
                                .selected_text(&m.rank_name)
                                .show_ui(ui, |ui| {
                                    for r in dto.ranks.iter().filter(|r| !r.is_owner_rank) {
                                        if ui
                                            .selectable_value(&mut chosen, r.id, &r.name)
                                            .clicked()
                                            && r.id != m.rank_id
                                        {
                                            *group_action = Some(GroupAction::AssignRank {
                                                conv_id: dto.conversation_id,
                                                user_id: m.user_id,
                                                rank_id: r.id,
                                            });
                                        }
                                    }
                                });
                        }

                        if dto.can_transfer_ownership
                            && !m.is_owner
                            && ui
                                .small_button("Ceder")
                                .on_hover_text("Transferir ownership")
                                .clicked()
                        {
                            *group_action = Some(GroupAction::TransferOwner {
                                conv_id: dto.conversation_id,
                                new_owner_id: m.user_id,
                            });
                        }

                        if dto.can_remove_members
                            && !m.is_owner
                            && ui
                                .small_button(egui::RichText::new("×").color(p.danger))
                                .on_hover_text("Expulsar del grupo")
                                .clicked()
                        {
                            *group_action = Some(GroupAction::RemoveMember {
                                conv_id: dto.conversation_id,
                                user_id: m.user_id,
                            });
                        }
                    });
                }
            });

            // Rangos
            elevated_frame(p).show(ui, |ui| {
                ui.label(egui::RichText::new(format!("Rangos ({})", dto.ranks.len())).strong());
                for r in &dto.ranks {
                    ui.horizontal_wrapped(|ui| {
                        let rcol = parse_hex_color(&r.color, p.accent_primary);
                        badge_pill(ui, &r.name, rcol.gamma_multiply(0.18), rcol);
                        let mut perms = Vec::new();
                        if r.can_send_messages {
                            perms.push("enviar");
                        }
                        if r.can_add_members {
                            perms.push("añadir");
                        }
                        if r.can_edit_group_info {
                            perms.push("editar");
                        }
                        if r.can_remove_members {
                            perms.push("expulsar");
                        }
                        if r.can_manage_ranks {
                            perms.push("rangos");
                        }
                        if r.can_assign_ranks {
                            perms.push("asignar");
                        }
                        if r.can_transfer_ownership {
                            perms.push("transferir");
                        }
                        ui.label(
                            egui::RichText::new(perms.join(" · "))
                                .small()
                                .color(p.text_muted),
                        );
                        if dto.can_manage_ranks
                            && !r.is_owner_rank
                            && ui
                                .small_button(egui::RichText::new("×").color(p.danger))
                                .on_hover_text("Eliminar rango")
                                .clicked()
                        {
                            *group_action = Some(GroupAction::DeleteRank {
                                conv_id: dto.conversation_id,
                                rank_id: r.id,
                            });
                        }
                    });
                }

                if dto.can_manage_ranks {
                    ui.separator();
                    ui.label(egui::RichText::new("Crear nuevo rango").strong().small());
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut app.chat_rank_name)
                                .margin(egui::Margin::symmetric(8.0, 6.0))
                                .desired_width(160.0)
                                .hint_text("Nombre del rango"),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut app.chat_rank_color)
                                .margin(egui::Margin::symmetric(8.0, 6.0))
                                .desired_width(90.0)
                                .hint_text("#00d4ff"),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut app.chat_rank_can_send, "Enviar");
                        ui.checkbox(&mut app.chat_rank_can_add, "Añadir");
                        ui.checkbox(&mut app.chat_rank_can_edit_info, "Editar info");
                        ui.checkbox(&mut app.chat_rank_can_delete, "Borrar msgs");
                        ui.checkbox(&mut app.chat_rank_can_remove, "Expulsar");
                        ui.checkbox(&mut app.chat_rank_can_manage, "Gestionar rangos");
                        ui.checkbox(&mut app.chat_rank_can_assign, "Asignar rangos");
                        ui.checkbox(&mut app.chat_rank_can_pin, "Fijar msgs");
                        ui.checkbox(&mut app.chat_rank_can_transfer, "Transferir");
                    });
                    if primary_button(ui, p, "+ Crear rango").clicked()
                        && !app.chat_rank_name.trim().is_empty()
                    {
                        *group_action = Some(GroupAction::CreateRank {
                            conv_id: dto.conversation_id,
                            req: CreateGroupRankRequest {
                                name: app.chat_rank_name.trim().to_string(),
                                color: Some(app.chat_rank_color.trim().to_string()),
                                can_send_messages: app.chat_rank_can_send,
                                can_add_members: app.chat_rank_can_add,
                                can_edit_group_info: app.chat_rank_can_edit_info,
                                can_delete_messages: app.chat_rank_can_delete,
                                can_remove_members: app.chat_rank_can_remove,
                                can_manage_ranks: app.chat_rank_can_manage,
                                can_assign_ranks: app.chat_rank_can_assign,
                                can_pin_messages: app.chat_rank_can_pin,
                                can_transfer_ownership: app.chat_rank_can_transfer,
                            },
                        });
                        app.chat_rank_name.clear();
                    }
                }
            });

            if danger_button(ui, p, "Salir del grupo").clicked() {
                *group_action = Some(GroupAction::LeaveGroup(dto.conversation_id));
            }
        });
}
