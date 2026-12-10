use aethravox_core::{ColorMode, DeviceProfile, ThemeKind};
use egui::{Color32, FontId, Pos2, Rect, Rounding, Stroke, Style, TextStyle, Vec2, Visuals};

/// Paleta completa de Aethravox Studios sincronizada con `preview-look.css`
/// (Aethravox, Shadow, CommonCents × modo oscuro / claro).
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_base: Color32,
    pub bg_surface: Color32,
    pub bg_elevated: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub accent_primary: Color32,
    #[allow(dead_code)]
    pub accent_primary_hover: Color32,
    pub accent_secondary: Color32,
    #[allow(dead_code)]
    pub accent_glow: Color32,
    pub text_primary: Color32,
    #[allow(dead_code)]
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub success: Color32,
    pub danger: Color32,
    #[allow(dead_code)]
    pub warning: Color32,
    pub is_dark: bool,
}

impl Palette {
    pub fn from(theme: ThemeKind, mode: ColorMode) -> Self {
        match (theme, mode) {
            (ThemeKind::Aethravox, ColorMode::Dark) => Self {
                bg_base: Color32::from_rgb(6, 3, 12),                // #06030C
                bg_surface: Color32::from_rgb(13, 8, 24),            // #0D0818
                bg_elevated: Color32::from_rgb(22, 16, 31),          // #16101F
                border_subtle: Color32::from_rgb(30, 24, 48),        // #1E1830
                border_strong: Color32::from_rgb(46, 36, 71),        // #2E2447
                accent_primary: Color32::from_rgb(224, 163, 8),      // #e0a308
                accent_primary_hover: Color32::from_rgb(244, 196, 48), // #f4c430
                accent_secondary: Color32::from_rgb(0, 212, 255),    // #00d4ff
                accent_glow: Color32::from_rgba_unmultiplied(224, 163, 8, 56),
                text_primary: Color32::from_rgb(248, 250, 252),      // #F8FAFC
                text_secondary: Color32::from_rgb(161, 161, 170),    // #A1A1AA
                text_muted: Color32::from_rgb(113, 113, 122),        // #71717A
                success: Color32::from_rgb(22, 163, 74),             // #16A34A
                danger: Color32::from_rgb(255, 62, 62),              // #ff3e3e
                warning: Color32::from_rgb(217, 119, 6),             // #D97706
                is_dark: true,
            },
            (ThemeKind::Shadow, ColorMode::Dark) => Self {
                bg_base: Color32::from_rgb(6, 3, 12),
                bg_surface: Color32::from_rgb(13, 8, 24),
                bg_elevated: Color32::from_rgb(22, 16, 31),
                border_subtle: Color32::from_rgb(46, 16, 101),       // #2E1065
                border_strong: Color32::from_rgb(76, 29, 149),       // #4C1D95
                accent_primary: Color32::from_rgb(147, 51, 234),     // #9333EA
                accent_primary_hover: Color32::from_rgb(168, 85, 247),
                accent_secondary: Color32::from_rgb(216, 180, 254),  // #D8B4FE
                accent_glow: Color32::from_rgba_unmultiplied(147, 51, 234, 72),
                text_primary: Color32::from_rgb(255, 255, 255),
                text_secondary: Color32::from_rgb(196, 181, 253),    // #C4B5FD
                text_muted: Color32::from_rgb(156, 163, 175),        // #9CA3AF
                success: Color32::from_rgb(0, 255, 136),
                danger: Color32::from_rgb(255, 62, 62),
                warning: Color32::from_rgb(234, 179, 8),
                is_dark: true,
            },
            (ThemeKind::CommonCents, ColorMode::Dark) => Self {
                bg_base: Color32::from_rgb(6, 3, 12),
                bg_surface: Color32::from_rgb(13, 8, 24),
                bg_elevated: Color32::from_rgb(22, 16, 31),
                border_subtle: Color32::from_rgb(30, 41, 59),        // #1E293B
                border_strong: Color32::from_rgb(51, 65, 85),        // #334155
                accent_primary: Color32::from_rgb(34, 197, 94),      // #22c55e
                accent_primary_hover: Color32::from_rgb(74, 222, 128),
                accent_secondary: Color32::from_rgb(59, 130, 246),   // #3b82f6
                accent_glow: Color32::from_rgba_unmultiplied(34, 197, 94, 56),
                text_primary: Color32::from_rgb(255, 255, 255),
                text_secondary: Color32::from_rgb(203, 213, 225),    // #CBD5E1
                text_muted: Color32::from_rgb(148, 163, 184),        // #94A3B8
                success: Color32::from_rgb(34, 197, 94),
                danger: Color32::from_rgb(239, 68, 68),
                warning: Color32::from_rgb(234, 179, 8),
                is_dark: true,
            },
            (ThemeKind::Aethravox, ColorMode::Light) => Self {
                bg_base: Color32::from_rgb(244, 245, 248),           // #F4F5F8
                bg_surface: Color32::from_rgb(255, 255, 255),
                bg_elevated: Color32::from_rgb(234, 236, 239),       // #EAECEF
                border_subtle: Color32::from_rgb(226, 229, 236),     // #E2E5EC
                border_strong: Color32::from_rgb(203, 209, 223),     // #CBD1DF
                accent_primary: Color32::from_rgb(224, 163, 8),
                accent_primary_hover: Color32::from_rgb(180, 83, 9),
                accent_secondary: Color32::from_rgb(2, 132, 199),    // #0284C7
                accent_glow: Color32::from_rgba_unmultiplied(224, 163, 8, 42),
                text_primary: Color32::from_rgb(15, 23, 42),         // #0F172A
                text_secondary: Color32::from_rgb(71, 85, 105),      // #475569
                text_muted: Color32::from_rgb(100, 116, 139),        // #64748B
                success: Color32::from_rgb(21, 128, 61),
                danger: Color32::from_rgb(220, 38, 38),
                warning: Color32::from_rgb(180, 83, 9),
                is_dark: false,
            },
            (ThemeKind::Shadow, ColorMode::Light) => Self {
                bg_base: Color32::from_rgb(246, 243, 251),           // #F6F3FB
                bg_surface: Color32::from_rgb(255, 255, 255),
                bg_elevated: Color32::from_rgb(239, 233, 250),       // #EFE9FA
                border_subtle: Color32::from_rgb(227, 218, 244),     // #E3DAF4
                border_strong: Color32::from_rgb(203, 188, 233),     // #CBBCE9
                accent_primary: Color32::from_rgb(168, 85, 247),
                accent_primary_hover: Color32::from_rgb(126, 34, 206),
                accent_secondary: Color32::from_rgb(124, 58, 237),
                accent_glow: Color32::from_rgba_unmultiplied(168, 85, 247, 46),
                text_primary: Color32::from_rgb(23, 14, 43),
                text_secondary: Color32::from_rgb(75, 61, 107),
                text_muted: Color32::from_rgb(109, 94, 142),
                success: Color32::from_rgb(21, 128, 61),
                danger: Color32::from_rgb(220, 38, 38),
                warning: Color32::from_rgb(180, 83, 9),
                is_dark: false,
            },
            (ThemeKind::CommonCents, ColorMode::Light) => Self {
                bg_base: Color32::from_rgb(243, 248, 245),           // #F3F8F5
                bg_surface: Color32::from_rgb(255, 255, 255),
                bg_elevated: Color32::from_rgb(230, 240, 234),       // #E6F0EA
                border_subtle: Color32::from_rgb(216, 229, 221),     // #D8E5DD
                border_strong: Color32::from_rgb(188, 207, 196),     // #BCCFC4
                accent_primary: Color32::from_rgb(34, 197, 94),
                accent_primary_hover: Color32::from_rgb(21, 128, 61),
                accent_secondary: Color32::from_rgb(37, 99, 235),
                accent_glow: Color32::from_rgba_unmultiplied(34, 197, 94, 42),
                text_primary: Color32::from_rgb(15, 23, 42),
                text_secondary: Color32::from_rgb(71, 85, 105),
                text_muted: Color32::from_rgb(100, 116, 139),
                success: Color32::from_rgb(21, 128, 61),
                danger: Color32::from_rgb(220, 38, 38),
                warning: Color32::from_rgb(180, 83, 9),
                is_dark: false,
            },
        }
    }
}

