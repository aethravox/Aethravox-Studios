use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use egui::load::Bytes;
use egui::{Color32, Pos2, Rect, Rounding, Stroke, Vec2};

use crate::api::AsyncRt;
use crate::theme::{contrast_fg, Palette};

pub static BRAND_LOGO_PNG: &[u8] = include_bytes!("../assets/shell/logo.png");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum AppIcon {
    // shell/
    ShellHamburger,
    ShellSidebarClose,
    ShellSidebarOpen,
    ShellBack,
    ShellMoon,
    ShellSun,
    ShellSearch,
    ShellUser,
    ShellPower,
    ShellChevronDown,
    ShellClose,
    ShellLock,
    ShellFullscreen,
    ShellFullscreenExit,
    ShellMail,
    ShellRefresh,
    ShellPlus,
    ShellTrash,
    ShellEdit,
    ShellSend,
    ShellCheck,

    // hub/
    HubHome,
    HubExplore,
    HubCategories,
    HubArrowRight,

    // aris/
    ArisSparkle,
    ArisPin,
    ArisChatNew,
    ArisThink,
    ArisBolt,

    // chat/
    ChatBubble,
    ChatPhone,
    ChatVideo,
    ChatScreen,
    ChatHangup,
    ChatPaperclip,
    ChatInfo,
    ChatGroupAdd,
    ChatImage,
    ChatMic,

    // friends/
    FriendsGroup,
    FriendsUserPlus,
    FriendsUserCheck,
    FriendsUserX,

    // communities/
    CommunitiesGlobe,
    CommunitiesChannelPlus,
    CommunitiesInvite,
    CommunitiesLeave,

    // docs/
    DocsFile,
    DocsUpload,
    DocsDownload,
    DocsEye,
    DocsMarkdown,

    // neon_canvas/
    CanvasBoard,
    CanvasPen,
    CanvasEraser,
    CanvasShapes,
    CanvasText,
    CanvasUndo,
    CanvasRedo,
    CanvasSave,
    CanvasExport,

    // aextube/
    AexTubeLogo,
    AexTubePlay,
    AexTubePause,
    AexTubeThumbsUp,
    AexTubeThumbsDown,
    AexTubeShorts,
    AexTubeBell,

    // playground/
    PlaygroundCode,
    PlaygroundRun,
    PlaygroundFolder,
    PlaygroundTerminal,

    // aexos/
    AexosDesktop,
    AexosAppsGrid,
    AexosFolder,
    AexosNotes,
    AexosBrowser,
    AexosSettings,
    AexosWallpaper,

    // transmit/
    TransmitAntenna,
    TransmitBroadcast,
    TransmitLinkShare,
    TransmitUsers,

    // downloads/
    DownloadsTray,
    DownloadsDesktopOs,
    DownloadsAndroid,
    DownloadsWasm,

    // zlibs/
    ZLibsBox,
    ZLibsPackage,
    ZLibsKey,
    ZLibsTerminal,

    // support/
    SupportLifebuoy,
    SupportTicket,
    SupportReply,

    // settings/
    SettingsGear,
    SettingsPalette,
    SettingsCamera,
    SettingsAward,
    SettingsShieldLock,
    SettingsQr,

    // admin/
    AdminShield,
    AdminBan,
    AdminGlobe,
    AdminKeyApi,
    AdminSliders,
}

