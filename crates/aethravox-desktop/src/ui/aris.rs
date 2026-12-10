use aethravox_core::{ArisChatDto, ArisMessageDto, ArisMode};
use egui::{Rounding, Stroke};

use crate::api::{
    spawn_aris_chats, spawn_aris_create_chat, spawn_aris_credits, spawn_aris_delete_chat,
    spawn_aris_messages, spawn_aris_pin_chat, spawn_aris_send,
};
use crate::app::AethravoxApp;
use crate::theme::{
    contrast_fg, draw_nav_icon, paint_ambient_glow, secondary_button, segmented_tab, NavIcon,
    Palette,
};

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let ctx = ui.ctx().clone();
    let mut create_chat = false;
    let mut select_chat: Option<i64> = None;
    let mut pin_chat: Option<i64> = None;
    let mut delete_chat: Option<i64> = None;
    let mut send_prompt: Option<String> = None;
    let mut refresh = false;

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
                    show_aris_list(
                        app,
                        ui,
                        p,
                        shell_w,
                        shell_h,
                        true,
                        &mut create_chat,
                        &mut refresh,
                        &mut select_chat,
                        &mut pin_chat,
                        &mut delete_chat,
                    );
                } else {
                    show_aris_pane(app, ui, p, shell_w, shell_h, true, &mut send_prompt);
                }
            } else {
                let left_w = (shell_w * 0.27).clamp(232.0, 286.0);
                let right_w = (shell_w - left_w).max(260.0);
                ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                ui.horizontal(|ui| {
                    let rail_resp = ui
                        .allocate_ui_with_layout(
                            egui::vec2(left_w, shell_h),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                show_aris_list(
                                    app,
                                    ui,
                                    p,
                                    left_w,
                                    shell_h,
                                    false,
                                    &mut create_chat,
                                    &mut refresh,
                                    &mut select_chat,
                                    &mut pin_chat,
                                    &mut delete_chat,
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
                            show_aris_pane(app, ui, p, right_w, shell_h, false, &mut send_prompt);
                        },
                    );
                });
            }
        });

    if refresh && !app.offline_mode && app.token.is_some() {
        spawn_aris_chats(
            &app.rt,
            app.tx.clone(),
            ctx.clone(),
            app.server_url.clone(),
            app.token.clone(),
        );
        spawn_aris_credits(
            &app.rt,
            app.tx.clone(),
            ctx.clone(),
            app.server_url.clone(),
            app.token.clone(),
        );
    }

    if create_chat {
        app.mobile_detail_open = true;
        if app.offline_mode || app.token.is_none() {
            let next_id = app.aris_chats.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            app.aris_chats.insert(
                0,
                ArisChatDto {
                    id: next_id,
                    title: format!("Chat #{next_id}"),
                    pinned: false,
                    updated_at: "Ahora".into(),
                },
            );
            app.active_aris_chat_id = next_id;
            app.aris_messages.clear();
            app.aris_copied_key = None;
        } else {
            spawn_aris_create_chat(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                None,
            );
        }
    }

    if let Some(cid) = select_chat {
        app.active_aris_chat_id = cid;
        app.aris_error = None;
        app.aris_copied_key = None;
        app.mobile_detail_open = true;
        if !app.offline_mode && app.token.is_some() {
            spawn_aris_messages(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                cid,
            );
        }
    }

    if let Some(cid) = pin_chat {
        if app.offline_mode || app.token.is_none() {
            if let Some(c) = app.aris_chats.iter_mut().find(|c| c.id == cid) {
                c.pinned = !c.pinned;
            }
        } else {
            spawn_aris_pin_chat(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                cid,
            );
        }
    }

    if let Some(cid) = delete_chat {
        if app.offline_mode || app.token.is_none() {
            app.aris_chats.retain(|c| c.id != cid);
            if app.active_aris_chat_id == cid {
                app.active_aris_chat_id = app.aris_chats.first().map(|c| c.id).unwrap_or(0);
            }
        } else {
            spawn_aris_delete_chat(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                app.token.clone(),
                cid,
            );
        }
    }

    if let Some(prompt) = send_prompt {
        if app.offline_mode || app.token.is_none() {
            if app.active_aris_chat_id == 0 {
                let next_id = app.aris_chats.iter().map(|c| c.id).max().unwrap_or(0) + 1;
                app.aris_chats.insert(
                    0,
                    ArisChatDto {
                        id: next_id,
                        title: prompt.chars().take(28).collect(),
                        pinned: false,
                        updated_at: "Ahora".into(),
                    },
                );
                app.active_aris_chat_id = next_id;
            }
            let next_id = app.aris_messages.len() as i64 + 1;
            app.aris_messages.push(ArisMessageDto {
                id: next_id,
                role: "user".into(),
                content: prompt.clone(),
                model: None,
                created_at: "Ahora".into(),
            });
            app.aris_messages.push(ArisMessageDto {
                id: next_id + 1,
                role: "assistant".into(),
                content: format!(
                    "[Modo {}] Recibido: \"{}\". Inicia sesión conectado al servidor para respuestas reales de Aris.",
                    app.aris_mode.label(),
                    prompt
                ),
                model: Some("Aris".into()),
                created_at: "Ahora".into(),
            });
        } else if app.active_aris_chat_id > 0 {
            app.aris_busy = true;
            app.aris_error = None;
            let next_id = app.aris_messages.len() as i64 + 1000;
            app.aris_messages.push(ArisMessageDto {
                id: next_id,
                role: "user".into(),
                content: prompt.clone(),
                model: None,
                created_at: "Ahora".into(),
            });
            spawn_aris_send(
                &app.rt,
                app.tx.clone(),
                ctx,
                app.server_url.clone(),
                app.token.clone(),
                app.active_aris_chat_id,
                prompt,
                app.aris_mode,
            );
        } else {
            // Auto-create chat and send immediately once created
            let auto_title: String = prompt.chars().take(42).collect();
            app.aris_busy = true;
            app.aris_error = None;
            app.aris_pending_prompt = Some(prompt);
            spawn_aris_create_chat(
                &app.rt,
                app.tx.clone(),
                ctx,
                app.server_url.clone(),
                app.token.clone(),
                Some(auto_title),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_aris_list(
    app: &AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    width: f32,
    height: f32,
    mobile: bool,
    create_chat: &mut bool,
    refresh: &mut bool,
    select_chat: &mut Option<i64>,
    pin_chat: &mut Option<i64>,
    delete_chat: &mut Option<i64>,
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
            let inner_w = (width - 28.0).max(160.0);
            let inner_h = (height - 28.0).max(180.0);
            ui.set_min_size(egui::vec2(inner_w, inner_h));
            ui.set_max_width(inner_w);
            ui.set_max_height(inner_h);
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);

            ui.horizontal(|ui| {
                ui.set_width(inner_w);
                let (ico_r, _) =
                    ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    ico_r,
                    Rounding::same(7.0),
                    p.accent_primary.gamma_multiply(0.14),
                );
                draw_nav_icon(ui.painter(), ico_r.shrink(5.0), NavIcon::Aris, p.accent_primary);
                ui.label(egui::RichText::new("Aris").heading().strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("+ Nuevo")
                                    .small()
                                    .strong()
                                    .color(contrast_fg(p.accent_primary)),
                            )
                            .fill(p.accent_primary)
                            .stroke(Stroke::NONE)
                            .rounding(Rounding::same(7.0))
                            .min_size(egui::vec2(0.0, 28.0)),
                        )
                        .clicked()
                    {
                        *create_chat = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("↻")
                                    .small()
                                    .color(p.text_primary),
                            )
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(1.0_f32, p.border_strong))
                            .rounding(Rounding::same(7.0))
                            .min_size(egui::vec2(28.0, 28.0)),
                        )
                        .on_hover_text("Actualizar")
                        .clicked()
                    {
                        *refresh = true;
                    }
                });
            });

            let sep_y = ui.cursor().min.y;
            let sep_x0 = ui.cursor().min.x;
            ui.painter().line_segment(
                [
                    egui::pos2(sep_x0, sep_y),
                    egui::pos2(sep_x0 + inner_w, sep_y),
                ],
                Stroke::new(1.0_f32, p.border_subtle),
            );
            ui.add_space(4.0);

            egui::ScrollArea::vertical()
                .id_salt("aris_chat_list")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if app.aris_chats.is_empty() {
                        ui.add_space(12.0);
                        egui::Frame::none()
                            .fill(p.bg_surface)
                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                            .rounding(Rounding::same(10.0))
                            .inner_margin(egui::Margin::same(12.0))
                            .show(ui, |ui| {
                                ui.set_width((inner_w - 24.0).max(100.0));
                                ui.label(
                                    egui::RichText::new(
                                        "Todavía no tienes chats con Aris. Escribe abajo o pulsa \"+ Nuevo\".",
                                    )
                                    .small()
                                    .color(p.text_muted),
                                );
                            });
                        return;
                    }

                    let row_inner_w = (inner_w - 24.0).max(110.0);
                    let title_col_w = (row_inner_w - 48.0).max(70.0);

                    for c in &app.aris_chats {
                        let active = c.id == app.active_aris_chat_id;
                        let mut acted = false;
                        let fr = egui::Frame::none()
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
                                ui.set_width(row_inner_w);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(title_col_w, 32.0),
                                        egui::Layout::top_down(egui::Align::LEFT),
                                        |ui| {
                                            ui.spacing_mut().item_spacing.y = 2.0;
                                            let title_rt = egui::RichText::new(&c.title).color(
                                                if active {
                                                    p.text_primary
                                                } else {
                                                    p.text_secondary
                                                },
                                            );
                                            ui.add(
                                                egui::Label::new(if active {
                                                    title_rt.strong()
                                                } else {
                                                    title_rt
                                                })
                                                .truncate()
                                                .selectable(false),
                                            );
                                            let sub = if c.pinned {
                                                format!("Fijado · {}", c.updated_at)
                                            } else {
                                                c.updated_at.clone()
                                            };
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(sub)
                                                        .small()
                                                        .color(p.text_muted),
                                                )
                                                .truncate()
                                                .selectable(false),
                                            );
                                        },
                                    );

                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(if c.pinned {
                                                    "★"
                                                } else {
                                                    "☆"
                                                })
                                                .color(if c.pinned {
                                                    p.accent_primary
                                                } else {
                                                    p.text_muted
                                                }),
                                            )
                                            .min_size(egui::vec2(20.0, 24.0))
                                            .frame(false),
                                        )
                                        .on_hover_text(if c.pinned { "Desfijar" } else { "Fijar" })
                                        .clicked()
                                    {
                                        *pin_chat = Some(c.id);
                                        acted = true;
                                    }

                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("×").color(p.text_muted),
                                            )
                                            .min_size(egui::vec2(20.0, 24.0))
                                            .frame(false),
                                        )
                                        .on_hover_text("Eliminar chat")
                                        .clicked()
                                    {
                                        *delete_chat = Some(c.id);
                                        acted = true;
                                    }
                                });
                            });

                        let row_resp = fr.response.interact(egui::Sense::click());
                        if row_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            if !active {
                                ui.painter().rect_stroke(
                                    row_resp.rect,
                                    Rounding::same(10.0),
                                    Stroke::new(1.0_f32, p.border_subtle),
                                );
                            }
                        }
                        if row_resp.clicked() && !acted {
                            *select_chat = Some(c.id);
                        }
                        if active {
                            let r = row_resp.rect;
                            let bar = egui::Rect::from_min_size(
                                egui::pos2(r.min.x + 2.0, r.min.y + 8.0),
                                egui::vec2(3.0, (r.height() - 16.0).max(8.0)),
                            );
                            ui.painter().rect_filled(bar, Rounding::same(2.0), p.accent_primary);
                        }
                        ui.add_space(4.0);
                    }
                });
        });
}