pub fn contrast_fg(bg: Color32) -> Color32 {
    let lum = 0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32;
    if lum > 142.0 {
        Color32::from_rgb(6, 3, 12)
    } else {
        Color32::from_rgb(248, 250, 252)
    }
}

pub fn surface_shadow(p: &Palette) -> egui::epaint::Shadow {
    if p.is_dark {
        egui::epaint::Shadow {
            offset: egui::vec2(0.0, 6.0),
            blur: 18.0,
            spread: 0.0,
            color: Color32::from_black_alpha(72),
        }
    } else {
        egui::epaint::Shadow {
            offset: egui::vec2(0.0, 4.0),
            blur: 14.0,
            spread: 0.0,
            color: Color32::from_black_alpha(18),
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, theme: ThemeKind, mode: ColorMode) -> Palette {
    apply_theme_for_device(ctx, theme, mode, DeviceProfile::Desktop)
}

pub fn apply_theme_for_device(
    ctx: &egui::Context,
    theme: ThemeKind,
    mode: ColorMode,
    profile: DeviceProfile,
) -> Palette {
    let p = Palette::from(theme, mode);

    let mut style = Style::default();
    match profile {
        DeviceProfile::Tv => {
            style.spacing.item_spacing = egui::vec2(14.0, 12.0);
            style.spacing.button_padding = egui::vec2(20.0, 11.0);
            style.spacing.window_margin = egui::Margin::same(22.0);
            style.spacing.interact_size = egui::vec2(52.0, 44.0);
            style.text_styles.insert(TextStyle::Heading, FontId::proportional(26.0));
            style.text_styles.insert(TextStyle::Body, FontId::proportional(17.5));
            style.text_styles.insert(TextStyle::Button, FontId::proportional(16.5));
            style.text_styles.insert(TextStyle::Small, FontId::proportional(13.5));
            style.text_styles.insert(TextStyle::Monospace, FontId::monospace(15.5));
        }
        DeviceProfile::Pdi => {
            style.spacing.item_spacing = egui::vec2(13.0, 11.0);
            style.spacing.button_padding = egui::vec2(18.0, 10.0);
            style.spacing.window_margin = egui::Margin::same(18.0);
            style.spacing.interact_size = egui::vec2(50.0, 42.0);
            style.text_styles.insert(TextStyle::Heading, FontId::proportional(24.0));
            style.text_styles.insert(TextStyle::Body, FontId::proportional(16.5));
            style.text_styles.insert(TextStyle::Button, FontId::proportional(15.5));
            style.text_styles.insert(TextStyle::Small, FontId::proportional(13.0));
            style.text_styles.insert(TextStyle::Monospace, FontId::monospace(14.5));
        }
        DeviceProfile::Mobile => {
            style.spacing.item_spacing = egui::vec2(10.0, 9.0);
            style.spacing.button_padding = egui::vec2(14.0, 9.0);
            style.spacing.window_margin = egui::Margin::same(14.0);
            style.spacing.interact_size = egui::vec2(44.0, 40.0);
            style.text_styles.insert(TextStyle::Heading, FontId::proportional(20.0));
            style.text_styles.insert(TextStyle::Body, FontId::proportional(15.0));
            style.text_styles.insert(TextStyle::Button, FontId::proportional(14.5));
            style.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
            style.text_styles.insert(TextStyle::Monospace, FontId::monospace(13.0));
        }
        DeviceProfile::Auto | DeviceProfile::Desktop => {
            style.spacing.item_spacing = egui::vec2(10.0, 9.0);
            style.spacing.button_padding = egui::vec2(14.0, 8.0);
            style.spacing.window_margin = egui::Margin::same(18.0);
            style.spacing.interact_size = egui::vec2(38.0, 34.0);
            style.text_styles.insert(TextStyle::Heading, FontId::proportional(20.5));
            style.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
            style.text_styles.insert(TextStyle::Button, FontId::proportional(13.5));
            style.text_styles.insert(TextStyle::Small, FontId::proportional(11.8));
            style.text_styles.insert(TextStyle::Monospace, FontId::monospace(12.5));
        }
    }

    // Scrollbars finos estilo preview-look.css sin solapar contenido
    style.spacing.scroll.floating = false;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 4.0;
    style.spacing.scroll.bar_outer_margin = 2.0;
    style.spacing.scroll.dormant_background_opacity = 0.0;
    style.spacing.scroll.active_background_opacity = 0.0;
    style.spacing.scroll.interact_background_opacity = 0.08;
    style.spacing.scroll.dormant_handle_opacity = 0.45;

    let mut visuals = match mode {
        ColorMode::Dark => Visuals::dark(),
        ColorMode::Light => Visuals::light(),
    };

    visuals.panel_fill = p.bg_base;
    visuals.window_fill = p.bg_surface;
    visuals.extreme_bg_color = p.bg_base;
    visuals.faint_bg_color = p.bg_elevated;
    visuals.override_text_color = Some(p.text_primary);
    visuals.window_rounding = Rounding::same(14.0);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.window_shadow = surface_shadow(&p);
    visuals.popup_shadow = surface_shadow(&p);
    visuals.menu_rounding = Rounding::same(10.0);
    visuals.selection.bg_fill = p.accent_primary.gamma_multiply(0.24);
    visuals.selection.stroke = Stroke::new(
        if profile == DeviceProfile::Tv { 2.5_f32 } else { 1.2_f32 },
        p.accent_primary,
    );
    visuals.text_cursor.stroke = Stroke::new(1.8_f32, p.accent_primary);

    visuals.widgets.noninteractive.bg_fill = p.bg_surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.bg_surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0);

    visuals.widgets.inactive.bg_fill = p.bg_elevated;
    visuals.widgets.inactive.weak_bg_fill = p.bg_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.rounding = Rounding::same(8.0);

    let hover_w = if profile == DeviceProfile::Tv { 2.6_f32 } else { 1.2_f32 };
    visuals.widgets.hovered.bg_fill = p.bg_elevated;
    visuals.widgets.hovered.weak_bg_fill = p.bg_elevated;
    visuals.widgets.hovered.bg_stroke = Stroke::new(hover_w, p.accent_primary);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, p.text_primary);
    visuals.widgets.hovered.rounding = Rounding::same(8.0);

    visuals.widgets.active.bg_fill = p.accent_primary.gamma_multiply(0.20);
    visuals.widgets.active.weak_bg_fill = p.accent_primary.gamma_multiply(0.20);
    visuals.widgets.active.bg_stroke = Stroke::new(1.8_f32, p.accent_primary);
    visuals.widgets.active.fg_stroke = Stroke::new(1.4_f32, p.text_primary);
    visuals.widgets.active.rounding = Rounding::same(8.0);

    visuals.widgets.open.bg_fill = p.bg_elevated;
    visuals.widgets.open.weak_bg_fill = p.bg_elevated;
    visuals.widgets.open.bg_stroke = Stroke::new(1.2_f32, p.accent_primary);
    visuals.widgets.open.fg_stroke = Stroke::new(1.2_f32, p.text_primary);
    visuals.widgets.open.rounding = Rounding::same(8.0);

    style.visuals = visuals;
    ctx.set_style(style);
    p
}

