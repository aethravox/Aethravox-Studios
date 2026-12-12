use aethravox_core::WebAppDto;
use egui::{Color32, Pos2, Rect, Rounding, Stroke, Vec2};

use crate::app::{AethravoxApp, HubViewMode, Route};
use crate::assets::{app_icon_for_slug, avatar_widget, paint_svg, AppIcon};
use crate::theme::{badge_pill, contrast_fg, parse_hex_color, primary_button, Palette};

/// Color de acento propio por aplicación (idéntico a aethravox/static/css/hub.css).
fn app_accent_color(slug: &str, fallback: Color32) -> Color32 {
    match slug {
        "aris" => Color32::from_rgb(224, 163, 8),        // #e0a308
        "chat" => Color32::from_rgb(0, 212, 255),        // #00d4ff
        "communities" => Color32::from_rgb(34, 197, 94), // #22c55e
        "friends" => Color32::from_rgb(56, 189, 248),    // #38bdf8
        "docs" => Color32::from_rgb(245, 158, 11),       // #f59e0b
        "aextube" => Color32::from_rgb(239, 68, 68),     // #ef4444
        "playground" => Color32::from_rgb(59, 130, 246), // #3b82f6
        "transmitir" => Color32::from_rgb(236, 72, 153), // #ec4899
        "aexos" => Color32::from_rgb(168, 85, 247),      // #a855f7
        "neon-canvas" => Color32::from_rgb(234, 179, 8), // #eab308
        "support" => Color32::from_rgb(16, 185, 129),    // #10b981
        "descargas" => Color32::from_rgb(0, 212, 255),   // #00d4ff
        "zlibs" => fallback,
        _ => fallback,
    }
}

/// Dibuja una flecha diagonal ↗ limpia igual a .app-card-arrow en web.
fn paint_arrow_up_right(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
    let half = size * 0.34;
    let bl = Pos2::new(center.x - half, center.y + half);
    let tr = Pos2::new(center.x + half, center.y - half);
    let tl = Pos2::new(center.x - half * 0.25, center.y - half);
    let br = Pos2::new(center.x + half, center.y + half * 0.25);
    let stroke = Stroke::new(1.6_f32, color);
    painter.line_segment([bl, tr], stroke);
    painter.line_segment([tl, tr], stroke);
    painter.line_segment([tr, br], stroke);
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}…", prefix.trim_end())
    } else {
        prefix
    }
}

