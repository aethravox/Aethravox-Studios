use aethravox_core::{ColorMode, DeviceProfile, ThemeKind};
use egui::{Color32, Pos2, Rect, Rounding, Stroke};

use crate::app::{AethravoxApp, Route};
use crate::theme::{
    avatar_badge, badge_pill, card_frame, danger_button, draw_brand_emblem, draw_nav_icon,
    icon_square_button, parse_hex_color, NavIcon, Palette,
};

fn all_nav_items(can_admin: bool) -> Vec<(NavIcon, &'static str, Route)> {
    let mut items = vec![
        (NavIcon::Hub, "Inicio (Hub)", Route::Hub),
        (NavIcon::Aris, "Aris IA", Route::Aris),
        (NavIcon::Chat, "Mensajería", Route::Chat),
        (NavIcon::Friends, "Amigos", Route::Friends),
        (NavIcon::Communities, "Comunidades", Route::Communities),
        (NavIcon::Docs, "Documentos", Route::Docs),
        (NavIcon::Canvas, "Neon / Pizarra PDI", Route::NeonCanvas),
        (NavIcon::AexTube, "aexTube", Route::AexTube),
        (NavIcon::Playground, "Playground", Route::Playground),
        (NavIcon::Aexos, "aexOS", Route::Aexos),
        (NavIcon::Transmit, "Transmitir", Route::Transmit),
        (NavIcon::Downloads, "Descargas", Route::Downloads),
        (NavIcon::ZLibs, "ZLibs (Zen)", Route::ZLibs),
        (NavIcon::Support, "Asistencia", Route::Support),
        (NavIcon::Settings, "Perfil y Tema", Route::Settings),
    ];
    if can_admin {
        items.push((NavIcon::Admin, "Admin", Route::Admin));
    }
    items
}