impl AppIcon {
    pub const fn uri(self) -> &'static str {
        match self {
            AppIcon::ShellHamburger => "bytes://assets/shell/hamburger.svg",
            AppIcon::ShellSidebarClose => "bytes://assets/shell/sidebar_close.svg",
            AppIcon::ShellSidebarOpen => "bytes://assets/shell/sidebar_open.svg",
            AppIcon::ShellBack => "bytes://assets/shell/back.svg",
            AppIcon::ShellMoon => "bytes://assets/shell/moon.svg",
            AppIcon::ShellSun => "bytes://assets/shell/sun.svg",
            AppIcon::ShellSearch => "bytes://assets/shell/search.svg",
            AppIcon::ShellUser => "bytes://assets/shell/user.svg",
            AppIcon::ShellPower => "bytes://assets/shell/power.svg",
            AppIcon::ShellChevronDown => "bytes://assets/shell/chevron_down.svg",
            AppIcon::ShellClose => "bytes://assets/shell/close.svg",
            AppIcon::ShellLock => "bytes://assets/shell/lock.svg",
            AppIcon::ShellFullscreen => "bytes://assets/shell/fullscreen.svg",
            AppIcon::ShellFullscreenExit => "bytes://assets/shell/fullscreen_exit.svg",
            AppIcon::ShellMail => "bytes://assets/shell/mail.svg",
            AppIcon::ShellRefresh => "bytes://assets/shell/refresh.svg",
            AppIcon::ShellPlus => "bytes://assets/shell/plus.svg",
            AppIcon::ShellTrash => "bytes://assets/shell/trash.svg",
            AppIcon::ShellEdit => "bytes://assets/shell/edit.svg",
            AppIcon::ShellSend => "bytes://assets/shell/send.svg",
            AppIcon::ShellCheck => "bytes://assets/shell/check.svg",

            AppIcon::HubHome => "bytes://assets/hub/home.svg",
            AppIcon::HubExplore => "bytes://assets/hub/explore.svg",
            AppIcon::HubCategories => "bytes://assets/hub/categories.svg",
            AppIcon::HubArrowRight => "bytes://assets/hub/arrow_right.svg",

            AppIcon::ArisSparkle => "bytes://assets/aris/aris.svg",
            AppIcon::ArisPin => "bytes://assets/aris/pin.svg",
            AppIcon::ArisChatNew => "bytes://assets/aris/chat_new.svg",
            AppIcon::ArisThink => "bytes://assets/aris/think.svg",
            AppIcon::ArisBolt => "bytes://assets/aris/bolt.svg",

            AppIcon::ChatBubble => "bytes://assets/chat/chat.svg",
            AppIcon::ChatPhone => "bytes://assets/chat/phone.svg",
            AppIcon::ChatVideo => "bytes://assets/chat/video.svg",
            AppIcon::ChatScreen => "bytes://assets/chat/screen.svg",
            AppIcon::ChatHangup => "bytes://assets/chat/hangup.svg",
            AppIcon::ChatPaperclip => "bytes://assets/chat/paperclip.svg",
            AppIcon::ChatInfo => "bytes://assets/chat/info.svg",
            AppIcon::ChatGroupAdd => "bytes://assets/chat/group_add.svg",
            AppIcon::ChatImage => "bytes://assets/chat/image.svg",
            AppIcon::ChatMic => "bytes://assets/chat/mic.svg",

            AppIcon::FriendsGroup => "bytes://assets/friends/friends.svg",
            AppIcon::FriendsUserPlus => "bytes://assets/friends/user_plus.svg",
            AppIcon::FriendsUserCheck => "bytes://assets/friends/user_check.svg",
            AppIcon::FriendsUserX => "bytes://assets/friends/user_x.svg",

            AppIcon::CommunitiesGlobe => "bytes://assets/communities/communities.svg",
            AppIcon::CommunitiesChannelPlus => "bytes://assets/communities/channel_plus.svg",
            AppIcon::CommunitiesInvite => "bytes://assets/communities/invite.svg",
            AppIcon::CommunitiesLeave => "bytes://assets/communities/leave.svg",

            AppIcon::DocsFile => "bytes://assets/docs/docs.svg",
            AppIcon::DocsUpload => "bytes://assets/docs/upload.svg",
            AppIcon::DocsDownload => "bytes://assets/docs/download.svg",
            AppIcon::DocsEye => "bytes://assets/docs/eye.svg",
            AppIcon::DocsMarkdown => "bytes://assets/docs/markdown.svg",

            AppIcon::CanvasBoard => "bytes://assets/neon_canvas/canvas.svg",
            AppIcon::CanvasPen => "bytes://assets/neon_canvas/pen.svg",
            AppIcon::CanvasEraser => "bytes://assets/neon_canvas/eraser.svg",
            AppIcon::CanvasShapes => "bytes://assets/neon_canvas/shapes.svg",
            AppIcon::CanvasText => "bytes://assets/neon_canvas/text.svg",
            AppIcon::CanvasUndo => "bytes://assets/neon_canvas/undo.svg",
            AppIcon::CanvasRedo => "bytes://assets/neon_canvas/redo.svg",
            AppIcon::CanvasSave => "bytes://assets/neon_canvas/save.svg",
            AppIcon::CanvasExport => "bytes://assets/neon_canvas/export.svg",

            AppIcon::AexTubeLogo => "bytes://assets/aextube/aextube.svg",
            AppIcon::AexTubePlay => "bytes://assets/aextube/play.svg",
            AppIcon::AexTubePause => "bytes://assets/aextube/pause.svg",
            AppIcon::AexTubeThumbsUp => "bytes://assets/aextube/thumbs_up.svg",
            AppIcon::AexTubeThumbsDown => "bytes://assets/aextube/thumbs_down.svg",
            AppIcon::AexTubeShorts => "bytes://assets/aextube/shorts.svg",
            AppIcon::AexTubeBell => "bytes://assets/aextube/bell.svg",

            AppIcon::PlaygroundCode => "bytes://assets/playground/playground.svg",
            AppIcon::PlaygroundRun => "bytes://assets/playground/run.svg",
            AppIcon::PlaygroundFolder => "bytes://assets/playground/folder.svg",
            AppIcon::PlaygroundTerminal => "bytes://assets/playground/terminal.svg",

            AppIcon::AexosDesktop => "bytes://assets/aexos/aexos.svg",
            AppIcon::AexosAppsGrid => "bytes://assets/aexos/apps_grid.svg",
            AppIcon::AexosFolder => "bytes://assets/aexos/folder_os.svg",
            AppIcon::AexosNotes => "bytes://assets/aexos/notes_os.svg",
            AppIcon::AexosBrowser => "bytes://assets/aexos/browser_os.svg",
            AppIcon::AexosSettings => "bytes://assets/aexos/settings_os.svg",
            AppIcon::AexosWallpaper => "bytes://assets/aexos/wallpaper.svg",

            AppIcon::TransmitAntenna => "bytes://assets/transmit/transmit.svg",
            AppIcon::TransmitBroadcast => "bytes://assets/transmit/broadcast.svg",
            AppIcon::TransmitLinkShare => "bytes://assets/transmit/link_share.svg",
            AppIcon::TransmitUsers => "bytes://assets/transmit/users.svg",

            AppIcon::DownloadsTray => "bytes://assets/downloads/downloads.svg",
            AppIcon::DownloadsDesktopOs => "bytes://assets/downloads/desktop_os.svg",
            AppIcon::DownloadsAndroid => "bytes://assets/downloads/android.svg",
            AppIcon::DownloadsWasm => "bytes://assets/downloads/wasm.svg",

            AppIcon::ZLibsBox => "bytes://assets/zlibs/zlibs.svg",
            AppIcon::ZLibsPackage => "bytes://assets/zlibs/package.svg",
            AppIcon::ZLibsKey => "bytes://assets/zlibs/key.svg",
            AppIcon::ZLibsTerminal => "bytes://assets/zlibs/terminal_pkg.svg",

            AppIcon::SupportLifebuoy => "bytes://assets/support/support.svg",
            AppIcon::SupportTicket => "bytes://assets/support/ticket.svg",
            AppIcon::SupportReply => "bytes://assets/support/reply.svg",

            AppIcon::SettingsGear => "bytes://assets/settings/settings.svg",
            AppIcon::SettingsPalette => "bytes://assets/settings/palette.svg",
            AppIcon::SettingsCamera => "bytes://assets/settings/camera.svg",
            AppIcon::SettingsAward => "bytes://assets/settings/award.svg",
            AppIcon::SettingsShieldLock => "bytes://assets/settings/shield_lock.svg",
            AppIcon::SettingsQr => "bytes://assets/settings/qr.svg",

            AppIcon::AdminShield => "bytes://assets/admin/admin.svg",
            AppIcon::AdminBan => "bytes://assets/admin/ban.svg",
            AppIcon::AdminGlobe => "bytes://assets/admin/globe.svg",
            AppIcon::AdminKeyApi => "bytes://assets/admin/key_api.svg",
            AppIcon::AdminSliders => "bytes://assets/admin/sliders.svg",
        }
    }

    pub const fn bytes(self) -> &'static [u8] {
        match self {
            AppIcon::ShellHamburger => include_bytes!("../assets/shell/hamburger.svg"),
            AppIcon::ShellSidebarClose => include_bytes!("../assets/shell/sidebar_close.svg"),
            AppIcon::ShellSidebarOpen => include_bytes!("../assets/shell/sidebar_open.svg"),
            AppIcon::ShellBack => include_bytes!("../assets/shell/back.svg"),
            AppIcon::ShellMoon => include_bytes!("../assets/shell/moon.svg"),
            AppIcon::ShellSun => include_bytes!("../assets/shell/sun.svg"),
            AppIcon::ShellSearch => include_bytes!("../assets/shell/search.svg"),
            AppIcon::ShellUser => include_bytes!("../assets/shell/user.svg"),
            AppIcon::ShellPower => include_bytes!("../assets/shell/power.svg"),
            AppIcon::ShellChevronDown => include_bytes!("../assets/shell/chevron_down.svg"),
            AppIcon::ShellClose => include_bytes!("../assets/shell/close.svg"),
            AppIcon::ShellLock => include_bytes!("../assets/shell/lock.svg"),
            AppIcon::ShellFullscreen => include_bytes!("../assets/shell/fullscreen.svg"),
            AppIcon::ShellFullscreenExit => include_bytes!("../assets/shell/fullscreen_exit.svg"),
            AppIcon::ShellMail => include_bytes!("../assets/shell/mail.svg"),
            AppIcon::ShellRefresh => include_bytes!("../assets/shell/refresh.svg"),
            AppIcon::ShellPlus => include_bytes!("../assets/shell/plus.svg"),
            AppIcon::ShellTrash => include_bytes!("../assets/shell/trash.svg"),
            AppIcon::ShellEdit => include_bytes!("../assets/shell/edit.svg"),
            AppIcon::ShellSend => include_bytes!("../assets/shell/send.svg"),
            AppIcon::ShellCheck => include_bytes!("../assets/shell/check.svg"),

            AppIcon::HubHome => include_bytes!("../assets/hub/home.svg"),
            AppIcon::HubExplore => include_bytes!("../assets/hub/explore.svg"),
            AppIcon::HubCategories => include_bytes!("../assets/hub/categories.svg"),
            AppIcon::HubArrowRight => include_bytes!("../assets/hub/arrow_right.svg"),

            AppIcon::ArisSparkle => include_bytes!("../assets/aris/aris.svg"),
            AppIcon::ArisPin => include_bytes!("../assets/aris/pin.svg"),
            AppIcon::ArisChatNew => include_bytes!("../assets/aris/chat_new.svg"),
            AppIcon::ArisThink => include_bytes!("../assets/aris/think.svg"),
            AppIcon::ArisBolt => include_bytes!("../assets/aris/bolt.svg"),

            AppIcon::ChatBubble => include_bytes!("../assets/chat/chat.svg"),
            AppIcon::ChatPhone => include_bytes!("../assets/chat/phone.svg"),
            AppIcon::ChatVideo => include_bytes!("../assets/chat/video.svg"),
            AppIcon::ChatScreen => include_bytes!("../assets/chat/screen.svg"),
            AppIcon::ChatHangup => include_bytes!("../assets/chat/hangup.svg"),
            AppIcon::ChatPaperclip => include_bytes!("../assets/chat/paperclip.svg"),
            AppIcon::ChatInfo => include_bytes!("../assets/chat/info.svg"),
            AppIcon::ChatGroupAdd => include_bytes!("../assets/chat/group_add.svg"),
            AppIcon::ChatImage => include_bytes!("../assets/chat/image.svg"),
            AppIcon::ChatMic => include_bytes!("../assets/chat/mic.svg"),

            AppIcon::FriendsGroup => include_bytes!("../assets/friends/friends.svg"),
            AppIcon::FriendsUserPlus => include_bytes!("../assets/friends/user_plus.svg"),
            AppIcon::FriendsUserCheck => include_bytes!("../assets/friends/user_check.svg"),
            AppIcon::FriendsUserX => include_bytes!("../assets/friends/user_x.svg"),

            AppIcon::CommunitiesGlobe => include_bytes!("../assets/communities/communities.svg"),
            AppIcon::CommunitiesChannelPlus => {
                include_bytes!("../assets/communities/channel_plus.svg")
            }
            AppIcon::CommunitiesInvite => include_bytes!("../assets/communities/invite.svg"),
            AppIcon::CommunitiesLeave => include_bytes!("../assets/communities/leave.svg"),

            AppIcon::DocsFile => include_bytes!("../assets/docs/docs.svg"),
            AppIcon::DocsUpload => include_bytes!("../assets/docs/upload.svg"),
            AppIcon::DocsDownload => include_bytes!("../assets/docs/download.svg"),
            AppIcon::DocsEye => include_bytes!("../assets/docs/eye.svg"),
            AppIcon::DocsMarkdown => include_bytes!("../assets/docs/markdown.svg"),

            AppIcon::CanvasBoard => include_bytes!("../assets/neon_canvas/canvas.svg"),
            AppIcon::CanvasPen => include_bytes!("../assets/neon_canvas/pen.svg"),
            AppIcon::CanvasEraser => include_bytes!("../assets/neon_canvas/eraser.svg"),
            AppIcon::CanvasShapes => include_bytes!("../assets/neon_canvas/shapes.svg"),
            AppIcon::CanvasText => include_bytes!("../assets/neon_canvas/text.svg"),
            AppIcon::CanvasUndo => include_bytes!("../assets/neon_canvas/undo.svg"),
            AppIcon::CanvasRedo => include_bytes!("../assets/neon_canvas/redo.svg"),
            AppIcon::CanvasSave => include_bytes!("../assets/neon_canvas/save.svg"),
            AppIcon::CanvasExport => include_bytes!("../assets/neon_canvas/export.svg"),

            AppIcon::AexTubeLogo => include_bytes!("../assets/aextube/aextube.svg"),
            AppIcon::AexTubePlay => include_bytes!("../assets/aextube/play.svg"),
            AppIcon::AexTubePause => include_bytes!("../assets/aextube/pause.svg"),
            AppIcon::AexTubeThumbsUp => include_bytes!("../assets/aextube/thumbs_up.svg"),
            AppIcon::AexTubeThumbsDown => include_bytes!("../assets/aextube/thumbs_down.svg"),
            AppIcon::AexTubeShorts => include_bytes!("../assets/aextube/shorts.svg"),
            AppIcon::AexTubeBell => include_bytes!("../assets/aextube/bell.svg"),

            AppIcon::PlaygroundCode => include_bytes!("../assets/playground/playground.svg"),
            AppIcon::PlaygroundRun => include_bytes!("../assets/playground/run.svg"),
            AppIcon::PlaygroundFolder => include_bytes!("../assets/playground/folder.svg"),
            AppIcon::PlaygroundTerminal => include_bytes!("../assets/playground/terminal.svg"),

            AppIcon::AexosDesktop => include_bytes!("../assets/aexos/aexos.svg"),
            AppIcon::AexosAppsGrid => include_bytes!("../assets/aexos/apps_grid.svg"),
            AppIcon::AexosFolder => include_bytes!("../assets/aexos/folder_os.svg"),
            AppIcon::AexosNotes => include_bytes!("../assets/aexos/notes_os.svg"),
            AppIcon::AexosBrowser => include_bytes!("../assets/aexos/browser_os.svg"),
            AppIcon::AexosSettings => include_bytes!("../assets/aexos/settings_os.svg"),
            AppIcon::AexosWallpaper => include_bytes!("../assets/aexos/wallpaper.svg"),

            AppIcon::TransmitAntenna => include_bytes!("../assets/transmit/transmit.svg"),
            AppIcon::TransmitBroadcast => include_bytes!("../assets/transmit/broadcast.svg"),
            AppIcon::TransmitLinkShare => include_bytes!("../assets/transmit/link_share.svg"),
            AppIcon::TransmitUsers => include_bytes!("../assets/transmit/users.svg"),

            AppIcon::DownloadsTray => include_bytes!("../assets/downloads/downloads.svg"),
            AppIcon::DownloadsDesktopOs => include_bytes!("../assets/downloads/desktop_os.svg"),
            AppIcon::DownloadsAndroid => include_bytes!("../assets/downloads/android.svg"),
            AppIcon::DownloadsWasm => include_bytes!("../assets/downloads/wasm.svg"),

            AppIcon::ZLibsBox => include_bytes!("../assets/zlibs/zlibs.svg"),
            AppIcon::ZLibsPackage => include_bytes!("../assets/zlibs/package.svg"),
            AppIcon::ZLibsKey => include_bytes!("../assets/zlibs/key.svg"),
            AppIcon::ZLibsTerminal => include_bytes!("../assets/zlibs/terminal_pkg.svg"),

            AppIcon::SupportLifebuoy => include_bytes!("../assets/support/support.svg"),
            AppIcon::SupportTicket => include_bytes!("../assets/support/ticket.svg"),
            AppIcon::SupportReply => include_bytes!("../assets/support/reply.svg"),

            AppIcon::SettingsGear => include_bytes!("../assets/settings/settings.svg"),
            AppIcon::SettingsPalette => include_bytes!("../assets/settings/palette.svg"),
            AppIcon::SettingsCamera => include_bytes!("../assets/settings/camera.svg"),
            AppIcon::SettingsAward => include_bytes!("../assets/settings/award.svg"),
            AppIcon::SettingsShieldLock => include_bytes!("../assets/settings/shield_lock.svg"),
            AppIcon::SettingsQr => include_bytes!("../assets/settings/qr.svg"),

            AppIcon::AdminShield => include_bytes!("../assets/admin/admin.svg"),
            AppIcon::AdminBan => include_bytes!("../assets/admin/ban.svg"),
            AppIcon::AdminGlobe => include_bytes!("../assets/admin/globe.svg"),
            AppIcon::AdminKeyApi => include_bytes!("../assets/admin/key_api.svg"),
            AppIcon::AdminSliders => include_bytes!("../assets/admin/sliders.svg"),
        }
    }
}

