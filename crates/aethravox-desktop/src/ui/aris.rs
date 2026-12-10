use aethravox_core::{ArisChatDto, ArisMessageDto, ArisMode};
use egui::Rounding;

use crate::api::{
    spawn_aris_chats, spawn_aris_create_chat, spawn_aris_credits, spawn_aris_delete_chat,
    spawn_aris_messages, spawn_aris_pin_chat, spawn_aris_send,
};
use crate::app::AethravoxApp;
use crate::theme::{badge_pill, card_frame, draw_nav_icon, primary_button, secondary_button, segmented_tab, NavIcon, Palette};

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let ctx = ui.ctx().clone();
    let mut create_chat = false;
    let mut select_chat: Option<i64> = None;
    let mut pin_chat: Option<i64> = None;
    let mut delete_chat: Option<i64> = None;
    let mut send_prompt: Option<String> = None;
    let mut refresh = false;

    let mobile = app.is_mobile_layout(&ctx);

    if mobile {
        if !app.mobile_detail_open {
            show_aris_list(
                app,
                ui,
                p,
                ui.available_width(),
                &mut create_chat,
                &mut refresh,
                &mut select_chat,
                &mut pin_chat,
                &mut delete_chat,
            );
        } else {
            show_aris_pane(app, ui, p, true, &mut send_prompt);
        }
    } else {
        ui.horizontal(|ui| {
            show_aris_list(
                app,
                ui,
                p,
                250.0,
                &mut create_chat,
                &mut refresh,
                &mut select_chat,
                &mut pin_chat,
                &mut delete_chat,
            );
            ui.add_space(8.0);
            show_aris_pane(app, ui, p, false, &mut send_prompt);
        });
    }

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
                    "[Modo {}] Recibido: \"{}\". Inicia sesión conectado al servidor para respuestas reales de Aris (Ollama / Failover).",
                    app.aris_mode.label(),
                    prompt
                ),
                model: Some("aris-demo".into()),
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
            app.aris_error = Some("Crea o selecciona un chat de Aris primero.".into());
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_aris_list(
    app: &AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    width: f32,
    create_chat: &mut bool,
    refresh: &mut bool,
    select_chat: &mut Option<i64>,
    pin_chat: &mut Option<i64>,
    delete_chat: &mut Option<i64>,
) {
    card_frame(p).show(ui, |ui| {
        ui.set_width(width);
        ui.set_min_height(ui.available_height());
        ui.horizontal(|ui| {
            let (ico_r, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
            draw_nav_icon(ui.painter(), ico_r, NavIcon::Aris, p.accent_primary);
            ui.heading("Aris");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary_button(ui, p, "+ Nuevo").clicked() {
                    *create_chat = true;
                }
                if ui.button("↻").on_hover_text("Actualizar").clicked() {
                    *refresh = true;
                }
            });
        });
        ui.separator();

        egui::ScrollArea::vertical()
            .id_salt("aris_chat_list")
            .show(ui, |ui| {
                for c in &app.aris_chats {
                    let active = c.id == app.active_aris_chat_id;
                    let mut acted = false;
                    let fr = egui::Frame::none()
                        .fill(if active { p.bg_elevated } else { p.bg_base })
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            if active { p.accent_primary } else { p.border_subtle },
                        ))
                        .rounding(Rounding::same(9.0))
                        .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .small_button("🗑")
                                        .on_hover_text("Eliminar chat")
                                        .clicked()
                                    {
                                        *delete_chat = Some(c.id);
                                        acted = true;
                                    }
                                    if ui
                                        .small_button("📌")
                                        .on_hover_text("Fijar / Desfijar")
                                        .clicked()
                                    {
                                        *pin_chat = Some(c.id);
                                        acted = true;
                                    }
                                    ui.with_layout(
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            let label = if c.pinned {
                                                format!("📌 {}", c.title)
                                            } else {
                                                c.title.clone()
                                            };
                                            ui.add(
                                                egui::Label::new(
                                                    egui::RichText::new(label).color(if active {
                                                        p.text_primary
                                                    } else {
                                                        p.text_secondary
                                                    }),
                                                )
                                                .truncate(),
                                            );
                                        },
                                    );
                                },
                            );
                        });
                    let row_resp = fr.response.interact(egui::Sense::click());
                    if row_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if row_resp.clicked() && !acted {
                        *select_chat = Some(c.id);
                    }
                    if active {
                        let r = row_resp.rect;
                        let bar = egui::Rect::from_min_size(
                            egui::pos2(r.min.x + 2.0, r.min.y + 6.0),
                            egui::vec2(3.0, (r.height() - 12.0).max(8.0)),
                        );
                        ui.painter().rect_filled(bar, Rounding::same(2.0), p.accent_primary);
                    }
                    ui.add_space(5.0);
                }
            });
    });
}