pub fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.bg_surface)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::same(16.0))
}

pub fn elevated_frame(p: &Palette) -> egui::Frame {
    egui::Frame::none()
        .fill(p.bg_elevated)
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .rounding(Rounding::same(10.0))
        .inner_margin(egui::Margin::same(12.0))
}

pub fn parse_hex_color(hex: &str, fallback: Color32) -> Color32 {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return Color32::from_rgb(r, g, b);
        }
    }
    fallback
}

pub fn primary_button(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    let fg = contrast_fg(p.accent_primary);
    let btn = egui::Button::new(egui::RichText::new(label).strong().color(fg))
        .fill(p.accent_primary)
        .stroke(Stroke::NONE)
        .rounding(Rounding::same(8.0))
        .min_size(egui::vec2(0.0, 34.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

#[allow(dead_code)]
pub fn secondary_button(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(label).color(p.text_primary))
        .fill(p.bg_base)
        .stroke(Stroke::new(1.0_f32, p.border_strong))
        .rounding(Rounding::same(8.0))
        .min_size(egui::vec2(0.0, 32.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

#[allow(dead_code)]
pub fn danger_button(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(label).color(p.danger))
        .fill(p.danger.gamma_multiply(0.08))
        .stroke(Stroke::new(1.0_f32, p.danger.gamma_multiply(0.38)))
        .rounding(Rounding::same(8.0))
        .min_size(egui::vec2(0.0, 32.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

#[allow(dead_code)]
pub fn segmented_tab(ui: &mut egui::Ui, p: &Palette, active: bool, label: &str) -> egui::Response {
    let (fill, fg) = if active {
        (p.accent_primary, contrast_fg(p.accent_primary))
    } else {
        (Color32::TRANSPARENT, p.text_secondary)
    };
    let btn = egui::Button::new(egui::RichText::new(label).strong().color(fg))
        .fill(fill)
        .stroke(Stroke::NONE)
        .rounding(Rounding::same(7.0))
        .min_size(egui::vec2(0.0, 30.0));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

pub fn badge_pill(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.28)))
        .rounding(Rounding::same(6.0))
        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).small().strong().color(fg));
        });
}

#[allow(dead_code)]
pub fn avatar_badge(
    ui: &mut egui::Ui,
    name: &str,
    accent: Color32,
    size: f32,
    p: &Palette,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let r = size * 0.5;
    painter.circle_filled(center, r, accent.gamma_multiply(0.18));
    painter.circle_stroke(center, r - 0.75, Stroke::new(1.5_f32, accent.gamma_multiply(0.85)));

    let mut initials = String::new();
    for part in name.split_whitespace().take(2) {
        if let Some(ch) = part.chars().next() {
            initials.push(ch.to_ascii_uppercase());
        }
    }
    if initials.is_empty() {
        initials.push('A');
    }

    painter.text(
        center,
        egui::Align2::CENTER_CENTER,
        &initials,
        FontId::proportional((size * 0.38).max(10.0)),
        if p.is_dark { p.text_primary } else { accent },
    );
}

#[allow(dead_code)]
pub fn paint_ambient_glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    for (scale, alpha) in [(1.45_f32, 8u8), (1.05, 14), (0.70, 22), (0.42, 30)] {
        let c = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
        painter.circle_filled(center, radius * scale, c);
    }
}