pub fn app_icon_for_slug(slug: &str) -> AppIcon {
    let s = slug.to_ascii_lowercase();
    if s.contains("aris") || s.contains("ia") || s.contains("ai") {
        AppIcon::ArisSparkle
    } else if s.contains("chat") || s.contains("mensaj") {
        AppIcon::ChatBubble
    } else if s.contains("amig") || s.contains("friend") {
        AppIcon::FriendsGroup
    } else if s.contains("comun") || s.contains("comm") {
        AppIcon::CommunitiesGlobe
    } else if s.contains("doc") {
        AppIcon::DocsFile
    } else if s.contains("neon") || s.contains("pizarra") || s.contains("canvas") {
        AppIcon::CanvasBoard
    } else if s.contains("tube") || s.contains("video") {
        AppIcon::AexTubeLogo
    } else if s.contains("play") || s.contains("lab") {
        AppIcon::PlaygroundCode
    } else if s.contains("aexos") || s.contains("os") || s.contains("term") {
        AppIcon::AexosDesktop
    } else if s.contains("trans") || s.contains("stream") || s.contains("webrtc") {
        AppIcon::TransmitAntenna
    } else if s.contains("descarg") || s.contains("down") {
        AppIcon::DownloadsTray
    } else if s.contains("zlib") || s.contains("zen") || s.contains("pkg") {
        AppIcon::ZLibsBox
    } else if s.contains("soport") || s.contains("asist") || s.contains("help") {
        AppIcon::SupportLifebuoy
    } else if s.contains("correo") || s.contains("mail") {
        AppIcon::ShellMail
    } else if s.contains("perfil") {
        AppIcon::ShellUser
    } else if s.contains("tema") || s.contains("sett") || s.contains("ajust") {
        AppIcon::SettingsGear
    } else if s.contains("admin") {
        AppIcon::AdminShield
    } else {
        AppIcon::HubHome
    }
}