fn show_aris_header_identity(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    show_back: bool,
) {
    if show_back && secondary_button(ui, p, "← Chats").clicked() {
        app.mobile_detail_open = false;
    }
    let (ico_r, _) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());
    ui.painter().rect_filled(
        ico_r,
        Rounding::same(9.0),
        p.accent_primary.gamma_multiply(0.15),
    );
    ui.painter().rect_stroke(
        ico_r,
        Rounding::same(9.0),
        Stroke::new(1.0_f32, p.accent_primary.gamma_multiply(0.35)),
    );
    draw_nav_icon(
        ui.painter(),
        ico_r.shrink(6.0),
        NavIcon::Aris,
        p.accent_primary,
    );

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Aris").strong().size(15.5));
            let (dot_r, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
            let dot_col = if app.offline_mode || app.token.is_none() {
                p.accent_secondary
            } else {
                p.success
            };
            ui.painter().circle_filled(dot_r.center(), 3.5, dot_col);
        });
        let sub = if app.offline_mode || app.token.is_none() {
            "Modo demo local".to_string()
        } else {
            format!(
                "Créditos hoy: {}/{}",
                app.aris_credits.remaining, app.aris_credits.daily_limit
            )
        };
        ui.label(egui::RichText::new(sub).small().color(p.text_muted));
    });
}