pub fn show(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette) {
    let Some(hub) = app.hub.clone() else {
        ui.centered_and_justified(|ui| {
            ui.label(egui::RichText::new("Cargando estudio…").color(p.text_muted));
        });
        return;
    };

    let mobile = app.is_mobile_layout(ui.ctx());
    let total_apps: usize = hub.categories.iter().map(|c| c.items.len()).sum();
    let registered_total =
        hub.stats.owner_count + hub.stats.admin_count + hub.stats.staff_count + hub.stats.user_count;

    egui::ScrollArea::vertical()
        .id_salt("hub_main_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // Descuenta un pequeño margen para evitar apriete/scroll horizontal con la barra vertical
            let content_w = (ui.available_width() - 6.0).max(260.0);
            ui.set_width(content_w);

            // 1. Cabecera de bienvenida compacta (.hub-welcome, 1:1 con hub.html)
            let role_c = parse_hex_color(&hub.user.role_color, p.accent_primary);
            let role_fg = parse_hex_color(&hub.user.role_text_color, Color32::WHITE);

            egui::Frame::none()
                .fill(p.bg_surface)
                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                .rounding(Rounding::same(12.0_f32))
                .inner_margin(egui::Margin::same(if mobile { 14.0 } else { 20.0 }))
                .show(ui, |ui| {
                    let inner_w = (content_w - if mobile { 28.0 } else { 40.0 }).max(200.0);
                    ui.set_width(inner_w);

                    let hub_view_mode = app.hub_view_mode;
                    let render_heading = |ui: &mut egui::Ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            match hub_view_mode {
                                HubViewMode::Home => {
                                    ui.label(
                                        egui::RichText::new("Hola, ")
                                            .size(20.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.label(
                                        egui::RichText::new(&hub.user.display)
                                            .size(20.0)
                                            .strong()
                                            .color(p.accent_primary),
                                    );
                                }
                                HubViewMode::Explore => {
                                    ui.label(
                                        egui::RichText::new("Explorar")
                                            .size(20.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                }
                                HubViewMode::Categories => {
                                    ui.label(
                                        egui::RichText::new("Categorías")
                                            .size(20.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                }
                                HubViewMode::Search => {
                                    ui.label(
                                        egui::RichText::new("Buscar")
                                            .size(20.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                }
                            }
                        });

                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(egui::RichText::new("Rol:").size(12.5).color(p.text_secondary));
                            badge_pill(ui, &hub.user.role_display, role_c, role_fg);
                            ui.label(egui::RichText::new("·").size(12.5).color(p.text_muted));
                            let (dot_r, _) =
                                ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                            ui.painter().circle_filled(dot_r.center(), 4.0, p.success);
                            ui.label(
                                egui::RichText::new(format!("{} en línea", hub.stats.online_count))
                                    .size(12.5)
                                    .color(p.text_secondary),
                            );
                            ui.label(egui::RichText::new("·").size(12.5).color(p.text_muted));
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} documentos",
                                    hub.stats.doc_count
                                ))
                                .size(12.5)
                                .color(p.text_secondary),
                            );
                            if registered_total > 0 {
                                ui.label(egui::RichText::new("·").size(12.5).color(p.text_muted));
                                ui.label(
                                    egui::RichText::new(format!("{registered_total} registrados"))
                                        .size(12.5)
                                        .color(p.text_secondary),
                                );
                            }
                        });
                    };

                    if mobile || inner_w < 640.0 {
                        ui.horizontal(|ui| {
                            avatar_widget(
                                ui,
                                &app.rt,
                                &app.server_url,
                                app.token.as_deref(),
                                &hub.user.avatar_url,
                                &hub.user.display,
                                p.border_strong,
                                48.0,
                                p,
                            );
                            ui.add_space(8.0);
                            ui.vertical(|ui| {
                                render_heading(ui);
                            });
                        });
                        if !hub.categories.is_empty() {
                            ui.add_space(12.0);
                            render_search_box(app, ui, p, inner_w);
                        }
                    } else {
                        ui.horizontal(|ui| {
                            avatar_widget(
                                ui,
                                &app.rt,
                                &app.server_url,
                                app.token.as_deref(),
                                &hub.user.avatar_url,
                                &hub.user.display,
                                p.border_strong,
                                56.0,
                                p,
                            );
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                render_heading(ui);
                            });
                            if !hub.categories.is_empty() {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let w = if app.hub_view_mode == HubViewMode::Search {
                                            300.0
                                        } else {
                                            220.0
                                        };
                                        render_search_box(app, ui, p, w);
                                    },
                                );
                            }
                        });
                    }
                });

            ui.add_space(18.0);

            if hub.categories.is_empty() {
                render_empty_state(
                    ui,
                    p,
                    content_w,
                    "No hay secciones disponibles",
                    "Contacta al Owner para que te asigne permisos.",
                );
                return;
            }

            // 2. Barra de filtros de categoría FUERA del hero (.hub-filter-bar)
            if app.hub_view_mode != HubViewMode::Categories {
                egui::ScrollArea::horizontal()
                    .id_salt("hub_filter_bar_scroll")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let all_lbl = format!("Todas ({total_apps})");
                            if filter_pill(ui, p, app.hub_cat_filter == "all", &all_lbl).clicked() {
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
                ui.add_space(18.0);
            }

            let q = app.hub_search.trim().to_ascii_lowercase();
            let mut clicked_app: Option<WebAppDto> = None;
            let gap = 14.0_f32;
            let cols = if content_w > 980.0 {
                3
            } else if content_w > 600.0 {
                2
            } else {
                1
            };
            let card_w = ((content_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();

            // 3. Vista Categorías: muestra SOLO tarjetas resumen si no hay categoría seleccionada ni búsqueda
            //    (corrige la duplicación anterior donde volvía a pintar todas las secciones debajo).
            if app.hub_view_mode == HubViewMode::Categories
                && app.hub_cat_filter == "all"
                && q.is_empty()
            {
                egui::Grid::new("hub_categories_overview")
                    .spacing([gap, gap])
                    .show(ui, |ui| {
                        for (idx, cat) in hub.categories.iter().enumerate() {
                            if render_category_summary_card(ui, p, card_w, &cat.name, cat.items.len())
                            {
                                app.hub_cat_filter = cat.slug.clone();
                            }
                            if (idx + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    });
                ui.add_space(18.0);
            } else {
                if app.hub_view_mode == HubViewMode::Categories && app.hub_cat_filter != "all" {
                    if filter_pill(ui, p, false, "← Todas las categorías").clicked() {
                        app.hub_cat_filter = "all".to_string();
                    }
                    ui.add_space(14.0);
                }

                let mut any_visible = false;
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
                    any_visible = true;

                    // Cabecera limpia de categoría (.cat-row-head): título + enlace monospace "Ver más →"
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(&cat.name)
                                .size(15.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        if app.hub_cat_filter == "all" {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let more = ui.add(
                                        egui::Label::new(
                                            egui::RichText::new("Ver más →")
                                                .monospace()
                                                .size(12.0)
                                                .color(p.text_muted),
                                        )
                                        .sense(egui::Sense::click()),
                                    );
                                    if more.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if more.clicked() {
                                        app.hub_cat_filter = cat.slug.clone();
                                    }
                                },
                            );
                        }
                    });
                    ui.add_space(10.0);

                    egui::Grid::new(format!("hub_grid_{}", cat.slug))
                        .spacing([gap, gap])
                        .show(ui, |ui| {
                            for (idx, w) in filtered.iter().enumerate() {
                                let unread = match w.slug.as_str() {
                                    "chat" => hub.stats.chat_unread,
                                    "communities" => hub.stats.community_unread,
                                    _ => 0,
                                };
                                if render_app_card_mini(ui, p, card_w, w, unread) {
                                    clicked_app = Some((*w).clone());
                                }
                                if (idx + 1) % cols == 0 {
                                    ui.end_row();
                                }
                            }
                        });

                    ui.add_space(22.0);
                }

                if !any_visible {
                    render_empty_state(
                        ui,
                        p,
                        content_w,
                        "Sin coincidencias",
                        "No hay aplicaciones que coincidan con tu búsqueda o filtro.",
                    );
                }
            }

            // 4. Acceso al panel de administración abajo a la derecha (.hub-admin-link, igual a hub.html)
            if hub.user.can_access_admin {
                ui.add_space(8.0);
                let y = ui.cursor().min.y;
                let x = ui.cursor().min.x;
                ui.painter().line_segment(
                    [Pos2::new(x, y), Pos2::new(x + content_w, y)],
                    Stroke::new(1.0_f32, p.border_subtle),
                );
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Panel de administración").clicked() {
                        let ctx = ui.ctx().clone();
                        app.navigate_to(&ctx, Route::Admin);
                    }
                });
                ui.add_space(8.0);
            }

            if let Some(w) = clicked_app {
                let ctx = ui.ctx().clone();
                app.open_app(&ctx, &w);
            }
        });
}