#[allow(dead_code)]
pub fn svg_image<'a>(icon: AppIcon, size: f32, tint: Color32) -> egui::Image<'a> {
    egui::Image::from_bytes(icon.uri(), Bytes::Static(icon.bytes()))
        .fit_to_exact_size(Vec2::splat(size))
        .tint(tint)
}

#[allow(dead_code)]
pub fn paint_svg(ui: &egui::Ui, rect: Rect, icon: AppIcon, tint: Color32) {
    egui::Image::from_bytes(icon.uri(), Bytes::Static(icon.bytes()))
        .fit_to_exact_size(rect.size())
        .tint(tint)
        .paint_at(ui, rect);
}

pub fn brand_logo_image<'a>(size: f32, rounding: f32) -> egui::Image<'a> {
    egui::Image::from_bytes("bytes://assets/shell/logo.png", Bytes::Static(BRAND_LOGO_PNG))
        .fit_to_exact_size(Vec2::splat(size))
        .rounding(Rounding::same(rounding))
}

#[allow(dead_code)]
pub fn svg_square_button(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: AppIcon,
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
    painter.rect_filled(rect, Rounding::same(6.0_f32), fill);
    painter.rect_stroke(rect, Rounding::same(6.0_f32), Stroke::new(1.0_f32, border));
    paint_svg(ui, rect.shrink(7.0), icon, fg);
    if tooltip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tooltip)
    }
}