fn show_aris_pane(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    show_back: bool,
    send_prompt: &mut Option<String>,
) {
    card_frame(p).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(ui.available_height());

        ui.horizontal_wrapped(|ui| {
            if show_back && secondary_button(ui, p, "← Chats").clicked() {
                app.mobile_detail_open = false;
            }
            let (ico_r, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
            ui.painter().rect_filled(
                ico_r,
                Rounding::same(7.0),
                p.accent_primary.gamma_multiply(0.14),
            );
            draw_nav_icon(ui.painter(), ico_r.shrink(4.0), NavIcon::Aris, p.accent_primary);
            ui.heading("Aris Core");
            if app.offline_mode || app.token.is_none() {
                badge_pill(
                    ui,
                    "Demo local",
                    p.accent_secondary.gamma_multiply(0.18),
                    p.accent_secondary,
                );
            } else {
                badge_pill(
                    ui,
                    &format!(
                        "Créditos: {}/{}",
                        app.aris_credits.remaining, app.aris_credits.daily_limit
                    ),
                    p.success.gamma_multiply(0.18),
                    p.success,
                );
            }
            egui::Frame::none()
                .fill(p.bg_base)
                .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                .rounding(Rounding::same(9.0))
                .inner_margin(egui::Margin::same(3.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for mode in [ArisMode::Instantaneo, ArisMode::Rapido, ArisMode::Pensando] {
                            if segmented_tab(ui, p, app.aris_mode == mode, mode.label()).clicked() {
                                app.aris_mode = mode;
                            }
                        }
                    });
                });
        });

        if let Some(err) = &app.aris_error {
            ui.label(egui::RichText::new(err).small().color(p.danger));
        }
        ui.separator();

        let msg_h = (ui.available_height() - 56.0).max(160.0);
        egui::ScrollArea::vertical()
            .id_salt("aris_msgs")
            .max_height(msg_h)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for m in &app.aris_messages {
                    let is_user = m.role == "user";
                    let bubble_round = Rounding {
                        nw: 14.0,
                        ne: 14.0,
                        sw: if is_user { 14.0 } else { 4.0 },
                        se: if is_user { 4.0 } else { 14.0 },
                    };
                    let fill = if is_user {
                        p.accent_secondary.gamma_multiply(0.11)
                    } else {
                        p.bg_elevated
                    };
                    let stroke = if is_user {
                        p.accent_secondary.gamma_multiply(0.32)
                    } else {
                        p.border_subtle
                    };
                    egui::Frame::none()
                        .fill(fill)
                        .stroke(egui::Stroke::new(1.0_f32, stroke))
                        .rounding(bubble_round)
                        .inner_margin(egui::Margin::symmetric(14.0, 11.0))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if !is_user {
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
                                }
                                ui.label(
                                    egui::RichText::new(if is_user { "Tú" } else { "Aris" })
                                        .strong()
                                        .color(if is_user {
                                            p.accent_secondary
                                        } else {
                                            p.accent_primary
                                        }),
                                );
                                if let Some(model) = &m.model {
                                    badge_pill(ui, model, p.bg_base, p.text_muted);
                                }
                                ui.label(
                                    egui::RichText::new(&m.created_at)
                                        .small()
                                        .color(p.text_muted),
                                );
                            });
                            ui.add_space(4.0);
                            ui.label(&m.content);
                        });
                    ui.add_space(6.0);
                }
                if app.aris_busy {
                    ui.label(
                        egui::RichText::new("✨ Aris está pensando…")
                            .italics()
                            .color(p.accent_primary),
                    );
                }
            });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let enter = ui
                .add(
                    egui::TextEdit::singleline(&mut app.aris_draft)
                        .desired_width((ui.available_width() - 105.0).max(120.0))
                        .hint_text("Pregúntale a Aris…"),
                )
                .lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter));

            let label = if app.aris_busy {
                "Pensando…"
            } else {
                "Enviar"
            };
            if (primary_button(ui, p, label).clicked() || enter) && !app.aris_busy {
                let prompt = app.aris_draft.trim().to_string();
                if !prompt.is_empty() {
                    *send_prompt = Some(prompt);
                    app.aris_draft.clear();
                }
            }
        });
    });
}
