use aethravox_core::WebAppDto;
use egui::{Color32, Rounding, Stroke, Vec2};

use crate::app::{AethravoxApp, HubViewMode};
use crate::assets::{app_icon_for_slug, avatar_widget, paint_svg, AppIcon};
use crate::theme::{
    badge_pill, card_frame, contrast_fg, paint_ambient_glow, parse_hex_color, Palette,
};

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let Some(hub) = app.hub.clone() else {
        ui.centered_and_justified(|ui| {
            ui.label(egui::RichText::new("Cargando estudio…").color(p.text_muted));
        });
        return;
    };

    let mobile = app.is_mobile_layout(ui.ctx());

    egui::ScrollArea::vertical()
        .id_salt("hub_main_scroll")
        .show(ui, |ui| {
            // Cabecera / Hero según vista activa (Inicio, Explorar, Categorías, Buscar)
            card_frame(p).show(ui, |ui| {
                if mobile {
                    ui.horizontal(|ui| {
                        let role_c = parse_hex_color(&hub.user.role_color, p.accent_primary);
                        avatar_widget(
                            ui,
                            &app.rt,
                            &app.server_url,
                            app.token.as_deref(),
                            &hub.user.avatar_url,
                            &hub.user.display,
                            role_c,
                            46.0,
                            p,
                        );
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            let heading_txt = match app.hub_view_mode {
                                HubViewMode::Home => format!("Hola, {}", hub.user.display),
                                HubViewMode::Explore => "Explorar aplicaciones".to_string(),
                                HubViewMode::Categories => "Categorías del estudio".to_string(),
                                HubViewMode::Search => "Buscar en Aethravox".to_string(),
                            };
                            ui.label(
                                egui::RichText::new(heading_txt)
                                    .size(19.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.label(
                                egui::RichText::new("Estudio nativo de Aethravox Studios")
                                    .small()
                                    .color(p.text_muted),
                            );
                        });
                    });
                    if app.hub_view_mode == HubViewMode::Home {
                        ui.add_space(10.0);
                        ui.horizontal_wrapped(|ui| {
                            stat_chip(ui, p, "Mensajes", hub.stats.chat_unread, p.accent_primary);
                            stat_chip(ui, p, "En línea", hub.stats.online_count, p.success);
                            stat_chip(ui, p, "Docs", hub.stats.doc_count, p.accent_secondary);
                        });
                    }
                } else {
                    ui.horizontal(|ui| {
                        let role_c = parse_hex_color(&hub.user.role_color, p.accent_primary);
                        let av_center = ui.cursor().min + egui::vec2(25.0, 25.0);
                        paint_ambient_glow(ui.painter(), av_center, 34.0, p.accent_primary);
                        avatar_widget(
                            ui,
                            &app.rt,
                            &app.server_url,
                            app.token.as_deref(),
                            &hub.user.avatar_url,
                            &hub.user.display,
                            role_c,
                            50.0,
                            p,
                        );

                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                let title_txt = match app.hub_view_mode {
                                    HubViewMode::Home => format!("Hola, {}", hub.user.display),
                                    HubViewMode::Explore => "Explorar aplicaciones".to_string(),
                                    HubViewMode::Categories => "Categorías del estudio".to_string(),
                                    HubViewMode::Search => "Buscar en Aethravox".to_string(),
                                };
                                ui.label(
                                    egui::RichText::new(title_txt)
                                        .size(21.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                let rfg =
                                    parse_hex_color(&hub.user.role_text_color, Color32::WHITE);
                                badge_pill(ui, &hub.user.role_display, role_c, rfg);
                            });
                            let sub_txt = match app.hub_view_mode {
                                HubViewMode::Home => {
                                    "Bienvenido al estudio nativo de Aethravox Studios"
                                }
                                HubViewMode::Explore => {
                                    "Descubre todas las aplicaciones y herramientas integradas"
                                }
                                HubViewMode::Categories => {
                                    "Explora cada colección de herramientas por área"
                                }
                                HubViewMode::Search => {
                                    "Encuentra al instante cualquier app o servicio por nombre"
                                }
                            };
                            ui.label(egui::RichText::new(sub_txt).color(p.text_secondary));
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            stat_chip(ui, p, "Docs", hub.stats.doc_count, p.accent_secondary);
                            stat_chip(ui, p, "En línea", hub.stats.online_count, p.success);
                            stat_chip(ui, p, "Mensajes", hub.stats.chat_unread, p.accent_primary);
                        });
                    });
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                // Barra de búsqueda + filtros tipo píldora
                ui.horizontal_wrapped(|ui| {
                    let (ico_r, _) =
                        ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    paint_svg(ui, ico_r, AppIcon::ShellSearch, p.text_muted);

                    let search_resp = ui.add(
                        egui::TextEdit::singleline(&mut app.hub_search)
                            .id(egui::Id::new("hub_search_input"))
                            .margin(egui::Margin::symmetric(10.0, 6.0))
                            .desired_width(if app.hub_view_mode == HubViewMode::Search {
                                ui.available_width().min(360.0).max(160.0)
                            } else {
                                ui.available_width().min(250.0).max(140.0)
                            })
                            .hint_text("Buscar aplicación o herramienta…"),
                    );
                    if app.hub_focus_search {
                        search_resp.request_focus();
                        app.hub_focus_search = false;
                    }

                    let all_active = app.hub_cat_filter == "all";
                    if filter_pill(ui, p, all_active, "Todas").clicked() {
                        app.hub_cat_filter = "all".to_string();
                    }
                    for cat in &hub.categories {
                        let active = app.hub_cat_filter == cat.slug;
                        let lbl = format!("{} ({})", cat.name, cat.items.len());
                        if filter_pill(ui, p, active, &lbl).clicked() {
                            app.hub_cat_filter = cat.slug.clone();
                        }
                    }
                });
            });

            ui.add_space(16.0);

            // Vista Categorías: tarjetas resumen clicables si no hay filtro ni búsqueda activa
            if app.hub_view_mode == HubViewMode::Categories
                && app.hub_cat_filter == "all"
                && app.hub_search.trim().is_empty()
            {
                let avail = ui.available_width();
                let cols = ((avail / 276.0).floor() as usize).clamp(1, 3);
                egui::Grid::new("hub_categories_overview")
                    .spacing([12.0, 12.0])
                    .show(ui, |ui| {
                        let card_w = (avail - (cols as f32 - 1.0) * 12.0) / cols as f32;
                        for (idx, cat) in hub.categories.iter().enumerate() {
                            let inner_w = (card_w - 28.0).max(180.0);
                            let fr = egui::Frame::none()
                                .fill(p.bg_surface)
                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                .rounding(Rounding::same(12.0_f32))
                                .inner_margin(egui::Margin::same(14.0))
                                .show(ui, |ui| {
                                    ui.set_width(inner_w);
                                    ui.horizontal(|ui| {
                                        let (tile_r, _) = ui.allocate_exact_size(
                                            Vec2::splat(36.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            tile_r,
                                            Rounding::same(8.0_f32),
                                            p.accent_primary.gamma_multiply(0.14),
                                        );
                                        paint_svg(
                                            ui,
                                            tile_r.shrink(8.0),
                                            AppIcon::HubCategories,
                                            p.accent_primary,
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(&cat.name)
                                                    .strong()
                                                    .size(15.0)
                                                    .color(p.text_primary),
                                            );
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} aplicaciones",
                                                    cat.items.len()
                                                ))
                                                .small()
                                                .color(p.text_muted),
                                            );
                                        });
                                    });
                                });
                            let resp = fr.response.interact(egui::Sense::click());
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter().rect_stroke(
                                    resp.rect,
                                    Rounding::same(12.0_f32),
                                    Stroke::new(1.5_f32, p.accent_primary),
                                );
                            }
                            if resp.clicked() {
                                app.hub_cat_filter = cat.slug.clone();
                            }
                            if (idx + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(18.0);
            }

            let q = app.hub_search.trim().to_ascii_lowercase();
            let mut clicked_app: Option<WebAppDto> = None;

            for cat in &hub.categories {
                if app.hub_cat_filter != "all" && app.hub_cat_filter != cat.slug {
                    continue;
                }

                let filtered: Vec<&WebAppDto> = cat
                    .items
                    .iter()
                    .filter(|w| {
                        if q.is_empty() {
                            true
                        } else {
                            w.name.to_ascii_lowercase().contains(&q)
                                || w.description.to_ascii_lowercase().contains(&q)
                                || w.slug.to_ascii_lowercase().contains(&q)
                        }
                    })
                    .collect();

                if filtered.is_empty() {
                    continue;
                }

                ui.horizontal(|ui| {
                    let (bar_r, _) =
                        ui.allocate_exact_size(egui::vec2(4.0, 18.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(bar_r, Rounding::same(2.0_f32), p.accent_primary);
                    ui.label(
                        egui::RichText::new(&cat.name)
                            .size(16.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    badge_pill(
                        ui,
                        &format!("{}", filtered.len()),
                        p.bg_elevated,
                        p.text_muted,
                    );
                });
                ui.add_space(8.0);

                let avail = ui.available_width();
                let cols = ((avail / 276.0).floor() as usize).clamp(1, 4);
                let card_w = (avail - (cols as f32 - 1.0) * 12.0) / cols as f32;

                egui::Grid::new(format!("hub_grid_{}", cat.slug))
                    .spacing([12.0, 12.0])
                    .show(ui, |ui| {
                        for (idx, w) in filtered.iter().enumerate() {
                            let accent = if !w.tag_color.is_empty() {
                                parse_hex_color(&w.tag_color, p.accent_primary)
                            } else {
                                p.accent_primary
                            };

                            let inner_w = (card_w - 28.0).max(180.0);
                            let frame_resp = egui::Frame::none()
                                .fill(p.bg_surface)
                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                .rounding(Rounding::same(12.0_f32))
                                .inner_margin(egui::Margin::same(14.0))
                                .show(ui, |ui| {
                                    ui.set_width(inner_w);
                                    ui.set_max_width(inner_w);
                                    ui.set_min_height(126.0);

                                    // Cabecera de tarjeta: icono SVG de la app + título + badge
                                    ui.horizontal(|ui| {
                                        let (tile_r, _) = ui.allocate_exact_size(
                                            egui::vec2(38.0, 38.0),
                                            egui::Sense::hover(),
                                        );
                                        let painter = ui.painter();
                                        painter.rect_filled(
                                            tile_r,
                                            Rounding::same(9.0_f32),
                                            accent.gamma_multiply(0.14),
                                        );
                                        painter.rect_stroke(
                                            tile_r,
                                            Rounding::same(9.0_f32),
                                            Stroke::new(1.0_f32, accent.gamma_multiply(0.36)),
                                        );
                                        paint_svg(
                                            ui,
                                            tile_r.shrink(8.0),
                                            app_icon_for_slug(&w.slug),
                                            accent,
                                        );

                                        ui.add_space(4.0);
                                        ui.vertical(|ui| {
                                            ui.horizontal_wrapped(|ui| {
                                                ui.label(
                                                    egui::RichText::new(&w.name)
                                                        .size(14.5)
                                                        .strong()
                                                        .color(p.text_primary),
                                                );
                                                if !w.clickable {
                                                    let (lock_r, _) = ui.allocate_exact_size(
                                                        egui::vec2(14.0, 14.0),
                                                        egui::Sense::hover(),
                                                    );
                                                    paint_svg(
                                                        ui,
                                                        lock_r,
                                                        AppIcon::ShellLock,
                                                        p.text_muted,
                                                    );
                                                } else if !w.tag_label.is_empty()
                                                    && w.tag_label != "Activo"
                                                {
                                                    badge_pill(
                                                        ui,
                                                        &w.tag_label,
                                                        accent.gamma_multiply(0.18),
                                                        accent,
                                                    );
                                                }
                                            });
                                            ui.label(
                                                egui::RichText::new(format!("/{}", w.slug))
                                                    .monospace()
                                                    .small()
                                                    .color(p.text_muted),
                                            );
                                        });
                                    });

                                    ui.add_space(8.0);
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(inner_w, 38.0),
                                        egui::Layout::top_down(egui::Align::LEFT),
                                        |ui| {
                                            ui.set_max_width(inner_w);
                                            ui.label(
                                                egui::RichText::new(&w.description)
                                                    .small()
                                                    .color(p.text_secondary),
                                            );
                                        },
                                    );
                                    ui.add_space(8.0);

                                    let line_y = ui.cursor().min.y;
                                    let line_x0 = ui.cursor().min.x;
                                    let line_x1 = line_x0 + ui.available_width();
                                    ui.painter().line_segment(
                                        [
                                            egui::pos2(line_x0, line_y),
                                            egui::pos2(line_x1, line_y),
                                        ],
                                        Stroke::new(1.0_f32, p.border_subtle),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let status_txt = if w.clickable {
                                            "Disponible"
                                        } else {
                                            "Bloqueado"
                                        };
                                        ui.label(
                                            egui::RichText::new(status_txt)
                                                .small()
                                                .color(p.text_muted),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if w.clickable {
                                                    let (ar, _) = ui.allocate_exact_size(
                                                        Vec2::splat(13.0),
                                                        egui::Sense::hover(),
                                                    );
                                                    paint_svg(
                                                        ui,
                                                        ar,
                                                        AppIcon::HubArrowRight,
                                                        p.accent_primary,
                                                    );
                                                }
                                                let cta = if w.clickable { "Abrir" } else { "Info" };
                                                ui.label(
                                                    egui::RichText::new(cta)
                                                        .small()
                                                        .strong()
                                                        .color(if w.clickable {
                                                            p.accent_primary
                                                        } else {
                                                            p.text_muted
                                                        }),
                                                );
                                            },
                                        );
                                    });
                                });

                            let resp = frame_resp.response.interact(egui::Sense::click());
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                let highlight = if w.clickable {
                                    p.accent_primary
                                } else {
                                    p.border_strong
                                };
                                ui.painter().rect_stroke(
                                    resp.rect,
                                    Rounding::same(12.0_f32),
                                    Stroke::new(1.5_f32, highlight),
                                );
                            }
                            if resp.clicked() {
                                clicked_app = Some((*w).clone());
                            }

                            if (idx + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    });

                ui.add_space(18.0);
            }

            if let Some(w) = clicked_app {
                let ctx = ui.ctx().clone();
                app.open_app(&ctx, &w);
            }
        });
}

fn filter_pill(ui: &mut egui::Ui, p: &Palette, active: bool, label: &str) -> egui::Response {
    let (fill, border, fg) = if active {
        (p.accent_primary, p.accent_primary, contrast_fg(p.accent_primary))
    } else {
        (p.bg_base, p.border_subtle, p.text_secondary)
    };
    let btn = egui::Button::new(egui::RichText::new(label).small().strong().color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(8.0_f32))
        .min_size(egui::vec2(0.0, 28.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn stat_chip(ui: &mut egui::Ui, p: &Palette, label: &str, value: i64, accent: Color32) {
    egui::Frame::none()
        .fill(p.bg_base)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(10.0_f32))
        .inner_margin(egui::Margin::symmetric(14.0, 8.0))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(value.to_string())
                        .size(17.0)
                        .strong()
                        .color(accent),
                );
                ui.label(egui::RichText::new(label).small().color(p.text_muted));
            });
        });
}