#[allow(dead_code)]
pub fn svg_button(ui: &mut egui::Ui, p: &Palette, icon: AppIcon, label: &str) -> egui::Response {
    let icon_sz = 14.0_f32;
    let pad_x = 12.0_f32;
    let gap = if label.is_empty() { 0.0_f32 } else { 6.0_f32 };
    let font = egui::FontId::proportional(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, p.text_primary);
    let w = (pad_x * 2.0 + icon_sz + gap + galley.size().x).max(32.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 32.0), egui::Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        Rounding::same(8.0_f32),
        if hovered { p.bg_elevated } else { p.bg_base },
    );
    painter.rect_stroke(
        rect,
        Rounding::same(8.0_f32),
        Stroke::new(
            1.0_f32,
            if hovered {
                p.accent_primary
            } else {
                p.border_strong
            },
        ),
    );
    let ico_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + pad_x, rect.center().y - icon_sz * 0.5),
        Vec2::splat(icon_sz),
    );
    paint_svg(
        ui,
        ico_rect,
        icon,
        if hovered {
            p.accent_primary
        } else {
            p.text_primary
        },
    );
    if !label.is_empty() {
        painter.galley(
            Pos2::new(
                rect.min.x + pad_x + icon_sz + gap,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            p.text_primary,
        );
    }
    resp
}

