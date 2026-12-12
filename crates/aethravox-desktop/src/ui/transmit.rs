use crate::api::spawn_fetch_transmit_rooms;
use crate::app::AethravoxApp;
use crate::assets::{
    svg_button, svg_danger_button, svg_image, svg_primary_button, AppIcon,
};
use crate::theme::{
    badge_pill, card_frame, elevated_frame, segmented_tab, Palette,
};

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let ctx = ui.ctx().clone();
    let base = app.server_url.trim_end_matches('/').to_string();

    let mut launch_role: Option<(&'static str, String)> = None;
    let mut connect_ws_join: Option<(String, String)> = None;
    let mut disconnect_ws = false;
    let mut refresh_rooms = false;

    egui::ScrollArea::vertical()
        .id_salt("transmit_scroll")
        .show(ui, |ui| {
            card_frame(p).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(svg_image(AppIcon::TransmitAntenna, 22.0, p.accent_primary));
                    ui.heading("Transmitir — Pantalla P2P");
                    if app.transmit_ws_connected {
                        badge_pill(
                            ui,
                            "● Control WS activo",
                            p.success.gamma_multiply(0.18),
                            p.success,
                        );
                    } else {
                        badge_pill(
                            ui,
                            "WebRTC Peer-to-Peer",
                            p.accent_secondary.gamma_multiply(0.18),
                            p.accent_secondary,
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if svg_button(ui, p, AppIcon::AexosBrowser, "Web").clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab(format!("{base}/transmitir")));
                        }
                        if svg_button(ui, p, AppIcon::ShellRefresh, "Salas activas")
                            .on_hover_text("Actualizar salas en vivo")
                            .clicked()
                        {
                            refresh_rooms = true;
                        }
                    });
                });

                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(
                        "Comparte pantalla, cámara y audio en tiempo real mediante salas WebRTC P2P con control remoto señalizado por el servidor.",
                    )
                    .color(p.text_muted),
                );

                if let Some(err) = &app.transmit_error {
                    ui.add_space(8.0);
                    egui::Frame::none()
                        .fill(p.danger.gamma_multiply(0.14))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(err).small().color(p.danger));
                        });
                }

                if !app.transmit_status.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(&app.transmit_status)
                            .small()
                            .color(p.accent_secondary),
                    );
                }

                ui.add_space(12.0);
                elevated_frame(p).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Sala:").strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut app.transmit_room)
                                .desired_width(ui.available_width().min(190.0))
                                .hint_text("estudio-01"),
                        );
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Contraseña:").strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut app.transmit_password)
                                .password(true)
                                .desired_width(ui.available_width().min(150.0))
                                .hint_text("aethra"),
                        );
                    });

                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Fuente de emisión:").small().color(p.text_muted));
                        if segmented_tab(ui, p, app.transmit_source_screen, "🖥 Pantalla").clicked() {
                            app.transmit_source_screen = true;
                        }
                        if segmented_tab(ui, p, !app.transmit_source_screen, "📷 Cámara").clicked() {
                            app.transmit_source_screen = false;
                        }
                    });

                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        let room_val = if app.transmit_room.trim().is_empty() {
                            "estudio-01".to_string()
                        } else {
                            app.transmit_room.trim().to_string()
                        };
                        if svg_primary_button(ui, p, AppIcon::TransmitBroadcast, "Emitir WebRTC")
                            .clicked()
                        {
                            if app.transmit_room.trim().is_empty() {
                                app.transmit_room = room_val.clone();
                            }
                            if app.transmit_password.trim().is_empty() {
                                app.transmit_password = "aethra".to_string();
                            }
                            launch_role = Some(("sender", room_val.clone()));
                        }
                        if svg_button(ui, p, AppIcon::DocsEye, "Ver transmisión").clicked() {
                            if app.transmit_room.trim().is_empty() {
                                app.transmit_room = room_val.clone();
                            }
                            if app.transmit_password.trim().is_empty() {
                                app.transmit_password = "aethra".to_string();
                            }
                            launch_role = Some(("receiver", room_val.clone()));
                        }
                        if !app.offline_mode && app.token.is_some() {
                            if app.transmit_ws_connected {
                                if svg_danger_button(
                                    ui,
                                    p,
                                    AppIcon::ShellClose,
                                    "Cerrar monitor WS",
                                )
                                .clicked()
                                {
                                    disconnect_ws = true;
                                }
                            } else if svg_button(
                                ui,
                                p,
                                AppIcon::TransmitLinkShare,
                                "Monitor / Control WS",
                            )
                            .on_hover_text("Conectar al canal WebSocket de esta sala para ver espectadores y control remoto")
                            .clicked()
                            {
                                let pass_val = if app.transmit_password.trim().is_empty() {
                                    "aethra".to_string()
                                } else {
                                    app.transmit_password.trim().to_string()
                                };
                                connect_ws_join = Some((room_val, pass_val));
                            }
                        }
                    });
                });

                if app.transmit_ws_connected {
                    ui.add_space(12.0);
                    elevated_frame(p).show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(egui::RichText::new("Control y espectadores de sala").strong());
                            if let Some(rname) = &app.transmit_active_room {
                                badge_pill(
                                    ui,
                                    rname,
                                    p.accent_primary.gamma_multiply(0.18),
                                    p.accent_primary,
                                );
                            }
                            if !app.transmit_owner_display.is_empty() {
                                ui.label(
                                    egui::RichText::new(format!("Emisor: {}", app.transmit_owner_display))
                                        .small()
                                        .color(p.text_muted),
                                );
                            }
                        });
                        ui.add_space(6.0);

                        if let Some((_, cname)) = &app.transmit_controller {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("🖱 Control remoto activo: {cname}"))
                                        .small()
                                        .color(p.accent_secondary),
                                );
                                if app.transmit_role.as_deref() == Some("sender")
                                    && svg_danger_button(
                                        ui,
                                        p,
                                        AppIcon::ShellClose,
                                        "Revocar control",
                                    )
                                    .clicked()
                                {
                                    let _ = crate::notify::send_transmit_json(
                                        serde_json::json!({ "type": "revoke_control" }).to_string(),
                                    );
                                }
                            });
                        } else if app.transmit_role.as_deref() == Some("receiver") {
                            if svg_button(
                                ui,
                                p,
                                AppIcon::TransmitUsers,
                                "Solicitar control remoto",
                            )
                            .clicked()
                            {
                                let _ = crate::notify::send_transmit_json(
                                    serde_json::json!({ "type": "request_control" }).to_string(),
                                );
                                app.transmit_status =
                                    "Solicitud de control remoto enviada al emisor…".into();
                            }
                        }

                        if !app.transmit_control_requests.is_empty() {
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("Solicitudes de control:").small().strong());
                            let reqs = app.transmit_control_requests.clone();
                            for (pid, pname) in reqs {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(egui::RichText::new(&pname).small());
                                    if svg_primary_button(ui, p, AppIcon::ShellCheck, "Aprobar")
                                        .clicked()
                                    {
                                        let _ = crate::notify::send_transmit_json(
                                            serde_json::json!({
                                                "type": "grant_control",
                                                "target": pid,
                                            })
                                            .to_string(),
                                        );
                                    }
                                });
                            }
                        }

                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "Espectadores conectados en monitor: {}",
                                app.transmit_peers.len()
                            ))
                            .small()
                            .color(p.text_muted),
                        );
                        for (_, pname) in &app.transmit_peers {
                            ui.label(egui::RichText::new(format!("  • {pname}")).small());
                        }
                    });
                }

                ui.add_space(12.0);
                elevated_frame(p).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new("Salas activas en el servidor").strong());
                        badge_pill(
                            ui,
                            &format!("{}", app.transmit_rooms.len()),
                            p.bg_surface,
                            p.text_secondary,
                        );
                    });
                    ui.add_space(6.0);
                    if app.transmit_rooms.is_empty() {
                        ui.label(
                            egui::RichText::new(
                                "No hay salas transmitiendo ahora mismo. Crea una arriba con '📺 Emitir WebRTC' o pulsa '↻ Salas activas'.",
                            )
                            .small()
                            .color(p.text_muted),
                        );
                    } else {
                        let rooms = app.transmit_rooms.clone();
                        for r in rooms {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new(&r.name).strong());
                                ui.label(
                                    egui::RichText::new(format!(
                                        "por {} · {} viendo",
                                        r.owner_display, r.receiver_count
                                    ))
                                    .small()
                                    .color(p.text_muted),
                                );
                                if svg_button(ui, p, AppIcon::ShellCheck, "Elegir").clicked() {
                                    app.transmit_room = r.name.clone();
                                }
                                if svg_primary_button(ui, p, AppIcon::DocsEye, "Ver").clicked() {
                                    app.transmit_room = r.name.clone();
                                    launch_role = Some(("receiver", r.name));
                                }
                            });
                            ui.add_space(4.0);
                        }
                    }
                });
            });
        });

    if refresh_rooms && !app.offline_mode && app.token.is_some() {
        spawn_fetch_transmit_rooms(
            &app.rt,
            app.tx.clone(),
            ctx.clone(),
            app.server_url.clone(),
            app.token.clone(),
        );
    }
    if disconnect_ws {
        crate::notify::stop_transmit_ws();
        app.transmit_ws_connected = false;
        app.transmit_active_room = None;
        app.transmit_role = None;
        app.transmit_peers.clear();
        app.transmit_control_requests.clear();
        app.transmit_controller = None;
        app.transmit_status = "Monitor WS desconectado.".into();
    }
    if let Some((room, pass)) = connect_ws_join {
        if let Some(tok) = app.token.clone() {
            let init = serde_json::json!({
                "type": "join_room",
                "name": room,
                "password": pass,
            })
            .to_string();
            app.transmit_error = None;
            app.transmit_status = "Conectando monitor WS…".into();
            crate::notify::start_transmit_ws(
                &app.rt,
                app.tx.clone(),
                ctx.clone(),
                app.server_url.clone(),
                tok,
                Some(init),
            );
        }
    }
    if let Some((role, room)) = launch_role {
        let pass = if app.transmit_password.trim().is_empty() {
            "aethra".to_string()
        } else {
            app.transmit_password.trim().to_string()
        };
        app.launch_webrtc_transmit(&ctx, role, &room, &pass, app.transmit_source_screen);
    }
}