fn show_aris_mode_selector(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    egui::Frame::none()
        .fill(p.bg_base)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(9.0))
        .inner_margin(egui::Margin::same(3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for mode in [
                    ArisMode::Instantaneo,
                    ArisMode::Rapido,
                    ArisMode::Pensando,
                ] {
                    if segmented_tab(ui, p, app.aris_mode == mode, mode.label()).clicked() {
                        app.aris_mode = mode;
                    }
                }
            });
        });
}

fn show_aris_pane(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    width: f32,
    height: f32,
    show_back: bool,
    send_prompt: &mut Option<String>,
) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, height),
        egui::Layout::top_down(egui::Align::LEFT),
        |ui| {
            ui.set_min_size(egui::vec2(width, height));
            ui.set_max_width(width);
            ui.set_max_height(height);
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

            // 1) Top header bar (single row on desktop, two clean rows on narrow mobile)
            let hdr_inner_w = (width - 40.0).max(120.0);
            let hdr_resp = egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(20.0, 12.0))
                .show(ui, |ui| {
                    ui.set_width(hdr_inner_w);
                    ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
                    if width >= 500.0 {
                        ui.horizontal(|ui| {
                            ui.set_width(hdr_inner_w);
                            show_aris_header_identity(app, ui, p, show_back);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    show_aris_mode_selector(app, ui, p);
                                },
                            );
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.set_width(hdr_inner_w);
                            show_aris_header_identity(app, ui, p, show_back);
                        });
                        show_aris_mode_selector(app, ui, p);
                    }
                })
                .response;

            ui.painter().line_segment(
                [
                    egui::pos2(hdr_resp.rect.min.x, hdr_resp.rect.max.y),
                    egui::pos2(hdr_resp.rect.max.x, hdr_resp.rect.max.y),
                ],
                Stroke::new(1.0_f32, p.border_subtle),
            );

            if let Some(err) = &app.aris_error {
                egui::Frame::none()
                    .fill(p.danger.gamma_multiply(0.12))
                    .inner_margin(egui::Margin::symmetric(20.0, 8.0))
                    .show(ui, |ui| {
                        ui.set_width(hdr_inner_w);
                        ui.label(egui::RichText::new(err).small().color(p.danger));
                    });
            }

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
                            ui.set_width(hdr_inner_w);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                let input_w = (ui.available_width() - 104.0).max(110.0);
                                let resp = ui.add(
                                    egui::TextEdit::singleline(&mut app.aris_draft)
                                        .margin(egui::Margin::symmetric(12.0, 9.0))
                                        .desired_width(input_w)
                                        .hint_text("Pregúntale cualquier cosa a Aris…"),
                                );
                                let enter = resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));

                                let label = if app.aris_busy {
                                    "Pensando…"
                                } else {
                                    "Enviar"
                                };
                                let btn_clicked = ui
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

                                if (btn_clicked || enter) && !app.aris_busy {
                                    let prompt = app.aris_draft.trim().to_string();
                                    if !prompt.is_empty() {
                                        *send_prompt = Some(prompt);
                                        app.aris_draft.clear();
                                        resp.request_focus();
                                    }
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
                    let copied_key = app.aris_copied_key.clone();
                    let mut copy_action: Option<(String, String)> = None;
                    let scroll_h = ui.available_height().max(80.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, scroll_h),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("aris_msgs")
                                .auto_shrink([false, false])
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    egui::Frame::none()
                                        .inner_margin(egui::Margin::symmetric(22.0, 16.0))
                                        .show(ui, |ui| {
                                            let row_w = (width - 52.0).max(180.0);
                                            ui.set_width(row_w);

                                            if app.aris_messages.is_empty() && !app.aris_busy {
                                                ui.add_space((scroll_h * 0.14).max(16.0));
                                                ui.vertical_centered(|ui| {
                                                    let (hero_r, _) = ui.allocate_exact_size(
                                                        egui::vec2(54.0, 54.0),
                                                        egui::Sense::hover(),
                                                    );
                                                    paint_ambient_glow(
                                                        ui.painter(),
                                                        hero_r.center(),
                                                        34.0,
                                                        p.accent_primary,
                                                    );
                                                    ui.painter().rect_filled(
                                                        hero_r,
                                                        Rounding::same(14.0),
                                                        p.bg_elevated,
                                                    );
                                                    ui.painter().rect_stroke(
                                                        hero_r,
                                                        Rounding::same(14.0),
                                                        Stroke::new(
                                                            1.2_f32,
                                                            p.accent_primary.gamma_multiply(0.5),
                                                        ),
                                                    );
                                                    draw_nav_icon(
                                                        ui.painter(),
                                                        hero_r.shrink(11.0),
                                                        NavIcon::Aris,
                                                        p.accent_primary,
                                                    );
                                                    ui.add_space(12.0);
                                                    ui.label(
                                                        egui::RichText::new("¿En qué te ayudo hoy?")
                                                            .heading()
                                                            .strong(),
                                                    );
                                                    ui.add_space(4.0);
                                                    ui.label(
                                                        egui::RichText::new(
                                                            "Elige un modo de razonamiento arriba o empieza con una idea:",
                                                        )
                                                        .color(p.text_secondary),
                                                    );
                                                    ui.add_space(14.0);
                                                    ui.horizontal_wrapped(|ui| {
                                                        for suggestion in [
                                                            "Explica la arquitectura paso a paso",
                                                            "Ayúdame a redactar un anuncio claro",
                                                            "Dame ideas prácticas para hoy",
                                                        ] {
                                                            if secondary_button(ui, p, suggestion)
                                                                .clicked()
                                                            {
                                                                *send_prompt =
                                                                    Some(suggestion.to_string());
                                                            }
                                                        }
                                                    });
                                                });
                                                return;
                                            }

                                            let body_font =
                                                egui::TextStyle::Body.resolve(ui.style());
                                            let mono_font = egui::FontId::monospace(12.5);
                                            let pending_from_history = !app.aris_busy
                                                && app
                                                    .aris_messages
                                                    .last()
                                                    .map(|m| m.role == "user")
                                                    .unwrap_or(false);

                                            for m in &app.aris_messages {
                                                let is_user = m.role == "user";
                                                let has_code = !is_user && m.content.contains("```");
                                                let max_bubble_w = if has_code {
                                                    (row_w * 0.86).clamp(240.0, 680.0)
                                                } else {
                                                    (row_w * 0.74).clamp(200.0, 620.0)
                                                };
                                                let text_wrap_w = (max_bubble_w - 28.0).max(120.0);

                                                enum PreparedSeg {
                                                    Text(std::sync::Arc<egui::Galley>),
                                                    Code { lang: String, code: String },
                                                }

                                                let raw_segments = if is_user {
                                                    vec![ArisSegment::Text(m.content.clone())]
                                                } else {
                                                    parse_aris_segments(&m.content)
                                                };

                                                let mut prepared: Vec<PreparedSeg> =
                                                    Vec::with_capacity(raw_segments.len());
                                                let mut max_seg_w = 0.0_f32;
                                                for seg in raw_segments {
                                                    match seg {
                                                        ArisSegment::Text(t) => {
                                                            let clean = if is_user {
                                                                t
                                                            } else {
                                                                format_aris_prose(&t)
                                                            };
                                                            let g = ui.fonts(|f| {
                                                                f.layout(
                                                                    clean,
                                                                    body_font.clone(),
                                                                    p.text_primary,
                                                                    text_wrap_w,
                                                                )
                                                            });
                                                            max_seg_w = max_seg_w.max(g.size().x);
                                                            prepared.push(PreparedSeg::Text(g));
                                                        }
                                                        ArisSegment::Code { lang, code } => {
                                                            let cg = ui.fonts(|f| {
                                                                f.layout(
                                                                    code.clone(),
                                                                    mono_font.clone(),
                                                                    p.text_primary,
                                                                    f32::INFINITY,
                                                                )
                                                            });
                                                            max_seg_w = max_seg_w
                                                                .max(cg.size().x + 26.0)
                                                                .max(260.0);
                                                            prepared.push(PreparedSeg::Code {
                                                                lang,
                                                                code,
                                                            });
                                                        }
                                                    }
                                                }

                                                let header_min_w =
                                                    if is_user { 130.0 } else { 220.0 };
                                                let desired_w = (max_seg_w + 30.0)
                                                    .max(header_min_w)
                                                    .min(max_bubble_w);

                                                let bubble_round = Rounding {
                                                    nw: 15.0,
                                                    ne: 15.0,
                                                    sw: if is_user { 15.0 } else { 4.0 },
                                                    se: if is_user { 4.0 } else { 15.0 },
                                                };
                                                let fill = if is_user {
                                                    p.accent_primary.gamma_multiply(0.14)
                                                } else {
                                                    p.bg_elevated
                                                };
                                                let stroke_c = if is_user {
                                                    p.accent_primary.gamma_multiply(0.36)
                                                } else {
                                                    p.border_subtle
                                                };

                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 0.0;
                                                    if is_user {
                                                        ui.add_space(
                                                            (row_w - desired_w).max(0.0),
                                                        );
                                                    }
                                                    egui::Frame::none()
                                                        .fill(fill)
                                                        .stroke(Stroke::new(1.0_f32, stroke_c))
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
                                                                    egui::vec2(6.0, 6.0);
                                                                ui.horizontal(|ui| {
                                                                    if !is_user {
                                                                        let (sp_r, _) = ui
                                                                            .allocate_exact_size(
                                                                                egui::vec2(
                                                                                    13.0, 13.0,
                                                                                ),
                                                                                egui::Sense::hover(),
                                                                            );
                                                                        draw_nav_icon(
                                                                            ui.painter(),
                                                                            sp_r,
                                                                            NavIcon::Aris,
                                                                            p.accent_primary,
                                                                        );
                                                                    }
                                                                    ui.label(
                                                                        egui::RichText::new(
                                                                            if is_user {
                                                                                "Tú"
                                                                            } else {
                                                                                "Aris"
                                                                            },
                                                                        )
                                                                        .strong()
                                                                        .small()
                                                                        .color(if is_user {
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
                                                                    if !is_user {
                                                                        let msg_key = format!(
                                                                            "msg:{}",
                                                                            m.id
                                                                        );
                                                                        let msg_copied = copied_key
                                                                            .as_deref()
                                                                            == Some(
                                                                                msg_key.as_str(),
                                                                            );
                                                                        ui.with_layout(
                                                                            egui::Layout::right_to_left(
                                                                                egui::Align::Center,
                                                                            ),
                                                                            |ui| {
                                                                                if aris_copy_button(
                                                                                    ui,
                                                                                    p,
                                                                                    msg_copied,
                                                                                )
                                                                                .clicked()
                                                                                {
                                                                                    copy_action = Some((
                                                                                        msg_key,
                                                                                        m.content
                                                                                            .clone(),
                                                                                    ));
                                                                                }
                                                                            },
                                                                        );
                                                                    }
                                                                });

                                                                for (seg_idx, seg) in
                                                                    prepared.into_iter().enumerate()
                                                                {
                                                                    match seg {
                                                                        PreparedSeg::Text(
                                                                            galley,
                                                                        ) => {
                                                                            ui.label(galley);
                                                                        }
                                                                        PreparedSeg::Code {
                                                                            lang,
                                                                            code,
                                                                        } => {
                                                                            let code_key = format!(
                                                                                "code:{}:{}",
                                                                                m.id, seg_idx
                                                                            );
                                                                            let is_copied =
                                                                                copied_key
                                                                                    .as_deref()
                                                                                    == Some(
                                                                                        code_key
                                                                                            .as_str(),
                                                                                    );
                                                                            egui::Frame::none()
                                                                                .fill(p.bg_base)
                                                                                .stroke(Stroke::new(
                                                                                    1.0_f32,
                                                                                    p.border_strong,
                                                                                ))
                                                                                .rounding(Rounding::same(
                                                                                    10.0,
                                                                                ))
                                                                                .inner_margin(
                                                                                    egui::Margin::same(
                                                                                        0.0,
                                                                                    ),
                                                                                )
                                                                                .show(ui, |ui| {
                                                                                    ui.set_width(
                                                                                        inner_w,
                                                                                    );
                                                                                    ui.set_max_width(
                                                                                        inner_w,
                                                                                    );
                                                                                    let bar_resp =
                                                                                        egui::Frame::none()
                                                                                            .fill(p.bg_elevated.gamma_multiply(0.75))
                                                                                            .rounding(Rounding {
                                                                                                nw: 10.0,
                                                                                                ne: 10.0,
                                                                                                sw: 0.0,
                                                                                                se: 0.0,
                                                                                            })
                                                                                            .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                                                                                            .show(ui, |ui| {
                                                                                                ui.set_width((inner_w - 20.0).max(60.0));
                                                                                                ui.horizontal(|ui| {
                                                                                                    let lang_label = if lang.is_empty() {
                                                                                                        "código"
                                                                                                    } else {
                                                                                                        lang.as_str()
                                                                                                    };
                                                                                                    ui.label(
                                                                                                        egui::RichText::new(lang_label.to_uppercase())
                                                                                                            .monospace()
                                                                                                            .size(10.5)
                                                                                                            .strong()
                                                                                                            .color(p.text_muted),
                                                                                                    );
                                                                                                    ui.with_layout(
                                                                                                        egui::Layout::right_to_left(egui::Align::Center),
                                                                                                        |ui| {
                                                                                                            if aris_copy_button(ui, p, is_copied).clicked() {
                                                                                                                copy_action = Some((code_key, code.clone()));
                                                                                                            }
                                                                                                        },
                                                                                                    );
                                                                                                });
                                                                                            })
                                                                                            .response;
                                                                                    ui.painter().line_segment(
                                                                                        [
                                                                                            egui::pos2(bar_resp.rect.min.x, bar_resp.rect.max.y),
                                                                                            egui::pos2(bar_resp.rect.max.x, bar_resp.rect.max.y),
                                                                                        ],
                                                                                        Stroke::new(1.0_f32, p.border_subtle),
                                                                                    );
                                                                                    egui::Frame::none()
                                                                                        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                                                                                        .show(ui, |ui| {
                                                                                            ui.set_width((inner_w - 20.0).max(60.0));
                                                                                            egui::ScrollArea::horizontal()
                                                                                                .id_salt(format!("aris_code_{}_{}", m.id, seg_idx))
                                                                                                .auto_shrink([false, true])
                                                                                                .show(ui, |ui| {
                                                                                                    ui.label(
                                                                                                        egui::RichText::new(&code)
                                                                                                            .monospace()
                                                                                                            .size(12.5)
                                                                                                            .color(p.text_primary),
                                                                                                    );
                                                                                                });
                                                                                        });
                                                                                });
                                                                        }
                                                                    }
                                                                }
                                                            });
                                                        });
                                                });
                                                ui.add_space(10.0);
                                            }

                                            if app.aris_busy || pending_from_history {
                                                egui::Frame::none()
                                                    .fill(p.bg_elevated)
                                                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                                    .rounding(Rounding {
                                                        nw: 15.0,
                                                        ne: 15.0,
                                                        sw: 4.0,
                                                        se: 15.0,
                                                    })
                                                    .inner_margin(egui::Margin::symmetric(
                                                        14.0, 10.0,
                                                    ))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            let (sp_r, _) = ui.allocate_exact_size(
                                                                egui::vec2(14.0, 14.0),
                                                                egui::Sense::hover(),
                                                            );
                                                            draw_nav_icon(
                                                                ui.painter(),
                                                                sp_r,
                                                                NavIcon::Aris,
                                                                p.accent_primary,
                                                            );
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    "Aris está redactando…",
                                                                )
                                                                .italics()
                                                                .color(p.accent_primary),
                                                            );
                                                        });
                                                    });
                                            }
                                        });
                                });
                        },
                    );
                    if let Some((key, text)) = copy_action {
                        ui.ctx().copy_text(text);
                        let is_msg = key.starts_with("msg:");
                        app.aris_copied_key = Some(key);
                        app.status_banner = Some(
                            if is_msg {
                                "Respuesta copiada al portapapeles"
                            } else {
                                "Código copiado al portapapeles"
                            }
                            .into(),
                        );
                    }
                },
            );
        },
    );
}