fn render_search_box(app: &mut AethravoxApp, ui: &mut egui::Ui, p: &Palette, width: f32) {
    egui::Frame::none()
        .fill(p.bg_base)
        .stroke(Stroke::new(1.0_f32, p.border_strong))
        .rounding(Rounding::same(8.0_f32))
        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
        .show(ui, |ui| {
            ui.set_width((width - 20.0).max(120.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (ico_r, _) =
                    ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
                paint_svg(ui, ico_r, AppIcon::ShellSearch, p.text_muted);
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut app.hub_search)
                        .id(egui::Id::new("hub_search_input"))
                        .frame(false)
                        .desired_width((width - 44.0).max(90.0))
                        .hint_text("Buscar aplicación…"),
                );
                if app.hub_focus_search {
                    resp.request_focus();
                    app.hub_focus_search = false;
                }
            });
        });
}

/// Tarjeta compacta horizontal (.app-card-mini) idéntica a aethravox/templates/hub/_category_row.html
fn render_app_card_mini(
    ui: &mut egui::Ui,
    p: &Palette,
    card_w: f32,
    w: &WebAppDto,
    unread: i64,
) -> bool {
    let card_h = 84.0_f32;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(card_w.max(200.0), card_h), egui::Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let alpha = if w.clickable { 1.0_f32 } else { 0.68_f32 };
    let accent = app_accent_color(&w.slug, p.accent_primary).gamma_multiply(alpha);
    let bg = if hovered { p.bg_elevated } else { p.bg_surface };
    let border = if hovered {
        if w.clickable {
            p.accent_primary
        } else {
            p.border_strong
        }
    } else {
        p.border_subtle
    };

    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(12.0_f32), bg);
    painter.rect_stroke(rect, Rounding::same(12.0_f32), Stroke::new(1.0_f32, border));

    let pad = 16.0_f32;
    let tile_rect = Rect::from_min_size(Pos2::new(rect.min.x + pad, rect.min.y + pad), Vec2::splat(44.0));
    painter.rect_filled(tile_rect, Rounding::same(10.0_f32), accent.gamma_multiply(0.12));
    painter.rect_stroke(
        tile_rect,
        Rounding::same(10.0_f32),
        Stroke::new(1.0_f32, accent.gamma_multiply(0.30)),
    );
    paint_svg(ui, tile_rect.shrink(11.0), app_icon_for_slug(&w.slug), accent);

    let text_x = tile_rect.max.x + 14.0;
    let right_x = rect.max.x - pad;
    let top_y = tile_rect.min.y + 9.0;

    // Icono derecho (candado si bloqueado, flecha diagonal ↗ si activo)
    let ico_center = Pos2::new(right_x - 7.0, top_y);
    let mut header_right_limit = right_x - 20.0;
    if !w.clickable {
        let lock_r = Rect::from_center_size(ico_center, Vec2::splat(14.0));
        paint_svg(ui, lock_r, AppIcon::ShellLock, p.text_muted.gamma_multiply(0.75));
    } else {
        let arrow_col = if hovered {
            p.accent_primary
        } else {
            p.text_muted.gamma_multiply(0.6)
        };
        let shift = if hovered { Vec2::new(1.5, -1.5) } else { Vec2::ZERO };
        paint_arrow_up_right(painter, ico_center + shift, 14.0, arrow_col);
    }

    // Badge circular de mensajes sin leer (Chat / Comunidades)
    if unread > 0 && w.clickable {
        let txt = if unread > 99 {
            "99+".to_string()
        } else {
            unread.to_string()
        };
        let galley = painter.layout_no_wrap(
            txt,
            egui::FontId::proportional(11.0),
            contrast_fg(p.accent_primary),
        );
        let bw = (galley.size().x + 10.0).max(18.0);
        let bh = 18.0_f32;
        let b_rect = Rect::from_min_size(
            Pos2::new(header_right_limit - bw, top_y - bh * 0.5),
            Vec2::new(bw, bh),
        );
        painter.rect_filled(b_rect, Rounding::same(9.0_f32), p.accent_primary);
        painter.galley(
            Pos2::new(
                b_rect.center().x - galley.size().x * 0.5,
                b_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            contrast_fg(p.accent_primary),
        );
        header_right_limit = b_rect.min.x - 6.0;
    }

    // Título + tag inline monospace "· Nuevo"
    let title_col = if hovered && w.clickable {
        p.accent_primary
    } else {
        p.text_primary.gamma_multiply(alpha)
    };
    let name_galley = painter.layout_no_wrap(
        w.name.clone(),
        egui::FontId::proportional(15.0),
        title_col,
    );
    let name_pos = Pos2::new(text_x, top_y - name_galley.size().y * 0.5);
    let name_end_x = name_pos.x + name_galley.size().x;
    let clipped_painter = painter.with_clip_rect(Rect::from_min_max(
        Pos2::new(text_x, rect.min.y + 8.0),
        Pos2::new(header_right_limit.max(text_x), rect.min.y + 40.0),
    ));
    clipped_painter.galley(name_pos, name_galley, title_col);

    if !w.tag_label.is_empty() && !w.tag_label.eq_ignore_ascii_case("activo") {
        let tag_col = if !w.tag_color.is_empty() {
            parse_hex_color(&w.tag_color, p.accent_primary)
        } else {
            p.accent_primary
        }
        .gamma_multiply(alpha);
        let tag_galley = painter.layout_no_wrap(
            format!("· {}", w.tag_label),
            egui::FontId::monospace(10.5),
            tag_col,
        );
        clipped_painter.galley(
            Pos2::new(name_end_x + 6.0, top_y - tag_galley.size().y * 0.5 + 0.5),
            tag_galley,
            tag_col,
        );
    }

    // Descripción acotada a 2 líneas dentro de la tarjeta (con clip para mantener altura uniforme)
    let desc_w = (right_x - text_x).max(60.0);
    let approx_max_chars = ((desc_w / 6.3).floor() as usize * 2).max(32);
    let desc_text = truncate_chars(&w.description, approx_max_chars);
    let desc_galley = painter.layout(
        desc_text,
        egui::FontId::proportional(12.2),
        p.text_secondary.gamma_multiply(alpha),
        desc_w,
    );
    let desc_clip = Rect::from_min_max(
        Pos2::new(text_x, tile_rect.min.y + 23.0),
        Pos2::new(right_x, rect.max.y - 10.0),
    );
    painter
        .with_clip_rect(desc_clip)
        .galley(Pos2::new(text_x, tile_rect.min.y + 23.0), desc_galley, p.text_secondary);

    resp.clicked()
}

