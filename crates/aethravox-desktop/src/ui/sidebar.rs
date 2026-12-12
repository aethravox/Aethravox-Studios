use aethravox_core::{ColorMode, ThemeKind};
use egui::{Color32, Pos2, Rect, Rounding, Stroke, Vec2};

use crate::app::{AethravoxApp, HubViewMode, Route};
use crate::assets::{
    app_icon_for_slug, avatar_widget, brand_logo_image, paint_avatar_in_rect, paint_svg,
    svg_danger_button, svg_square_button, AppIcon,
};
use crate::theme::{badge_pill, card_frame, parse_hex_color, Palette};

#[derive(Clone, Copy)]
enum SidebarTarget {
    Route(Route),
    HubMode(HubViewMode),
    SettingsAppearance,
    SettingsProfile,
    AethraMail,
}

struct NavItemSpec {
    icon: AppIcon,
    label: &'static str,
    target: SidebarTarget,
    is_profile: bool,
}

fn web_core_nav_items() -> Vec<NavItemSpec> {
    vec![
        NavItemSpec {
            icon: AppIcon::HubHome,
            label: "Inicio",
            target: SidebarTarget::HubMode(HubViewMode::Home),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::ArisSparkle,
            label: "Aris",
            target: SidebarTarget::Route(Route::Aris),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::HubExplore,
            label: "Explorar",
            target: SidebarTarget::HubMode(HubViewMode::Explore),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::HubCategories,
            label: "Categorías",
            target: SidebarTarget::HubMode(HubViewMode::Categories),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::ZLibsBox,
            label: "ZLibs",
            target: SidebarTarget::Route(Route::ZLibs),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::ShellSearch,
            label: "Buscar",
            target: SidebarTarget::HubMode(HubViewMode::Search),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::SettingsGear,
            label: "Ajustes",
            target: SidebarTarget::SettingsAppearance,
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::ShellUser,
            label: "Perfil",
            target: SidebarTarget::SettingsProfile,
            is_profile: true,
        },
    ]
}

fn native_app_nav_items(can_admin: bool) -> Vec<NavItemSpec> {
    let mut items = vec![
        NavItemSpec {
            icon: AppIcon::ChatBubble,
            label: "Mensajería",
            target: SidebarTarget::Route(Route::Chat),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::FriendsGroup,
            label: "Amigos",
            target: SidebarTarget::Route(Route::Friends),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::CommunitiesGlobe,
            label: "Comunidades",
            target: SidebarTarget::Route(Route::Communities),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::DocsFile,
            label: "Documentos",
            target: SidebarTarget::Route(Route::Docs),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::CanvasBoard,
            label: "Neon Canvas",
            target: SidebarTarget::Route(Route::NeonCanvas),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::AexTubeLogo,
            label: "aexTube",
            target: SidebarTarget::Route(Route::AexTube),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::PlaygroundCode,
            label: "Playground",
            target: SidebarTarget::Route(Route::Playground),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::AexosDesktop,
            label: "aexOS",
            target: SidebarTarget::Route(Route::Aexos),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::TransmitAntenna,
            label: "Transmitir",
            target: SidebarTarget::Route(Route::Transmit),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::DownloadsTray,
            label: "Descargas",
            target: SidebarTarget::Route(Route::Downloads),
            is_profile: false,
        },
        NavItemSpec {
            icon: AppIcon::SupportLifebuoy,
            label: "Asistencia",
            target: SidebarTarget::Route(Route::Support),
            is_profile: false,
        },
    ];
    if can_admin {
        items.push(NavItemSpec {
            icon: AppIcon::AdminShield,
            label: "Admin",
            target: SidebarTarget::Route(Route::Admin),
            is_profile: false,
        });
    }
    items
}

fn is_target_active(app: &AethravoxApp, target: SidebarTarget) -> bool {
    match target {
        SidebarTarget::Route(r) => app.route == r,
        SidebarTarget::HubMode(m) => app.route == Route::Hub && app.hub_view_mode == m,
        SidebarTarget::SettingsAppearance => {
            app.route == Route::Settings && !app.settings_tab_profile
        }
        SidebarTarget::SettingsProfile => app.route == Route::Settings && app.settings_tab_profile,
        SidebarTarget::AethraMail => false,
    }
}