pub fn show_topbar(app: &mut AethravoxApp, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
    let mobile = app.is_mobile_layout(ctx);
    let resolved = app.resolved_device(ctx);

    ui.horizontal_centered(|ui| {
        if !mobile {
            let toggle_ico = if app.sidebar_collapsed {
                NavIcon::CollapseRight
            } else {
                NavIcon::CollapseLeft
            };
            let tip = if app.sidebar_collapsed {
                "Expandir barra lateral"
            } else {
                "Contraer barra lateral"
            };
            if icon_square_button(ui, p, toggle_ico, false, tip).clicked() {
                app.sidebar_collapsed = !app.sidebar_collapsed;
            }
        }

        // Logo geométrico Aethravox
        let (logo_rect, _) =
            ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
        draw_brand_emblem(ui.painter(), logo_rect.center(), 11.5, p);

        ui.label(
            egui::RichText::new(if mobile {
                "Aethravox"
            } else {
                "Aethravox Studios"
            })
            .strong()
            .size(if mobile { 15.0 } else { 15.5 })
            .color(p.text_primary),
        );

        if !mobile && ctx.screen_rect().width() >= 1060.0 {
            ui.label(egui::RichText::new("/").color(p.border_strong));
            ui.label(
                egui::RichText::new("AI Engineers · App Dev · Games")
                    .small()
                    .color(p.text_muted),
            );
        }

        if app.offline_mode && !mobile {
            badge_pill(
                ui,
                "Preview local",
                p.accent_secondary.gamma_multiply(0.14),
                p.accent_secondary,
            );
        }

        if !mobile {
            match resolved {
                DeviceProfile::Tv => badge_pill(
                    ui,
                    "TV",
                    p.accent_primary.gamma_multiply(0.16),
                    p.accent_primary,
                ),
                DeviceProfile::Pdi => badge_pill(
                    ui,
                    "PDI",
                    p.accent_secondary.gamma_multiply(0.16),
                    p.accent_secondary,
                ),
                _ => {}
            }
        }

        if let Some(banner) = app.status_banner.clone() {
            if !mobile {
                badge_pill(
                    ui,
                    &banner,
                    p.accent_primary.gamma_multiply(0.16),
                    p.accent_primary,
                );
                if icon_square_button(ui, p, NavIcon::Close, false, "Ocultar aviso").clicked() {
                    app.status_banner = None;
                }
            }
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if mobile {
                if icon_square_button(ui, p, NavIcon::Logout, false, "Cerrar sesión").clicked() {
                    app.logout();
                }
            } else if danger_button(ui, p, "Cerrar sesión").clicked() {
                app.logout();
            }

            if !mobile {
                if let Some(hub) = &app.hub {
                    let role_bg = parse_hex_color(&hub.user.role_color, p.accent_primary);
                    let role_fg = parse_hex_color(&hub.user.role_text_color, Color32::WHITE);
                    badge_pill(ui, &hub.user.role_display, role_bg, role_fg);
                    ui.label(
                        egui::RichText::new(&hub.user.display)
                            .strong()
                            .color(p.text_primary),
                    );
                    avatar_badge(ui, &hub.user.display, p.accent_primary, 28.0, p);
                }

                let fs_ico = if app.fullscreen {
                    NavIcon::ExitFullscreen
                } else {
                    NavIcon::Fullscreen
                };
                if icon_square_button(
                    ui,
                    p,
                    fs_ico,
                    app.fullscreen,
                    "Pantalla completa (ideal TV / PDI)",
                )
                .clicked()
                {
                    app.toggle_fullscreen(ctx);
                }
            }

            let mode_ico = match app.color_mode {
                ColorMode::Dark => NavIcon::Sun,
                ColorMode::Light => NavIcon::Moon,
            };
            if icon_square_button(ui, p, mode_ico, false, "Cambiar modo claro / oscuro").clicked()
            {
                let next = match app.color_mode {
                    ColorMode::Dark => ColorMode::Light,
                    ColorMode::Light => ColorMode::Dark,
                };
                app.set_color_mode(ctx, next);
            }

            if !mobile {
                let aris_active = app.route == Route::Aris;
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(74.0, 32.0), egui::Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let fill = if aris_active {
                    p.accent_primary.gamma_multiply(0.18)
                } else if resp.hovered() {
                    p.accent_primary.gamma_multiply(0.12)
                } else {
                    p.bg_base
                };
                let border = if aris_active || resp.hovered() {
                    p.accent_primary
                } else {
                    p.accent_primary.gamma_multiply(0.45)
                };
                let painter = ui.painter();
                painter.rect_filled(rect, Rounding::same(7.0), fill);
                painter.rect_stroke(rect, Rounding::same(7.0), Stroke::new(1.0_f32, border));
                let ico_rect = Rect::from_min_size(
                    Pos2::new(rect.min.x + 8.0, rect.center().y - 7.0),
                    egui::vec2(14.0, 14.0),
                );
                draw_nav_icon(painter, ico_rect, NavIcon::Aris, p.accent_primary);
                painter.text(
                    Pos2::new(rect.min.x + 28.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "Aris",
                    egui::FontId::proportional(13.0),
                    p.accent_primary,
                );
                if resp.clicked() {
                    app.navigate_to(ctx, Route::Aris);
                }
            }
        });
    });
}