#[allow(dead_code)]
pub fn draw_brand_emblem(painter: &egui::Painter, center: Pos2, radius: f32, p: &Palette) {
    // Hexágono exterior estilo Aethravox
    let mut hex = Vec::with_capacity(6);
    for i in 0..6 {
        let angle = (i as f32) * std::f32::consts::FRAC_PI_3 - std::f32::consts::FRAC_PI_2;
        hex.push(Pos2::new(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        ));
    }
    painter.add(egui::Shape::convex_polygon(
        hex,
        p.bg_elevated,
        Stroke::new(1.6_f32, p.accent_primary),
    ));

    // Chevron "A" estilizado en el centro
    let w = radius * 0.48;
    let h = radius * 0.50;
    let apex = Pos2::new(center.x, center.y - h * 0.72);
    let left = Pos2::new(center.x - w, center.y + h * 0.65);
    let right = Pos2::new(center.x + w, center.y + h * 0.65);
    let stroke = Stroke::new((radius * 0.14).max(1.6), p.accent_primary);
    painter.line_segment([left, apex], stroke);
    painter.line_segment([apex, right], stroke);
    painter.line_segment(
        [
            Pos2::new(center.x - w * 0.48, center.y + h * 0.18),
            Pos2::new(center.x + w * 0.48, center.y + h * 0.18),
        ],
        Stroke::new((radius * 0.12).max(1.4), p.accent_secondary),
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum NavIcon {
    Hub,
    Aris,
    Chat,
    Friends,
    Communities,
    Docs,
    Canvas,
    AexTube,
    Playground,
    Aexos,
    Transmit,
    Downloads,
    ZLibs,
    Support,
    Settings,
    Admin,
    Sun,
    Moon,
    Menu,
    CollapseLeft,
    CollapseRight,
    Fullscreen,
    ExitFullscreen,
    Logout,
    Search,
    Lock,
    Close,
}

#[allow(dead_code)]
pub fn icon_for_slug(slug: &str) -> NavIcon {
    let s = slug.to_ascii_lowercase();
    if s.contains("aris") || s.contains("ia") || s.contains("ai") {
        NavIcon::Aris
    } else if s.contains("chat") || s.contains("mensaj") {
        NavIcon::Chat
    } else if s.contains("amig") || s.contains("friend") {
        NavIcon::Friends
    } else if s.contains("comun") || s.contains("comm") {
        NavIcon::Communities
    } else if s.contains("doc") {
        NavIcon::Docs
    } else if s.contains("neon") || s.contains("pizarra") || s.contains("canvas") {
        NavIcon::Canvas
    } else if s.contains("tube") || s.contains("video") {
        NavIcon::AexTube
    } else if s.contains("play") || s.contains("lab") {
        NavIcon::Playground
    } else if s.contains("aexos") || s.contains("os") || s.contains("term") {
        NavIcon::Aexos
    } else if s.contains("trans") || s.contains("stream") || s.contains("webrtc") {
        NavIcon::Transmit
    } else if s.contains("descarg") || s.contains("down") {
        NavIcon::Downloads
    } else if s.contains("zlib") || s.contains("zen") || s.contains("pkg") {
        NavIcon::ZLibs
    } else if s.contains("soport") || s.contains("asist") || s.contains("help") {
        NavIcon::Support
    } else if s.contains("perfil") || s.contains("tema") || s.contains("sett") {
        NavIcon::Settings
    } else if s.contains("admin") {
        NavIcon::Admin
    } else {
        NavIcon::Hub
    }
}

#[allow(dead_code)]
pub fn draw_nav_icon(painter: &egui::Painter, rect: Rect, icon: NavIcon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.36;
    let sw = (s * 0.23).clamp(1.3, 2.0);
    let st = Stroke::new(sw, color);

    match icon {
        NavIcon::Hub => {
            let gap = s * 0.20;
            let cell = (s - gap * 0.5) * 0.92;
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let p0 = Pos2::new(
                    c.x + dx * (gap + cell * 0.5) - cell * 0.5,
                    c.y + dy * (gap + cell * 0.5) - cell * 0.5,
                );
                painter.rect_stroke(
                    Rect::from_min_size(p0, Vec2::splat(cell)),
                    Rounding::same(2.0),
                    st,
                );
            }
        }
        NavIcon::Aris => {
            // 4-point star sparkle
            let pts = vec![
                Pos2::new(c.x, c.y - s * 1.15),
                Pos2::new(c.x + s * 0.30, c.y - s * 0.30),
                Pos2::new(c.x + s * 1.15, c.y),
                Pos2::new(c.x + s * 0.30, c.y + s * 0.30),
                Pos2::new(c.x, c.y + s * 1.15),
                Pos2::new(c.x - s * 0.30, c.y + s * 0.30),
                Pos2::new(c.x - s * 1.15, c.y),
                Pos2::new(c.x - s * 0.30, c.y - s * 0.30),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
            painter.circle_filled(Pos2::new(c.x + s * 0.78, c.y - s * 0.78), s * 0.16, color);
        }
        NavIcon::Chat => {
            let box_r = Rect::from_center_size(
                Pos2::new(c.x, c.y - s * 0.08),
                egui::vec2(s * 2.0, s * 1.45),
            );
            painter.rect_stroke(box_r, Rounding::same(3.5), st);
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.45, box_r.max.y),
                    Pos2::new(c.x - s * 0.72, c.y + s * 1.02),
                ],
                st,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.72, c.y + s * 1.02),
                    Pos2::new(c.x - s * 0.05, box_r.max.y),
                ],
                st,
            );
        }
        NavIcon::Friends => {
            // Persona principal
            painter.circle_stroke(Pos2::new(c.x - s * 0.26, c.y - s * 0.42), s * 0.36, st);
            let arc1: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let a = std::f32::consts::PI * (i as f32 / 8.0);
                    Pos2::new(
                        c.x - s * 0.26 - s * 0.62 * a.cos(),
                        c.y + s * 0.82 - s * 0.56 * a.sin(),
                    )
                })
                .collect();
            painter.add(egui::Shape::line(arc1, st));
            // Segunda persona al lado
            painter.circle_stroke(Pos2::new(c.x + s * 0.50, c.y - s * 0.32), s * 0.26, st);
            let arc2: Vec<Pos2> = (0..=6)
                .map(|i| {
                    let a = std::f32::consts::PI * (i as f32 / 6.0) * 0.55;
                    Pos2::new(
                        c.x + s * 0.46 + s * 0.48 * a.sin(),
                        c.y + s * 0.82 - s * 0.45 * (1.0 - a.cos()),
                    )
                })
                .collect();
            painter.add(egui::Shape::line(arc2, st));
        }
        NavIcon::Communities => {
            painter.circle_stroke(c, s * 0.94, st);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.92, c.y), Pos2::new(c.x + s * 0.92, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y - s * 0.94), Pos2::new(c.x, c.y + s * 0.94)],
                st,
            );
            let left_arc: Vec<Pos2> = (-4..=4)
                .map(|k| {
                    let t = (k as f32) / 4.0 * std::f32::consts::FRAC_PI_2;
                    Pos2::new(c.x - s * 0.44 * t.cos(), c.y + s * 0.94 * t.sin())
                })
                .collect();
            let right_arc: Vec<Pos2> = (-4..=4)
                .map(|k| {
                    let t = (k as f32) / 4.0 * std::f32::consts::FRAC_PI_2;
                    Pos2::new(c.x + s * 0.44 * t.cos(), c.y + s * 0.94 * t.sin())
                })
                .collect();
            painter.add(egui::Shape::line(left_arc, st));
            painter.add(egui::Shape::line(right_arc, st));
        }
        NavIcon::Docs => {
            let r = Rect::from_center_size(c, egui::vec2(s * 1.55, s * 1.95));
            painter.rect_stroke(r, Rounding::same(2.5), st);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.42, c.y - s * 0.35), Pos2::new(c.x + s * 0.42, c.y - s * 0.35)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.42, c.y + s * 0.05), Pos2::new(c.x + s * 0.42, c.y + s * 0.05)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.42, c.y + s * 0.45), Pos2::new(c.x + s * 0.15, c.y + s * 0.45)],
                st,
            );
        }
        NavIcon::Canvas => {
            let r = Rect::from_center_size(c, egui::vec2(s * 1.9, s * 1.5));
            painter.rect_stroke(r, Rounding::same(2.5), st);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.55, c.y + s * 0.35), Pos2::new(c.x - s * 0.1, c.y - s * 0.32)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.1, c.y - s * 0.32), Pos2::new(c.x + s * 0.25, c.y + s * 0.20)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.25, c.y + s * 0.20), Pos2::new(c.x + s * 0.62, c.y - s * 0.25)],
                st,
            );
        }
        NavIcon::AexTube => {
            let r = Rect::from_center_size(c, egui::vec2(s * 2.0, s * 1.45));
            painter.rect_stroke(r, Rounding::same(3.5), st);
            let tri = vec![
                Pos2::new(c.x - s * 0.28, c.y - s * 0.38),
                Pos2::new(c.x + s * 0.45, c.y),
                Pos2::new(c.x - s * 0.28, c.y + s * 0.38),
            ];
            painter.add(egui::Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        NavIcon::Playground => {
            // Code/Flask brackets < / >
            painter.line_segment(
                [Pos2::new(c.x - s * 0.45, c.y - s * 0.45), Pos2::new(c.x - s * 0.90, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.90, c.y), Pos2::new(c.x - s * 0.45, c.y + s * 0.45)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.45, c.y - s * 0.45), Pos2::new(c.x + s * 0.90, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.90, c.y), Pos2::new(c.x + s * 0.45, c.y + s * 0.45)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.18, c.y - s * 0.62), Pos2::new(c.x - s * 0.18, c.y + s * 0.62)],
                st,
            );
        }
        NavIcon::Aexos => {
            let r = Rect::from_center_size(c, egui::vec2(s * 2.0, s * 1.55));
            painter.rect_stroke(r, Rounding::same(2.5), st);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.52, c.y - s * 0.28), Pos2::new(c.x - s * 0.15, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.15, c.y), Pos2::new(c.x - s * 0.52, c.y + s * 0.28)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.05, c.y + s * 0.28), Pos2::new(c.x + s * 0.55, c.y + s * 0.28)],
                st,
            );
        }
        NavIcon::Transmit => {
            painter.circle_filled(Pos2::new(c.x, c.y + s * 0.25), s * 0.22, color);
            for rad in [s * 0.58, s * 0.96] {
                let pts: Vec<Pos2> = (-2..=2)
                    .map(|k| {
                        let a = (k as f32) * 0.42 - std::f32::consts::FRAC_PI_2;
                        Pos2::new(c.x + rad * a.cos(), c.y + s * 0.25 + rad * a.sin())
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, st));
            }
            painter.line_segment(
                [Pos2::new(c.x, c.y + s * 0.45), Pos2::new(c.x, c.y + s * 0.92)],
                st,
            );
        }
        NavIcon::Downloads => {
            painter.line_segment(
                [Pos2::new(c.x, c.y - s * 0.85), Pos2::new(c.x, c.y + s * 0.35)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.42, c.y - s * 0.08), Pos2::new(c.x, c.y + s * 0.38)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.42, c.y - s * 0.08), Pos2::new(c.x, c.y + s * 0.38)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.78, c.y + s * 0.78), Pos2::new(c.x + s * 0.78, c.y + s * 0.78)],
                st,
            );
        }
        NavIcon::ZLibs => {
            let r = Rect::from_center_size(c, egui::vec2(s * 1.7, s * 1.7));
            painter.rect_stroke(r, Rounding::same(2.5), st);
            painter.line_segment(
                [Pos2::new(r.min.x, c.y - s * 0.25), Pos2::new(r.max.x, c.y - s * 0.25)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x, r.min.y), Pos2::new(c.x, c.y - s * 0.25)],
                st,
            );
        }
        NavIcon::Support => {
            painter.circle_stroke(c, s * 0.92, st);
            painter.line_segment(
                [Pos2::new(c.x - s * 0.40, c.y), Pos2::new(c.x + s * 0.40, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y - s * 0.40), Pos2::new(c.x, c.y + s * 0.40)],
                st,
            );
        }
        NavIcon::Settings => {
            painter.circle_stroke(c, s * 0.42, st);
            for i in 0..6 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_3;
                let p0 = Pos2::new(c.x + s * 0.56 * a.cos(), c.y + s * 0.56 * a.sin());
                let p1 = Pos2::new(c.x + s * 0.96 * a.cos(), c.y + s * 0.96 * a.sin());
                painter.line_segment([p0, p1], st);
            }
        }
        NavIcon::Admin => {
            let pts = vec![
                Pos2::new(c.x, c.y - s * 0.98),
                Pos2::new(c.x + s * 0.80, c.y - s * 0.62),
                Pos2::new(c.x + s * 0.68, c.y + s * 0.30),
                Pos2::new(c.x, c.y + s * 0.98),
                Pos2::new(c.x - s * 0.68, c.y + s * 0.30),
                Pos2::new(c.x - s * 0.80, c.y - s * 0.62),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        NavIcon::Sun => {
            painter.circle_stroke(c, s * 0.45, st);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let p0 = Pos2::new(c.x + s * 0.68 * a.cos(), c.y + s * 0.68 * a.sin());
                let p1 = Pos2::new(c.x + s * 0.98 * a.cos(), c.y + s * 0.98 * a.sin());
                painter.line_segment([p0, p1], st);
            }
        }
        NavIcon::Moon => {
            // Luna creciente geométrica
            let mut pts = Vec::new();
            let r_out = s * 0.88;
            for i in 0..=10 {
                let a = 0.55 + (i as f32 / 10.0) * (std::f32::consts::TAU - 1.75);
                pts.push(Pos2::new(c.x + r_out * a.cos(), c.y + r_out * a.sin()));
            }
            let r_in = s * 0.62;
            let shift = Pos2::new(c.x + s * 0.34, c.y - s * 0.22);
            for i in (0..=8).rev() {
                let a = 0.85 + (i as f32 / 8.0) * (std::f32::consts::TAU - 2.35);
                pts.push(Pos2::new(shift.x + r_in * a.cos(), shift.y + r_in * a.sin()));
            }
            painter.add(egui::Shape::closed_line(pts, st));
        }
        NavIcon::Menu => {
            for dy in [-0.55_f32, 0.0, 0.55] {
                painter.line_segment(
                    [Pos2::new(c.x - s * 0.85, c.y + s * dy), Pos2::new(c.x + s * 0.85, c.y + s * dy)],
                    st,
                );
            }
        }
        NavIcon::CollapseLeft => {
            painter.line_segment(
                [Pos2::new(c.x + s * 0.35, c.y - s * 0.60), Pos2::new(c.x - s * 0.35, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.35, c.y), Pos2::new(c.x + s * 0.35, c.y + s * 0.60)],
                st,
            );
        }
        NavIcon::CollapseRight => {
            painter.line_segment(
                [Pos2::new(c.x - s * 0.35, c.y - s * 0.60), Pos2::new(c.x + s * 0.35, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.35, c.y), Pos2::new(c.x - s * 0.35, c.y + s * 0.60)],
                st,
            );
        }
        NavIcon::Fullscreen => {
            let d = s * 0.78;
            let k = s * 0.34;
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = Pos2::new(c.x + sx * d, c.y + sy * d);
                painter.line_segment([corner, Pos2::new(corner.x - sx * k, corner.y)], st);
                painter.line_segment([corner, Pos2::new(corner.x, corner.y - sy * k)], st);
            }
        }
        NavIcon::ExitFullscreen => {
            let d = s * 0.35;
            let k = s * 0.42;
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = Pos2::new(c.x + sx * d, c.y + sy * d);
                painter.line_segment([corner, Pos2::new(corner.x + sx * k, corner.y)], st);
                painter.line_segment([corner, Pos2::new(corner.x, corner.y + sy * k)], st);
            }
        }
        NavIcon::Logout => {
            painter.line_segment(
                [Pos2::new(c.x + s * 0.1, c.y - s * 0.75), Pos2::new(c.x - s * 0.7, c.y - s * 0.75)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.7, c.y - s * 0.75), Pos2::new(c.x - s * 0.7, c.y + s * 0.75)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.7, c.y + s * 0.75), Pos2::new(c.x + s * 0.1, c.y + s * 0.75)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - s * 0.15, c.y), Pos2::new(c.x + s * 0.85, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.45, c.y - s * 0.38), Pos2::new(c.x + s * 0.85, c.y)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + s * 0.45, c.y + s * 0.38), Pos2::new(c.x + s * 0.85, c.y)],
                st,
            );
        }
        NavIcon::Search => {
            let lens = Pos2::new(c.x - s * 0.16, c.y - s * 0.16);
            painter.circle_stroke(lens, s * 0.56, st);
            painter.line_segment(
                [Pos2::new(c.x + s * 0.26, c.y + s * 0.26), Pos2::new(c.x + s * 0.82, c.y + s * 0.82)],
                st,
            );
        }
        NavIcon::Lock => {
            let body = Rect::from_center_size(Pos2::new(c.x, c.y + s * 0.30), egui::vec2(s * 1.40, s * 1.02));
            painter.rect_stroke(body, Rounding::same(2.5), st);
            let shackle: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let a = std::f32::consts::PI * (i as f32 / 8.0);
                    Pos2::new(
                        c.x - s * 0.42 * a.cos(),
                        c.y - s * 0.22 - s * 0.56 * a.sin(),
                    )
                })
                .collect();
            painter.add(egui::Shape::line(shackle, st));
        }
        NavIcon::Close => {
            let d = s * 0.62;
            painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], st);
            painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], st);
        }
    }
}

#[allow(dead_code)]
pub fn icon_square_button(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: NavIcon,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let fill = if active {
        p.accent_primary.gamma_multiply(0.16)
    } else if hovered {
        p.bg_elevated
    } else {
        p.bg_base
    };
    let border = if active || hovered {
        p.accent_primary
    } else {
        p.border_subtle
    };
    let fg = if active || hovered {
        p.accent_primary
    } else {
        p.text_secondary
    };
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(7.0), fill);
    painter.rect_stroke(rect, Rounding::same(7.0), Stroke::new(1.0_f32, border));
    draw_nav_icon(painter, rect.shrink(6.0), icon, fg);
    if tooltip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tooltip)
    }
}