fn activate_target(app: &mut AethravoxApp, ctx: &egui::Context, target: SidebarTarget) {
    match target {
        SidebarTarget::Route(r) => app.navigate_to(ctx, r),
        SidebarTarget::HubMode(mode) => {
            app.hub_view_mode = mode;
            if mode == HubViewMode::Search {
                app.hub_focus_search = true;
            }
            if mode != HubViewMode::Categories && app.hub_cat_filter != "all" && mode == HubViewMode::Home {
                app.hub_cat_filter = "all".to_string();
            }
            app.navigate_to(ctx, Route::Hub);
        }
        SidebarTarget::SettingsAppearance => {
            app.settings_tab_profile = false;
            app.navigate_to(ctx, Route::Settings);
        }
        SidebarTarget::SettingsProfile => {
            app.settings_tab_profile = true;
            app.navigate_to(ctx, Route::Settings);
        }
        SidebarTarget::AethraMail => {
            app.mobile_menu_open = false;
            let base = app.server_url.trim_end_matches('/');
            ctx.open_url(egui::OpenUrl::new_tab(format!("{base}/correo")));
        }
    }
}

pub fn show_topbar(app: &mut AethravoxApp, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
    let screen_w = ctx.screen_rect().width();
    let mobile = app.is_mobile_layout(ctx);

    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = if mobile { 6.0 } else { 8.0 };

        // Botón camaleón izquierdo (hamburguesa en móvil, collapse sidebar en PC)
        let toggle_ico = if mobile {
            AppIcon::ShellHamburger
        } else if app.sidebar_collapsed {
            AppIcon::ShellSidebarOpen
        } else {
            AppIcon::ShellSidebarClose
        };
        let tip = if mobile {
            "Abrir menú"
        } else if app.sidebar_collapsed {
            "Expandir barra lateral"
        } else {
            "Contraer barra lateral"
        };
        if svg_square_button(
            ui,
            p,
            toggle_ico,
            mobile && app.mobile_menu_open,
            tip,
        )
        .clicked()
        {
            if mobile {
                app.mobile_menu_open = !app.mobile_menu_open;
            } else {
                app.sidebar_collapsed = !app.sidebar_collapsed;
            }
        }

        // Logo PNG real de Aethravox Studios (.aethravox-logo-img { height: 28px; })
        ui.add(brand_logo_image(28.0, 6.0));

        if screen_w >= 460.0 {
            ui.label(
                egui::RichText::new("Aethravox Studios")
                    .strong()
                    .size(14.5)
                    .color(p.text_primary),
            );
        }

        if !mobile && screen_w >= 980.0 {
            ui.label(egui::RichText::new("/").color(p.border_strong));
            ui.label(
                egui::RichText::new("AI Engineers · App Dev · Games")
                    .size(12.0)
                    .color(p.text_muted),
            );
        }

        if let Some(banner) = app.status_banner.clone() {
            if !mobile && screen_w >= 1120.0 {
                badge_pill(
                    ui,
                    &banner,
                    p.accent_primary.gamma_multiply(0.16),
                    p.accent_primary,
                );
                if svg_square_button(ui, p, AppIcon::ShellClose, false, "Ocultar aviso").clicked() {
                    app.status_banner = None;
                }
            }
        }

        // Acciones derechas en el orden exacto de la web:
        // [Modo] [Aris] [Descargas] [Tema: ...] [Avatar Perfil]
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;

            // 1. Avatar circular de Perfil (32x32)
            let (av_url, av_name) = app
                .hub
                .as_ref()
                .map(|h| (h.user.avatar_url.as_str(), h.user.display.as_str()))
                .unwrap_or(("", "Usuario"));
            let (av_rect, av_resp) =
                ui.allocate_exact_size(Vec2::splat(32.0), egui::Sense::click());
            if av_resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let av_border = if is_target_active(app, SidebarTarget::SettingsProfile)
                || av_resp.hovered()
            {
                p.accent_primary
            } else {
                p.border_subtle
            };
            paint_avatar_in_rect(
                ui,
                &app.rt,
                &app.server_url,
                app.token.as_deref(),
                av_url,
                av_name,
                av_border,
                av_rect,
                p,
            );
            if av_resp.on_hover_text("Ver perfil").clicked() {
                activate_target(app, ctx, SidebarTarget::SettingsProfile);
            }

            // 2. Selector de tema visual (.aethravox-header-theme-select)
            let theme_w = if screen_w <= 420.0 {
                92.0
            } else if mobile {
                122.0
            } else {
                182.0
            };
            let current_theme_lbl = if screen_w <= 420.0 {
                match app.theme {
                    ThemeKind::Aethravox => "Aethravox",
                    ThemeKind::Shadow => "Shadow",
                    ThemeKind::CommonCents => "CommonCents",
                }
            } else {
                match app.theme {
                    ThemeKind::Aethravox => "Tema: Aethravox Studios",
                    ThemeKind::Shadow => "Tema: Shadow Studios",
                    ThemeKind::CommonCents => "Tema: CommonCents",
                }
            };
            let mut chosen_theme = app.theme;
            egui::ComboBox::from_id_salt("topbar_theme_combo")
                .width(theme_w)
                .selected_text(egui::RichText::new(current_theme_lbl).size(12.0))
                .show_ui(ui, |ui| {
                    for (kind, txt) in [
                        (ThemeKind::Aethravox, "Tema: Aethravox Studios"),
                        (ThemeKind::Shadow, "Tema: Shadow Studios"),
                        (ThemeKind::CommonCents, "Tema: CommonCents"),
                    ] {
                        if ui.selectable_value(&mut chosen_theme, kind, txt).clicked() {
                            app.set_theme(ctx, kind);
                        }
                    }
                });

            // 3. Botón Descargas (32x32)
            if svg_square_button(
                ui,
                p,
                AppIcon::DownloadsTray,
                app.route == Route::Downloads,
                "Descargas nativas",
            )
            .clicked()
            {
                app.navigate_to(ctx, Route::Downloads);
            }

            // 4. Botón Aris
            let aris_active = app.route == Route::Aris;
            if mobile {
                if svg_square_button(ui, p, AppIcon::ArisSparkle, aris_active, "Abrir Asistente Aris")
                    .clicked()
                {
                    app.navigate_to(ctx, Route::Aris);
                }
            } else {
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(72.0, 32.0), egui::Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let fill = if aris_active {
                    p.accent_primary.gamma_multiply(0.16)
                } else if resp.hovered() {
                    p.accent_primary.gamma_multiply(0.10)
                } else {
                    p.bg_base
                };
                let border = if aris_active || resp.hovered() {
                    p.accent_primary
                } else {
                    p.accent_primary.gamma_multiply(0.45)
                };
                let painter = ui.painter();
                painter.rect_filled(rect, Rounding::same(6.0_f32), fill);
                painter.rect_stroke(rect, Rounding::same(6.0_f32), Stroke::new(1.0_f32, border));
                let ico_rect = Rect::from_min_size(
                    Pos2::new(rect.min.x + 9.0, rect.center().y - 7.0),
                    Vec2::splat(14.0),
                );
                paint_svg(ui, ico_rect, AppIcon::ArisSparkle, p.accent_primary);
                painter.text(
                    Pos2::new(rect.min.x + 28.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "Aris",
                    egui::FontId::proportional(12.5),
                    p.text_primary,
                );
                if resp.on_hover_text("Abrir Asistente Aris").clicked() {
                    app.navigate_to(ctx, Route::Aris);
                }
            }

            // 5. Botón Modo Claro / Oscuro (32x32)
            let mode_ico = match app.color_mode {
                ColorMode::Dark => AppIcon::ShellSun,
                ColorMode::Light => AppIcon::ShellMoon,
            };
            if svg_square_button(
                ui,
                p,
                mode_ico,
                false,
                "Cambiar modo claro / oscuro",
            )
            .clicked()
            {
                let next = match app.color_mode {
                    ColorMode::Dark => ColorMode::Light,
                    ColorMode::Light => ColorMode::Dark,
                };
                app.set_color_mode(ctx, next);
            }
        });
    });
}

