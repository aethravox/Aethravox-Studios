use aethravox_core::{ArisChatDto, ArisMessageDto, ArisMode, PlaygroundFileDto};
use egui::{Rounding, Stroke};

use crate::api::{
    spawn_aris_chats, spawn_aris_create_chat, spawn_aris_credits, spawn_aris_delete_chat,
    spawn_aris_messages, spawn_aris_pin_chat, spawn_aris_send,
};
use crate::app::{AethravoxApp, Route};
use crate::assets::{
    svg_button, svg_image, svg_primary_button, svg_square_button, AppIcon,
};
use crate::pg_workspace::{sanitize_rel_path, PlaygroundMode};
use crate::theme::{
    contrast_fg, paint_ambient_glow, secondary_button, segmented_tab, Palette,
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
        // Si el chat anterior quedó vacío (0 mensajes), lo eliminamos en vez de acumular vacíos
        let prev_id = app.active_aris_chat_id;
        if prev_id > 0 && app.aris_messages.is_empty() && !app.aris_busy {
            if app.offline_mode || app.token.is_none() {
                app.aris_chats.retain(|c| c.id != prev_id);
            } else {
                spawn_aris_delete_chat(
                    &app.rt,
                    app.tx.clone(),
                    ctx.clone(),
                    app.server_url.clone(),
                    app.token.clone(),
                    prev_id,
                );
            }
        }
        // Modo borrador: el chat no se crea en servidor ni en la lista hasta enviar el primer mensaje
        app.active_aris_chat_id = 0;
        app.aris_messages.clear();
        app.aris_error = None;
        app.aris_copied_key = None;
        app.mobile_detail_open = true;
    }

    if let Some(cid) = select_chat {
        let prev_id = app.active_aris_chat_id;
        if prev_id > 0 && prev_id != cid && app.aris_messages.is_empty() && !app.aris_busy {
            if app.offline_mode || app.token.is_none() {
                app.aris_chats.retain(|c| c.id != prev_id);
            } else {
                spawn_aris_delete_chat(
                    &app.rt,
                    app.tx.clone(),
                    ctx.clone(),
                    app.server_url.clone(),
                    app.token.clone(),
                    prev_id,
                );
            }
        }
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
                thinking: None,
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
                thinking: None,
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
                thinking: None,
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
                ui.put(ico_r.shrink(5.0), svg_image(AppIcon::ArisSparkle, 16.0, p.accent_primary));
                ui.label(egui::RichText::new("Aris").heading().strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if svg_primary_button(ui, p, AppIcon::ArisChatNew, "Nuevo").clicked() {
                        *create_chat = true;
                    }
                    if svg_square_button(ui, p, AppIcon::ShellRefresh, false, "Actualizar")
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

                                    let pin_r = ui
                                        .add(svg_image(
                                            AppIcon::ArisPin,
                                            14.0,
                                            if c.pinned {
                                                p.accent_primary
                                            } else {
                                                p.text_muted
                                            },
                                        ))
                                        .interact(egui::Sense::click())
                                        .on_hover_text(if c.pinned { "Desfijar" } else { "Fijar" });
                                    if pin_r.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if pin_r.clicked() {
                                        *pin_chat = Some(c.id);
                                        acted = true;
                                    }

                                    let del_r = ui
                                        .add(svg_image(AppIcon::ShellTrash, 14.0, p.text_muted))
                                        .interact(egui::Sense::click())
                                        .on_hover_text("Eliminar chat");
                                    if del_r.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if del_r.clicked() {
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
    if show_back && svg_button(ui, p, AppIcon::ShellBack, "Chats").clicked() {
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
    ui.put(
        ico_r.shrink(6.0),
        svg_image(AppIcon::ArisSparkle, 20.0, p.accent_primary),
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
                    let mut playground_action: Option<(usize, Vec<(String, String)>)> = None;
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
                                                    ui.put(
                                                        hero_r.shrink(11.0),
                                                        svg_image(
                                                            AppIcon::ArisSparkle,
                                                            32.0,
                                                            p.accent_primary,
                                                        ),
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
                                                let mut msg_code_blocks: Vec<(String, String)> =
                                                    Vec::new();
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
                                                            msg_code_blocks.push((lang.clone(), code.clone()));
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
                                                                        ui.add(svg_image(
                                                                            AppIcon::ArisSparkle,
                                                                            14.0,
                                                                            p.accent_primary,
                                                                        ));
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

                                                                if !is_user {
                                                                    if let Some(thought) = m.thinking.as_deref() {
                                                                        if !thought.trim().is_empty() {
                                                                            egui::CollapsingHeader::new(
                                                                                egui::RichText::new("Razonamiento")
                                                                                    .size(11.5)
                                                                                    .color(p.text_muted),
                                                                            )
                                                                            .id_salt(format!("aris_think_{}", m.id))
                                                                            .default_open(false)
                                                                            .show(ui, |ui| {
                                                                                ui.label(
                                                                                    egui::RichText::new(thought.trim())
                                                                                        .size(11.5)
                                                                                        .italics()
                                                                                        .color(p.text_secondary),
                                                                                );
                                                                            });
                                                                            ui.add_space(4.0);
                                                                        }
                                                                    }
                                                                }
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
                                                                                                    let block_pos = msg_code_blocks
                                                                                                        .iter()
                                                                                                        .position(|(bl, bc)| bl == &lang && bc == &code)
                                                                                                        .unwrap_or(0);
                                                                                                    ui.with_layout(
                                                                                                        egui::Layout::right_to_left(egui::Align::Center),
                                                                                                        |ui| {
                                                                                                            if aris_copy_button(ui, p, is_copied).clicked() {
                                                                                                                copy_action = Some((code_key, code.clone()));
                                                                                                            }
                                                                                                            if aris_playground_button(ui, p).clicked() {
                                                                                                                playground_action = Some((block_pos, msg_code_blocks.clone()));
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
                                                            ui.add(svg_image(
                                                                AppIcon::ArisThink,
                                                                15.0,
                                                                p.accent_primary,
                                                            ));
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
                    if let Some((clicked_idx, blocks)) = playground_action {
                        send_aris_blocks_to_playground(app, ui.ctx(), clicked_idx, &blocks);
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

fn aris_playground_button(ui: &mut egui::Ui, p: &Palette) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new("🧪 A Playground")
                .size(11.0)
                .strong()
                .color(p.accent_secondary),
        )
        .fill(p.accent_primary.gamma_multiply(0.14))
        .stroke(Stroke::new(1.0_f32, p.accent_primary.gamma_multiply(0.45)))
        .rounding(Rounding::same(6.0)),
    )
    .on_hover_text("Llevar código directo a Playground")
}

fn is_web_lang(lang: &str) -> bool {
    matches!(
        lang,
        "html" | "htm" | "css" | "scss" | "js" | "javascript" | "mjs" | "svg"
    )
}

fn is_rust_lang(lang: &str) -> bool {
    matches!(lang, "rust" | "rs" | "toml" | "cargo")
}

fn infer_path_for_block(
    code: &str,
    lang: &str,
    idx_1: usize,
    used: &mut Vec<String>,
) -> String {
    for raw in code.lines().take(3) {
        let t = raw.trim();
        let rest = t
            .strip_prefix("//")
            .or_else(|| t.strip_prefix('#'))
            .or_else(|| t.strip_prefix("/*"))
            .or_else(|| t.strip_prefix("<!--"));
        if let Some(mut cand) = rest {
            cand = cand.trim();
            cand = cand.strip_suffix("*/").unwrap_or(cand).trim();
            cand = cand.strip_suffix("-->").unwrap_or(cand).trim();
            for prefix in ["file:", "archivo:", "path:"] {
                if cand.to_lowercase().starts_with(prefix) {
                    cand = cand[prefix.len()..].trim();
                }
            }
            if !cand.contains(' ') && cand.contains('.') {
                if let Some(clean) = sanitize_rel_path(cand) {
                    if !used.iter().any(|u| u == &clean) {
                        used.push(clean.clone());
                        return clean;
                    }
                }
            }
        }
    }

    let base = match lang {
        "toml" | "cargo" => {
            if used.iter().any(|u| u == "Cargo.toml") {
                format!("config_{idx_1}.toml")
            } else {
                "Cargo.toml".to_string()
            }
        }
        "rust" | "rs" => {
            if used.iter().any(|u| u == "src/main.rs") {
                format!("src/mod_{idx_1}.rs")
            } else {
                "src/main.rs".to_string()
            }
        }
        "html" | "htm" => "index.html".to_string(),
        "css" | "scss" => "styles.css".to_string(),
        "js" | "javascript" | "mjs" => "app.js".to_string(),
        "ts" | "typescript" => "main.ts".to_string(),
        "py" | "python" => "main.py".to_string(),
        "json" => "data.json".to_string(),
        "sh" | "bash" => "run.sh".to_string(),
        "sql" => "schema.sql".to_string(),
        "md" | "markdown" => "README.md".to_string(),
        other
            if !other.is_empty()
                && other != "código"
                && other != "codigo"
                && other
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') =>
        {
            format!("archivo_{idx_1}.{other}")
        }
        _ => format!("archivo_{idx_1}.txt"),
    };

    let mut candidate = base.clone();
    let mut suffix = 2usize;
    while used.iter().any(|u| u == &candidate) {
        if let Some(dot) = base.rfind('.') {
            candidate = format!("{}_{}{}", &base[..dot], suffix, &base[dot..]);
        } else {
            candidate = format!("{}_{}", base, suffix);
        }
        suffix += 1;
    }
    used.push(candidate.clone());
    candidate
}

fn send_aris_blocks_to_playground(
    app: &mut AethravoxApp,
    ctx: &egui::Context,
    clicked_idx: usize,
    blocks: &[(String, String)],
) {
    if blocks.is_empty() {
        return;
    }
    let items: Vec<(String, String)> = blocks
        .iter()
        .map(|(l, c)| (l.trim().to_lowercase(), c.clone()))
        .collect();
    let clicked_pos = clicked_idx.min(items.len().saturating_sub(1));
    let (clicked_lang, clicked_code) = &items[clicked_pos];

    let all_web = items.iter().all(|(l, _)| is_web_lang(l));
    let has_rust = items.iter().any(|(l, _)| is_rust_lang(l));

    app.pg_stream_stage = 0;
    app.pg_stream_cursor = 0;
    app.pg_rename_open = false;
    app.pg_error = None;
    app.pg_note = "🧪 Código enviado directo desde Aris Chat".to_string();

    if is_web_lang(clicked_lang) && (all_web || !has_rust) {
        app.pg_mode = PlaygroundMode::WebLive;
        let mut html = String::new();
        let mut css = String::new();
        let mut js = String::new();
        for (l, c) in &items {
            match l.as_str() {
                "html" | "htm" | "svg" => html = c.clone(),
                "css" | "scss" => css = c.clone(),
                "js" | "javascript" | "mjs" => js = c.clone(),
                _ => {}
            }
        }
        match clicked_lang.as_str() {
            "html" | "htm" | "svg" => {
                html = clicked_code.clone();
                app.pg_tab = 0;
            }
            "css" | "scss" => {
                css = clicked_code.clone();
                app.pg_tab = 1;
            }
            _ => {
                js = clicked_code.clone();
                app.pg_tab = 2;
            }
        }
        app.pg_html = html;
        app.pg_css = css;
        app.pg_js = js;
    } else {
        let mut used = Vec::new();
        let mut files = Vec::with_capacity(items.len() + 1);
        let mut active_path = String::new();
        for (idx, (l, c)) in items.iter().enumerate() {
            let path = infer_path_for_block(c, l, idx + 1, &mut used);
            if idx == clicked_pos {
                active_path = path.clone();
            }
            files.push(PlaygroundFileDto {
                path,
                content: c.clone(),
            });
        }
        let rust_detected = has_rust
            || files
                .iter()
                .any(|f| f.path.ends_with(".rs") || f.path == "Cargo.toml");
        if rust_detected && !files.iter().any(|f| f.path == "Cargo.toml") {
            files.insert(
                0,
                PlaygroundFileDto {
                    path: "Cargo.toml".into(),
                    content: "[package]\nname = \"aethravox_app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n".into(),
                },
            );
        }
        let active_idx = files
            .iter()
            .position(|f| f.path == active_path)
            .unwrap_or(0);
        app.pg_mode = if rust_detected {
            PlaygroundMode::RustProject
        } else {
            PlaygroundMode::MultiFile
        };
        app.pg_files = files;
        app.pg_active_file = active_idx;
    }

    app.navigate_to(ctx, Route::Playground);
    app.status_banner = Some("Código enviado directo a Playground.".into());
}