pub fn show_sidebar(app: &mut AethravoxApp, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
    let compact = app.sidebar_collapsed;
    let can_admin = app
        .hub
        .as_ref()
        .map(|h| h.user.can_access_admin)
        .unwrap_or(false);
    let nav_items = all_nav_items(can_admin);
    let mut clicked_route: Option<Route> = None;

    ui.vertical(|ui| {
        let bottom_reserve = if compact { 10.0 } else { 126.0 };
        let scroll_h = (ui.available_height() - bottom_reserve).max(160.0);

        egui::ScrollArea::vertical()
            .id_salt("sidebar_nav_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                ui.add_space(4.0);
                for (ico, label, target) in nav_items {
                    let active = app.route == target;
                    let row_w = ui.available_width();
                    let row_h = 35.0;
                    let (rect, mut resp) =
                        ui.allocate_exact_size(egui::vec2(row_w, row_h), egui::Sense::click());
                    let hovered = resp.hovered();
                    if hovered {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if compact {
                        resp = resp.on_hover_text(label);
                    }

                    let fill = if active {
                        p.bg_elevated
                    } else if hovered {
                        p.bg_base
                    } else {
                        Color32::TRANSPARENT
                    };
                    let painter = ui.painter();
                    if fill != Color32::TRANSPARENT {
                        painter.rect_filled(rect, Rounding::same(8.0), fill);
                    }
                    if active {
                        painter.rect_stroke(
                            rect,
                            Rounding::same(8.0),
                            Stroke::new(1.0_f32, p.border_strong),
                        );
                        // Indicador vertical izquierdo de acento
                        let bar = Rect::from_min_size(
                            Pos2::new(rect.min.x + 2.0, rect.min.y + 7.0),
                            egui::vec2(3.0, rect.height() - 14.0),
                        );
                        painter.rect_filled(bar, Rounding::same(2.0), p.accent_primary);
                    }

                    let icon_color = if active {
                        p.accent_primary
                    } else if hovered {
                        p.text_primary
                    } else {
                        p.text_secondary
                    };
                    let text_color = if active || hovered {
                        p.text_primary
                    } else {
                        p.text_secondary
                    };

                    if compact {
                        let ico_rect = Rect::from_center_size(rect.center(), egui::vec2(18.0, 18.0));
                        draw_nav_icon(painter, ico_rect, ico, icon_color);
                    } else {
                        let ico_rect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 12.0, rect.center().y - 8.5),
                            egui::vec2(17.0, 17.0),
                        );
                        draw_nav_icon(painter, ico_rect, ico, icon_color);
                        painter.text(
                            Pos2::new(rect.min.x + 38.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(13.2),
                            text_color,
                        );
                    }

                    if resp.clicked() {
                        clicked_route = Some(target);
                    }
                }
            });

        if !compact {
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.add_space(2.0);
                egui::Frame::none()
                    .fill(p.bg_base)
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                            ui.label(
                                egui::RichText::new("TEMA Y PANTALLA")
                                    .small()
                                    .strong()
                                    .color(p.text_muted),
                            );
                            ui.add_space(5.0);

                            let themes = [
                                (ThemeKind::Aethravox, "Aethra", Color32::from_rgb(224, 163, 8)),
                                (ThemeKind::Shadow, "Shadow", Color32::from_rgb(147, 51, 234)),
                                (ThemeKind::CommonCents, "Cents", Color32::from_rgb(34, 197, 94)),
                            ];
                            ui.columns(3, |cols| {
                                for (idx, (t, name, swatch)) in themes.into_iter().enumerate() {
                                    let selected = app.theme == t;
                                    cols[idx].vertical(|ui| {
                                        let w = ui.available_width();
                                        let (rect, resp) = ui.allocate_exact_size(
                                            egui::vec2(w, 26.0),
                                            egui::Sense::click(),
                                        );
                                        if resp.hovered() {
                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        }
                                        let painter = ui.painter();
                                        let fill = if selected {
                                            p.bg_elevated
                                        } else if resp.hovered() {
                                            p.bg_surface
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        painter.rect_filled(rect, Rounding::same(6.0), fill);
                                        painter.rect_stroke(
                                            rect,
                                            Rounding::same(6.0),
                                            Stroke::new(
                                                1.0_f32,
                                                if selected { swatch } else { p.border_subtle },
                                            ),
                                        );
                                        painter.circle_filled(
                                            Pos2::new(rect.min.x + 8.0, rect.center().y),
                                            3.0,
                                            swatch,
                                        );
                                        painter.text(
                                            Pos2::new(rect.min.x + 14.0, rect.center().y),
                                            egui::Align2::LEFT_CENTER,
                                            name,
                                            egui::FontId::proportional(10.5),
                                            if selected { p.text_primary } else { p.text_secondary },
                                        );
                                        if resp.clicked() {
                                            app.set_theme(ctx, t);
                                        }
                                    });
                                }
                            });

                            ui.add_space(6.0);
                            egui::Frame::none()
                                .fill(p.bg_surface)
                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                .rounding(Rounding::same(7.0))
                                .inner_margin(egui::Margin::same(2.0))
                                .show(ui, |ui| {
                                    let modes = [
                                        (DeviceProfile::Auto, "Auto"),
                                        (DeviceProfile::Tv, "TV"),
                                        (DeviceProfile::Pdi, "PDI"),
                                        (DeviceProfile::Mobile, "Móv"),
                                    ];
                                    ui.columns(4, |cols| {
                                        for (idx, (dp, name)) in modes.into_iter().enumerate() {
                                            let sel = app.device_profile == dp;
                                            cols[idx].vertical(|ui| {
                                                let w = ui.available_width();
                                                let (rect, resp) = ui.allocate_exact_size(
                                                    egui::vec2(w, 22.0),
                                                    egui::Sense::click(),
                                                );
                                                if resp.hovered() {
                                                    ui.ctx()
                                                        .set_cursor_icon(egui::CursorIcon::PointingHand);
                                                }
                                                let painter = ui.painter();
                                                if sel {
                                                    painter.rect_filled(
                                                        rect,
                                                        Rounding::same(5.0),
                                                        p.bg_elevated,
                                                    );
                                                }
                                                painter.text(
                                                    rect.center(),
                                                    egui::Align2::CENTER_CENTER,
                                                    name,
                                                    egui::FontId::proportional(10.8),
                                                    if sel {
                                                        p.accent_primary
                                                    } else {
                                                        p.text_muted
                                                    },
                                                );
                                                if resp.clicked() {
                                                    app.set_device_profile(ctx, dp);
                                                }
                                            });
                                        }
                                    });
                                });
                        });
                    });
            });
        }
    });

    if let Some(target) = clicked_route {
        app.navigate_to(ctx, target);
    }
}