fn render_sidebar_row(
    app: &AethravoxApp,
    ui: &mut egui::Ui,
    p: &Palette,
    item: &NavItemSpec,
    compact: bool,
) -> bool {
    let active = is_target_active(app, item.target);
    let row_w = ui.available_width();
    let row_h = 36.0_f32;
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(row_w, row_h), egui::Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if compact {
        resp = resp.on_hover_text(item.label);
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
        painter.rect_filled(rect, Rounding::same(8.0_f32), fill);
    }
    if active {
        painter.rect_stroke(
            rect,
            Rounding::same(8.0_f32),
            Stroke::new(1.0_f32, p.accent_primary),
        );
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

    let ico_rect = if compact {
        Rect::from_center_size(rect.center(), Vec2::splat(18.0))
    } else {
        Rect::from_min_size(
            Pos2::new(rect.min.x + 12.0, rect.center().y - 9.0),
            Vec2::splat(18.0),
        )
    };

    if item.is_profile {
        if let Some(hub) = &app.hub {
            if !hub.user.avatar_url.is_empty() {
                paint_avatar_in_rect(
                    ui,
                    &app.rt,
                    &app.server_url,
                    app.token.as_deref(),
                    &hub.user.avatar_url,
                    &hub.user.display,
                    if active { p.accent_primary } else { p.border_strong },
                    ico_rect.expand(1.5),
                    p,
                );
            } else {
                paint_svg(ui, ico_rect, item.icon, icon_color);
            }
        } else {
            paint_svg(ui, ico_rect, item.icon, icon_color);
        }
    } else {
        paint_svg(ui, ico_rect, item.icon, icon_color);
    }

    if !compact {
        painter.text(
            Pos2::new(rect.min.x + 40.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            item.label,
            egui::FontId::proportional(13.2),
            text_color,
        );
    }

    resp.clicked()
}

pub fn show_sidebar(app: &mut AethravoxApp, ui: &mut egui::Ui, ctx: &egui::Context, p: &Palette) {
    let compact = app.sidebar_collapsed;
    let can_admin = app
        .hub
        .as_ref()
        .map(|h| h.user.can_access_admin)
        .unwrap_or(false);

    let core_items = web_core_nav_items();
    let app_items = native_app_nav_items(can_admin);
    let mut pending_target: Option<SidebarTarget> = None;

    ui.vertical(|ui| {
        let footer_h = if compact { 196.0_f32 } else { 118.0_f32 };
        let scroll_h = (ui.available_height() - footer_h).max(150.0);

        egui::ScrollArea::vertical()
            .id_salt("sidebar_nav_scroll")
            .max_height(scroll_h)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                for item in &core_items {
                    if render_sidebar_row(app, ui, p, item, compact) {
                        pending_target = Some(item.target);
                    }
                }

                ui.add_space(6.0);
                if compact {
                    ui.separator();
                } else {
                    ui.label(
                        egui::RichText::new("APLICACIONES")
                            .size(10.5)
                            .strong()
                            .color(p.text_muted),
                    );
                }
                ui.add_space(2.0);
                for item in &app_items {
                    if render_sidebar_row(app, ui, p, item, compact) {
                        pending_target = Some(item.target);
                    }
                }

                ui.add_space(6.0);
                if compact {
                    ui.separator();
                } else {
                    ui.label(
                        egui::RichText::new("SERVICIO INDEPENDIENTE")
                            .size(10.5)
                            .strong()
                            .color(p.text_muted),
                    );
                }
                ui.add_space(2.0);
                let mail_item = NavItemSpec {
                    icon: AppIcon::ShellMail,
                    label: "AethraMail",
                    target: SidebarTarget::AethraMail,
                    is_profile: false,
                };
                if render_sidebar_row(app, ui, p, &mail_item, compact) {
                    pending_target = Some(mail_item.target);
                }
            });

        // Footer fijo del sidebar (idéntico a _sidebar.html + preview-look.css)
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.add_space(2.0);

            // Botón Cerrar sesión
            if compact {
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 32.0),
                    egui::Sense::click(),
                );
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    Rounding::same(8.0_f32),
                    p.danger.gamma_multiply(if resp.hovered() { 0.16 } else { 0.08 }),
                );
                painter.rect_stroke(
                    rect,
                    Rounding::same(8.0_f32),
                    Stroke::new(1.0_f32, p.danger.gamma_multiply(0.32)),
                );
                let ico_r = Rect::from_center_size(rect.center(), Vec2::splat(16.0));
                paint_svg(ui, ico_r, AppIcon::ShellPower, p.danger);
                if resp.on_hover_text("Cerrar sesión").clicked() {
                    app.logout();
                }
            } else if svg_danger_button(ui, p, AppIcon::ShellPower, "Cerrar sesión").clicked() {
                app.logout();
            }

            ui.add_space(6.0);

            // Segmento Oscuro / Claro (.sidebar-mode-seg)
            egui::Frame::none()
                .fill(p.bg_base)
                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                .rounding(Rounding::same(8.0_f32))
                .inner_margin(egui::Margin::same(3.0))
                .show(ui, |ui| {
                    let modes = [
                        (ColorMode::Dark, AppIcon::ShellMoon, "Oscuro"),
                        (ColorMode::Light, AppIcon::ShellSun, "Claro"),
                    ];
                    if compact {
                        for (mode, ico, tip) in modes {
                            let active = app.color_mode == mode;
                            let (rect, resp) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 24.0),
                                egui::Sense::click(),
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if active {
                                ui.painter().rect_filled(
                                    rect,
                                    Rounding::same(5.0_f32),
                                    p.bg_elevated,
                                );
                            }
                            let fg = if active { p.text_primary } else { p.text_muted };
                            paint_svg(
                                ui,
                                Rect::from_center_size(rect.center(), Vec2::splat(13.0)),
                                ico,
                                fg,
                            );
                            if resp.on_hover_text(tip).clicked() {
                                app.set_color_mode(ctx, mode);
                            }
                        }
                    } else {
                        ui.columns(2, |cols| {
                            for (idx, (mode, ico, lbl)) in modes.into_iter().enumerate() {
                                let active = app.color_mode == mode;
                                cols[idx].vertical(|ui| {
                                    let (rect, resp) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), 26.0),
                                        egui::Sense::click(),
                                    );
                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if active {
                                        ui.painter().rect_filled(
                                            rect,
                                            Rounding::same(5.0_f32),
                                            p.bg_elevated,
                                        );
                                    }
                                    let fg = if active { p.text_primary } else { p.text_muted };
                                    let ico_r = Rect::from_min_size(
                                        Pos2::new(rect.center().x - 28.0, rect.center().y - 6.5),
                                        Vec2::splat(13.0),
                                    );
                                    paint_svg(ui, ico_r, ico, fg);
                                    ui.painter().text(
                                        Pos2::new(rect.center().x - 10.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        lbl,
                                        egui::FontId::proportional(11.5),
                                        fg,
                                    );
                                    if resp.clicked() {
                                        app.set_color_mode(ctx, mode);
                                    }
                                });
                            }
                        });
                    }
                });

            ui.add_space(6.0);

            // 3 Swatches de tema con 2 circulitos (.sidebar-theme-swatches)
            let swatches = [
                (
                    ThemeKind::Aethravox,
                    "Tema Aethravox Studios",
                    Color32::from_rgb(224, 163, 8),
                    Color32::from_rgb(0, 212, 255),
                ),
                (
                    ThemeKind::Shadow,
                    "Tema Shadow Studios",
                    Color32::from_rgb(147, 51, 234),
                    Color32::from_rgb(216, 180, 254),
                ),
                (
                    ThemeKind::CommonCents,
                    "Tema CommonCents",
                    Color32::from_rgb(34, 197, 94),
                    Color32::from_rgb(59, 130, 246),
                ),
            ];
            let current_theme = app.theme;
            let paint_swatch = |ui: &mut egui::Ui,
                                active: bool,
                                tip: &str,
                                c1: Color32,
                                c2: Color32|
             -> bool {
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 28.0),
                    egui::Sense::click(),
                );
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let painter = ui.painter();
                painter.rect_filled(
                    rect,
                    Rounding::same(6.0_f32),
                    if active { p.bg_elevated } else { p.bg_base },
                );
                painter.rect_stroke(
                    rect,
                    Rounding::same(6.0_f32),
                    Stroke::new(
                        1.0_f32,
                        if active || resp.hovered() {
                            p.accent_primary
                        } else {
                            p.border_subtle
                        },
                    ),
                );
                let cy = rect.center().y;
                let cx = rect.center().x;
                painter.circle_filled(Pos2::new(cx - 5.5, cy), 4.0, c1);
                painter.circle_filled(Pos2::new(cx + 5.5, cy), 4.0, c2);
                resp.on_hover_text(tip).clicked()
            };

            let mut picked_theme: Option<ThemeKind> = None;
            if compact {
                for (t, tip, c1, c2) in swatches {
                    if paint_swatch(ui, current_theme == t, tip, c1, c2) {
                        picked_theme = Some(t);
                    }
                    ui.add_space(3.0);
                }
            } else {
                ui.columns(3, |cols| {
                    for (idx, (t, tip, c1, c2)) in swatches.into_iter().enumerate() {
                        cols[idx].vertical(|ui| {
                            if paint_swatch(ui, current_theme == t, tip, c1, c2) {
                                picked_theme = Some(t);
                            }
                        });
                    }
                });
            }
            if let Some(t) = picked_theme {
                app.set_theme(ctx, t);
            }

            ui.add_space(4.0);
            let top_sep_y = ui.cursor().min.y;
            ui.painter().line_segment(
                [
                    Pos2::new(ui.max_rect().min.x, top_sep_y),
                    Pos2::new(ui.max_rect().max.x, top_sep_y),
                ],
                Stroke::new(1.0_f32, p.border_subtle),
            );
            ui.add_space(6.0);
        });
    });

    if let Some(target) = pending_target {
        activate_target(app, ctx, target);
    }
}