enum ArisSegment {
    Text(String),
    Code { lang: String, code: String },
}

fn parse_aris_segments(content: &str) -> Vec<ArisSegment> {
    let mut out = Vec::new();
    let mut rest = content;
    while let Some(start) = rest.find("```") {
        let before = rest[..start].trim_matches('\n');
        if !before.trim().is_empty() {
            out.push(ArisSegment::Text(before.to_string()));
        }
        let after_ticks = &rest[start + 3..];
        let (lang, body_start) = match after_ticks.find('\n') {
            Some(nl) => (after_ticks[..nl].trim().to_string(), &after_ticks[nl + 1..]),
            None => (String::new(), after_ticks),
        };
        if let Some(end) = body_start.find("```") {
            let code = body_start[..end]
                .trim_end_matches(&['\r', '\n'][..])
                .to_string();
            out.push(ArisSegment::Code { lang, code });
            rest = &body_start[end + 3..];
        } else {
            let code = body_start
                .trim_end_matches(&['\r', '\n'][..])
                .to_string();
            out.push(ArisSegment::Code { lang, code });
            rest = "";
            break;
        }
    }
    let tail = rest.trim_matches('\n');
    if !tail.trim().is_empty() || out.is_empty() {
        out.push(ArisSegment::Text(if tail.is_empty() {
            content.to_string()
        } else {
            tail.to_string()
        }));
    }
    out
}