#[allow(dead_code)]
pub fn svg_primary_button(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: AppIcon,
    label: &str,
) -> egui::Response {
    let fg = contrast_fg(p.accent_primary);
    let icon_sz = 14.0_f32;
    let pad_x = 14.0_f32;
    let gap = if label.is_empty() { 0.0_f32 } else { 6.0_f32 };
    let font = egui::FontId::proportional(13.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, fg);
    let w = (pad_x * 2.0 + icon_sz + gap + galley.size().x).max(34.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 34.0), egui::Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let fill = if hovered {
        p.accent_primary_hover
    } else {
        p.accent_primary
    };
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(8.0_f32), fill);
    let ico_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + pad_x, rect.center().y - icon_sz * 0.5),
        Vec2::splat(icon_sz),
    );
    paint_svg(ui, ico_rect, icon, fg);
    if !label.is_empty() {
        painter.galley(
            Pos2::new(
                rect.min.x + pad_x + icon_sz + gap,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            fg,
        );
    }
    resp
}

#[allow(dead_code)]
pub fn svg_danger_button(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: AppIcon,
    label: &str,
) -> egui::Response {
    let icon_sz = 14.0_f32;
    let pad_x = 12.0_f32;
    let gap = if label.is_empty() { 0.0_f32 } else { 6.0_f32 };
    let font = egui::FontId::proportional(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, p.danger);
    let w = (pad_x * 2.0 + icon_sz + gap + galley.size().x).max(32.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 32.0), egui::Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        Rounding::same(8.0_f32),
        p.danger.gamma_multiply(if hovered { 0.16 } else { 0.08 }),
    );
    painter.rect_stroke(
        rect,
        Rounding::same(8.0_f32),
        Stroke::new(1.0_f32, p.danger.gamma_multiply(if hovered { 0.7 } else { 0.35 })),
    );
    let ico_rect = Rect::from_min_size(
        Pos2::new(rect.min.x + pad_x, rect.center().y - icon_sz * 0.5),
        Vec2::splat(icon_sz),
    );
    paint_svg(ui, ico_rect, icon, p.danger);
    if !label.is_empty() {
        painter.galley(
            Pos2::new(
                rect.min.x + pad_x + icon_sz + gap,
                rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            p.danger,
        );
    }
    resp
}

// ==================== Caché de imágenes remotas HTTP/HTTPS ====================

enum RemoteEntry {
    Loading,
    Ready {
        bytes: Arc<[u8]>,
        ext: &'static str,
        version: u64,
    },
    Failed {
        at_gen: u64,
    },
}

#[derive(Default)]
struct RemoteCacheState {
    entries: HashMap<String, RemoteEntry>,
    generation: u64,
}

static REMOTE_CACHE: OnceLock<Arc<Mutex<RemoteCacheState>>> = OnceLock::new();
static HTTP_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

fn cache_handle() -> Arc<Mutex<RemoteCacheState>> {
    REMOTE_CACHE
        .get_or_init(|| Arc::new(Mutex::new(RemoteCacheState::default())))
        .clone()
}

fn shared_http_client() -> &'static reqwest::Client {
    HTTP_CLIENT.get_or_init(|| {
        #[cfg(not(target_arch = "wasm32"))]
        {
            reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .build()
                .unwrap_or_else(|_| reqwest::Client::new())
        }
        #[cfg(target_arch = "wasm32")]
        {
            reqwest::Client::new()
        }
    })
}

pub fn resolve_server_url(server_url: &str, raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Some(trimmed.to_string())
    } else if trimmed.starts_with('/') {
        Some(format!("{}{}", server_url.trim_end_matches('/'), trimmed))
    } else {
        Some(format!("{}/{}", server_url.trim_end_matches('/'), trimmed))
    }
}

fn fnv1a_64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in s.as_bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn detect_image_ext(content_type: Option<&str>, url: &str, bytes: &[u8]) -> &'static str {
    // Prioridad 1: magic bytes reales (evita que Content-Type erróneos rompan el decodificador)
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "png";
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "jpg";
    }
    if bytes.starts_with(b"GIF8") {
        return "gif";
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return "webp";
    }
    if bytes.starts_with(b"BM") {
        return "bmp";
    }
    let head = std::str::from_utf8(&bytes[..bytes.len().min(512)]).unwrap_or("");
    if head.contains("<svg") {
        return "svg";
    }
    // Prioridad 2: Content-Type HTTP
    if let Some(ct) = content_type {
        let ct_l = ct.to_ascii_lowercase();
        if ct_l.contains("svg") {
            return "svg";
        }
        if ct_l.contains("png") {
            return "png";
        }
        if ct_l.contains("jpeg") || ct_l.contains("jpg") {
            return "jpg";
        }
        if ct_l.contains("webp") {
            return "webp";
        }
        if ct_l.contains("gif") {
            return "gif";
        }
        if ct_l.contains("bmp") {
            return "bmp";
        }
    }
    // Prioridad 3: extensión de URL
    let lower_u = url.split('?').next().unwrap_or(url).to_ascii_lowercase();
    if lower_u.ends_with(".svg") {
        "svg"
    } else if lower_u.ends_with(".jpg") || lower_u.ends_with(".jpeg") {
        "jpg"
    } else if lower_u.ends_with(".webp") {
        "webp"
    } else if lower_u.ends_with(".gif") {
        "gif"
    } else if lower_u.ends_with(".bmp") {
        "bmp"
    } else {
        "png"
    }
}