/// Barra inferior móvil (exacta a web base.html: Inicio, Aris, Explorar, Buscar, Perfil)
pub fn show_mobile_bottom_bar(
    app: &mut AethravoxApp,
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    p: &Palette,
) {
    let items = [
        (
            AppIcon::HubHome,
            "Inicio",
            SidebarTarget::HubMode(HubViewMode::Home),
            false,
        ),
        (
            AppIcon::ArisSparkle,
            "Aris",
            SidebarTarget::Route(Route::Aris),
            false,
        ),
        (
            AppIcon::HubExplore,
            "Explorar",
            SidebarTarget::HubMode(HubViewMode::Explore),
            false,
        ),
        (
            AppIcon::ShellSearch,
            "Buscar",
            SidebarTarget::HubMode(HubViewMode::Search),
            false,
        ),
        (
            AppIcon::ShellUser,
            "Perfil",
            SidebarTarget::SettingsProfile,
            true,
        ),
    ];

    let mut pending: Option<SidebarTarget> = None;

    ui.columns(5, |cols| {
        for (i, (ico, lbl, target, is_profile)) in items.into_iter().enumerate() {
            let active = !app.mobile_menu_open && is_target_active(app, target);
            cols[i].vertical_centered(|ui| {
                let w = ui.available_width();
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(w, 50.0), egui::Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let painter = ui.painter();
                if active {
                    painter.rect_filled(
                        rect.shrink2(egui::vec2(2.0, 2.0)),
                        Rounding::same(8.0_f32),
                        p.accent_primary.gamma_multiply(0.12),
                    );
                    let pill = Rect::from_center_size(
                        Pos2::new(rect.center().x, rect.min.y + 2.0),
                        egui::vec2(24.0, 2.5),
                    );
                    painter.rect_filled(pill, Rounding::same(2.0_f32), p.accent_primary);
                }
                let fg = if active {
                    p.accent_primary
                } else {
                    p.text_muted
                };
                let ico_rect = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.min.y + 18.0),
                    Vec2::splat(18.0),
                );
                if is_profile {
                    if let Some(hub) = &app.hub {
                        if !hub.user.avatar_url.is_empty() {
                            paint_avatar_in_rect(
                                ui,
                                &app.rt,
                                &app.server_url,
                                app.token.as_deref(),
                                &hub.user.avatar_url,
                                &hub.user.display,
                                if active { p.accent_primary } else { p.border_strong },
                                ico_rect.expand(2.0),
                                p,
                            );
                        } else {
                            paint_svg(ui, ico_rect, ico, fg);
                        }
                    } else {
                        paint_svg(ui, ico_rect, ico, fg);
                    }
                } else {
                    paint_svg(ui, ico_rect, ico, fg);
                }
                painter.text(
                    Pos2::new(rect.center().x, rect.min.y + 38.0),
                    egui::Align2::CENTER_CENTER,
                    lbl,
                    egui::FontId::proportional(11.0),
                    fg,
                );
                if resp.clicked() {
                    pending = Some(target);
                }
            });
        }
    });

    if let Some(target) = pending {
        activate_target(app, ctx, target);
    }
}