fn render_category_summary_card(
    ui: &mut egui::Ui,
    p: &Palette,
    card_w: f32,
    name: &str,
    count: usize,
) -> bool {
    let card_h = 76.0_f32;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(card_w.max(200.0), card_h), egui::Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        Rounding::same(12.0_f32),
        if hovered { p.bg_elevated } else { p.bg_surface },
    );
    painter.rect_stroke(
        rect,
        Rounding::same(12.0_f32),
        Stroke::new(
            1.0_f32,
            if hovered {
                p.accent_primary
            } else {
                p.border_subtle
            },
        ),
    );
    let tile_r = Rect::from_min_size(Pos2::new(rect.min.x + 16.0, rect.min.y + 16.0), Vec2::splat(44.0));
    painter.rect_filled(
        tile_r,
        Rounding::same(10.0_f32),
        p.accent_primary.gamma_multiply(0.12),
    );
    painter.rect_stroke(
        tile_r,
        Rounding::same(10.0_f32),
        Stroke::new(1.0_f32, p.accent_primary.gamma_multiply(0.30)),
    );
    paint_svg(ui, tile_r.shrink(12.0), AppIcon::HubCategories, p.accent_primary);

    let text_x = tile_r.max.x + 14.0;
    painter.text(
        Pos2::new(text_x, rect.center().y - 9.0),
        egui::Align2::LEFT_CENTER,
        name,
        egui::FontId::proportional(15.0),
        if hovered { p.accent_primary } else { p.text_primary },
    );
    let count_txt = if count == 1 {
        "1 app disponible".to_string()
    } else {
        format!("{count} apps disponibles")
    };
    painter.text(
        Pos2::new(text_x, rect.center().y + 10.0),
        egui::Align2::LEFT_CENTER,
        count_txt,
        egui::FontId::proportional(12.2),
        p.text_secondary,
    );
    paint_arrow_up_right(
        painter,
        Pos2::new(rect.max.x - 22.0, rect.min.y + 24.0),
        14.0,
        if hovered {
            p.accent_primary
        } else {
            p.text_muted.gamma_multiply(0.6)
        },
    );

    resp.clicked()
}

fn render_empty_state(ui: &mut egui::Ui, p: &Palette, width: f32, title: &str, subtitle: &str) {
    egui::Frame::none()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(12.0_f32))
        .inner_margin(egui::Margin::symmetric(20.0, 28.0))
        .show(ui, |ui| {
            ui.set_width((width - 40.0).max(200.0));
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .size(15.5)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                ui.label(egui::RichText::new(subtitle).size(12.8).color(p.text_muted));
            });
        });
}

fn filter_pill(ui: &mut egui::Ui, p: &Palette, active: bool, label: &str) -> egui::Response {
    // Estilo web .hub-filter-btn: activo usa bg_elevated + borde acento + texto primario
    let (fill, border, fg) = if active {
        (p.bg_elevated, p.accent_primary, p.text_primary)
    } else {
        (p.bg_surface, p.border_subtle, p.text_secondary)
    };
    let btn = egui::Button::new(egui::RichText::new(label).size(12.0).color(fg))
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, border))
        .rounding(Rounding::same(8.0_f32))
        .min_size(egui::vec2(0.0, 32.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
