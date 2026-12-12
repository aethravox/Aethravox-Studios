use aethravox_core::{
    ColorMode, LinkConsumeRequest, LoginRequest, RecoverRequest, RegisterRequest,
    ResetPasswordRequest,
};
use egui::{Color32, Rounding, Stroke};

use crate::api::{spawn_link_consume, spawn_login, spawn_recover, spawn_register, spawn_reset};
use crate::app::AethravoxApp;
use crate::assets::{
    brand_logo_image, svg_button, svg_primary_button, AppIcon,
};
use crate::theme::{paint_ambient_glow, segmented_tab, Palette};

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
    let mobile = app.is_mobile_layout(ctx);

    egui::ScrollArea::vertical().id_salt("login_scroll").show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(if mobile { 18.0 } else { 38.0 });

            // Logo real de Aethravox Studios con halo ambiental
            let emblem_sz = if mobile { 64.0 } else { 80.0 };
            let (emblem_rect, _) =
                ui.allocate_exact_size(egui::vec2(emblem_sz, emblem_sz), egui::Sense::hover());
            paint_ambient_glow(
                ui.painter(),
                emblem_rect.center(),
                emblem_sz * 0.78,
                p.accent_primary,
            );
            ui.put(emblem_rect, brand_logo_image(emblem_sz, 16.0));

            ui.add_space(10.0);
            ui.label(
                egui::RichText::new("Aethravox Studios")
                    .size(if mobile { 23.0 } else { 27.0 })
                    .strong()
                    .color(p.text_primary),
            );
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new("AI Engineers · App Dev · Games")
                    .small()
                    .color(p.text_muted),
            );
            ui.add_space(if mobile { 14.0 } else { 22.0 });

            let card_w = (ui.available_width() - 24.0).clamp(260.0, 436.0);
            egui::Frame::none()
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, p.border_strong))
                .rounding(Rounding::same(16.0))
                .inner_margin(egui::Margin::same(if mobile { 16.0 } else { 26.0 }))
                .show(ui, |ui| {
                    ui.set_width(card_w);
                    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {

                    // Pestañas segmentadas estilo auth-tabs
                    egui::Frame::none()
                        .fill(p.bg_base)
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .rounding(Rounding::same(11.0))
                        .inner_margin(egui::Margin::same(4.0))
                        .show(ui, |ui| {
                            let tabs = [
                                (0u8, "Entrar"),
                                (1u8, "Registro"),
                                (2u8, "Recuperar"),
                                (3u8, "Vincular"),
                            ];
                            if card_w < 380.0 {
                                ui.columns(2, |cols| {
                                    for (idx, (mode, lbl)) in tabs[..2].iter().copied().enumerate() {
                                        cols[idx].vertical_centered_justified(|ui| {
                                            if segmented_tab(ui, p, app.auth_mode == mode, lbl)
                                                .clicked()
                                            {
                                                app.auth_mode = mode;
                                                app.auth_tab_register = mode == 1;
                                                app.auth_error = None;
                                                app.auth_info = None;
                                            }
                                        });
                                    }
                                });
                                ui.add_space(4.0);
                                ui.columns(2, |cols| {
                                    for (idx, (mode, lbl)) in tabs[2..].iter().copied().enumerate() {
                                        cols[idx].vertical_centered_justified(|ui| {
                                            if segmented_tab(ui, p, app.auth_mode == mode, lbl)
                                                .clicked()
                                            {
                                                app.auth_mode = mode;
                                                app.auth_tab_register = mode == 1;
                                                app.auth_error = None;
                                                app.auth_info = None;
                                            }
                                        });
                                    }
                                });
                            } else {
                                ui.columns(4, |cols| {
                                    for (idx, (mode, lbl)) in tabs.into_iter().enumerate() {
                                        cols[idx].vertical_centered_justified(|ui| {
                                            if segmented_tab(ui, p, app.auth_mode == mode, lbl)
                                                .clicked()
                                            {
                                                app.auth_mode = mode;
                                                app.auth_tab_register = mode == 1;
                                                app.auth_error = None;
                                                app.auth_info = None;
                                            }
                                        });
                                    }
                                });
                            }
                        });

                    ui.add_space(16.0);

                    if let Some(err) = &app.auth_error {
                        egui::Frame::none()
                            .fill(p.danger.gamma_multiply(0.12))
                            .stroke(Stroke::new(1.0_f32, p.danger.gamma_multiply(0.45)))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(egui::RichText::new(err).color(p.danger).small());
                            });
                        ui.add_space(10.0);
                    }
                    if let Some(info) = &app.auth_info {
                        egui::Frame::none()
                            .fill(p.accent_secondary.gamma_multiply(0.10))
                            .stroke(Stroke::new(1.0_f32, p.accent_secondary.gamma_multiply(0.45)))
                            .rounding(Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new(info)
                                        .color(p.accent_secondary)
                                        .small(),
                                );
                            });
                        ui.add_space(10.0);
                    }

                    match app.auth_mode {
                        0 | 1 => {
                            let is_reg = app.auth_mode == 1;
                            ui.label(
                                egui::RichText::new("Usuario")
                                    .small()
                                    .strong()
                                    .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.login_username)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::symmetric(10.0, 9.0))
                                    .hint_text("Tu usuario"),
                            );

                            if is_reg {
                                ui.add_space(10.0);
                                ui.label(
                                    egui::RichText::new("Correo AethraMail")
                                        .small()
                                        .strong()
                                        .color(p.text_secondary),
                                );
                                ui.add_space(4.0);
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.register_email)
                                        .desired_width(f32::INFINITY)
                                        .margin(egui::Margin::symmetric(10.0, 9.0))
                                        .hint_text("usuario@aethra.sac"),
                                );
                            }

                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new("Contraseña")
                                    .small()
                                    .strong()
                                    .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.login_password)
                                    .password(true)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::symmetric(10.0, 9.0))
                                    .hint_text("••••••••"),
                            );

                            ui.add_space(16.0);
                            ui.add_enabled_ui(!app.auth_busy, |ui| {
                                let btn_label = if app.auth_busy {
                                    "Conectando…"
                                } else if is_reg {
                                    "Crear cuenta"
                                } else {
                                    "Entrar al Estudio"
                                };
                                ui.vertical_centered_justified(|ui| {
                                    let btn_ico = if is_reg {
                                        AppIcon::FriendsUserPlus
                                    } else {
                                        AppIcon::ShellUser
                                    };
                                    if svg_primary_button(ui, p, btn_ico, btn_label).clicked() {
                                        app.auth_busy = true;
                                        app.auth_error = None;
                                        app.auth_info = None;
                                        if is_reg {
                                            spawn_register(
                                                &app.rt,
                                                app.tx.clone(),
                                                ctx.clone(),
                                                app.server_url.clone(),
                                                RegisterRequest {
                                                    username: app.login_username.trim().to_string(),
                                                    email: app.register_email.trim().to_string(),
                                                    password: app.login_password.clone(),
                                                },
                                            );
                                        } else {
                                            spawn_login(
                                                &app.rt,
                                                app.tx.clone(),
                                                ctx.clone(),
                                                app.server_url.clone(),
                                                LoginRequest {
                                                    username: app.login_username.trim().to_string(),
                                                    password: app.login_password.clone(),
                                                    remember: true,
                                                },
                                            );
                                        }
                                    }
                                });
                            });
                        }
                        2 => {
                            ui.label(
                                egui::RichText::new("1. Solicitar token de recuperación")
                                    .strong()
                                    .small()
                                    .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.recover_email)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::symmetric(10.0, 9.0))
                                    .hint_text("Tu email registrado"),
                            );
                            ui.add_space(8.0);
                            ui.add_enabled_ui(!app.auth_busy, |ui| {
                                if svg_button(ui, p, AppIcon::ShellSend, "Enviar instrucciones")
                                    .clicked()
                                    && !app.recover_email.trim().is_empty()
                                {
                                    app.auth_busy = true;
                                    app.auth_error = None;
                                    spawn_recover(
                                        &app.rt,
                                        app.tx.clone(),
                                        ctx.clone(),
                                        app.server_url.clone(),
                                        RecoverRequest {
                                            email: app.recover_email.trim().to_string(),
                                        },
                                    );
                                }
                            });

                            ui.add_space(10.0);
                            ui.separator();
                            ui.add_space(10.0);

                            ui.label(
                                egui::RichText::new("2. Restablecer con token")
                                    .strong()
                                    .small()
                                    .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.reset_token)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::symmetric(10.0, 9.0))
                                    .hint_text("Token de recuperación"),
                            );
                            ui.add_space(8.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.reset_new_password)
                                    .password(true)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::symmetric(10.0, 9.0))
                                    .hint_text("Nueva contraseña"),
                            );
                            ui.add_space(12.0);
                            ui.add_enabled_ui(!app.auth_busy, |ui| {
                                ui.vertical_centered_justified(|ui| {
                                    if svg_primary_button(
                                        ui,
                                        p,
                                        AppIcon::ShellLock,
                                        "Cambiar contraseña",
                                    )
                                    .clicked()
                                        && !app.reset_token.trim().is_empty()
                                        && !app.reset_new_password.is_empty()
                                    {
                                        app.auth_busy = true;
                                        app.auth_error = None;
                                        spawn_reset(
                                            &app.rt,
                                            app.tx.clone(),
                                            ctx.clone(),
                                            app.server_url.clone(),
                                            ResetPasswordRequest {
                                                token: app.reset_token.trim().to_string(),
                                                new_password: app.reset_new_password.clone(),
                                            },
                                        );
                                    }
                                });
                            });
                        }
                        _ => {
                            ui.label(
                                egui::RichText::new(
                                    "Introduce el código de 6 dígitos generado desde otro dispositivo ya conectado:",
                                )
                                .small()
                                .color(p.text_secondary),
                            );
                            ui.add_space(8.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.link_code_input)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::symmetric(10.0, 9.0))
                                    .hint_text("Código de 6 dígitos o token QR"),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                egui::RichText::new("Nombre de este dispositivo")
                                    .small()
                                    .strong()
                                    .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                            ui.add(
                                egui::TextEdit::singleline(&mut app.link_device_name)
                                    .desired_width(f32::INFINITY)
                                    .margin(egui::Margin::symmetric(10.0, 9.0))
                                    .hint_text("Ej. Mi Android / Tablet"),
                            );
                            ui.add_space(14.0);
                            ui.add_enabled_ui(!app.auth_busy, |ui| {
                                ui.vertical_centered_justified(|ui| {
                                    if svg_primary_button(
                                        ui,
                                        p,
                                        AppIcon::SettingsQr,
                                        "Vincular dispositivo",
                                    )
                                    .clicked()
                                        && !app.link_code_input.trim().is_empty()
                                    {
                                        app.auth_busy = true;
                                        app.auth_error = None;
                                        spawn_link_consume(
                                            &app.rt,
                                            app.tx.clone(),
                                            ctx.clone(),
                                            app.server_url.clone(),
                                            LinkConsumeRequest {
                                                code: app.link_code_input.trim().to_string(),
                                                device_name: Some(
                                                    app.link_device_name.trim().to_string(),
                                                ),
                                            },
                                        );
                                    }
                                });
                            });
                        }
                    }

                    ui.add_space(14.0);
                    ui.separator();
                    ui.add_space(10.0);

                    ui.horizontal_wrapped(|ui| {
                        if svg_button(ui, p, AppIcon::AexosDesktop, "Modo local").clicked() {
                            let name: String = if app.login_username.trim().is_empty() {
                                "Aethravox".to_string()
                            } else {
                                app.login_username.trim().to_string()
                            };
                            app.enter_offline_demo(&name, false);
                        }
                        if svg_button(ui, p, AppIcon::ShellUser, "Invitado").clicked() {
                            app.enter_offline_demo("Invitado", true);
                        }
                        let (mode_ico, mode_lbl) = match app.color_mode {
                            ColorMode::Dark => (AppIcon::ShellSun, "Modo claro"),
                            ColorMode::Light => (AppIcon::ShellMoon, "Modo oscuro"),
                        };
                        if svg_button(ui, p, mode_ico, mode_lbl).clicked() {
                            let next = match app.color_mode {
                                ColorMode::Dark => ColorMode::Light,
                                ColorMode::Light => ColorMode::Dark,
                            };
                            app.set_color_mode(ctx, next);
                        }
                    });

                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        let link_style = |txt: &str| {
                            egui::RichText::new(txt)
                                .small()
                                .color(p.text_muted)
                        };
                        if ui
                            .add(
                                egui::Button::new(link_style("Privacidad"))
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                            )
                            .clicked()
                        {
                            app.legal_modal = Some("privacidad");
                        }
                        ui.label(egui::RichText::new("·").small().color(p.text_muted));
                        if ui
                            .add(
                                egui::Button::new(link_style("Términos de uso"))
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                            )
                            .clicked()
                        {
                            app.legal_modal = Some("terminos");
                        }
                    });
                    });
                });

            ui.add_space(24.0);
        });
    });

    if let Some(kind) = app.legal_modal {
        let mut open = true;
        let title = if kind == "privacidad" {
            "Política de Privacidad — Aethravox Studios"
        } else {
            "Términos de Uso — Aethravox Studios"
        };
        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(360.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    if kind == "privacidad" {
                        ui.label("Tus datos de sesión, mensajes y perfil se almacenan exclusivamente en el servidor de Aethravox Studios configurado arriba. No compartimos información con terceros ni rastreamos actividad fuera de la plataforma.");
                    } else {
                        ui.label("El uso de Aethravox Studios, Aris IA, Comunidades, aexTube y AethraMail implica respetar las normas de convivencia de la plataforma y no abusar de los recursos ni intentar vulnerar cuentas ajenas.");
                    }
                });
                ui.add_space(12.0);
                if svg_primary_button(ui, p, AppIcon::ShellClose, "Cerrar").clicked() {
                    app.legal_modal = None;
                }
            });
        if !open {
            app.legal_modal = None;
        }
    }
}