/// Drawer de cuenta móvil (abierto desde el botón hamburguesa superior izquierdo, idéntico a base.html)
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
    let core_items = web_core_nav_items();
    let app_items = native_app_nav_items(can_admin);
    let mut pending: Option<SidebarTarget> = None;

    egui::ScrollArea::vertical()
        .id_salt("mobile_drawer_scroll")
        .show(ui, |ui| {
            card_frame(p).show(ui, |ui| {
                // Cabecera de cuenta (.aethravox-account-header)
                ui.horizontal(|ui| {
                    let (av_url, disp, role, role_col) = match &app.hub {
                        Some(h) => (
                            h.user.avatar_url.as_str(),
                            h.user.display.as_str(),
                            h.user.role_display.as_str(),
                            parse_hex_color(&h.user.role_color, p.accent_primary),
                        ),
                        None => ("", "Usuario", "Miembro", p.accent_primary),
                    };
                    let av_r = avatar_widget(
                        ui,
                        &app.rt,
                        &app.server_url,
                        app.token.as_deref(),
                        av_url,
                        disp,
                        role_col,
                        46.0,
                        p,
                    );
                    if av_r.interact(egui::Sense::click()).clicked() {
                        pending = Some(SidebarTarget::SettingsProfile);
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(disp)
                                .strong()
                                .size(15.5)
                                .color(p.text_primary),
                        );
                        badge_pill(ui, role, role_col.gamma_multiply(0.18), role_col);
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if svg_square_button(ui, p, AppIcon::ShellClose, false, "Cerrar menú")
                            .clicked()
                        {
                            app.mobile_menu_open = false;
                        }
                    });
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                // Secciones web principales
                for item in &core_items {
                    if render_sidebar_row(app, ui, p, item, false) {
                        pending = Some(item.target);
                    }
                    ui.add_space(2.0);
                }

                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("APLICACIONES")
                        .size(11.0)
                        .strong()
                        .color(p.text_muted),
                );
                ui.add_space(4.0);

                let cols = 2;
                egui::Grid::new("mobile_drawer_apps_grid")
                    .num_columns(cols)
                    .spacing([8.0, 8.0])
                    .show(ui, |ui| {
                        let cell_w = ((ui.available_width() - 8.0) / 2.0).max(120.0);
                        for (idx, item) in app_items.iter().enumerate() {
                            let active = is_target_active(app, item.target);
                            let (rect, resp) = ui.allocate_exact_size(
                                egui::vec2(cell_w, 42.0),
                                egui::Sense::click(),
                            );
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            let painter = ui.painter();
                            painter.rect_filled(
                                rect,
                                Rounding::same(9.0_f32),
                                if active {
                                    p.bg_elevated
                                } else {
                                    p.bg_base
                                },
                            );
                            painter.rect_stroke(
                                rect,
                                Rounding::same(9.0_f32),
                                Stroke::new(
                                    1.0_f32,
                                    if active {
                                        p.accent_primary
                                    } else {
                                        p.border_subtle
                                    },
                                ),
                            );
                            let ico_r = Rect::from_min_size(
                                Pos2::new(rect.min.x + 11.0, rect.center().y - 8.5),
                                Vec2::splat(17.0),
                            );
                            let fg = if active {
                                p.accent_primary
                            } else {
                                p.text_primary
                            };
                            paint_svg(ui, ico_r, item.icon, fg);
                            painter.text(
                                Pos2::new(rect.min.x + 34.0, rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                item.label,
                                egui::FontId::proportional(12.8),
                                fg,
                            );
                            if resp.clicked() {
                                pending = Some(item.target);
                            }
                            if idx % cols == 1 {
                                ui.end_row();
                            }
                        }
                    });

                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("SERVICIO INDEPENDIENTE")
                        .size(11.0)
                        .strong()
                        .color(p.text_muted),
                );
                ui.add_space(4.0);
                let mail_item = NavItemSpec {
                    icon: AppIcon::ShellMail,
                    label: "AethraMail",
                    target: SidebarTarget::AethraMail,
                    is_profile: false,
                };
                if render_sidebar_row(app, ui, p, &mail_item, false) {
                    pending = Some(mail_item.target);
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                if svg_danger_button(ui, p, AppIcon::ShellPower, "Cerrar sesión").clicked() {
                    app.mobile_menu_open = false;
                    app.logout();
                }
            });
        });

    if let Some(target) = pending {
        activate_target(app, ctx, target);
    }
}

#[allow(dead_code)]
pub fn icon_for_app_slug(slug: &str) -> AppIcon {
    app_icon_for_slug(slug)
}