pub fn show_mobile_bottom_bar(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    p: &Palette,
) {
    let quick: &[(NavIcon, &str, Route)] = &[
        (NavIcon::Hub, "Hub", Route::Hub),
        (NavIcon::Aris, "Aris", Route::Aris),
        (NavIcon::Chat, "Chat", Route::Chat),
        (NavIcon::Canvas, "Pizarra", Route::NeonCanvas),
    ];

    let mut nav_to: Option<Route> = None;

    ui.columns(5, |cols| {
        for (i, (ico, lbl, target)) in quick.iter().enumerate() {
            let active = !app.mobile_menu_open && app.route == *target;
            cols[i].vertical_centered(|ui| {
                let w = ui.available_width();
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(w, 46.0), egui::Sense::click());
                let painter = ui.painter();
                if active {
                    painter.rect_filled(
                        rect.shrink2(egui::vec2(2.0, 1.0)),
                        Rounding::same(8.0),
                        p.accent_primary.gamma_multiply(0.12),
                    );
                    let pill = Rect::from_center_size(
                        Pos2::new(rect.center().x, rect.min.y + 2.0),
                        egui::vec2(22.0, 2.5),
                    );
                    painter.rect_filled(pill, Rounding::same(2.0), p.accent_primary);
                }
                let fg = if active {
                    p.accent_primary
                } else {
                    p.text_muted
                };
                let ico_rect = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.min.y + 16.0),
                    egui::vec2(17.0, 17.0),
                );
                draw_nav_icon(painter, ico_rect, *ico, fg);
                painter.text(
                    Pos2::new(rect.center().x, rect.min.y + 34.0),
                    egui::Align2::CENTER_CENTER,
                    *lbl,
                    egui::FontId::proportional(11.0),
                    fg,
                );
                if resp.clicked() {
                    nav_to = Some(*target);
                }
            });
        }
        cols[4].vertical_centered(|ui| {
            let active = app.mobile_menu_open;
            let w = ui.available_width();
            let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 46.0), egui::Sense::click());
            let painter = ui.painter();
            if active {
                painter.rect_filled(
                    rect.shrink2(egui::vec2(2.0, 1.0)),
                    Rounding::same(8.0),
                    p.accent_primary.gamma_multiply(0.12),
                );
            }
            let fg = if active {
                p.accent_primary
            } else {
                p.text_muted
            };
            let ico_rect = Rect::from_center_size(
                Pos2::new(rect.center().x, rect.min.y + 16.0),
                egui::vec2(17.0, 17.0),
            );
            draw_nav_icon(painter, ico_rect, NavIcon::Menu, fg);
            painter.text(
                Pos2::new(rect.center().x, rect.min.y + 34.0),
                egui::Align2::CENTER_CENTER,
                "Menú",
                egui::FontId::proportional(11.0),
                fg,
            );
            if resp.clicked() {
                app.mobile_menu_open = !app.mobile_menu_open;
            }
        });
    });

    if let Some(target) = nav_to {
        app.navigate_to(ctx, target);
    }
}