fn format_aris_prose(text: &str) -> String {
    let mut lines = Vec::new();
    for raw in text.lines() {
        let mut line = raw.trim_end().to_string();
        let trimmed = line.trim_start();
        if let Some(h) = trimmed
            .strip_prefix("### ")
            .or_else(|| trimmed.strip_prefix("## "))
            .or_else(|| trimmed.strip_prefix("# "))
        {
            line = h.trim().to_string();
        } else if let Some(b) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            line = format!("• {}", b.trim());
        }
        line = line.replace("**", "");
        lines.push(line);
    }
    lines.join("\n")
}

fn aris_copy_button(ui: &mut egui::Ui, p: &Palette, is_copied: bool) -> egui::Response {
    let btn_txt = if is_copied { "✓ Copiado" } else { "Copiar" };
    let btn_col = if is_copied { p.success } else { p.text_secondary };
    let btn_fill = if is_copied {
        p.success.gamma_multiply(0.14)
    } else {
        p.bg_base
    };
    let btn_stroke = if is_copied {
        p.success.gamma_multiply(0.45)
    } else {
        p.border_subtle
    };
    ui.add(
        egui::Button::new(
            egui::RichText::new(btn_txt)
                .size(11.0)
                .strong()
                .color(btn_col),
        )
        .fill(btn_fill)
        .stroke(Stroke::new(1.0_f32, btn_stroke))
        .rounding(Rounding::same(6.0)),
    )
}