pub fn is_image_filename_or_mime(filename: &str, mime: &str) -> bool {
    let m = mime.trim().to_ascii_lowercase();
    if m.starts_with("image/") {
        return true;
    }
    let f = filename.split('?').next().unwrap_or(filename).trim().to_ascii_lowercase();
    matches!(
        f.rsplit('.').next(),
        Some("png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "svg")
    )
}

pub enum RemoteImageStatus {
    Ready { uri: String, bytes: Arc<[u8]> },
    Loading,
    Failed,
    Empty,
}

#[allow(dead_code)]
pub fn invalidate_remote_image(ctx: &egui::Context, server_url: &str, raw_url: &str) {
    let Some(full_url) = resolve_server_url(server_url, raw_url) else {
        return;
    };
    let cache = cache_handle();
    if let Ok(mut guard) = cache.lock() {
        if let Some(RemoteEntry::Ready { ext, version, .. }) = guard.entries.remove(&full_url) {
            let old_uri = format!("bytes://aethra_{:016x}_v{}.{}", fnv1a_64(&full_url), version, ext);
            ctx.forget_image(&old_uri);
        }
        guard.generation += 1;
    }
    ctx.request_repaint();
}

pub fn retry_remote_image(ctx: &egui::Context, server_url: &str, raw_url: &str) {
    invalidate_remote_image(ctx, server_url, raw_url);
}

pub fn ensure_remote_image(
    ctx: &egui::Context,
    rt: &AsyncRt,
    server_url: &str,
    token: Option<&str>,
    raw_url: &str,
) -> RemoteImageStatus {
    let Some(full_url) = resolve_server_url(server_url, raw_url) else {
        return RemoteImageStatus::Empty;
    };

    let cache = cache_handle();
    {
        let mut guard = match cache.lock() {
            Ok(g) => g,
            Err(_) => return RemoteImageStatus::Failed,
        };
        let cur_gen = guard.generation;
        let retry_stale_fail = matches!(
            guard.entries.get(&full_url),
            Some(RemoteEntry::Failed { at_gen }) if cur_gen.saturating_sub(*at_gen) > 24
        );
        if retry_stale_fail {
            guard.entries.remove(&full_url);
        } else if let Some(entry) = guard.entries.get(&full_url) {
            return match entry {
                RemoteEntry::Ready { bytes, ext, version } => RemoteImageStatus::Ready {
                    uri: format!("bytes://aethra_{:016x}_v{}.{}", fnv1a_64(&full_url), version, ext),
                    bytes: Arc::clone(bytes),
                },
                RemoteEntry::Loading => RemoteImageStatus::Loading,
                RemoteEntry::Failed { .. } => RemoteImageStatus::Failed,
            };
        }

        if guard.entries.len() > 240 {
            let drop_keys: Vec<String> = guard
                .entries
                .iter()
                .filter_map(|(k, v)| match v {
                    RemoteEntry::Failed { .. } => Some(k.clone()),
                    RemoteEntry::Ready { version, .. } if cur_gen.saturating_sub(*version) > 96 => {
                        Some(k.clone())
                    }
                    _ => None,
                })
                .take(120)
                .collect();
            for k in drop_keys {
                if let Some(RemoteEntry::Ready { ext, version, .. }) = guard.entries.remove(&k) {
                    let old_uri = format!("bytes://aethra_{:016x}_v{}.{}", fnv1a_64(&k), version, ext);
                    ctx.forget_image(&old_uri);
                }
            }
            if guard.entries.len() > 260 {
                let extra: Vec<String> = guard.entries.keys().take(64).cloned().collect();
                for k in extra {
                    guard.entries.remove(&k);
                }
            }
        }
        guard.entries.insert(full_url.clone(), RemoteEntry::Loading);
    }

    let base_trimmed = server_url.trim_end_matches('/').to_string();
    let attach_auth = if full_url.starts_with(&base_trimmed) {
        token.map(|t| t.to_string()).filter(|t| !t.is_empty())
    } else {
        None
    };
    let fetch_url = full_url.clone();
    let cache_clone = Arc::clone(&cache);
    let ctx_clone = ctx.clone();

    rt.spawn(async move {
        let client = shared_http_client();
        let mut req = client.get(&fetch_url);
        if let Some(tok) = attach_auth {
            req = req.bearer_auth(tok);
        }
        let outcome = match req.send().await {
            Ok(resp) if resp.status().is_success() => {
                let ct = resp
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .map(|s| s.to_string());
                match resp.bytes().await {
                    Ok(raw_bytes) if !raw_bytes.is_empty() && raw_bytes.len() <= 16 * 1024 * 1024 => {
                        let vec_bytes = raw_bytes.to_vec();
                        let ext = detect_image_ext(ct.as_deref(), &fetch_url, &vec_bytes);
                        Some((Arc::from(vec_bytes), ext))
                    }
                    _ => None,
                }
            }
            _ => None,
        };

        if let Ok(mut guard) = cache_clone.lock() {
            guard.generation += 1;
            let version = guard.generation;
            match outcome {
                Some((bytes, ext)) => {
                    guard.entries.insert(
                        fetch_url,
                        RemoteEntry::Ready {
                            bytes,
                            ext,
                            version,
                        },
                    );
                }
                None => {
                    guard.entries.insert(fetch_url, RemoteEntry::Failed { at_gen: version });
                }
            }
        }
        ctx_clone.request_repaint();
    });

    RemoteImageStatus::Loading
}

/// Pinta el avatar real del usuario (si `avatar_url` resuelve a una imagen) dentro de un círculo
/// limpio o cae al círculo con iniciales / silueta.
#[allow(clippy::too_many_arguments)]
pub fn paint_avatar_in_rect(
    ui: &egui::Ui,
    rt: &AsyncRt,
    server_url: &str,
    token: Option<&str>,
    avatar_url: &str,
    name: &str,
    accent: Color32,
    rect: Rect,
    p: &Palette,
) {
    let painter = ui.painter();
    let center = rect.center();
    let size = rect.width().min(rect.height());
    let r = size * 0.5;

    let status = ensure_remote_image(ui.ctx(), rt, server_url, token, avatar_url);
    if let RemoteImageStatus::Ready { uri, bytes } = status {
        let sq = Rect::from_center_size(center, Vec2::splat(size));
        egui::Image::from_bytes(uri, Bytes::Shared(bytes))
            .fit_to_exact_size(Vec2::splat(size))
            .rounding(Rounding::same(r))
            .paint_at(ui, sq);
        painter.circle_stroke(
            center,
            (r - 0.6).max(1.0),
            Stroke::new(1.2_f32, accent.gamma_multiply(0.85)),
        );
        return;
    }

    painter.circle_filled(center, r, accent.gamma_multiply(0.18));
    painter.circle_stroke(
        center,
        (r - 0.75).max(1.0),
        Stroke::new(1.4_f32, accent.gamma_multiply(0.85)),
    );

    let mut initials = String::new();
    for part in name.split_whitespace().take(2) {
        if let Some(ch) = part.chars().next() {
            initials.push(ch.to_ascii_uppercase());
        }
    }
    if initials.is_empty() {
        let ico_r = Rect::from_center_size(center, Vec2::splat(size * 0.55));
        paint_svg(ui, ico_r, AppIcon::ShellUser, if p.is_dark { p.text_primary } else { accent });
    } else {
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            &initials,
            egui::FontId::proportional((size * 0.38).max(9.0)),
            if p.is_dark { p.text_primary } else { accent },
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn avatar_widget(
    ui: &mut egui::Ui,
    rt: &AsyncRt,
    server_url: &str,
    token: Option<&str>,
    avatar_url: &str,
    name: &str,
    accent: Color32,
    size: f32,
    p: &Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    paint_avatar_in_rect(ui, rt, server_url, token, avatar_url, name, accent, rect, p);
    resp
}

pub fn local_image_preview(
    ui: &mut egui::Ui,
    filename: &str,
    bytes: &[u8],
    max_size: Vec2,
    rounding: f32,
) -> Option<egui::Response> {
    if bytes.is_empty() {
        return None;
    }
    let ext = detect_image_ext(None, filename, bytes);
    let uri = format!(
        "bytes://aethra_local_{:016x}_{}.{}",
        fnv1a_64(filename) ^ (bytes.len() as u64),
        bytes.first().copied().unwrap_or(0),
        ext
    );
    let shared: Arc<[u8]> = Arc::from(bytes.to_vec());
    let img = egui::Image::from_bytes(uri, Bytes::Shared(shared))
        .max_size(max_size)
        .maintain_aspect_ratio(true)
        .rounding(Rounding::same(rounding));
    let resp = ui.add(img).interact(egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    Some(resp)
}

#[allow(clippy::too_many_arguments)]
pub fn remote_image_preview(
    ui: &mut egui::Ui,
    rt: &AsyncRt,
    server_url: &str,
    token: Option<&str>,
    raw_url: &str,
    max_size: Vec2,
    rounding: f32,
    p: &Palette,
) -> Option<egui::Response> {
    match ensure_remote_image(ui.ctx(), rt, server_url, token, raw_url) {
        RemoteImageStatus::Ready { uri, bytes } => {
            let img = egui::Image::from_bytes(uri, Bytes::Shared(bytes))
                .max_size(max_size)
                .maintain_aspect_ratio(true)
                .rounding(Rounding::same(rounding));
            let resp = ui.add(img).interact(egui::Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            Some(resp)
        }
        RemoteImageStatus::Loading => {
            let ph_w = max_size.x.clamp(90.0, 220.0);
            let ph_h = (max_size.y * 0.55).clamp(48.0, 120.0);
            egui::Frame::none()
                .fill(p.bg_elevated.gamma_multiply(0.75))
                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                .rounding(Rounding::same(rounding))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.set_min_size(Vec2::new(ph_w, ph_h));
                    ui.centered_and_justified(|ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(egui::RichText::new("Cargando imagen…").small().color(p.text_muted));
                        });
                    });
                });
            None
        }
        RemoteImageStatus::Failed => {
            let resp = egui::Frame::none()
                .fill(p.bg_elevated.gamma_multiply(0.6))
                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                .rounding(Rounding::same(rounding))
                .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(svg_image(AppIcon::ChatImage, 16.0, p.text_muted));
                        ui.label(
                            egui::RichText::new("Vista previa no disponible · Reintentar")
                                .small()
                                .color(p.text_secondary),
                        );
                    });
                })
                .response
                .interact(egui::Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                retry_remote_image(ui.ctx(), server_url, raw_url);
            }
            None
        }
        RemoteImageStatus::Empty => None,
    }
}