pub fn show_mobile_drawer(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    p: &Palette,
) {
    let can_admin = app
        .hub
        .as_ref()
        .map(|h| h.user.can_access_admin)
        .unwrap_or(false);
    let nav_items = all_nav_items(can_admin);
    let mut clicked: Option<Route> = None;

    egui::ScrollArea::vertical()
        .id_salt("mobile_drawer_scroll")
        .show(ui, |ui| {
            card_frame(p).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (logo_r, _) =
                        ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
                    draw_brand_emblem(ui.painter(), logo_r.center(), 10.5, p);
                    ui.heading("Menú completo");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_square_button(ui, p, NavIcon::Close, false, "Cerrar menú").clicked()
                        {
                            app.mobile_menu_open = false;
                        }
                    });
                });
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);

                let cols = 2;
                egui::Grid::new("mobile_drawer_grid")
                    .num_columns(cols)
                    .spacing([8.0, 8.0])
                    .show(ui, |ui| {
                        let cell_w = ((ui.available_width() - 8.0) / 2.0).max(120.0);
                        for (idx, (ico, label, target)) in nav_items.into_iter().enumerate() {
                            let active = app.route == target;
                            let (rect, resp) = ui.allocate_exact_size(
                                egui::vec2(cell_w, 46.0),
                                egui::Sense::click(),
                            );
                            let painter = ui.painter();
                            let fill = if active {
                                p.accent_primary.gamma_multiply(0.14)
                            } else {
                                p.bg_elevated
                            };
                            let border = if active {
                                p.accent_primary
                            } else {
                                p.border_subtle
                            };
                            painter.rect_filled(rect, Rounding::same(10.0), fill);
                            painter.rect_stroke(
                                rect,
                                Rounding::same(10.0),
                                Stroke::new(1.0_f32, border),
                            );
                            let ico_rect = Rect::from_min_size(
                                Pos2::new(rect.min.x + 12.0, rect.center().y - 8.5),
                                egui::vec2(17.0, 17.0),
                            );
                            let fg = if active {
                                p.accent_primary
                            } else {
                                p.text_primary
                            };
                            draw_nav_icon(painter, ico_rect, ico, fg);
                            painter.text(
                                Pos2::new(rect.min.x + 36.0, rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                label,
                                egui::FontId::proportional(13.0),
                                fg,
                            );
                            if resp.clicked() {
                                clicked = Some(target);
                            }
                            if idx % cols == 1 {
                                ui.end_row();
                            }
                        }
                    });
            });
        });

    if let Some(target) = clicked {
        app.navigate_to(ctx, target);
    }
}
