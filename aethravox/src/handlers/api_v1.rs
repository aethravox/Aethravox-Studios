use std::collections::HashMap;

use aethravox_core::{
    base64_decode, AddGroupMemberRequest, AdminAuditDto, AdminBanRequest, AdminIpBansPayload,
    AdminOverviewDto, AdminRoleDto, AdminRoleRequest, AdminRolesPayload, AdminTitleDto,
    AdminAddApiKeyRequest, AdminApiKeyDto, AdminApiProviderDto, AdminApisConfigDto,
    AdminApisPayload, AdminCreateDownloadRequest, AdminCreateUserRequest, AdminCreateWebRequest,
    AdminDownloadRowDto, AdminKeyCapRequest, AdminReorderProviderRequest, AdminRotationLogDto,
    AdminSaveProviderRequest, AdminTestApiKeyResult, AdminTitlesPayload, AdminToggleRequest, AdminUnlockRequest, AdminUnlockResponse,
    AdminUpdateDocRequest, AdminUploadDocRequest, AdminUserDto, AdminWebDto, AdminWebHtmlRequest,
    AdminWebPermDto, AdminWebTagRequest, AexosLinkRequest,
    AexosProfileDto, AexosSavePrefsRequest, AexosSwitchRequest, ApiError, ArisChatDto,
    ArisCreateChatRequest, ArisCreditsDto, ArisMessageDto, ArisSendRequest, ArisSendResponse,
    AssignMemberRankRequest, AssignUserRoleIdRequest, AuthSuccess, BulkDeleteMessagesRequest,
    BulkDeleteMessagesResponse, CategoryRowDto, ChangePasswordRequest, ChatConversationDto,
    ChatGroupManageDto, ChatGroupMemberDto, ChatGroupRankDto, ChatMessageDto, ChatMessageInfoDto,
    CommunityDetailDto, CommunityDto, CommunityGroupDto, CreateCommunityGroupRequest,
    CreateCommunityRequest, CreateGroupRankRequest, CreateGroupRequest, CreateIpBanRequest,
    CreateTicketRequest, DeleteRoleRequest, DocumentDto, DownloadAppDto, DownloadFileDto,
    DownloadPlatformDto, EditMessageRequest, EmailIdBody, EmailRequestBody, EmailVerifyBody,
    EmailsPayload, FriendDto, FriendRequestBody, FriendsPayload, HubPayload, HubStatsDto,
    InviteCommunityRequest, IpBanDto, LinkCodeDto, LinkConsumeRequest, LinkedDeviceDto,
    LoginRequest, PendingFriendDto, PermissionDefDto, PlaygroundGenRequest, PlaygroundGenResult,
    ProfilePayload, PublicProfileDto, PublicTitleDto, RecoverRequest, RecoverResponse,
    RegisterRequest, ReplyTicketRequest, ResetPasswordRequest, SaveRoleRequest, SaveTitleRequest,
    SendMessageRequest, SessionDto, SetRolePermsRequest, SetRoleWebPermsRequest, StartDmRequest,
    StartDmResponse, SuspendUserRequest, SystemConfigDto, ThemeKind, ThemeSelectRequest,
    TicketActionRequest, TicketDetailDto, TicketDto, TicketMessageDto, TitleAssignRequest, TransmitRoomSummaryDto,
    TitleDto, TitleHolderDto, TransferGroupOwnershipRequest, UpdateGroupInfoRequest,
    UpdateProfileRequest, UpdateTitlesRequest, UploadAvatarRequest, UploadChatMediaRequest,
    UploadGroupImageRequest, UploadVideoRequest, UserEmailDto, UserIpHistoryDto, UserSearchDto, UserSummary,
    VideoDto, VideoReactRequest, WebAppDto, ZLibCreateTokenRequest, ZLibCreateTokenResponse, ZLibPackageDetailDto, ZLibPackageDto, ZLibPublishRequest,
};
use axum::{
    extract::{ws::WebSocketUpgrade, Path, Query, Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use futures::StreamExt;
use serde::Deserialize;

use crate::{
    auth_mw::get_client_ip,
    db::verify_password,
    handlers::aris::{
        compute_aris_credit_cost,
        core::{
            build_core_system_prompt, generate_single_completion, process_aris_core_actions,
            run_playground_generation, PlaygroundGenPayload,
        },
        external::chat_with_failover,
        ollama::{chat_stream_ollama_opts, OllamaMessage, OllamaStreamItem},
    },
    models::{
        sanitize_text, validate_email, validate_password, validate_username, ActionOnUser,
        is_role, Message, User, Web, PERMISSIONS,
    },
    AppState,
};

const HIDDEN_SLUGS: &[&str] = &["hub", "login", "dashboard", "correo"];

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        // Auth & Hub
        .route("/api/v1/auth/login", post(login))
        .route("/api/v1/auth/register", post(register))
        .route("/api/v1/auth/logout", post(logout))
        .route("/api/v1/auth/recover", post(auth_recover))
        .route("/api/v1/auth/reset", post(auth_reset))
        .route("/api/v1/link/code", get(link_code))
        .route("/api/v1/link/consume", post(link_consume))
        .route("/api/v1/me", get(me))
        .route("/api/v1/hub", get(hub))
        .route("/api/v1/theme", post(select_theme))
        // Chat & Llamadas
        .route("/api/v1/chat/ws", get(chat_ws))
        .route("/rtc/call", get(rtc_call_page))
        // Transmitir Pantalla (WebRTC signaling + rooms)
        .route("/api/v1/transmit/ws", get(transmit_ws))
        .route("/api/v1/transmit/ice", get(transmit_ice))
        .route("/api/v1/transmit/rooms", get(transmit_rooms_list))
        .route("/rtc/transmit", get(rtc_transmit_page))
        .route("/api/v1/chat/conversations", get(chat_conversations))
        .route(
            "/api/v1/chat/conversations/:id/messages",
            get(chat_messages).post(chat_send),
        )
        .route("/api/v1/chat/conversations/:id/read", post(chat_mark_read))
        .route(
            "/api/v1/chat/conversations/:id/upload",
            post(chat_upload_media),
        )
        .route(
            "/api/v1/chat/conversations/:id/group_image",
            post(chat_group_upload_image),
        )
        .route("/api/v1/chat/messages/:id/edit", post(chat_edit_message))
        .route("/api/v1/chat/messages/:id/delete", post(chat_delete_message))
        .route(
            "/api/v1/chat/messages/bulk_delete",
            post(chat_bulk_delete_messages),
        )
        .route("/api/v1/chat/messages/:id/info", get(chat_message_info))
        .route("/api/v1/chat/dm", post(chat_start_dm))
        .route("/api/v1/chat/group", post(chat_create_group))
        .route(
            "/api/v1/chat/conversations/:id/manage",
            get(chat_group_manage),
        )
        .route(
            "/api/v1/chat/conversations/:id/info",
            post(chat_group_update_info),
        )
        .route(
            "/api/v1/chat/conversations/:id/leave",
            post(chat_group_leave),
        )
        .route(
            "/api/v1/chat/conversations/:id/members/add",
            post(chat_group_add_member),
        )
        .route(
            "/api/v1/chat/conversations/:id/members/:user_id/remove",
            post(chat_group_remove_member),
        )
        .route(
            "/api/v1/chat/conversations/:id/ranks/assign",
            post(chat_group_assign_rank),
        )
        .route(
            "/api/v1/chat/conversations/:id/ranks/create",
            post(chat_group_create_rank),
        )
        .route(
            "/api/v1/chat/conversations/:id/ranks/:rank_id",
            delete(chat_group_delete_rank),
        )
        .route(
            "/api/v1/chat/conversations/:id/transfer",
            post(chat_group_transfer_ownership),
        )
        // Aris IA
        .route("/api/v1/aris/credits", get(aris_credits))
        .route(
            "/api/v1/aris/chats",
            get(aris_list_chats).post(aris_create_chat),
        )
        .route("/api/v1/aris/chats/:id", delete(aris_delete_chat))
        .route("/api/v1/aris/chats/:id/pin", post(aris_pin_chat))
        .route("/api/v1/aris/chats/:id/messages", get(aris_get_messages))
        .route("/api/v1/aris/chats/:id/send", post(aris_send_message))
        .route(
            "/api/v1/aris/playground/generate",
            post(aris_playground_generate),
        )
        // Amigos
        .route("/api/v1/friends", get(friends_list))
        .route("/api/v1/friends/search", get(friends_search))
        .route("/api/v1/friends/request", post(friends_send_request))
        .route("/api/v1/friends/accept/:id", post(friends_accept))
        .route("/api/v1/friends/reject/:id", post(friends_reject))
        .route("/api/v1/friends/remove/:id", post(friends_remove))
        // Comunidades
        .route("/api/v1/communities", get(communities_list))
        .route("/api/v1/communities/create", post(communities_create))
        .route("/api/v1/communities/:id", get(communities_detail))
        .route("/api/v1/communities/:id/join", post(communities_join))
        .route("/api/v1/communities/:id/leave", post(communities_leave))
        .route(
            "/api/v1/communities/:id/group",
            post(communities_create_group),
        )
        .route(
            "/api/v1/communities/:id/inviteable",
            get(communities_inviteable),
        )
        .route("/api/v1/communities/:id/invite", post(communities_invite))
        // Documentos & Descargas
        .route("/api/v1/docs", get(docs_list))
        .route("/api/v1/docs/:id", delete(docs_delete))
        .route("/api/v1/downloads", get(downloads_list))
        // Asistencia / Tickets
        .route(
            "/api/v1/support/tickets",
            get(support_list_tickets).post(support_create_ticket),
        )
        .route("/api/v1/support/tickets/:id", get(support_ticket_detail))
        .route(
            "/api/v1/support/tickets/:id/reply",
            post(support_reply_ticket),
        )
        .route(
            "/api/v1/support/tickets/:id/action",
            post(support_ticket_action),
        )
        // Perfil, Títulos, Avatar y Sesiones
        .route("/api/v1/profile", get(profile_get))
        .route("/api/v1/profile/update", post(profile_update))
        .route("/api/v1/profile/avatar", post(profile_avatar))
        .route("/api/v1/profile/titles", post(profile_titles))
        .route("/api/v1/profile/password", post(profile_password))
        .route("/api/v1/profile/logout_all", post(profile_logout_all))
        .route(
            "/api/v1/profile/sessions/:token/revoke",
            post(profile_revoke_session),
        )
        .route(
            "/api/v1/profile/devices/:token/revoke",
            post(profile_revoke_device),
        )
        .route("/api/v1/users/:username/profile", get(user_public_profile))
        // Correo interno (AethraMail)
        .route("/api/v1/emails", get(emails_list))
        .route("/api/v1/emails/request", post(emails_request))
        .route("/api/v1/emails/verify", post(emails_verify))
        .route("/api/v1/emails/primary", post(emails_set_primary))
        .route("/api/v1/emails/remove", post(emails_remove))
        // aexTube
        .route("/api/v1/aextube/videos", get(aextube_list))
        .route("/api/v1/aextube/upload", post(aextube_upload))
        .route(
            "/api/v1/aextube/videos/:id/react",
            post(aextube_react),
        )
        .route("/api/v1/aextube/videos/:id/view", post(aextube_view))
        .route("/api/v1/aextube/videos/:id", delete(aextube_delete))
        .route("/api/v1/aextube/videos/:id/thumb", get(aextube_thumb))
        .route(
            "/api/v1/aextube/channels/:author/subscribe",
            post(aextube_subscribe),
        )
        // aexOS
        .route("/api/v1/aexos/profiles", get(aexos_profiles))
        .route("/api/v1/aexos/link", post(aexos_link))
        .route("/api/v1/aexos/switch", post(aexos_switch))
        .route("/api/v1/aexos/prefs", post(aexos_save_prefs))
        .route("/api/v1/aexos/profiles/:id", delete(aexos_delete_profile))
        // Admin Unlock / Lock
        .route("/api/v1/admin/unlock", post(admin_unlock))
        .route("/api/v1/admin/lock", post(admin_lock))
        .merge(
            Router::new()
        // Admin
        .route("/api/v1/admin/overview", get(admin_overview))
        .route("/api/v1/admin/users/:id/role", post(admin_set_role))
        .route("/api/v1/admin/users/:id/role_id", post(admin_assign_role_id))
        .route("/api/v1/admin/users/:id/ban", post(admin_ban_user))
        .route("/api/v1/admin/users/:id/suspend", post(admin_suspend_user))
        .route("/api/v1/admin/users/:id/unban", post(admin_unban_user))
        .route("/api/v1/admin/users/:id/delete", post(admin_delete_user))
        .route(
            "/api/v1/admin/users/:id/force_logout",
            post(admin_force_logout),
        )
        .route("/api/v1/admin/webs/:id/toggle", post(admin_toggle_web))
        .route("/api/v1/admin/ip_bans", get(admin_ip_bans_list))
        .route("/api/v1/admin/ip_bans/create", post(admin_ip_bans_create))
        .route(
            "/api/v1/admin/ip_bans/:id/revoke",
            post(admin_ip_bans_revoke),
        )
        .route(
            "/api/v1/admin/config",
            get(admin_config_get).post(admin_config_set),
        )
        .route("/api/v1/admin/roles", get(admin_roles_list))
        .route("/api/v1/admin/roles/create", post(admin_roles_create))
        .route("/api/v1/admin/roles/:id/update", post(admin_roles_update))
        .route("/api/v1/admin/roles/:id/delete", post(admin_roles_delete))
        .route("/api/v1/admin/roles/:id/perms", post(admin_roles_set_perms))
        .route(
            "/api/v1/admin/roles/:id/web_perms",
            post(admin_roles_set_web_perms),
        )
        .route("/api/v1/admin/titles", get(admin_titles_list))
        .route("/api/v1/admin/titles/create", post(admin_titles_create))
        .route("/api/v1/admin/titles/:id/update", post(admin_titles_update))
        .route("/api/v1/admin/titles/:id/delete", post(admin_titles_delete))
        .route("/api/v1/admin/titles/:id/assign", post(admin_titles_assign))
        .route("/api/v1/admin/titles/:id/revoke", post(admin_titles_revoke))
        // Admin Users extra & Webs CRUD
        .route("/api/v1/admin/users/create", post(admin_create_user))
        .route("/api/v1/admin/users/:id/ips", get(admin_user_ips))
        .route("/api/v1/admin/webs/create", post(admin_create_web))
        .route("/api/v1/admin/webs/:id/html", post(admin_update_web_html))
        .route("/api/v1/admin/webs/:id/tag", post(admin_set_web_tag))
        .route("/api/v1/admin/webs/:id", delete(admin_delete_web))
        // Admin APIs Aris & Rotación
        .route("/api/v1/admin/apis", get(admin_apis_get))
        .route("/api/v1/admin/apis/keys", post(admin_apis_add_key))
        .route(
            "/api/v1/admin/apis/keys/reset-cooldowns",
            post(admin_apis_reset_cooldowns),
        )
        .route(
            "/api/v1/admin/apis/keys/:id/toggle",
            post(admin_apis_toggle_key),
        )
        .route("/api/v1/admin/apis/keys/:id/cap", post(admin_apis_update_key_cap))
        .route("/api/v1/admin/apis/keys/:id/test", post(admin_apis_test_key))
        .route("/api/v1/admin/apis/keys/:id", delete(admin_apis_delete_key))
        .route("/api/v1/admin/apis/providers", post(admin_apis_add_provider))
        .route(
            "/api/v1/admin/apis/providers/:id/update",
            post(admin_apis_update_provider),
        )
        .route(
            "/api/v1/admin/apis/providers/:id/toggle",
            post(admin_apis_toggle_provider),
        )
        .route(
            "/api/v1/admin/apis/providers/:id/priority",
            post(admin_apis_reorder_provider),
        )
        .route(
            "/api/v1/admin/apis/providers/:id",
            delete(admin_apis_delete_provider),
        )
        .route("/api/v1/admin/apis/config", post(admin_apis_save_config))
        .route("/api/v1/admin/apis/logs", delete(admin_apis_clear_logs))
        // Admin Docs CRUD
        .route("/api/v1/admin/docs/upload", post(admin_docs_upload))
        .route("/api/v1/admin/docs/:id/update", post(admin_docs_update))
        .route(
            "/api/v1/admin/docs/:id/regenerate",
            post(admin_docs_regenerate),
        )
        // Admin Descargas CRUD
        .route("/api/v1/admin/downloads", get(admin_downloads_list))
        .route(
            "/api/v1/admin/downloads/create",
            post(admin_downloads_create),
        )
        .route("/api/v1/admin/downloads/:id", delete(admin_downloads_delete))
                .layer(middleware::from_fn_with_state(state.clone(), require_v1_admin_unlock)),
        )
        // ZLibs (Zen Registry)
        .route("/api/v1/zlibs/packages", get(zlibs_packages))
        .route("/api/v1/zlibs/packages/:name", get(zlibs_package_detail))
        .route("/api/v1/zlibs/mine", get(zlibs_mine))
        .route("/api/v1/zlibs/tokens", post(zlibs_create_token))
        .route("/api/v1/zlibs/tokens/:id", delete(zlibs_revoke_token))
        .route("/api/v1/zlibs/publish", post(zlibs_publish))
}

fn json_err(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(ApiError { error: msg.into() })).into_response()
}

fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())?;
    let trimmed = raw.trim();
    trimmed
        .strip_prefix("Bearer ")
        .or_else(|| trimmed.strip_prefix("bearer "))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

async fn resolve_bearer_or_guest(state: &AppState, headers: &HeaderMap) -> User {
    if let Some(tok) = extract_bearer_token(headers) {
        if let Ok(Some(u)) = state.db.get_session_user(&tok).await {
            return u;
        }
    }
    let rid = state
        .invitado_role_id
        .get_or_try_init(|| async { state.db.role_id_by_key("invitado").await })
        .await
        .ok()
        .copied()
        .flatten();
    User::guest(rid)
}

async fn require_bearer_user(state: &AppState, headers: &HeaderMap) -> Result<User, Response> {
    let Some(tok) = extract_bearer_token(headers) else {
        return Err(json_err(
            StatusCode::UNAUTHORIZED,
            "Token de sesión requerido.",
        ));
    };
    match state.db.get_session_user(&tok).await {
        Ok(Some(u)) => Ok(u),
        _ => Err(json_err(
            StatusCode::UNAUTHORIZED,
            "Sesión inválida o expirada.",
        )),
    }
}

async fn build_user_summary(state: &AppState, user: &User) -> UserSummary {
    let (role_css_key, role_display) = state.db.role_display(user).await;
    let role_colors = state.role_colors.snapshot();
    let (role_color, role_text_color) = role_colors
        .get(&role_css_key)
        .map(|e| (e.color.clone(), e.text.clone()))
        .unwrap_or_else(|| ("#6b7280".to_string(), "#ffffff".to_string()));

    let can_access_admin = if user.id == 0 {
        false
    } else {
        state.db.user_has_perm(user, "admin.access").await
    };

    let theme = if user.id == 0 {
        ThemeKind::Aethravox
    } else {
        state
            .db
            .get_user_theme(user.id)
            .await
            .map(|t| ThemeKind::from_key(&t))
            .unwrap_or(ThemeKind::Aethravox)
    };

    UserSummary {
        id: user.id,
        username: user.username.clone(),
        display: user.display(),
        role_key: role_css_key,
        role_display,
        role_color,
        role_text_color,
        is_guest: user.id == 0,
        can_access_admin,
        bio: user.bio.clone().unwrap_or_default(),
        avatar_url: user.avatar(),
        theme,
    }
}

// ===================== Auth & Hub =====================

async fn login(State(state): State<AppState>, Json(req): Json<LoginRequest>) -> Response {
    let user = match state.db.find_user_by_username(req.username.trim()).await {
        Ok(Some(u)) => u,
        _ => return json_err(StatusCode::UNAUTHORIZED, "Usuario no encontrado."),
    };

    if state.db.is_aexos_only_user(user.id).await {
        return json_err(
            StatusCode::FORBIDDEN,
            "Esta cuenta es exclusiva de aexOS y no tiene contraseña externa.",
        );
    }

    if !verify_password(&req.password, &user.password_hash) {
        return json_err(StatusCode::UNAUTHORIZED, "Contraseña incorrecta.");
    }

    if let Ok(Some(ban)) = state.db.is_user_banned(user.id).await {
        return json_err(
            StatusCode::FORBIDDEN,
            ban.reason.unwrap_or_else(|| "Cuenta baneada.".to_string()),
        );
    }

    if let Ok(Some(susp)) = state.db.is_user_suspended(user.id).await {
        return json_err(
            StatusCode::FORBIDDEN,
            susp.reason
                .unwrap_or_else(|| "Cuenta suspendida temporalmente.".to_string()),
        );
    }

    let _ = state.db.touch_last_login(user.id).await;
    let Ok((token, _)) = state.db.create_session(user.id, req.remember).await else {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo crear la sesión.",
        );
    };

    let summary = build_user_summary(&state, &user).await;
    Json(AuthSuccess {
        token,
        user: summary,
    })
    .into_response()
}

async fn register(State(state): State<AppState>, Json(req): Json<RegisterRequest>) -> Response {
    if let Err(e) = validate_username(&req.username) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    if let Err(e) = validate_email(&req.email) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    if let Err(e) = validate_password(&req.password) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }

    if state
        .db
        .find_user_by_username(&req.username)
        .await
        .ok()
        .flatten()
        .is_some()
    {
        return json_err(
            StatusCode::CONFLICT,
            "Ese nombre de usuario ya está en uso.",
        );
    }

    if state
        .db
        .find_user_by_email(&req.email)
        .await
        .ok()
        .flatten()
        .is_some()
    {
        return json_err(StatusCode::CONFLICT, "Ese email ya está registrado.");
    }

    let uid = match state
        .db
        .create_user(&req.username, &req.email, &req.password)
        .await
    {
        Ok(id) => id,
        Err(e) => {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error creando cuenta: {e}"),
            )
        }
    };

    let Ok(Some(user)) = state.db.find_user_by_id(uid).await else {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Usuario no encontrado tras crear.",
        );
    };

    let Ok((token, _)) = state.db.create_session(uid, true).await else {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo crear sesión.",
        );
    };

    let summary = build_user_summary(&state, &user).await;
    Json(AuthSuccess {
        token,
        user: summary,
    })
    .into_response()
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(tok) = extract_bearer_token(&headers) {
        let _ = state.db.delete_session(&tok).await;
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    match require_bearer_user(&state, &headers).await {
        Ok(user) => Json(build_user_summary(&state, &user).await).into_response(),
        Err(resp) => resp,
    }
}

async fn select_theme(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ThemeSelectRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let theme = ThemeKind::from_key(&req.theme);
    let _ = state.db.set_user_theme(user.id, theme.as_str()).await;
    Json(serde_json::json!({ "ok": true, "theme": theme.as_str() })).into_response()
}

async fn hub(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = resolve_bearer_or_guest(&state, &headers).await;
    let summary = build_user_summary(&state, &user).await;

    let visible: Vec<Web> = state
        .db
        .list_webs_for_user_obj(&user)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|w| !HIDDEN_SLUGS.contains(&w.slug.as_str()))
        .collect();

    let cats = state.db.list_categories().await.unwrap_or_default();
    let pairs = state.db.list_app_category_pairs().await.unwrap_or_default();
    let app_to_cat: HashMap<i64, i64> = pairs.into_iter().collect();

    let mut by_cat: HashMap<i64, Vec<WebAppDto>> = HashMap::new();
    for w in &visible {
        if let Some(&cid) = app_to_cat.get(&w.id) {
            let dto = WebAppDto {
                id: w.id,
                slug: w.slug.clone(),
                name: w.name.clone(),
                description: w.description_or_empty(),
                icon: w.icon_emoji(),
                url: w.effective_url(),
                tag: w.tag_normalized(),
                tag_label: w.tag_label().to_string(),
                tag_color: w.tag_color().to_string(),
                clickable: w.is_clickable_for(&user.role),
                lock_message: w.tag_display_message(),
            };
            by_cat.entry(cid).or_default().push(dto);
        }
    }

    let categories: Vec<CategoryRowDto> = cats
        .into_iter()
        .filter_map(|c| {
            let items = by_cat.remove(&c.id)?;
            if items.is_empty() {
                None
            } else {
                Some(CategoryRowDto {
                    name: c.name,
                    slug: c.slug,
                    items,
                })
            }
        })
        .collect();

    let (owner_count, admin_count, staff_count, user_count) =
        state.db.count_users_by_role().await.unwrap_or((0, 0, 0, 0));
    let online_count = state
        .db
        .list_online_user_ids()
        .await
        .unwrap_or_default()
        .len() as i64;
    let doc_count = state.db.list_documents().await.unwrap_or_default().len() as i64;
    let chat_unread = if user.id == 0 {
        0
    } else {
        state
            .db
            .count_total_unread_for_user(user.id)
            .await
            .unwrap_or(0)
    };
    let community_unread = if user.id == 0 {
        0
    } else {
        state
            .db
            .count_community_unread_for_user(user.id)
            .await
            .unwrap_or(0)
    };

    Json(HubPayload {
        user: summary,
        categories,
        stats: HubStatsDto {
            online_count,
            doc_count,
            chat_unread,
            community_unread,
            owner_count,
            admin_count,
            staff_count,
            user_count,
        },
    })
    .into_response()
}

// ===================== Chat (REST) =====================

fn chat_preview(body: &str) -> String {
    if body.starts_with("[IMG]") || body.starts_with("[IMAGE]") {
        "📷 Imagen".to_string()
    } else if body.starts_with("[VOICE]") {
        "🎙️ Nota de voz".to_string()
    } else if body.starts_with("[FILE]") {
        "📎 Archivo".to_string()
    } else {
        body.to_string()
    }
}

fn message_to_dto(m: &Message, sender: String, my_id: i64) -> ChatMessageDto {
    let content = if m.deleted_at.is_some() {
        "🚫 Mensaje eliminado".to_string()
    } else {
        m.body.clone()
    };
    ChatMessageDto {
        id: m.id,
        conversation_id: m.conversation_id,
        sender,
        content,
        created_at: m.created_at.format("%H:%M").to_string(),
        is_mine: m.sender_id == my_id,
    }
}

async fn chat_conversations(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let convs = state
        .db
        .list_user_conversations(user.id)
        .await
        .unwrap_or_default();
    let mut out: Vec<ChatConversationDto> = Vec::with_capacity(convs.len());

    for c in convs {
        let last = state.db.get_last_message(c.id).await.ok().flatten();
        let unread = state
            .db
            .count_unread_in_conversation(c.id, user.id)
            .await
            .unwrap_or(0);
        let is_group = c.conv_type != "dm";

        let title = if is_group {
            c.name.clone().unwrap_or_else(|| "Grupo".to_string())
        } else {
            let members = state
                .db
                .get_conversation_members(c.id)
                .await
                .unwrap_or_default();
            let other_id = members.into_iter().find(|&m| m != user.id).unwrap_or(0);
            state
                .db
                .find_user_by_id(other_id)
                .await
                .ok()
                .flatten()
                .map(|u| u.display())
                .unwrap_or_else(|| "Usuario".to_string())
        };

        let last_message = match last {
            Some(m) if m.deleted_at.is_some() => "🚫 Mensaje eliminado".to_string(),
            Some(m) => chat_preview(&m.body),
            None => String::new(),
        };

        out.push(ChatConversationDto {
            id: c.id,
            title,
            is_group,
            last_message,
            unread_count: unread,
        });
    }

    Json(out).into_response()
}

async fn chat_messages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.is_conversation_member(id, user.id).await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No eres miembro de esta conversación.",
        );
    }

    let msgs = state.db.list_messages(id, 200).await.unwrap_or_default();

    let mut names: HashMap<i64, String> = HashMap::new();
    for m in &msgs {
        if !names.contains_key(&m.sender_id) {
            let name = state
                .db
                .find_user_by_id(m.sender_id)
                .await
                .ok()
                .flatten()
                .map(|u| u.display())
                .unwrap_or_else(|| format!("User {}", m.sender_id));
            names.insert(m.sender_id, name);
        }
    }

    let out: Vec<ChatMessageDto> = msgs
        .iter()
        .map(|m| {
            let sender = names.get(&m.sender_id).cloned().unwrap_or_default();
            message_to_dto(m, sender, user.id)
        })
        .collect();

    Json(out).into_response()
}

async fn chat_send(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<SendMessageRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    let body = req.body.trim().to_string();
    if body.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El mensaje no puede estar vacío.");
    }
    if body.chars().count() > 4000 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Mensaje demasiado largo (máx 4000 caracteres).",
        );
    }
    if !state.db.is_conversation_member(id, user.id).await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No eres miembro de esta conversación.",
        );
    }

    if let Ok(Some(rank)) = state.db.get_member_rank(id, user.id).await {
        if rank.can_send_messages == 0 {
            return json_err(
                StatusCode::FORBIDDEN,
                "No tienes permiso para enviar mensajes en este grupo.",
            );
        }
    }

    let msg_id = match state.db.send_message(id, user.id, &body).await {
        Ok(mid) if mid > 0 => mid,
        _ => {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "No se pudo guardar el mensaje.",
            )
        }
    };

    let sender_name = user.display();
    let sender_avatar = user.avatar();
    let now = chrono::Utc::now();
    let created_at = now.format("%H:%M").to_string();
    let created_iso = now.to_rfc3339();

    let members = state
        .db
        .get_conversation_members(id)
        .await
        .unwrap_or_default();
    let other_online = {
        let conns = state.ws_connections.lock().await;
        members
            .iter()
            .any(|&m| m != user.id && conns.contains_key(&m))
    };
    let status = if other_online { "delivered" } else { "sent" };
    if other_online {
        let _ = state.db.mark_messages_delivered(id).await;
    }

    let mut offline_members: Vec<i64> = Vec::new();
    {
        let conns = state.ws_connections.lock().await;
        for member_id in members {
            if let Some(tx) = conns.get(&member_id) {
                let mut payload = serde_json::json!({
                    "type": "message",
                    "id": msg_id,
                    "conversation_id": id,
                    "sender_id": user.id,
                    "sender_name": sender_name,
                    "sender_avatar": sender_avatar,
                    "body": body,
                    "time": created_at,
                    "created_iso": created_iso,
                    "status": status
                });
                if member_id == user.id {
                    payload["is_self"] = serde_json::json!(true);
                }
                let _ = tx.send(payload.to_string());
            } else if member_id != user.id {
                offline_members.push(member_id);
            }
        }
    }

    if !offline_members.is_empty() {
        let push_arc = state.push.clone();
        let db = state.db.clone();
        let body_preview = chat_preview(&body);
        let payload = serde_json::json!({
            "title": sender_name,
            "body": body_preview,
            "tag": format!("msg-{}", id),
            "type": "message",
            "conversation_id": id,
            "url": "/chat",
            "requireInteraction": false
        });
        tokio::spawn(async move {
            if let Some(pm) = push_arc.as_ref() {
                for uid in offline_members {
                    pm.send_to_user(&db, uid, &payload).await;
                }
            }
        });
    }

    Json(ChatMessageDto {
        id: msg_id,
        conversation_id: id,
        sender: sender_name,
        content: body,
        created_at,
        is_mine: true,
    })
    .into_response()
}

async fn chat_mark_read(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.is_conversation_member(id, user.id).await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No eres miembro de esta conversación.",
        );
    }

    let _ = state.db.mark_conversation_read(id, user.id).await;

    let members = state
        .db
        .get_conversation_members(id)
        .await
        .unwrap_or_default();
    let conns = state.ws_connections.lock().await;
    for member_id in members {
        if member_id != user.id {
            if let Some(tx) = conns.get(&member_id) {
                let _ = tx.send(
                    serde_json::json!({
                        "type": "status_update",
                        "conversation_id": id,
                        "reader_id": user.id,
                        "status": "read"
                    })
                    .to_string(),
                );
            }
        }
    }

    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn chat_start_dm(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<StartDmRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let target = match state.db.find_user_by_username(req.username.trim()).await {
        Ok(Some(u)) => u,
        _ => return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado."),
    };
    if target.id == user.id {
        return json_err(StatusCode::BAD_REQUEST, "No puedes abrir DM contigo mismo.");
    }
    if let Ok(Some(existing)) = state.db.find_dm(user.id, target.id).await {
        return Json(StartDmResponse {
            conversation_id: existing.id,
        })
        .into_response();
    }
    let Ok(conv_id) = state.db.create_conversation("dm", None, user.id).await else {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo crear la conversación.",
        );
    };
    let _ = state.db.add_conversation_member(conv_id, user.id).await;
    let _ = state.db.add_conversation_member(conv_id, target.id).await;
    Json(StartDmResponse {
        conversation_id: conv_id,
    })
    .into_response()
}

async fn chat_create_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateGroupRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let name = req.name.trim();
    if name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El nombre del grupo es obligatorio.");
    }
    let desc = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let Ok(conv_id) = state.db.create_group(name, desc, user.id).await else {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, "No se pudo crear el grupo.");
    };
    let _ = state.db.add_conversation_member(conv_id, user.id).await;
    let _ = state.db.create_default_ranks(conv_id, user.id).await;
    for uname in &req.members {
        let uname = uname.trim();
        if uname.is_empty() {
            continue;
        }
        if let Ok(Some(u)) = state.db.find_user_by_username(uname).await {
            let _ = state.db.add_conversation_member(conv_id, u.id).await;
        }
    }
    Json(StartDmResponse {
        conversation_id: conv_id,
    })
    .into_response()
}

// ===================== Aris IA (REST) =====================

async fn aris_credits(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let st = crate::db::aris::get_aris_credits_status(&state.db.pool, user.id)
        .await
        .unwrap_or(crate::handlers::aris::ArisCreditsStatus {
            daily_limit: 120,
            daily_used: 0,
            remaining: 120,
        });
    Json(ArisCreditsDto {
        daily_limit: st.daily_limit,
        daily_used: st.daily_used,
        remaining: st.remaining,
    })
    .into_response()
}

async fn aris_list_chats(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let chats = crate::db::aris::list_aris_chats_for_user(&state.db.pool, user.id)
        .await
        .unwrap_or_default();
    let out: Vec<ArisChatDto> = chats
        .into_iter()
        .map(|c| ArisChatDto {
            id: c.id,
            title: c.title,
            pinned: c.pinned,
            updated_at: c.updated_at,
        })
        .collect();
    Json(out).into_response()
}

async fn aris_create_chat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ArisCreateChatRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let title = req
        .title
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Chat con Aris".to_string());
    match crate::db::aris::create_aris_chat(&state.db.pool, user.id, &title, 50).await {
        Ok(id) => Json(ArisChatDto {
            id,
            title,
            pinned: false,
            updated_at: chrono::Utc::now().to_rfc3339(),
        })
        .into_response(),
        Err(_) => json_err(StatusCode::INTERNAL_SERVER_ERROR, "No se pudo crear el chat."),
    }
}

async fn aris_delete_chat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chat_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let owner = matches!(
        crate::db::aris::get_aris_chat(&state.db.pool, chat_id).await,
        Ok(Some(c)) if c.owner_id == user.id
    );
    if !owner {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = crate::db::aris::delete_aris_chat(&state.db.pool, chat_id).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn aris_pin_chat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chat_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let owner = matches!(
        crate::db::aris::get_aris_chat(&state.db.pool, chat_id).await,
        Ok(Some(c)) if c.owner_id == user.id
    );
    if !owner {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    match crate::db::aris::toggle_aris_chat_pin(&state.db.pool, chat_id).await {
        Ok(pinned) => Json(serde_json::json!({ "ok": true, "pinned": pinned })).into_response(),
        Err(_) => json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error actualizando pin."),
    }
}

async fn aris_get_messages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chat_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let is_owner = matches!(
        crate::db::aris::get_aris_chat(&state.db.pool, chat_id).await,
        Ok(Some(c)) if c.owner_id == user.id
    );
    let member = crate::db::aris::get_aris_member(&state.db.pool, chat_id, user.id)
        .await
        .ok()
        .flatten();
    if !is_owner && member.is_none() {
        return json_err(StatusCode::FORBIDDEN, "No tienes acceso a este chat.");
    }
    let full = is_owner || member.map(|m| m.can_read_history).unwrap_or(false);
    let limit = if full { 200 } else { 20 };

    match crate::db::aris::list_aris_messages(&state.db.pool, chat_id, limit).await {
        Ok(msgs) => {
            let out: Vec<ArisMessageDto> = msgs
                .into_iter()
                .map(|m| {
                    let is_aris = m.role == "aris" || m.role == "assistant";
                    let thinking = m
                        .meta_json
                        .as_deref()
                        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
                        .and_then(|v| v.get("thinking").and_then(|t| t.as_str()).map(|s| s.to_string()))
                        .filter(|s| !s.trim().is_empty());
                    ArisMessageDto {
                        id: m.id,
                        role: if is_aris {
                            "assistant".to_string()
                        } else {
                            m.role
                        },
                        content: m.content,
                        model: if is_aris {
                            m.model.filter(|s| !s.trim().is_empty()).or_else(|| Some("Aris".to_string()))
                        } else {
                            None
                        },
                        thinking,
                        created_at: m.created_at,
                    }
                })
                .collect();
            Json(out).into_response()
        }
        Err(_) => json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error cargando mensajes."),
    }
}

async fn aris_send_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(chat_id): Path<i64>,
    Json(req): Json<ArisSendRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let content = req.content.trim().to_string();
    if content.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El mensaje no puede estar vacío.");
    }

    let lanes = state.db.user_aris_lanes(&user).await;
    if !lanes.chat {
        return json_err(
            StatusCode::FORBIDDEN,
            "Tu rol no tiene habilitado el carril de Chat con Aris.",
        );
    }

    let chat = match crate::db::aris::get_aris_chat(&state.db.pool, chat_id).await {
        Ok(Some(c)) => c,
        _ => return json_err(StatusCode::NOT_FOUND, "Chat de Aris no encontrado."),
    };
    let can_send = if chat.owner_id == user.id {
        true
    } else {
        crate::db::aris::get_aris_member(&state.db.pool, chat_id, user.id)
            .await
            .ok()
            .flatten()
            .map(|m| m.can_send)
            .unwrap_or(false)
    };
    if !can_send {
        return json_err(StatusCode::FORBIDDEN, "No autorizado para enviar en este chat.");
    }

    // Rate limiting igual que en web (handlers/aris/mod.rs)
    let hourly_limit: i64 = crate::db::aris::aris_get_config(&state.db.pool, "hourly_limit")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let daily_limit: i64 = crate::db::aris::aris_get_config(&state.db.pool, "daily_limit")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok())
        .unwrap_or(150);
    match crate::db::aris::aris_rate_limit_check(&state.db.pool, user.id).await {
        Ok((hourly, daily)) if hourly >= hourly_limit || daily >= daily_limit => {
            return json_err(
                StatusCode::TOO_MANY_REQUESTS,
                "Has alcanzado el límite de mensajes de Aris. Intenta más tarde.",
            );
        }
        Err(_) => {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "No se pudo verificar el límite de uso de Aris.",
            );
        }
        _ => {}
    }

    let mode = req.mode.api_mode();
    let think = req.mode.think();
    let thinking_level: &str = match req.thinking_level.as_deref().map(str::trim) {
        Some(lvl @ ("muy_bajo" | "bajo" | "medio" | "alto" | "muy_alto" | "extremo")) => lvl,
        _ => {
            if think {
                "medio"
            } else {
                "muy_bajo"
            }
        }
    };
    let cost = compute_aris_credit_cost(mode, think, thinking_level, &[]);

    let credits_after = match crate::db::aris::consume_aris_daily_credits(
        &state.db.pool,
        user.id,
        Some(chat_id),
        mode,
        think,
        thinking_level,
        "",
        cost,
    )
    .await
    {
        Ok(st) => st,
        Err(msg) => return json_err(StatusCode::TOO_MANY_REQUESTS, msg),
    };

    let user_meta_json = serde_json::json!({
        "mode": mode,
        "thinking_enabled": think,
        "thinking_level": thinking_level,
        "credit_cost": cost,
    })
    .to_string();

    let user_msg_id = crate::db::aris::add_aris_message_with_meta(
        &state.db.pool,
        chat_id,
        Some(user.id),
        "user",
        &content,
        None,
        None,
        Some(&user_meta_json),
    )
    .await
    .unwrap_or(0);
    let _ = crate::db::aris::aris_rate_limit_increment(&state.db.pool, user.id).await;
    let _ = crate::db::aris::touch_aris_chat(&state.db.pool, chat_id).await;

    let history = crate::db::aris::list_aris_messages(&state.db.pool, chat_id, chat.history_limit)
        .await
        .unwrap_or_default();
    let ollama_messages: Vec<OllamaMessage> = history
        .iter()
        .map(|m| OllamaMessage {
            role: if m.role == "aris" {
                "assistant".to_string()
            } else {
                "user".to_string()
            },
            content: m.content.clone(),
            images: None,
        })
        .collect();

    let base_system = crate::db::aris::aris_get_config(&state.db.pool, "system_prompt")
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| {
            "Eres Aris, el asistente conectado al núcleo de Aethravox Studios.".to_string()
        });
    let mut system_prompt =
        build_core_system_prompt(&state, &user, &lanes, &base_system, &content).await;
    if think {
        let depth_hint = match thinking_level {
            "muy_bajo" => "Pensamiento muy bajo: razona de forma muy breve y concisa.",
            "bajo" => "Pensamiento bajo: incluye solo el razonamiento esencial.",
            "medio" => "Pensamiento medio: analiza pasos y alternativas equilibradamente.",
            "alto" => "Pensamiento alto: analiza en profundidad casos borde y arquitectura.",
            "muy_alto" => "Pensamiento muy alto: razonamiento exhaustivo paso a paso.",
            "extremo" => "Pensamiento extremo: análisis máximo y verificación rigurosa.",
            _ => "",
        };
        if !depth_hint.is_empty() {
            system_prompt.push_str("\n\nMODO DE RAZONAMIENTO: ");
            system_prompt.push_str(depth_hint);
        }
    } else if mode == "instantaneo" {
        system_prompt
            .push_str("\n\nMODO INSTANTÁNEO: Responde directo al grano sin rodeos ni relleno.");
    }

    let local_enabled = crate::db::aris::aris_get_config(&state.db.pool, "local_enabled")
        .await
        .ok()
        .flatten()
        .map(|v| v.trim() != "0" && v.trim() != "false")
        .unwrap_or(true);

    let ollama_url = crate::db::aris::aris_get_config(&state.db.pool, "ollama_url")
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| "http://127.0.0.1:11434".to_string());

    let bg_state = state.clone();
    let bg_user = user.clone();
    let bg_lanes = lanes.clone();
    let bg_chat_title = chat.title.clone();
    let bg_mode = mode.to_string();
    let bg_level = thinking_level.to_string();

    let bg_task = tokio::spawn(async move {
        let started_at = std::time::Instant::now();
        let mut full_response = String::new();
        let mut thinking_response = String::new();
        let mut used_model = String::from("Aris");
        let mut used_provider = String::from("ollama");

        if local_enabled {
            if let Ok(mut stream) = chat_stream_ollama_opts(
                &ollama_url,
                "Aris",
                &system_prompt,
                ollama_messages.clone(),
                think,
                &bg_mode,
                &bg_level,
            )
            .await
            {
                while let Some(item) = stream.next().await {
                    match item {
                        Ok(OllamaStreamItem::Thinking(t)) => thinking_response.push_str(&t),
                        Ok(OllamaStreamItem::Chunk(t)) => full_response.push_str(&t),
                        Err(_) => break,
                    }
                }
            }
        }

        if !full_response.trim().is_empty() {
            let _ = crate::db::aris::add_rotation_log(
                &bg_state.db.pool,
                "aris_chat",
                &bg_chat_title,
                "Aris Local (Ollama)",
                "server-local",
                &used_model,
                "ok",
                started_at.elapsed().as_millis() as i64,
                "Respuesta servida por motor local Ollama",
            )
            .await;
        }

        if full_response.trim().is_empty() {
            match chat_with_failover(
                &bg_state.db.pool,
                &ollama_messages,
                &system_prompt,
                &bg_chat_title,
            )
            .await
            {
                Ok((text, model, provider)) => {
                    full_response = text;
                    used_model = model;
                    used_provider = provider;
                }
                Err(e) => {
                    return Err(format!("Aris no pudo responder ahora: {e}"));
                }
            }
        }

        let final_response =
            process_aris_core_actions(&bg_state, &bg_user, &bg_lanes, &full_response).await;
        let thinking_opt = if thinking_response.trim().is_empty() {
            None
        } else {
            Some(thinking_response)
        };
        let asst_meta_json = serde_json::json!({
            "mode": bg_mode,
            "thinking_enabled": think,
            "thinking_level": bg_level,
            "credit_cost": cost,
            "thinking": thinking_opt,
        })
        .to_string();

        let asst_msg_id = crate::db::aris::add_aris_message_with_meta(
            &bg_state.db.pool,
            chat_id,
            None,
            "aris",
            &final_response,
            Some(&used_model),
            Some(&used_provider),
            Some(&asst_meta_json),
        )
        .await
        .unwrap_or(0);
        let _ = crate::db::aris::purge_aris_history(&bg_state.db.pool, chat_id).await;
        let _ = crate::db::aris::touch_aris_chat(&bg_state.db.pool, chat_id).await;
        Ok((asst_msg_id, final_response, used_model, thinking_opt))
    });

    let (asst_msg_id, final_response, used_model, thinking_opt) = match bg_task.await {
        Ok(Ok(quad)) => quad,
        Ok(Err(msg)) => return json_err(StatusCode::SERVICE_UNAVAILABLE, msg),
        Err(_) => return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error interno de Aris."),
    };

    let now_str = chrono::Utc::now().format("%H:%M").to_string();
    Json(ArisSendResponse {
        user_message: ArisMessageDto {
            id: user_msg_id,
            role: "user".into(),
            content,
            model: None,
            thinking: None,
            created_at: now_str.clone(),
        },
        assistant_message: ArisMessageDto {
            id: asst_msg_id,
            role: "assistant".into(),
            content: final_response,
            model: Some(used_model),
            thinking: thinking_opt,
            created_at: now_str,
        },
        credits: ArisCreditsDto {
            daily_limit: credits_after.daily_limit,
            daily_used: credits_after.daily_used,
            remaining: credits_after.remaining,
        },
    })
    .into_response()
}

async fn aris_playground_generate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<PlaygroundGenRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&user, "aris.lane.playground").await {
        return json_err(
            StatusCode::FORBIDDEN,
            "Tu rol no tiene permiso para usar Aris en Playground (aris.lane.playground).",
        );
    }
    if req.prompt.trim().is_empty() && req.compiler_errors.trim().is_empty() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Describe qué quieres construir en Playground.",
        );
    }
    let payload = PlaygroundGenPayload {
        prompt: req.prompt,
        mode: req.mode,
        current_html: req.current_html,
        current_css: req.current_css,
        current_js: req.current_js,
        files: req.files,
        compiler_errors: req.compiler_errors,
    };
    let out = run_playground_generation(&state, &payload).await;
    Json(PlaygroundGenResult {
        html: out.html,
        css: out.css,
        js: out.js,
        files: out.files,
        entry_file: out.entry_file,
        note: out.note,
        model: out.model,
        provider: out.provider,
    })
    .into_response()
}

// ===================== Amigos =====================

async fn friends_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let friend_ids = state.db.list_friends(user.id).await.unwrap_or_default();
    let online_ids = state.db.list_online_user_ids().await.unwrap_or_default();
    let role_colors = state.role_colors.snapshot();

    let mut friends = Vec::new();
    for fid in friend_ids {
        if let Ok(Some(f)) = state.db.find_user_by_id(fid).await {
            let (role_key, role_display) = state.db.role_display(&f).await;
            let role_color = role_colors
                .get(&role_key)
                .map(|e| e.color.clone())
                .unwrap_or_else(|| "#6b7280".to_string());
            friends.push(FriendDto {
                id: f.id,
                username: f.username.clone(),
                display: f.display(),
                online: online_ids.contains(&f.id),
                role_display,
                role_color,
            });
        }
    }
    friends.sort_by(|a, b| {
        b.online
            .cmp(&a.online)
            .then_with(|| a.display.to_lowercase().cmp(&b.display.to_lowercase()))
    });

    let req_ids = state
        .db
        .list_pending_requests(user.id)
        .await
        .unwrap_or_default();
    let mut pending = Vec::new();
    for rid in req_ids {
        if let Ok(Some(r)) = state.db.find_user_by_id(rid).await {
            pending.push(PendingFriendDto {
                id: r.id,
                username: r.username.clone(),
                display: r.display(),
            });
        }
    }

    Json(FriendsPayload { friends, pending }).into_response()
}

#[derive(Deserialize)]
struct SearchQ {
    q: String,
}

async fn friends_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<SearchQ>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let all = state.db.list_users().await.unwrap_or_default();
    let query = q.q.trim().to_lowercase();
    let friend_ids = state.db.list_friends(user.id).await.unwrap_or_default();
    let pending = state
        .db
        .list_pending_requests(user.id)
        .await
        .unwrap_or_default();

    let mut out = Vec::new();
    for u in &all {
        if u.id == user.id || u.status != "active" {
            continue;
        }
        if !query.is_empty()
            && !u.username.to_lowercase().contains(&query)
            && !u.display().to_lowercase().contains(&query)
        {
            continue;
        }
        if friend_ids.contains(&u.id) || pending.contains(&u.id) {
            continue;
        }
        let (_, role_display) = state.db.role_display(u).await;
        out.push(UserSearchDto {
            id: u.id,
            username: u.username.clone(),
            display: u.display(),
            role_display,
        });
    }
    Json(out).into_response()
}

async fn friends_send_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<FriendRequestBody>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let target = match state.db.find_user_by_username(req.username.trim()).await {
        Ok(Some(u)) => u,
        _ => return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado."),
    };
    if target.id == user.id {
        return json_err(
            StatusCode::BAD_REQUEST,
            "No puedes enviarte solicitud a ti mismo.",
        );
    }
    if state
        .db
        .are_friends(user.id, target.id)
        .await
        .unwrap_or(false)
    {
        return json_err(StatusCode::CONFLICT, "Ya son amigos.");
    }
    let _ = state.db.send_friend_request(user.id, target.id).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn friends_accept(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(requester_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.accept_friend_request(user.id, requester_id).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn friends_reject(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(requester_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.reject_friend_request(user.id, requester_id).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn friends_remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(friend_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.remove_friend(user.id, friend_id).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

// ===================== Comunidades =====================

async fn communities_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = resolve_bearer_or_guest(&state, &headers).await;
    let all = state.db.list_all_communities().await.unwrap_or_default();
    let mut out = Vec::with_capacity(all.len());
    for c in all {
        let is_member = if user.id == 0 {
            false
        } else {
            state.db.is_community_member(c.id, user.id).await
        };
        let member_count = state
            .db
            .list_community_members(c.id)
            .await
            .map(|m| m.len() as i64)
            .unwrap_or(0);
        out.push(CommunityDto {
            id: c.id,
            name: c.name,
            description: c.description.unwrap_or_default(),
            icon: c.icon.unwrap_or_else(|| "🌐".into()),
            is_member,
            is_owner: c.owner_id == user.id,
            member_count,
        });
    }
    Json(out).into_response()
}

async fn communities_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateCommunityRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let name = req.name.trim();
    if name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El nombre es obligatorio.");
    }
    let desc = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let icon = req.icon.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let Ok(id) = state.db.create_community(name, desc, icon, user.id).await else {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo crear la comunidad.",
        );
    };
    let _ = state
        .db
        .audit(
            Some(user.id),
            "community_created",
            Some(&format!("id={id} name={name}")),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true, "id": id })).into_response()
}

async fn communities_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let user = resolve_bearer_or_guest(&state, &headers).await;
    let Some(c) = state.db.get_community(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Comunidad no encontrada.");
    };
    let is_member = if user.id == 0 {
        false
    } else {
        state.db.is_community_member(c.id, user.id).await
    };
    let member_count = state
        .db
        .list_community_members(c.id)
        .await
        .map(|m| m.len() as i64)
        .unwrap_or(0);
    let groups = state
        .db
        .list_community_conversations(c.id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|g| CommunityGroupDto {
            id: g.id,
            name: g.name.unwrap_or_else(|| "Grupo".into()),
            description: g.description.unwrap_or_default(),
        })
        .collect();
    Json(CommunityDetailDto {
        community: CommunityDto {
            id: c.id,
            name: c.name,
            description: c.description.unwrap_or_default(),
            icon: c.icon.unwrap_or_else(|| "🌐".into()),
            is_member,
            is_owner: c.owner_id == user.id,
            member_count,
        },
        groups,
    })
    .into_response()
}

async fn communities_join(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.join_community(id, user.id).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn communities_leave(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.leave_community(id, user.id).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn communities_create_group(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<CreateCommunityGroupRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.is_community_member(id, user.id).await {
        return json_err(StatusCode::FORBIDDEN, "Debes unirte a la comunidad primero.");
    }
    let name = req.name.trim();
    if name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El nombre del grupo es obligatorio.");
    }
    let desc = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let Ok(conv_id) = state
        .db
        .create_community_group(id, name, desc, user.id)
        .await
    else {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error creando grupo.");
    };
    let _ = state.db.add_conversation_member(conv_id, user.id).await;
    let _ = state.db.create_default_ranks(conv_id, user.id).await;
    Json(serde_json::json!({ "ok": true, "group_id": conv_id })).into_response()
}

async fn communities_inviteable(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let friend_ids = state.db.list_friends(user.id).await.unwrap_or_default();
    let mut out = Vec::new();
    for fid in friend_ids {
        if state.db.is_community_member(id, fid).await {
            continue;
        }
        if let Ok(Some(f)) = state.db.find_user_by_id(fid).await {
            let (_, role_display) = state.db.role_display(&f).await;
            out.push(UserSearchDto {
                id: f.id,
                username: f.username.clone(),
                display: f.display(),
                role_display,
            });
        }
    }
    Json(out).into_response()
}

async fn communities_invite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<InviteCommunityRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.is_community_member(id, user.id).await {
        return json_err(StatusCode::FORBIDDEN, "No eres miembro.");
    }
    let friends = state.db.list_friends(user.id).await.unwrap_or_default();
    for uid in req.user_ids {
        if friends.contains(&uid) && !state.db.is_community_member(id, uid).await {
            let _ = state.db.join_community(id, uid).await;
        }
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

// ===================== Documentos & Descargas =====================

async fn docs_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let _user = resolve_bearer_or_guest(&state, &headers).await;
    let docs = state.db.list_documents().await.unwrap_or_default();
    let out: Vec<DocumentDto> = docs
        .into_iter()
        .map(|d| DocumentDto {
            id: d.id,
            title: d.title.clone(),
            description: d.description.clone().unwrap_or_default(),
            file_name: d.file_name.clone(),
            file_type: d.file_type.clone(),
            icon: d.icon().to_string(),
            size: d.human_size(),
            created_at: d.created_at.format("%d/%m/%Y").to_string(),
            has_preview: d.has_preview(),
            downloaded: d.downloaded,
        })
        .collect();
    Json(out).into_response()
}

fn format_dl_size(bytes: i64) -> String {
    let b = bytes as f64;
    if b >= 1024.0 * 1024.0 {
        format!("{:.1} MB", b / 1024.0 / 1024.0)
    } else if b >= 1024.0 {
        format!("{:.0} KB", b / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

async fn downloads_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let _user = resolve_bearer_or_guest(&state, &headers).await;
    let rows = state.db.list_active_downloads().await.unwrap_or_default();
    let order: &[(&str, &str, &str, bool)] = &[
        ("windows", "Windows", "🪟", false),
        ("linux", "Linux", "🐧", false),
        ("android", "Android", "🤖", false),
        ("macos", "macOS", "🍎", true),
        ("ios", "iOS", "📱", true),
    ];

    let platforms: Vec<DownloadPlatformDto> = order
        .iter()
        .map(|(key, name, icon, cs)| {
            let mut apps: Vec<DownloadAppDto> = Vec::new();
            for r in rows.iter().filter(|r| r.platform == *key) {
                let fr = DownloadFileDto {
                    id: r.id,
                    version: if r.version.is_empty() {
                        "—".into()
                    } else {
                        r.version.clone()
                    },
                    orig_name: if r.orig_name.is_empty() {
                        r.filename.clone()
                    } else {
                        r.orig_name.clone()
                    },
                    size_mb: format_dl_size(r.size_bytes),
                    created_at: r.created_at.chars().take(10).collect(),
                    url: format!("/descargas/files/{}", r.filename),
                };
                if let Some(pos) = apps.iter().position(|a| a.slug == r.app_slug) {
                    apps[pos].files.push(fr);
                } else {
                    apps.push(DownloadAppDto {
                        slug: r.app_slug.clone(),
                        name: r.app_name.clone(),
                        files: vec![fr],
                    });
                }
            }
            DownloadPlatformDto {
                key: (*key).to_string(),
                name: (*name).to_string(),
                icon: (*icon).to_string(),
                coming_soon: *cs,
                apps,
            }
        })
        .collect();

    Json(platforms).into_response()
}

// ===================== Asistencia / Tickets =====================

async fn support_list_tickets(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = resolve_bearer_or_guest(&state, &headers).await;
    if user.id == 0 {
        return Json(Vec::<TicketDto>::new()).into_response();
    }
    let can_view_all = state.db.user_has_perm(&user, "tickets.view").await;
    let rows = if can_view_all {
        state.db.list_all_tickets().await.unwrap_or_default()
    } else {
        state.db.list_user_tickets(user.id).await.unwrap_or_default()
    };

    let mut out = Vec::with_capacity(rows.len());
    for t in rows {
        let owner_name = state
            .db
            .find_user_by_id(t.user_id)
            .await
            .ok()
            .flatten()
            .map(|u| u.username)
            .unwrap_or_else(|| "usuario".into());
        out.push(TicketDto {
            id: t.id,
            ticket_type: t.ticket_type,
            subject: t.subject,
            body: t.body,
            status: t.status,
            resolucion: t.resolucion.unwrap_or_default(),
            created_at: t.created_at.format("%d/%m/%Y %H:%M").to_string(),
            owner_name,
        });
    }
    Json(out).into_response()
}

async fn support_create_ticket(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateTicketRequest>,
) -> Response {
    let user = resolve_bearer_or_guest(&state, &headers).await;
    let subject = req.subject.trim();
    let body = req.body.trim();
    if subject.is_empty() || body.is_empty() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "El asunto y el mensaje no pueden estar vacíos.",
        );
    }
    if user.id == 0 {
        let tt = req.ticket_type.as_str();
        if tt != "bug" && tt != "sugerencia" {
            return json_err(
                StatusCode::FORBIDDEN,
                "Categoría no permitida para invitados.",
            );
        }
        let Some(owner) = state
            .db
            .find_user_by_username("invitado")
            .await
            .ok()
            .flatten()
        else {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Cuenta invitado no disponible.",
            );
        };
        let ip = get_client_ip(&headers).unwrap_or_default();
        if !state.guest_rate_limiter.allow(&ip).await {
            return json_err(
                StatusCode::TOO_MANY_REQUESTS,
                "Demasiados tickets desde tu IP. Espera un rato.",
            );
        }
        let id = state
            .db
            .create_guest_ticket(owner.id, tt, subject, body, &ip)
            .await
            .unwrap_or(0);
        return Json(serde_json::json!({ "ok": true, "id": id })).into_response();
    }

    let id = state
        .db
        .create_ticket(user.id, &req.ticket_type, subject, body)
        .await
        .unwrap_or(0);
    Json(serde_json::json!({ "ok": true, "id": id })).into_response()
}

async fn support_ticket_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let Some(t) = state.db.get_ticket(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Ticket no encontrado.");
    };
    if t.user_id != user.id && !state.db.user_has_perm(&user, "tickets.view").await {
        return json_err(StatusCode::FORBIDDEN, "No tienes acceso a este ticket.");
    }

    let owner_name = state
        .db
        .find_user_by_id(t.user_id)
        .await
        .ok()
        .flatten()
        .map(|u| u.username)
        .unwrap_or_else(|| "desconocido".into());
    let reclamado_por_nombre = match t.reclamado_por {
        Some(aid) => state
            .db
            .find_user_by_id(aid)
            .await
            .ok()
            .flatten()
            .map(|u| u.display())
            .unwrap_or_else(|| "Admin".into()),
        None => String::new(),
    };
    let is_admin = state.db.user_has_perm(&user, "tickets.respond").await;

    let msgs = state.db.list_ticket_messages(id).await.unwrap_or_default();
    let mut msg_dtos = Vec::with_capacity(msgs.len());
    for m in msgs {
        let sender_name = state
            .db
            .find_user_by_id(m.from_user_id)
            .await
            .ok()
            .flatten()
            .map(|u| u.display())
            .unwrap_or_else(|| "Usuario".into());
        msg_dtos.push(TicketMessageDto {
            id: m.id,
            body: m.body,
            sender_name,
            is_admin: m.is_admin != 0,
            created_at: m.created_at.format("%d/%m/%Y %H:%M").to_string(),
        });
    }

    Json(TicketDetailDto {
        ticket: TicketDto {
            id: t.id,
            ticket_type: t.ticket_type,
            subject: t.subject,
            body: t.body,
            status: t.status,
            resolucion: t.resolucion.unwrap_or_default(),
            created_at: t.created_at.format("%d/%m/%Y %H:%M").to_string(),
            owner_name,
        },
        reclamado_por_nombre,
        is_admin,
        messages: msg_dtos,
    })
    .into_response()
}

async fn support_reply_ticket(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<ReplyTicketRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let Some(t) = state.db.get_ticket(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Ticket no encontrado.");
    };
    let is_admin = state.db.user_has_perm(&user, "tickets.respond").await;
    if t.user_id != user.id && !is_admin {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let body = req.body.trim();
    if body.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El mensaje está vacío.");
    }
    let flag = if is_admin { 1 } else { 0 };
    let _ = state.db.add_ticket_message(id, user.id, flag, body).await;
    if is_admin {
        let _ = state.db.reclamar_ticket_if_unclaimed(id, user.id).await;
    }
    let _ = state
        .db
        .update_ticket_status(id, if is_admin { "answered" } else { "open" })
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn support_ticket_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<TicketActionRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&user, "tickets.respond").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    match req.action.as_str() {
        "claim" => {
            let _ = state.db.reclamar_ticket(id, user.id).await;
        }
        "resolve" => {
            let _ = state.db.terminar_ticket(id).await;
        }
        "reject" => {
            let _ = state.db.rechazar_ticket(id).await;
        }
        "close" => {
            let _ = state.db.cerrar_ticket(id).await;
        }
        _ => return json_err(StatusCode::BAD_REQUEST, "Acción inválida."),
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

// ===================== Perfil, Títulos y Sesiones =====================

async fn profile_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let current_tok = extract_bearer_token(&headers).unwrap_or_default();
    let (_, role_display) = state.db.role_display(&user).await;

    let titles = state
        .db
        .list_user_titles(user.id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|t| TitleDto {
            id: t.id,
            name: t.name,
            effect: t.effect,
            description: t.description.unwrap_or_default(),
            selected: user.visible_title_1 == Some(t.id)
                || user.visible_title_2 == Some(t.id)
                || user.visible_title_3 == Some(t.id),
            is_primary: user.primary_title_id == Some(t.id),
        })
        .collect();

    let sessions = state
        .db
        .list_user_sessions(user.id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|s| SessionDto {
            token_prefix: s.token.chars().take(10).collect(),
            is_current: s.token == current_tok,
            token: s.token,
            remember: s.remember != 0,
            created_at: s.created_at.format("%d/%m/%Y %H:%M").to_string(),
            last_seen: s.last_seen_at.format("%d/%m/%Y %H:%M").to_string(),
            expires: s.expires_at.format("%d/%m/%Y %H:%M").to_string(),
        })
        .collect();

    let now = chrono::Utc::now();
    let linked_devices = state
        .db
        .list_linked_devices(user.id)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|d| LinkedDeviceDto {
            token: d.token,
            device_name: d.device_name.unwrap_or_else(|| "(sin nombre)".into()),
            created_at: d.created_at.format("%d/%m/%Y %H:%M").to_string(),
            last_seen: d.last_seen_at.format("%d/%m/%Y %H:%M").to_string(),
            expires: d
                .link_expires_at
                .map(|t| t.format("%d/%m/%Y %H:%M").to_string())
                .unwrap_or_else(|| "—".into()),
            active: d.link_expires_at.map(|t| t > now).unwrap_or(false),
        })
        .collect();

    Json(ProfilePayload {
        username: user.username.clone(),
        email: user.email.clone(),
        display_name: user.display_name.clone().unwrap_or_default(),
        bio: user.bio.clone().unwrap_or_default(),
        avatar_url: user.avatar(),
        role_display,
        created_at: user.created_at.format("%d/%m/%Y").to_string(),
        last_login: user
            .last_login_at
            .map(|d| d.format("%d/%m/%Y %H:%M").to_string())
            .unwrap_or_else(|| "—".into()),
        usage: user.usage_string(),
        titles,
        sessions,
        linked_devices,
    })
    .into_response()
}

async fn profile_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UpdateProfileRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let dn = sanitize_text(&req.display_name, 64);
    let bio = sanitize_text(&req.bio, 500);
    let dn_opt = if dn.is_empty() { None } else { Some(dn.as_str()) };
    let bio_opt = if bio.is_empty() { None } else { Some(bio.as_str()) };
    let _ = state.db.update_profile(user.id, dn_opt, bio_opt, None).await;
    let _ = state
        .db
        .audit(Some(user.id), "profile_update", Some("desktop"), None)
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn profile_titles(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UpdateTitlesRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let v1 = req.visible_ids.first().copied();
    let v2 = req.visible_ids.get(1).copied();
    let v3 = req.visible_ids.get(2).copied();
    match state
        .db
        .set_user_title_selection(user.id, req.primary_id, v1, v2, v3)
        .await
    {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => json_err(
            StatusCode::BAD_REQUEST,
            format!("No se pudo guardar títulos: {e}"),
        ),
    }
}

async fn profile_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ChangePasswordRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if let Err(e) = validate_password(&req.new_password) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    if !verify_password(&req.current, &user.password_hash) {
        return json_err(
            StatusCode::UNAUTHORIZED,
            "La contraseña actual es incorrecta.",
        );
    }
    if state
        .db
        .update_password(user.id, &req.new_password)
        .await
        .is_err()
    {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error actualizando contraseña.",
        );
    }
    let _ = state
        .db
        .audit(Some(user.id), "password_change", Some("desktop"), None)
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn profile_revoke_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let sessions = state
        .db
        .list_user_sessions(user.id)
        .await
        .unwrap_or_default();
    if !sessions.iter().any(|s| s.token == token) {
        return json_err(StatusCode::FORBIDDEN, "Sesión no encontrada.");
    }
    let _ = state.db.revoke_session_by_token(&token).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn profile_revoke_device(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.revoke_linked_device(user.id, &token).await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

// ===================== aexTube =====================

async fn aextube_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = resolve_bearer_or_guest(&state, &headers).await;
    let rows = crate::handlers::aextube::list_videos_for_user(&state, user.id).await;
    let out: Vec<VideoDto> = rows
        .into_iter()
        .map(|v| VideoDto {
            id: v.id,
            user_id: v.user_id,
            author: v.author,
            title: v.title,
            description: v.description,
            is_short: v.is_short,
            file_path: v.file_path,
            mime_type: v.mime_type,
            size_bytes: v.size_bytes,
            likes: v.likes,
            dislikes: v.dislikes,
            views: v.views,
            created_at: v.created_at,
            user_reaction: v.user_reaction,
            subscribed: v.subscribed,
            channel_subscribers: v.channel_subscribers,
        })
        .collect();
    Json(out).into_response()
}

async fn aextube_react(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(video_id): Path<i64>,
    Json(req): Json<VideoReactRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if req.kind != "like" && req.kind != "dislike" {
        return json_err(StatusCode::BAD_REQUEST, "Reacción inválida.");
    }
    let existing: Option<(String,)> = sqlx::query_as(
        "SELECT reaction FROM aextube_reactions WHERE video_id = ? AND user_id = ?",
    )
    .bind(video_id)
    .bind(user.id)
    .fetch_optional(&state.db.pool)
    .await
    .unwrap_or(None);

    if let Some((prev,)) = existing {
        if prev == req.kind {
            let _ =
                sqlx::query("DELETE FROM aextube_reactions WHERE video_id = ? AND user_id = ?")
                    .bind(video_id)
                    .bind(user.id)
                    .execute(&state.db.pool)
                    .await;
        } else {
            let _ = sqlx::query(
                "UPDATE aextube_reactions SET reaction = ? WHERE video_id = ? AND user_id = ?",
            )
            .bind(&req.kind)
            .bind(video_id)
            .bind(user.id)
            .execute(&state.db.pool)
            .await;
        }
    } else {
        let _ = sqlx::query(
            "INSERT INTO aextube_reactions (video_id, user_id, reaction) VALUES (?, ?, ?)",
        )
        .bind(video_id)
        .bind(user.id)
        .bind(&req.kind)
        .execute(&state.db.pool)
        .await;
    }

    let likes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM aextube_reactions WHERE video_id = ? AND reaction = 'like'",
    )
    .bind(video_id)
    .fetch_one(&state.db.pool)
    .await
    .unwrap_or(0);
    let dislikes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM aextube_reactions WHERE video_id = ? AND reaction = 'dislike'",
    )
    .bind(video_id)
    .fetch_one(&state.db.pool)
    .await
    .unwrap_or(0);
    let _ = sqlx::query("UPDATE aextube_videos SET likes = ?, dislikes = ? WHERE id = ?")
        .bind(likes)
        .bind(dislikes)
        .bind(video_id)
        .execute(&state.db.pool)
        .await;

    Json(serde_json::json!({ "ok": true, "likes": likes, "dislikes": dislikes })).into_response()
}

async fn aextube_view(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(video_id): Path<i64>,
) -> Response {
    let _user = resolve_bearer_or_guest(&state, &headers).await;
    let _ = sqlx::query("UPDATE aextube_videos SET views = views + 1 WHERE id = ?")
        .bind(video_id)
        .execute(&state.db.pool)
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn aextube_subscribe(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(author): Path<String>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let clean_author = author.trim().to_string();
    let exists: Option<(i64,)> = sqlx::query_as(
        "SELECT 1 FROM aextube_subscriptions WHERE channel_author = ? AND user_id = ?",
    )
    .bind(&clean_author)
    .bind(user.id)
    .fetch_optional(&state.db.pool)
    .await
    .unwrap_or(None);

    if exists.is_some() {
        let _ = sqlx::query(
            "DELETE FROM aextube_subscriptions WHERE channel_author = ? AND user_id = ?",
        )
        .bind(&clean_author)
        .bind(user.id)
        .execute(&state.db.pool)
        .await;
    } else {
        let _ = sqlx::query(
            "INSERT OR IGNORE INTO aextube_subscriptions (channel_author, user_id) VALUES (?, ?)",
        )
        .bind(&clean_author)
        .bind(user.id)
        .execute(&state.db.pool)
        .await;
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn aextube_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(video_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let row: Option<(i64, String)> =
        sqlx::query_as("SELECT user_id, file_path FROM aextube_videos WHERE id = ?")
            .bind(video_id)
            .fetch_optional(&state.db.pool)
            .await
            .unwrap_or(None);
    let Some((owner_id, file_path)) = row else {
        return json_err(StatusCode::NOT_FOUND, "Vídeo no encontrado.");
    };
    let can_mod = state.db.user_has_perm(&user, "admin.access").await;
    if owner_id != user.id && !can_mod {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = sqlx::query("DELETE FROM aextube_videos WHERE id = ?")
        .bind(video_id)
        .execute(&state.db.pool)
        .await;
    if let Some(fname) = file_path.strip_prefix("/aextube/media/") {
        if !fname.contains("..") && !fname.contains('/') {
            let _ = std::fs::remove_file(format!("data/aextube/{fname}"));
        }
    }
    let _ = std::fs::remove_file(format!("data/aextube/thumbs/{video_id}.jpg"));
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn aextube_thumb(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(video_id): Path<i64>,
) -> Response {
    if let Err(resp) = require_bearer_user(&state, &headers).await {
        return resp;
    }
    crate::handlers::aextube::serve_video_thumb(&state, video_id).await
}

// ===================== aexOS =====================

async fn build_aexos_profile_dtos(state: &AppState, owner: &User) -> Vec<AexosProfileDto> {
    let rows = state
        .db
        .list_aexos_accounts(owner)
        .await
        .unwrap_or_default();
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let user_opt = state.db.find_user_by_id(r.user_id).await.ok().flatten();
        let can_admin = match &user_opt {
            Some(u) => state.db.user_has_perm(u, "admin.access").await,
            None => false,
        };
        let (_, role_display) = match &user_opt {
            Some(u) => state.db.role_display(u).await,
            None => ("usuario".into(), "Usuario".into()),
        };
        out.push(AexosProfileDto {
            user_id: r.user_id,
            is_primary: r.user_id == owner.id,
            username: r.username.clone(),
            display_name: r.display_name.unwrap_or_else(|| r.username),
            role_display,
            can_admin,
            wallpaper: r.wallpaper,
            show_desktop_icons: r.show_desktop_icons != 0,
            pinned_apps_json: r.pinned_apps_json,
            files_json: r.files_json,
            notes_text: r.notes_text,
        });
    }
    out
}

async fn aexos_profiles(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.ensure_primary_aexos_prefs(&user).await;
    Json(build_aexos_profile_dtos(&state, &user).await).into_response()
}

async fn aexos_link(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AexosLinkRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    match state
        .db
        .link_existing_aexos_account(&user, &req.username, &req.password)
        .await
    {
        Ok(_) => Json(build_aexos_profile_dtos(&state, &user).await).into_response(),
        Err(e) => json_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn aexos_switch(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AexosSwitchRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if req.user_id != user.id {
        if let Err(e) = state
            .db
            .verify_and_create_aexos_session(user.id, req.user_id, req.password.as_deref())
            .await
        {
            return json_err(StatusCode::UNAUTHORIZED, e.to_string());
        }
    }
    Json(serde_json::json!({ "ok": true, "active_user_id": req.user_id })).into_response()
}

async fn aexos_save_prefs(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AexosSavePrefsRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    match state
        .db
        .save_aexos_prefs(
            user.id,
            req.profile_user_id,
            &req.wallpaper,
            req.show_desktop_icons,
            &req.pinned_apps_json,
            &req.files_json,
            &req.notes_text,
        )
        .await
    {
        Ok(_) => Json(serde_json::json!({ "ok": true })).into_response(),
        Err(e) => json_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

async fn aexos_delete_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(target_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    match state.db.delete_aexos_account(user.id, target_id).await {
        Ok(_) => Json(build_aexos_profile_dtos(&state, &user).await).into_response(),
        Err(e) => json_err(StatusCode::BAD_REQUEST, e.to_string()),
    }
}

fn bearer_admin_unlock_key(headers: &HeaderMap, user_id: i64) -> String {
    use sha2::{Digest, Sha256};
    let tok = extract_bearer_token(headers).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(tok.as_bytes());
    let digest = hex::encode(hasher.finalize());
    format!("v1:{}:{}", user_id, digest)
}

async fn require_v1_admin_unlock(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let user = match require_bearer_user(&state, req.headers()).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&user, "admin.access").await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes acceso al panel de administración.",
        );
    }
    let key = bearer_admin_unlock_key(req.headers(), user.id);
    let ttl_secs = state.cfg.admin_unlock_ttl_minutes * 60;
    let now_epoch = chrono::Utc::now().timestamp();
    let valid = {
        let mut unlocks = state.admin_unlocks.lock().await;
        unlocks.retain(|_, v| v.expires_at > now_epoch);
        if let Some(entry) = unlocks.get_mut(&key) {
            if entry.user_id == user.id && entry.expires_at > now_epoch {
                entry.expires_at = now_epoch + ttl_secs;
                true
            } else {
                false
            }
        } else {
            false
        }
    };
    if valid {
        next.run(req).await
    } else {
        json_err(
            StatusCode::LOCKED,
            "Panel admin bloqueado. Confirma tu contraseña para desbloquearlo.",
        )
    }
}

async fn admin_unlock(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminUnlockRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.access").await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes acceso al panel de administración.",
        );
    }
    if req.password.is_empty() || !verify_password(&req.password, &actor.password_hash) {
        let _ = state
            .db
            .audit(Some(actor.id), "admin_unlock_failed", None, None)
            .await;
        return json_err(StatusCode::UNAUTHORIZED, "Contraseña incorrecta.");
    }
    let ttl_secs = (state.cfg.admin_unlock_ttl_minutes * 60).max(60);
    let now_epoch = chrono::Utc::now().timestamp();
    let key = bearer_admin_unlock_key(&headers, actor.id);
    {
        let mut unlocks = state.admin_unlocks.lock().await;
        unlocks.retain(|_, v| v.expires_at > now_epoch);
        unlocks.insert(
            key,
            crate::AdminUnlock {
                user_id: actor.id,
                expires_at: now_epoch + ttl_secs,
            },
        );
    }
    let _ = state
        .db
        .audit(Some(actor.id), "admin_unlock_ok", None, None)
        .await;
    Json(AdminUnlockResponse {
        ttl_seconds: ttl_secs,
    })
    .into_response()
}

async fn admin_lock(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Ok(actor) = require_bearer_user(&state, &headers).await {
        let key = bearer_admin_unlock_key(&headers, actor.id);
        let mut unlocks = state.admin_unlocks.lock().await;
        unlocks.remove(&key);
    }
    StatusCode::NO_CONTENT.into_response()
}

// ===================== Admin =====================

async fn admin_overview(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.access").await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes acceso al panel de administración.",
        );
    }

    let (owner_count, admin_count, staff_count, user_count) =
        state.db.count_users_by_role().await.unwrap_or((0, 0, 0, 0));
    let total_users = owner_count + admin_count + staff_count + user_count;
    let webs_raw = state.db.list_all_webs().await.unwrap_or_default();
    let audit_total = state.db.count_audit_entries().await.unwrap_or(0);
    let visits_7d = state.db.total_visits_in_days(7).await.unwrap_or(0);

    let users_raw = state.db.list_users().await.unwrap_or_default();
    let mut users = Vec::with_capacity(users_raw.len());
    for u in users_raw {
        users.push(AdminUserDto {
            id: u.id,
            username: u.username.clone(),
            display: u.display(),
            email: u.email.clone(),
            role: u.role.clone(),
            status: u.status.clone(),
            last_login: u
                .last_login_at
                .map(|d| d.format("%d/%m/%Y %H:%M").to_string())
                .unwrap_or_else(|| "—".into()),
        });
    }

    let webs = webs_raw
        .iter()
        .map(|w| AdminWebDto {
            id: w.id,
            slug: w.slug.clone(),
            name: w.name.clone(),
            icon: w.icon_emoji(),
            is_active: w.is_active != 0,
            is_public: w.is_public != 0,
            tag: w.tag_label().to_string(),
            is_system: crate::handlers::admin::is_system_slug(&w.slug),
            is_core: crate::handlers::admin::is_core_slug(&w.slug),
            is_custom: w.is_custom != 0,
            has_html: w.html_content.as_deref().is_some_and(|h| !h.is_empty()),
            url: w.url.clone(),
            html_content: w.html_content.clone().unwrap_or_default(),
            tag_raw: w.tag.clone().unwrap_or_else(|| "activo".to_string()),
            tag_message: w.tag_message.clone().unwrap_or_default(),
            tag_opens_at: w
                .tag_opens_at
                .map(|d| d.format("%Y-%m-%dT%H:%M").to_string())
                .unwrap_or_default(),
        })
        .collect();

    let audit_raw = state
        .db
        .list_audit_entries(40, 0)
        .await
        .unwrap_or_default();
    let mut audit = Vec::with_capacity(audit_raw.len());
    for a in audit_raw {
        let username = match a.user_id {
            Some(uid) => state
                .db
                .find_user_by_id(uid)
                .await
                .ok()
                .flatten()
                .map(|u| u.username)
                .unwrap_or_else(|| format!("#{uid}")),
            None => "sistema".into(),
        };
        audit.push(AdminAuditDto {
            id: a.id,
            username,
            action: a.action,
            detail: a.detail.unwrap_or_default(),
            created_at: a.created_at.format("%d/%m %H:%M").to_string(),
        });
    }

    Json(AdminOverviewDto {
        total_users,
        owner_count,
        admin_count,
        staff_count,
        user_count,
        web_count: webs_raw.len() as i64,
        audit_total,
        visits_7d,
        users,
        webs,
        audit,
    })
    .into_response()
}

async fn admin_set_role(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<AdminRoleRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let req_role = if req.role == "user" {
        "usuario"
    } else {
        req.role.as_str()
    };
    if !is_role(req_role) {
        return json_err(StatusCode::BAD_REQUEST, "Rol inválido.");
    }
    let Some(target) = state.db.find_user_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    if !state.db.user_has_perm(&actor, "users.role.change").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    if target.id == actor.id && target.role == "owner" && req_role != "owner" {
        return json_err(StatusCode::FORBIDDEN, "No puedes quitarte el rol Owner.");
    }
    if req_role == "owner" && actor.role != "owner" {
        return json_err(StatusCode::FORBIDDEN, "Solo el Owner puede asignar Owner.");
    }
    if actor.role != "owner" {
        let actor_rid = match actor.role_id {
            Some(rid) => Some(rid),
            None => state.db.role_id_by_key(&actor.role).await.ok().flatten(),
        };
        let target_rid = match target.role_id {
            Some(rid) => Some(rid),
            None => state.db.role_id_by_key(&target.role).await.ok().flatten(),
        };
        let allowed = match (actor_rid, target_rid) {
            (Some(ar_id), Some(tr_id)) => {
                match (state.db.get_role(ar_id).await, state.db.get_role(tr_id).await) {
                    (Ok(Some(ar)), Ok(Some(tr))) => {
                        crate::handlers::roles::can_act_on_role(&actor, &ar, &target, &tr)
                    }
                    _ => actor.can_act_on(&target, ActionOnUser::ChangeRole),
                }
            }
            _ => actor.can_act_on(&target, ActionOnUser::ChangeRole),
        };
        if !allowed {
            return json_err(StatusCode::FORBIDDEN, "No autorizado.");
        }
    }
    if let Err(e) = state.db.set_user_role(id, req_role).await {
        return json_err(StatusCode::BAD_REQUEST, format!("Error cambiando rol: {e}"));
    }
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "role_change",
            Some(&format!("{} -> {} (id={id})", target.username, req_role)),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_ban_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<AdminBanRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let Some(target) = state.db.find_user_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    let perm = if req.permanent {
        "users.ban.permanent"
    } else {
        "users.ban.temporary"
    };
    let act = if req.permanent {
        ActionOnUser::BanPermanent
    } else {
        ActionOnUser::BanTemporary
    };
    if !state.db.user_has_perm(&actor, perm).await || !actor.can_act_on(&target, act) {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let reason = if req.reason.trim().is_empty() {
        None
    } else {
        Some(req.reason.trim())
    };
    let _ = state
        .db
        .create_ban(id, actor.id, reason, req.permanent, req.duration_hours)
        .await;
    let _ = state.db.set_user_status(id, "banned").await;
    let _ = state.db.revoke_all_user_sessions(id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "user_ban",
            Some(&format!("{} (id={id})", target.username)),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_unban_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let Some(target) = state.db.find_user_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    if !state.db.user_has_perm(&actor, "users.unban").await
        || !actor.can_act_on(&target, ActionOnUser::BanTemporary)
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let now = chrono::Utc::now();
    let _ = sqlx::query(
        "UPDATE user_bans SET revoked_at = ? WHERE user_id = ? AND revoked_at IS NULL",
    )
    .bind(now)
    .bind(id)
    .execute(&state.db.pool)
    .await;
    let _ = sqlx::query(
        "UPDATE user_suspensions SET revoked_at = ? WHERE user_id = ? AND revoked_at IS NULL",
    )
    .bind(now)
    .bind(id)
    .execute(&state.db.pool)
    .await;
    let _ = state.db.set_user_status(id, "active").await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "user_unban",
            Some(&format!("{} (id={id})", target.username)),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_force_logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let Some(target) = state.db.find_user_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    if !state.db.user_has_perm(&actor, "users.force_logout").await
        || !actor.can_act_on(&target, ActionOnUser::ForceLogout)
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.revoke_all_user_sessions(id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "force_logout",
            Some(&format!("{} (id={id})", target.username)),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_toggle_web(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "webs.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(w) = state.db.get_web_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Sección no encontrada.");
    };
    let next = w.is_active == 0;
    let _ = state.db.set_web_active(id, next).await;
    Json(serde_json::json!({ "ok": true, "is_active": next })).into_response()
}

// ===================== Recuperación, Vinculación, Correo y Chat Edit/Delete =====================

async fn auth_recover(
    State(state): State<AppState>,
    Json(req): Json<RecoverRequest>,
) -> Response {
    let email = req.email.trim().to_string();
    if let Err(e) = validate_email(&email) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    let info_msg = "Si el email existe, recibirás instrucciones de recuperación.";
    let Some(user) = state.db.find_user_by_email(&email).await.ok().flatten() else {
        return Json(RecoverResponse {
            ok: true,
            info: info_msg.to_string(),
            dev_token: None,
        })
        .into_response();
    };

    let Ok(token) = state.db.create_recovery_token(user.id).await else {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo generar el token de recuperación.",
        );
    };

    let base = state.cfg.public_url.trim_end_matches('/');
    let link = format!("{base}/reset?token={token}");
    let cancel_link = format!("{base}/reset/cancel?token={token}");
    let internal_email = state.db.primary_verified_email(user.id).await.ok().flatten();

    if let (Some(client), Some(to)) = (state.aethramail.as_ref().as_ref(), &internal_email) {
        let body = format!(
            "Recuperación de contraseña — Aethravox Studios\n\n\
             Recibimos una solicitud para cambiar la contraseña de tu cuenta.\n\n\
             ➜ Token de recuperación: {token}\n\
             ➜ Enlace web: {link}\n\
             ➜ ¿No fuiste tú? Anula el enlace: {cancel_link}\n\n\
             El token expira en 30 minutos.\n\n— Aethravox Studios"
        );
        let _ = client
            .send_email(to.as_str(), "Recuperación de contraseña — Aethravox", &body)
            .await;
        return Json(RecoverResponse {
            ok: true,
            info: format!("{info_msg} Enviado a tu correo interno {to}."),
            dev_token: None,
        })
        .into_response();
    }

    Json(RecoverResponse {
        ok: true,
        info: format!("{info_msg} (Modo dev: usa el token mostrado abajo)"),
        dev_token: Some(token),
    })
    .into_response()
}

async fn auth_reset(
    State(state): State<AppState>,
    Json(req): Json<ResetPasswordRequest>,
) -> Response {
    let tok = req.token.trim();
    if tok.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Token de recuperación requerido.");
    }
    if let Err(e) = validate_password(&req.new_password) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    match state.db.consume_recovery_token(tok).await {
        Ok(Some(user_id)) => {
            if state
                .db
                .update_password(user_id, &req.new_password)
                .await
                .is_err()
            {
                return json_err(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Error al actualizar la contraseña.",
                );
            }
            let _ = state
                .db
                .audit(Some(user_id), "password_reset", Some("desktop"), None)
                .await;
            Json(serde_json::json!({ "ok": true })).into_response()
        }
        _ => json_err(
            StatusCode::BAD_REQUEST,
            "Token inválido, expirado o ya utilizado.",
        ),
    }
}

async fn link_code(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.cleanup_link_codes().await;
    match state.db.create_link_code(user.id).await {
        Ok((code, numeric_code, expires)) => Json(LinkCodeDto {
            code,
            numeric_code,
            expires_at: expires.format("%H:%M:%S UTC").to_string(),
            target_username: user.username,
        })
        .into_response(),
        Err(_) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo generar el código de vinculación.",
        ),
    }
}

async fn link_consume(
    State(state): State<AppState>,
    Json(req): Json<LinkConsumeRequest>,
) -> Response {
    let normalized: String = req
        .code
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect::<String>()
        .to_uppercase();
    if normalized.is_empty() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Introduce el código de 6 dígitos o token de vinculación.",
        );
    }
    let Some(link) = state
        .db
        .find_active_link_code(&normalized)
        .await
        .ok()
        .flatten()
    else {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Código inválido, usado o expirado (dura 60 s).",
        );
    };

    let device_name = req
        .device_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(80).collect::<String>())
        .unwrap_or_else(|| "Cliente Nativo".to_string());

    let Ok((token, _)) = state
        .db
        .create_linked_session(link.user_id, link.user_id, Some(&device_name))
        .await
    else {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error creando la sesión vinculada.",
        );
    };

    let won = state
        .db
        .consume_link_code(&link.code, &token)
        .await
        .unwrap_or(false);
    if !won {
        let _ = state.db.revoke_session_by_token(&token).await;
        return json_err(
            StatusCode::CONFLICT,
            "Ese código ya fue usado por otro dispositivo.",
        );
    }

    let Some(user) = state.db.find_user_by_id(link.user_id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    let _ = state
        .db
        .audit(
            Some(user.id),
            "device_linked",
            Some(&format!("desktop device={device_name}")),
            None,
        )
        .await;
    let summary = build_user_summary(&state, &user).await;
    Json(AuthSuccess {
        token,
        user: summary,
    })
    .into_response()
}

async fn chat_edit_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(msg_id): Path<i64>,
    Json(req): Json<EditMessageRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let new_body = req.body.trim();
    if new_body.is_empty() || new_body.chars().count() > 4000 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "El mensaje debe tener entre 1 y 4000 caracteres.",
        );
    }
    match state.db.edit_message(msg_id, user.id, new_body).await {
        Ok(true) => Json(serde_json::json!({ "ok": true })).into_response(),
        Ok(false) => json_err(
            StatusCode::FORBIDDEN,
            "No puedes editar este mensaje (solo autor y máx. 15 min).",
        ),
        Err(_) => json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error editando mensaje."),
    }
}

async fn chat_delete_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(msg_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    match state.db.soft_delete_message(msg_id, user.id).await {
        Ok(true) => Json(serde_json::json!({ "ok": true })).into_response(),
        Ok(false) => json_err(
            StatusCode::FORBIDDEN,
            "No puedes borrar este mensaje (solo autor y máx. 30 min).",
        ),
        Err(_) => json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error borrando mensaje."),
    }
}

async fn profile_logout_all(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.revoke_all_user_sessions(user.id).await;
    let _ = state
        .db
        .audit(Some(user.id), "logout_all", Some("desktop"), None)
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn build_emails_payload(state: &AppState, user_id: i64) -> EmailsPayload {
    let rows = state.db.list_user_emails(user_id).await.unwrap_or_default();
    let emails = rows
        .into_iter()
        .map(|e| UserEmailDto {
            id: e.id,
            email: e.email.clone(),
            verified: e.is_verified(),
            is_primary: e.is_primary != 0,
        })
        .collect();
    let aethramail_url = crate::handlers::correo::resolve_aethramail_url(state).await;
    EmailsPayload {
        emails,
        aethramail_url,
    }
}

async fn emails_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    Json(build_emails_payload(&state, user.id).await).into_response()
}

async fn emails_request(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<EmailRequestBody>,
) -> Response {
    use rand::RngCore;
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let email = req.email.trim().to_string();
    if let Err(err) = validate_email(&email) {
        return json_err(StatusCode::BAD_REQUEST, err);
    }
    if state
        .db
        .user_email_exists(user.id, &email)
        .await
        .unwrap_or(false)
        && state
            .db
            .user_email_is_verified(user.id, &email)
            .await
            .unwrap_or(false)
    {
        return json_err(
            StatusCode::CONFLICT,
            "Ese correo ya está vinculado y verificado.",
        );
    }
    let Some(client) = state.aethramail.as_ref().as_ref() else {
        return json_err(
            StatusCode::SERVICE_UNAVAILABLE,
            "El servicio AethraMail no está disponible en este servidor.",
        );
    };

    let mut buf = [0u8; 4];
    rand::rngs::OsRng.fill_bytes(&mut buf);
    let code = format!("{:08}", u32::from_le_bytes(buf) % 100_000_000);
    let expires = chrono::Utc::now() + chrono::Duration::minutes(15);

    if state
        .db
        .create_email_change_request(user.id, &email, &code, expires)
        .await
        .is_err()
    {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error guardando solicitud de verificación.",
        );
    }

    let body = format!(
        "Verificación de correo — Aethravox Studios\n\n\
         Tu código de verificación (8 dígitos): {code}\n\n\
         Introdúcelo en Ajustes → Correo Interno. Expira en 15 minutos.\n\n— Aethravox Studios"
    );
    match client
        .send_email(&email, "Código de verificación — Aethravox", &body)
        .await
    {
        Ok(_) => Json(serde_json::json!({
            "ok": true,
            "message": format!("Código de 8 dígitos enviado a {email}.")
        }))
        .into_response(),
        Err(_) => json_err(
            StatusCode::BAD_REQUEST,
            "No se pudo enviar el código. ¿Existe ese correo en AethraMail?",
        ),
    }
}

async fn emails_verify(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<EmailVerifyBody>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let email = req.email.trim().to_string();
    let code = req.code.trim().to_string();
    if code.len() != 8 || !code.chars().all(|c| c.is_ascii_digit()) {
        return json_err(StatusCode::BAD_REQUEST, "El código debe ser de 8 dígitos.");
    }
    match state.db.find_valid_email_change(user.id, &code).await {
        Ok(Some((req_id, new_email))) => {
            if new_email != email {
                return json_err(
                    StatusCode::BAD_REQUEST,
                    "Ese código no corresponde a ese correo.",
                );
            }
            let _ = state.db.consume_email_change(req_id).await;
            if state
                .db
                .add_verified_user_email(user.id, &email)
                .await
                .is_err()
            {
                return json_err(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Error al vincular el correo.",
                );
            }
            let _ = state
                .db
                .audit(Some(user.id), "email_linked", Some(&email), None)
                .await;
            Json(build_emails_payload(&state, user.id).await).into_response()
        }
        _ => json_err(
            StatusCode::BAD_REQUEST,
            "Código incorrecto, expirado o ya utilizado.",
        ),
    }
}

async fn emails_set_primary(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<EmailIdBody>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.set_primary_user_email(user.id, req.email_id).await;
    Json(build_emails_payload(&state, user.id).await).into_response()
}

async fn emails_remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<EmailIdBody>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.remove_user_email(user.id, req.email_id).await;
    Json(build_emails_payload(&state, user.id).await).into_response()
}

// ===================== Gestión de Grupos (Chat) =====================

async fn build_group_manage_dto(
    state: &AppState,
    conv_id: i64,
    viewer_id: i64,
) -> Result<ChatGroupManageDto, Response> {
    if !state.db.is_conversation_member(conv_id, viewer_id).await {
        return Err(json_err(
            StatusCode::FORBIDDEN,
            "No eres miembro de esta conversación.",
        ));
    }
    let Some(conv) = state.db.get_conversation(conv_id).await.ok().flatten() else {
        return Err(json_err(StatusCode::NOT_FOUND, "Conversación no encontrada."));
    };
    if conv.conv_type == "dm" {
        return Err(json_err(
            StatusCode::BAD_REQUEST,
            "Solo los grupos tienen administración de miembros y rangos.",
        ));
    }

    let owner_id = conv.owner_id.unwrap_or(conv.created_by);
    let mut ranks_raw = state
        .db
        .list_conversation_ranks(conv_id)
        .await
        .unwrap_or_default();
    if ranks_raw.is_empty() {
        let _ = state.db.create_default_ranks(conv_id, owner_id).await;
        ranks_raw = state
            .db
            .list_conversation_ranks(conv_id)
            .await
            .unwrap_or_default();
    }

    let my_rank = state
        .db
        .get_member_rank(conv_id, viewer_id)
        .await
        .ok()
        .flatten();
    let is_owner =
        owner_id == viewer_id || my_rank.as_ref().map(|r| r.is_owner_rank != 0).unwrap_or(false);

    let ranks: Vec<ChatGroupRankDto> = ranks_raw
        .into_iter()
        .map(|r| ChatGroupRankDto {
            id: r.id,
            name: r.name,
            color: r.color.unwrap_or_else(|| "#888888".into()),
            position: r.position,
            is_owner_rank: r.is_owner_rank != 0,
            can_send_messages: r.can_send_messages != 0,
            can_add_members: r.can_add_members != 0,
            can_edit_group_info: r.can_edit_group_info != 0,
            can_delete_messages: r.can_delete_messages != 0,
            can_remove_members: r.can_remove_members != 0,
            can_manage_ranks: r.can_manage_ranks != 0,
            can_assign_ranks: r.can_assign_ranks != 0,
            can_pin_messages: r.can_pin_messages != 0,
            can_transfer_ownership: r.can_transfer_ownership != 0,
        })
        .collect();

    let member_ids = state
        .db
        .get_conversation_members(conv_id)
        .await
        .unwrap_or_default();
    let mut members = Vec::with_capacity(member_ids.len());
    for mid in member_ids {
        if let Ok(Some(u)) = state.db.find_user_by_id(mid).await {
            let r = state.db.get_member_rank(conv_id, mid).await.ok().flatten();
            let rank_id = r.as_ref().map(|x| x.id).unwrap_or(0);
            let rank_name = r
                .as_ref()
                .map(|x| x.name.clone())
                .unwrap_or_else(|| "Miembro".into());
            let rank_color = r
                .as_ref()
                .and_then(|x| x.color.clone())
                .unwrap_or_else(|| "#888888".into());
            let member_is_owner =
                mid == owner_id || r.as_ref().map(|x| x.is_owner_rank != 0).unwrap_or(false);
            members.push(ChatGroupMemberDto {
                user_id: u.id,
                username: u.username.clone(),
                display: u.display(),
                rank_id,
                rank_name,
                rank_color,
                is_owner: member_is_owner,
            });
        }
    }

    Ok(ChatGroupManageDto {
        conversation_id: conv.id,
        name: conv.name.unwrap_or_else(|| "Grupo".into()),
        description: conv.description.unwrap_or_default(),
        image_url: conv.image_url.unwrap_or_default(),
        is_group: conv.conv_type != "dm",
        owner_id,
        my_user_id: viewer_id,
        can_add_members: is_owner
            || my_rank
                .as_ref()
                .map(|r| r.can_add_members != 0)
                .unwrap_or(false),
        can_edit_group_info: is_owner
            || my_rank
                .as_ref()
                .map(|r| r.can_edit_group_info != 0)
                .unwrap_or(false),
        can_remove_members: is_owner
            || my_rank
                .as_ref()
                .map(|r| r.can_remove_members != 0)
                .unwrap_or(false),
        can_manage_ranks: is_owner
            || my_rank
                .as_ref()
                .map(|r| r.can_manage_ranks != 0)
                .unwrap_or(false),
        can_assign_ranks: is_owner
            || my_rank
                .as_ref()
                .map(|r| r.can_assign_ranks != 0)
                .unwrap_or(false),
        can_transfer_ownership: is_owner
            || my_rank
                .as_ref()
                .map(|r| r.can_transfer_ownership != 0)
                .unwrap_or(false),
        members,
        ranks,
    })
}

async fn chat_group_manage(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(dto) => Json(dto).into_response(),
        Err(resp) => resp,
    }
}

async fn chat_group_update_info(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
    Json(req): Json<UpdateGroupInfoRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if !info.can_edit_group_info {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para editar la información del grupo.",
        );
    }
    let name = req.name.trim();
    if name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El nombre del grupo es obligatorio.");
    }
    let desc = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let _ = sqlx::query("UPDATE conversations SET name = ?, description = ? WHERE id = ?")
        .bind(name)
        .bind(desc)
        .bind(conv_id)
        .execute(&state.db.pool)
        .await;
    match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(dto) => Json(dto).into_response(),
        Err(resp) => resp,
    }
}

async fn chat_group_leave(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if info.owner_id == user.id && info.members.len() > 1 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Eres el propietario del grupo. Transfiere el ownership antes de salir.",
        );
    }
    let _ = sqlx::query("DELETE FROM conversation_members WHERE conversation_id = ? AND user_id = ?")
        .bind(conv_id)
        .bind(user.id)
        .execute(&state.db.pool)
        .await;
    Json(serde_json::json!({ "ok": true, "conversation_id": conv_id })).into_response()
}

async fn chat_group_add_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
    Json(req): Json<AddGroupMemberRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if !info.can_add_members {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para añadir miembros al grupo.",
        );
    }
    let uname = req.username.trim().trim_start_matches('@');
    let Some(target) = state.db.find_user_by_username(uname).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    if state.db.is_conversation_member(conv_id, target.id).await {
        return json_err(StatusCode::CONFLICT, "Ese usuario ya pertenece al grupo.");
    }
    let _ = state.db.add_conversation_member(conv_id, target.id).await;
    if let Some(default_rank) = info.ranks.iter().find(|r| !r.is_owner_rank && r.name == "Miembro")
        .or_else(|| info.ranks.iter().find(|r| !r.is_owner_rank))
    {
        let _ = state
            .db
            .set_member_rank(conv_id, target.id, default_rank.id)
            .await;
    }
    match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(dto) => Json(dto).into_response(),
        Err(resp) => resp,
    }
}

async fn chat_group_remove_member(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((conv_id, target_id)): Path<(i64, i64)>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if !info.can_remove_members {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para expulsar miembros.",
        );
    }
    if target_id == info.owner_id {
        return json_err(
            StatusCode::BAD_REQUEST,
            "No puedes expulsar al propietario del grupo.",
        );
    }
    let _ = sqlx::query("DELETE FROM conversation_members WHERE conversation_id = ? AND user_id = ?")
        .bind(conv_id)
        .bind(target_id)
        .execute(&state.db.pool)
        .await;
    match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(dto) => Json(dto).into_response(),
        Err(resp) => resp,
    }
}

async fn chat_group_assign_rank(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
    Json(req): Json<AssignMemberRankRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if !info.can_assign_ranks {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para asignar rangos.",
        );
    }
    if !state.db.is_conversation_member(conv_id, req.user_id).await {
        return json_err(StatusCode::NOT_FOUND, "Miembro no encontrado en el grupo.");
    }
    if !info.ranks.iter().any(|r| r.id == req.rank_id) {
        return json_err(StatusCode::BAD_REQUEST, "Rango inválido para este grupo.");
    }
    let _ = state
        .db
        .set_member_rank(conv_id, req.user_id, req.rank_id)
        .await;
    match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(dto) => Json(dto).into_response(),
        Err(resp) => resp,
    }
}

async fn chat_group_create_rank(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
    Json(req): Json<CreateGroupRankRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if !info.can_manage_ranks {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para gestionar rangos.",
        );
    }
    let name = req.name.trim();
    if name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El nombre del rango es obligatorio.");
    }
    let color = req
        .color
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let _ = state
        .db
        .create_rank(
            conv_id,
            name,
            color,
            req.can_send_messages,
            req.can_add_members,
            req.can_edit_group_info,
            req.can_delete_messages,
            req.can_remove_members,
            req.can_manage_ranks,
            req.can_assign_ranks,
            req.can_pin_messages,
            req.can_transfer_ownership,
        )
        .await;
    match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(dto) => Json(dto).into_response(),
        Err(resp) => resp,
    }
}

async fn chat_group_delete_rank(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((conv_id, rank_id)): Path<(i64, i64)>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if !info.can_manage_ranks {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para eliminar rangos.",
        );
    }
    if !info.ranks.iter().any(|r| r.id == rank_id) {
        return json_err(StatusCode::NOT_FOUND, "Rango no encontrado.");
    }
    match state.db.delete_rank(rank_id).await {
        Ok(true) => match build_group_manage_dto(&state, conv_id, user.id).await {
            Ok(dto) => Json(dto).into_response(),
            Err(resp) => resp,
        },
        Ok(false) => json_err(
            StatusCode::BAD_REQUEST,
            "No se puede eliminar: miembros lo usan o es el rango Owner.",
        ),
        Err(_) => json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error eliminando rango."),
    }
}

async fn chat_group_transfer_ownership(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
    Json(req): Json<TransferGroupOwnershipRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if !info.can_transfer_ownership {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para transferir el ownership.",
        );
    }
    if !state
        .db
        .is_conversation_member(conv_id, req.new_owner_id)
        .await
    {
        return json_err(StatusCode::NOT_FOUND, "El nuevo propietario debe ser miembro.");
    }
    let _ = state.db.transfer_ownership(conv_id, req.new_owner_id).await;
    if req.new_owner_id != user.id {
        if let Some(fallback_rank) = info
            .ranks
            .iter()
            .find(|r| !r.is_owner_rank && r.name == "Admin")
            .or_else(|| info.ranks.iter().find(|r| !r.is_owner_rank))
        {
            let _ = state
                .db
                .set_member_rank(conv_id, user.id, fallback_rank.id)
                .await;
        }
    }
    match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(dto) => Json(dto).into_response(),
        Err(resp) => resp,
    }
}

// ===================== Admin Extendido (Bans IP, Config, Suspensión, Eliminar) =====================

async fn admin_suspend_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<SuspendUserRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let Some(target) = state.db.find_user_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    if !state.db.user_has_perm(&actor, "users.suspend").await
        || !actor.can_act_on(&target, ActionOnUser::Suspend)
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let hours = req.duration_hours.max(1);
    let reason = if req.reason.trim().is_empty() {
        None
    } else {
        Some(req.reason.trim())
    };
    let _ = state
        .db
        .create_suspension(id, actor.id, reason, hours)
        .await;
    let _ = state.db.set_user_status(id, "suspended").await;
    let _ = state.db.revoke_all_user_sessions(id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "user_suspend",
            Some(&format!("{} (id={id}) {}h", target.username, hours)),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_delete_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let Some(target) = state.db.find_user_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    if target.role == "owner" {
        return json_err(
            StatusCode::FORBIDDEN,
            "No se puede eliminar la cuenta del Owner.",
        );
    }
    if !state.db.user_has_perm(&actor, "users.delete").await
        || !actor.can_act_on(&target, ActionOnUser::Delete)
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.delete_user(id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "user_delete",
            Some(&format!("{} (id={id})", target.username)),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_ip_bans_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "ip_bans.view").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado para ver bans de IP.");
    }

    let active_raw = state.db.list_active_ip_bans().await.unwrap_or_default();
    let history_raw = state.db.list_ip_bans_history(50).await.unwrap_or_default();

    let mut admin_names: HashMap<i64, String> = HashMap::new();
    for b in active_raw.iter().chain(history_raw.iter()) {
        if let Some(uid) = b.banned_by {
            if !admin_names.contains_key(&uid) {
                if let Ok(Some(u)) = state.db.find_user_by_id(uid).await {
                    admin_names.insert(uid, u.username);
                }
            }
        }
    }

    let map_ban = |b: crate::models::IpBan| IpBanDto {
        id: b.id,
        ip: b.ip,
        reason: b.reason,
        banned_by_username: b.banned_by.and_then(|id| admin_names.get(&id).cloned()),
        created_at: b.created_at.format("%d/%m/%Y %H:%M").to_string(),
        expires_at: b
            .expires_at
            .map(|dt| dt.format("%d/%m/%Y %H:%M").to_string())
            .unwrap_or_else(|| "Permanente".into()),
        is_permanent: b.expires_at.is_none(),
        revoked: b.revoked_at.is_some(),
    };

    Json(AdminIpBansPayload {
        active: active_raw.into_iter().map(&map_ban).collect(),
        history: history_raw.into_iter().map(map_ban).collect(),
    })
    .into_response()
}

async fn admin_ip_bans_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateIpBanRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "ip_bans.create").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado para crear bans de IP.");
    }
    let ip = req.ip.trim().to_string();
    let reason = req.reason.trim().to_string();
    if ip.is_empty() || reason.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "La IP y el motivo son obligatorios.");
    }
    let expires_at = if req.permanent {
        None
    } else {
        let hours = req.duration_hours.unwrap_or(24).max(1);
        Some(chrono::Utc::now() + chrono::Duration::hours(hours))
    };
    let _ = state
        .db
        .ban_ip(&ip, &reason, Some(actor.id), expires_at)
        .await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "ip_ban_created",
            Some(&format!("ip={ip} reason={reason}")),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_ip_bans_revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(ban_id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "ip_bans.revoke").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado para revocar bans de IP.");
    }
    let _ = state.db.revoke_ip_ban(ban_id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "ip_ban_revoked",
            Some(&format!("ban_id={ban_id}")),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn build_system_config_dto(state: &AppState) -> SystemConfigDto {
    let entries = state.db.list_config().await.unwrap_or_default();
    let map: HashMap<String, String> = entries
        .into_iter()
        .map(|c| (c.key, c.value))
        .collect();
    SystemConfigDto {
        studio_name: map.get("studio_name").cloned().unwrap_or_default(),
        foundation_date: map.get("foundation_date").cloned().unwrap_or_default(),
        allow_public_register: map
            .get("allow_public_register")
            .map(|s| s == "1")
            .unwrap_or(true),
        default_role: map
            .get("default_role")
            .cloned()
            .unwrap_or_else(|| "usuario".into()),
        maintenance_mode: map
            .get("maintenance_mode")
            .map(|s| s == "1")
            .unwrap_or(false),
    }
}

async fn admin_config_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "config.edit").await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No autorizado para editar la configuración del sistema.",
        );
    }
    Json(build_system_config_dto(&state).await).into_response()
}

async fn admin_config_set(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SystemConfigDto>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "config.edit").await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No autorizado para editar la configuración del sistema.",
        );
    }
    let studio_name = if req.studio_name.trim().is_empty() {
        "Aethravox Studios"
    } else {
        req.studio_name.trim()
    };
    let _ = state
        .db
        .set_config("studio_name", studio_name, actor.id)
        .await;
    let _ = state
        .db
        .set_config("foundation_date", req.foundation_date.trim(), actor.id)
        .await;
    let _ = state
        .db
        .set_config(
            "allow_public_register",
            if req.allow_public_register { "1" } else { "0" },
            actor.id,
        )
        .await;
    if is_role(req.default_role.trim()) {
        let _ = state
            .db
            .set_config("default_role", req.default_role.trim(), actor.id)
            .await;
    }
    let _ = state
        .db
        .set_config(
            "maintenance_mode",
            if req.maintenance_mode { "1" } else { "0" },
            actor.id,
        )
        .await;
    let _ = state
        .db
        .audit(Some(actor.id), "config_update", Some("system_config"), None)
        .await;
    Json(build_system_config_dto(&state).await).into_response()
}

async fn docs_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "docs.delete").await
        && !state.db.user_has_perm(&actor, "admin.access").await
    {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para eliminar documentos.",
        );
    }
    let Some(doc) = state.db.get_document(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Documento no encontrado.");
    };
    let _ = std::fs::remove_file(&doc.file_path);
    if let Some(p) = &doc.preview_path {
        if !p.is_empty() {
            let _ = std::fs::remove_file(p);
        }
    }
    let _ = state.db.delete_document(id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "doc_delete",
            Some(&format!("id={} {}", id, doc.title)),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

// ===================== aexTube Subida Nativa (JSON + Base64) =====================

async fn aextube_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UploadVideoRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let title = req.title.trim().to_string();
    if title.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El título es obligatorio.");
    }
    let bytes = match base64_decode(&req.data_base64) {
        Ok(b) => b,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    if bytes.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El archivo de vídeo está vacío.");
    }
    if bytes.len() > 20 * 1024 * 1024 {
        return json_err(
            StatusCode::PAYLOAD_TOO_LARGE,
            "El vídeo supera el límite de 20 MB.",
        );
    }

    let lower_name = req.filename.to_lowercase();
    let ct_lower = req.content_type.to_lowercase();
    let ext = if ct_lower.contains("webm") || lower_name.ends_with(".webm") {
        "webm"
    } else if ct_lower.contains("quicktime") || lower_name.ends_with(".mov") {
        "mov"
    } else if ct_lower.contains("ogg") || lower_name.ends_with(".ogv") || lower_name.ends_with(".ogg")
    {
        "ogv"
    } else {
        "mp4"
    };
    let mime_type = if req.content_type.trim().is_empty() {
        match ext {
            "webm" => "video/webm".to_string(),
            "mov" => "video/quicktime".to_string(),
            "ogv" => "video/ogg".to_string(),
            _ => "video/mp4".to_string(),
        }
    } else {
        req.content_type.clone()
    };

    if std::fs::create_dir_all("data/aextube").is_err() {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo preparar la carpeta multimedia.",
        );
    }
    let filename = format!("{}.{}", crate::db::random_hex(12), ext);
    let disk_path = format!("data/aextube/{filename}");
    if std::fs::write(&disk_path, &bytes).is_err() {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo guardar el vídeo en el servidor.",
        );
    }

    let public_url = format!("/aextube/media/{filename}");
    let author = user.display();
    let size_bytes = bytes.len() as i64;
    let desc = req.description.trim().to_string();

    let res = sqlx::query_scalar::<_, i64>(
        "INSERT INTO aextube_videos (user_id, author, title, description, is_short, file_path, mime_type, size_bytes)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)
         RETURNING id",
    )
    .bind(user.id)
    .bind(&author)
    .bind(&title)
    .bind(&desc)
    .bind(req.is_short as i64)
    .bind(&public_url)
    .bind(&mime_type)
    .bind(size_bytes)
    .fetch_one(&state.db.pool)
    .await;

    match res {
        Ok(_) => {
            let rows = crate::handlers::aextube::list_videos_for_user(&state, user.id).await;
            let out: Vec<VideoDto> = rows
                .into_iter()
                .map(|v| VideoDto {
                    id: v.id,
                    user_id: v.user_id,
                    author: v.author,
                    title: v.title,
                    description: v.description,
                    is_short: v.is_short,
                    file_path: v.file_path,
                    mime_type: v.mime_type,
                    size_bytes: v.size_bytes,
                    likes: v.likes,
                    dislikes: v.dislikes,
                    views: v.views,
                    created_at: v.created_at,
                    user_reaction: v.user_reaction,
                    subscribed: v.subscribed,
                    channel_subscribers: v.channel_subscribers,
                })
                .collect();
            Json(out).into_response()
        }
        Err(_) => {
            let _ = std::fs::remove_file(&disk_path);
            json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error registrando el vídeo en la base de datos.",
            )
        }
    }
}

// ===================== Helpers Batch 3 =====================

fn resolve_hex_color(raw: Option<&str>, fallback: &str) -> String {
    let (bg, _) = crate::role_color::parse_role_color(raw);
    if bg.starts_with('#') {
        return bg;
    }
    if let Some(r) = raw {
        if let Some(pos) = r.find('#') {
            let candidate: String = r[pos..]
                .chars()
                .take_while(|c| *c == '#' || c.is_ascii_hexdigit())
                .collect();
            if candidate.len() == 7 || candidate.len() == 4 {
                return candidate;
            }
        }
    }
    fallback.to_string()
}

fn image_ext_strict(content_type: &str, filename: &str) -> Option<&'static str> {
    match content_type.trim().to_ascii_lowercase().as_str() {
        "image/jpeg" | "image/jpg" => Some("jpg"),
        "image/png" => Some("png"),
        "image/gif" => Some("gif"),
        "image/webp" => Some("webp"),
        "image/bmp" => Some("bmp"),
        _ => {
            let lower = filename.trim().to_ascii_lowercase();
            match lower.rsplit_once('.').map(|(_, e)| e) {
                Some("jpg" | "jpeg") => Some("jpg"),
                Some("png") => Some("png"),
                Some("gif") => Some("gif"),
                Some("webp") => Some("webp"),
                Some("bmp") => Some("bmp"),
                _ => None,
            }
        }
    }
}

fn safe_chat_mime_to_ext(mime: &str, orig_name: &str) -> &'static str {
    match mime.trim().to_ascii_lowercase().as_str() {
        "image/jpeg" | "image/jpg" => return "jpg",
        "image/png" => return "png",
        "image/gif" => return "gif",
        "image/webp" => return "webp",
        "image/bmp" => return "bmp",
        "video/mp4" => return "mp4",
        "video/webm" => return "webm",
        "video/ogg" => return "ogv",
        "video/quicktime" => return "mov",
        "audio/mpeg" | "audio/mp3" => return "mp3",
        "audio/ogg" => return "oga",
        "audio/wav" | "audio/x-wav" => return "wav",
        "audio/webm" => return "weba",
        "audio/aac" => return "aac",
        "audio/mp4" => return "m4a",
        "application/pdf" => return "pdf",
        "application/zip" | "application/x-zip-compressed" => return "zip",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => return "docx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => return "xlsx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation" => return "pptx",
        "text/plain" => return "txt",
        "text/csv" => return "csv",
        "application/json" => return "json",
        "application/msword" => return "doc",
        "application/vnd.ms-excel" => return "xls",
        "application/vnd.ms-powerpoint" => return "ppt",
        _ => {}
    }
    let lower = orig_name.to_ascii_lowercase();
    let after_dot = lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    match after_dot {
        "jpg" | "jpeg" => "jpg",
        "png" => "png",
        "gif" => "gif",
        "webp" => "webp",
        "bmp" => "bmp",
        "mp4" | "m4v" => "mp4",
        "webm" => "webm",
        "ogv" => "ogv",
        "mov" => "mov",
        "mp3" | "ogg" => "mp3",
        "oga" => "oga",
        "wav" => "wav",
        "weba" => "weba",
        "aac" => "aac",
        "m4a" => "m4a",
        "pdf" => "pdf",
        "zip" => "zip",
        "txt" => "txt",
        "csv" => "csv",
        "json" => "json",
        "docx" => "docx",
        "xlsx" => "xlsx",
        "pptx" => "pptx",
        "doc" | "xls" | "ppt" => "doc",
        _ => "bin",
    }
}

// ===================== Avatar y Perfil Público =====================

async fn profile_avatar(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UploadAvatarRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };

    if req.remove {
        let _ = state.db.update_profile(user.id, None, None, Some("")).await;
        let _ = state
            .db
            .audit(Some(user.id), "avatar_removed", Some("desktop"), None)
            .await;
        return Json(serde_json::json!({ "ok": true, "avatar_url": "" })).into_response();
    }

    let bytes = match base64_decode(&req.data_base64) {
        Ok(b) => b,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    if bytes.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "La imagen está vacía.");
    }
    if bytes.len() > 5 * 1024 * 1024 {
        return json_err(
            StatusCode::PAYLOAD_TOO_LARGE,
            "La imagen supera el límite de 5 MB.",
        );
    }

    let Some(ext) = image_ext_strict(&req.content_type, &req.filename) else {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Formato no permitido. Usa PNG, JPG, GIF, WEBP o BMP.",
        );
    };

    let dir = "data/avatars";
    if std::fs::create_dir_all(dir).is_err() {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo preparar el directorio de avatares.",
        );
    }

    let temp_path = format!("{}/{}_temp.{}", dir, user.id, ext);
    let webp_path = format!("{}/{}.webp", dir, user.id);
    if std::fs::write(&temp_path, &bytes).is_err() {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "No se pudo guardar el avatar en disco.",
        );
    }

    let ts = chrono::Utc::now().timestamp();
    let cwebp = std::process::Command::new("cwebp")
        .arg("-q")
        .arg("80")
        .arg("-resize")
        .arg("400")
        .arg("0")
        .arg(&temp_path)
        .arg("-o")
        .arg(&webp_path)
        .output();

    let avatar_url = match cwebp {
        Ok(o) if o.status.success() => {
            let _ = std::fs::remove_file(&temp_path);
            format!("/avatars/{}.webp?v={}", user.id, ts)
        }
        _ => {
            let fallback = format!("{}/{}.{}", dir, user.id, ext);
            let _ = std::fs::rename(&temp_path, &fallback);
            let _ = std::fs::remove_file(&webp_path);
            format!("/avatars/{}.{}?v={}", user.id, ext, ts)
        }
    };

    let _ = state
        .db
        .update_profile(user.id, None, None, Some(&avatar_url))
        .await;
    let _ = state
        .db
        .audit(Some(user.id), "avatar_updated", Some("desktop"), None)
        .await;

    Json(serde_json::json!({ "ok": true, "avatar_url": avatar_url })).into_response()
}

async fn user_public_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(username): Path<String>,
) -> Response {
    let viewer = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let clean_uname = username.trim().trim_start_matches('@');
    let Ok(Some(user)) = state.db.find_user_by_username(clean_uname).await else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };

    if user.status != "active" && !state.db.user_has_perm(&viewer, "profile.view_suspended").await {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    }

    let to_public_title = |t: crate::models::Title| PublicTitleDto {
        id: t.id,
        name: t.name,
        effect: t.effect,
        description: t.description.unwrap_or_default(),
    };

    let primary_title = state
        .db
        .get_primary_title(user.id)
        .await
        .ok()
        .flatten()
        .map(to_public_title);

    let mut visible_titles = Vec::new();
    for tid in [user.visible_title_1, user.visible_title_2, user.visible_title_3]
        .into_iter()
        .flatten()
    {
        if let Ok(Some(t)) = state.db.get_title(tid).await {
            visible_titles.push(to_public_title(t));
        }
    }

    let (role_css_key, role_display) = state.db.role_display(&user).await;
    let role_colors = state.role_colors.snapshot();
    let role_color = role_colors
        .get(&role_css_key)
        .map(|e| resolve_hex_color(Some(&e.color), "#6b7280"))
        .unwrap_or_else(|| "#6b7280".to_string());

    let is_friend = if user.id == viewer.id {
        false
    } else {
        state.db.are_friends(viewer.id, user.id).await.unwrap_or(false)
    };

    Json(PublicProfileDto {
        id: user.id,
        username: user.username.clone(),
        display: user.display(),
        avatar_url: user.avatar(),
        role_display,
        role_color,
        bio: user.bio.clone().unwrap_or_default(),
        created_at: user.created_at.format("%d/%m/%Y").to_string(),
        is_self: user.id == viewer.id,
        is_friend,
        primary_title,
        visible_titles,
    })
    .into_response()
}

// ===================== Chat Multimedia, Info, Imagen de Grupo y Borrado Masivo =====================

async fn chat_upload_media(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
    Json(req): Json<UploadChatMediaRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.is_conversation_member(conv_id, user.id).await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No eres miembro de esta conversación.",
        );
    }
    if let Ok(Some(rank)) = state.db.get_member_rank(conv_id, user.id).await {
        if rank.can_send_messages == 0 {
            return json_err(
                StatusCode::FORBIDDEN,
                "No tienes permiso para enviar mensajes en este grupo.",
            );
        }
    }

    let bytes = match base64_decode(&req.data_base64) {
        Ok(b) => b,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    if bytes.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El archivo está vacío.");
    }

    let kind = req.kind.trim().to_ascii_lowercase();
    let hex_name = crate::db::random_hex(16);

    let body = if kind == "image" {
        if bytes.len() > 5 * 1024 * 1024 {
            return json_err(
                StatusCode::PAYLOAD_TOO_LARGE,
                "La imagen supera el límite de 5 MB.",
            );
        }
        let Some(ext) = image_ext_strict(&req.content_type, &req.filename) else {
            return json_err(
                StatusCode::BAD_REQUEST,
                "Formato de imagen no válido (usa PNG, JPG, GIF, WEBP o BMP).",
            );
        };
        let dir = "data/chat_images";
        if std::fs::create_dir_all(dir).is_err() {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error preparando carpeta de imágenes.",
            );
        }
        let orig_path = format!("{}/{}_orig.{}", dir, hex_name, ext);
        let webp_path = format!("{}/{}.webp", dir, hex_name);
        if std::fs::write(&orig_path, &bytes).is_err() {
            return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error guardando imagen.");
        }
        let cwebp = std::process::Command::new("cwebp")
            .arg("-q")
            .arg("80")
            .arg("-resize")
            .arg("1200")
            .arg("0")
            .arg(&orig_path)
            .arg("-o")
            .arg(&webp_path)
            .output();
        let final_filename = match cwebp {
            Ok(o) if o.status.success() => {
                let _ = std::fs::remove_file(&orig_path);
                format!("{}.webp", hex_name)
            }
            _ => {
                let fallback = format!("{}/{}.{}", dir, hex_name, ext);
                let _ = std::fs::rename(&orig_path, &fallback);
                format!("{}.{}", hex_name, ext)
            }
        };
        format!("[IMG]/chat/images/{}", final_filename)
    } else {
        if bytes.len() > 20 * 1024 * 1024 {
            return json_err(
                StatusCode::PAYLOAD_TOO_LARGE,
                "El archivo supera el límite de 20 MB.",
            );
        }
        let dir = "data/chat_files";
        if std::fs::create_dir_all(dir).is_err() {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error preparando carpeta de archivos.",
            );
        }
        let mime = if req.content_type.trim().is_empty() {
            "application/octet-stream"
        } else {
            req.content_type.trim()
        };
        let ext = safe_chat_mime_to_ext(mime, &req.filename);
        let final_filename = format!("{}.{}", hex_name, ext);
        let path = format!("{}/{}", dir, final_filename);
        if std::fs::write(&path, &bytes).is_err() {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Error guardando archivo.",
            );
        }
        if kind == "voice" {
            let dur = req.duration.unwrap_or(0).max(0);
            format!("[VOICE]/chat/files/{}:{}", final_filename, dur)
        } else {
            let clean_name: String = req
                .filename
                .trim()
                .chars()
                .filter(|c| *c != '\n' && *c != '\r' && *c != ':')
                .take(120)
                .collect();
            let display_name = if clean_name.is_empty() {
                format!("archivo.{}", ext)
            } else {
                clean_name
            };
            format!(
                "[FILE]/chat/files/{}:{}:{}:{}",
                final_filename,
                display_name,
                mime,
                bytes.len()
            )
        }
    };

    let msg_id = match state.db.send_message(conv_id, user.id, &body).await {
        Ok(mid) if mid > 0 => mid,
        _ => {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                "No se pudo guardar el mensaje multimedia.",
            )
        }
    };

    let sender_name = user.display();
    let sender_avatar = user.avatar();
    let now = chrono::Utc::now();
    let created_at = now.format("%H:%M").to_string();
    let created_iso = now.to_rfc3339();
    let members = state
        .db
        .get_conversation_members(conv_id)
        .await
        .unwrap_or_default();
    let conns = state.ws_connections.lock().await;
    for member_id in members {
        if let Some(tx) = conns.get(&member_id) {
            let mut payload = serde_json::json!({
                "type": "message",
                "id": msg_id,
                "conversation_id": conv_id,
                "sender_id": user.id,
                "sender_name": sender_name,
                "sender_avatar": sender_avatar,
                "body": body,
                "time": created_at,
                "created_iso": created_iso,
                "status": "sent"
            });
            if member_id == user.id {
                payload["is_self"] = serde_json::json!(true);
            }
            let _ = tx.send(payload.to_string());
        }
    }

    Json(ChatMessageDto {
        id: msg_id,
        conversation_id: conv_id,
        sender: sender_name,
        content: body,
        created_at,
        is_mine: true,
    })
    .into_response()
}

async fn chat_group_upload_image(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(conv_id): Path<i64>,
    Json(req): Json<UploadGroupImageRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let info = match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(d) => d,
        Err(resp) => return resp,
    };
    if !info.is_group {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Solo los grupos pueden tener imagen.",
        );
    }
    if !info.can_edit_group_info {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para cambiar la imagen del grupo.",
        );
    }

    let bytes = match base64_decode(&req.data_base64) {
        Ok(b) => b,
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    if bytes.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "La imagen está vacía.");
    }
    if bytes.len() > 5 * 1024 * 1024 {
        return json_err(
            StatusCode::PAYLOAD_TOO_LARGE,
            "La imagen del grupo supera 5 MB.",
        );
    }
    let Some(ext) = image_ext_strict(&req.content_type, &req.filename) else {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Formato no permitido. Usa PNG, JPG, GIF, WEBP o BMP.",
        );
    };

    let dir = "data/group_images";
    if std::fs::create_dir_all(dir).is_err() {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error preparando directorio de imágenes de grupo.",
        );
    }
    let temp_path = format!("{}/{}_temp.{}", dir, conv_id, ext);
    let webp_path = format!("{}/{}.webp", dir, conv_id);
    if std::fs::write(&temp_path, &bytes).is_err() {
        return json_err(StatusCode::INTERNAL_SERVER_ERROR, "Error guardando imagen.");
    }

    let ts = chrono::Utc::now().timestamp();
    let cwebp = std::process::Command::new("cwebp")
        .arg("-q")
        .arg("80")
        .arg("-resize")
        .arg("400")
        .arg("0")
        .arg(&temp_path)
        .arg("-o")
        .arg(&webp_path)
        .output();

    let image_url = match cwebp {
        Ok(o) if o.status.success() => {
            let _ = std::fs::remove_file(&temp_path);
            format!("/group_images/{}.webp?v={}", conv_id, ts)
        }
        _ => {
            let fallback = format!("{}/{}.{}", dir, conv_id, ext);
            let _ = std::fs::rename(&temp_path, &fallback);
            let _ = std::fs::remove_file(&webp_path);
            format!("/group_images/{}.{}?v={}", conv_id, ext, ts)
        }
    };

    let _ = sqlx::query("UPDATE conversations SET image_url = ? WHERE id = ?")
        .bind(&image_url)
        .bind(conv_id)
        .execute(&state.db.pool)
        .await;

    match build_group_manage_dto(&state, conv_id, user.id).await {
        Ok(dto) => Json(dto).into_response(),
        Err(resp) => resp,
    }
}

async fn chat_bulk_delete_messages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<BulkDeleteMessagesRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if req.ids.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "No se seleccionaron mensajes.");
    }
    if req.ids.len() > 200 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Máximo 200 mensajes por operación.",
        );
    }

    let mut ok = Vec::new();
    let mut denied = Vec::new();
    let mut broadcast_convs: HashMap<i64, Vec<i64>> = HashMap::new();

    for &msg_id in &req.ids {
        let Ok(Some(msg)) = state.db.get_message(msg_id).await else {
            denied.push(msg_id);
            continue;
        };
        let conv_id = msg.conversation_id;
        if !state.db.is_conversation_member(conv_id, user.id).await {
            denied.push(msg_id);
            continue;
        }
        let success = if msg.sender_id == user.id {
            state
                .db
                .soft_delete_message(msg_id, user.id)
                .await
                .unwrap_or(false)
        } else {
            let rank = state
                .db
                .get_member_rank(conv_id, user.id)
                .await
                .ok()
                .flatten();
            let group_can = rank
                .as_ref()
                .map(|r| r.can_delete_messages != 0 || r.is_owner_rank != 0)
                .unwrap_or(false);
            let hub_can = state.db.user_has_perm(&user, "chat.moderate").await;
            if !group_can && !hub_can {
                denied.push(msg_id);
                continue;
            }
            state
                .db
                .soft_delete_message_admin(msg_id)
                .await
                .unwrap_or(false)
        };

        if success {
            ok.push(msg_id);
            broadcast_convs.entry(conv_id).or_default().push(msg_id);
        } else {
            denied.push(msg_id);
        }
    }

    if !broadcast_convs.is_empty() {
        let conns = state.ws_connections.lock().await;
        for (conv_id, ids) in &broadcast_convs {
            let members = state
                .db
                .get_conversation_members(*conv_id)
                .await
                .unwrap_or_default();
            for member_id in members {
                if let Some(tx) = conns.get(&member_id) {
                    for &id in ids {
                        let _ = tx.send(
                            serde_json::json!({
                                "type": "message_deleted",
                                "id": id,
                                "conversation_id": conv_id,
                            })
                            .to_string(),
                        );
                    }
                }
            }
        }
    }

    Json(BulkDeleteMessagesResponse { ok, denied }).into_response()
}

async fn chat_message_info(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(msg_id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let Ok(Some(msg)) = state.db.get_message(msg_id).await else {
        return json_err(StatusCode::NOT_FOUND, "Mensaje no encontrado.");
    };
    if !state
        .db
        .is_conversation_member(msg.conversation_id, user.id)
        .await
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let sender_name = state
        .db
        .find_user_by_id(msg.sender_id)
        .await
        .ok()
        .flatten()
        .map(|u| u.display())
        .unwrap_or_else(|| format!("Usuario #{}", msg.sender_id));
    let body = if msg.deleted_at.is_some() {
        "🚫 Mensaje eliminado".to_string()
    } else {
        msg.body.clone()
    };

    Json(ChatMessageInfoDto {
        id: msg.id,
        conversation_id: msg.conversation_id,
        sender_name,
        created_at: msg.created_at.format("%d/%m/%Y %H:%M:%S UTC").to_string(),
        status: msg.status,
        edited_at: msg
            .edited_at
            .as_ref()
            .map(|d| d.format("%d/%m/%Y %H:%M:%S UTC").to_string()),
        deleted_at: msg
            .deleted_at
            .as_ref()
            .map(|d| d.format("%d/%m/%Y %H:%M:%S UTC").to_string()),
        body,
    })
    .into_response()
}

// ===================== Admin: Roles configurables, Permisos y Títulos =====================

async fn admin_assign_role_id(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<AssignUserRoleIdRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "users.role.change").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(target) = state.db.find_user_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    };
    if target.role == "owner" {
        return json_err(StatusCode::FORBIDDEN, "No puedes cambiar el rol del Owner.");
    }
    if actor.role != "owner" {
        let actor_rid = match actor.role_id {
            Some(rid) => Some(rid),
            None => state.db.role_id_by_key(&actor.role).await.ok().flatten(),
        };
        let target_rid = match target.role_id {
            Some(rid) => Some(rid),
            None => state.db.role_id_by_key(&target.role).await.ok().flatten(),
        };
        let allowed = match (actor_rid, target_rid) {
            (Some(ar_id), Some(tr_id)) => {
                match (state.db.get_role(ar_id).await, state.db.get_role(tr_id).await) {
                    (Ok(Some(ar)), Ok(Some(tr))) => {
                        crate::handlers::roles::can_act_on_role(&actor, &ar, &target, &tr)
                    }
                    _ => actor.can_act_on(&target, ActionOnUser::ChangeRole),
                }
            }
            _ => actor.can_act_on(&target, ActionOnUser::ChangeRole),
        };
        if !allowed {
            return json_err(
                StatusCode::FORBIDDEN,
                "Tu jerarquía no permite modificar este usuario.",
            );
        }
    }

    let Some(new_role) = state.db.get_role(req.role_id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Rol destino no encontrado.");
    };
    if new_role.is_protected() || new_role.role_key == "owner" {
        return json_err(
            StatusCode::FORBIDDEN,
            "No se puede asignar el rol protegido Owner.",
        );
    }

    match state.db.assign_user_role(id, req.role_id).await {
        Ok(_) => {
            let _ = state
                .db
                .audit(
                    Some(actor.id),
                    "role_assign",
                    Some(&format!("user={} role_id={}", target.username, req.role_id)),
                    None,
                )
                .await;
            Json(serde_json::json!({ "ok": true })).into_response()
        }
        Err(e) => json_err(StatusCode::BAD_REQUEST, format!("{e}")),
    }
}

async fn build_admin_roles_payload(state: &AppState) -> AdminRolesPayload {
    let roles_raw = state.db.list_roles().await.unwrap_or_default();
    let webs_raw = state.db.list_all_webs().await.unwrap_or_default();

    let mut roles = Vec::with_capacity(roles_raw.len());
    for r in roles_raw {
        let perms = state.db.role_perms(r.id).await.unwrap_or_default();
        let web_ids = state.db.role_web_perms(r.id).await.unwrap_or_default();
        let user_count = state.db.count_users_with_role(r.id).await.unwrap_or(0);
        let resolved_color = resolve_hex_color(r.color.as_deref(), "#6b7280");
        roles.push(AdminRoleDto {
            id: r.id,
            is_system: r.is_system(),
            is_protected: r.is_protected(),
            name: r.name,
            role_key: r.role_key,
            color: r.color.unwrap_or_default(),
            resolved_color,
            position: r.position,
            description: r.description.unwrap_or_default(),
            user_count,
            perms,
            web_ids,
        });
    }

    let all_perms = PERMISSIONS
        .iter()
        .map(|p| PermissionDefDto {
            key: p.key.to_string(),
            category: p.category.to_string(),
            label: p.label.to_string(),
        })
        .collect();

    let all_webs = webs_raw
        .into_iter()
        .map(|w| AdminWebPermDto {
            id: w.id,
            icon: w.icon_emoji(),
            name: w.name,
            slug: w.slug,
        })
        .collect();

    AdminRolesPayload {
        roles,
        all_perms,
        all_webs,
    }
}

async fn admin_roles_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "roles.manage").await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para gestionar roles.",
        );
    }
    Json(build_admin_roles_payload(&state).await).into_response()
}

async fn admin_roles_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SaveRoleRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "roles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let name = req.name.trim();
    if name.is_empty() || name.chars().count() > 32 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "El nombre del rol debe tener entre 1 y 32 caracteres.",
        );
    }
    let color = req
        .color
        .as_deref()
        .map(str::trim)
        .filter(|c| c.starts_with('#') && !c.is_empty() && c.len() <= 64)
        .map(String::from);
    let position = req.position.clamp(0, 999);
    let desc = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(String::from);

    if let Err(e) = state
        .db
        .create_role(name, color.as_deref(), position, desc.as_deref())
        .await
    {
        return json_err(StatusCode::BAD_REQUEST, format!("Error creando rol: {e}"));
    }
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "role_create",
            Some(&format!("name={name}")),
            None,
        )
        .await;
    state.role_colors.refresh(&state.db).await;
    Json(build_admin_roles_payload(&state).await).into_response()
}

async fn admin_roles_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<SaveRoleRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "roles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(role) = state.db.get_role(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Rol no encontrado.");
    };
    let name = req.name.trim();
    if name.is_empty() || name.chars().count() > 32 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "El nombre del rol debe tener entre 1 y 32 caracteres.",
        );
    }
    let color = req
        .color
        .as_deref()
        .map(str::trim)
        .filter(|c| c.starts_with('#') && !c.is_empty() && c.len() <= 64)
        .map(String::from);
    let position = if role.is_protected() {
        role.position
    } else {
        req.position.clamp(0, 999)
    };
    let desc = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(String::from);

    if let Err(e) = state
        .db
        .update_role(id, name, color.as_deref(), position, desc.as_deref())
        .await
    {
        return json_err(
            StatusCode::BAD_REQUEST,
            format!("Error actualizando rol: {e}"),
        );
    }
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "role_update",
            Some(&format!("id={id}")),
            None,
        )
        .await;
    state.role_colors.refresh(&state.db).await;
    Json(build_admin_roles_payload(&state).await).into_response()
}

async fn admin_roles_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<DeleteRoleRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "roles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    if actor.role_id == Some(id) {
        return json_err(
            StatusCode::BAD_REQUEST,
            "No puedes eliminar tu propio rol.",
        );
    }
    let Some(role) = state.db.get_role(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Rol no encontrado.");
    };
    if role.is_system() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "No se puede eliminar un rol del sistema.",
        );
    }

    let user_count = state.db.count_users_with_role(id).await.unwrap_or(0);
    if user_count > 0 {
        let Some(target) = req.reassign_to else {
            return json_err(
                StatusCode::BAD_REQUEST,
                "Este rol tiene usuarios asignados; indica a qué rol reasignarlos.",
            );
        };
        if target == id {
            return json_err(
                StatusCode::BAD_REQUEST,
                "El rol destino no puede ser el mismo que se elimina.",
            );
        }
        match state.db.get_role(target).await {
            Ok(Some(t)) if t.role_key != "owner" => {}
            _ => return json_err(StatusCode::BAD_REQUEST, "Rol destino inválido."),
        }
        let _ = state.db.reassign_users_role(id, target).await;
    }

    if let Err(e) = state.db.delete_role(id).await {
        return json_err(StatusCode::BAD_REQUEST, format!("{e}"));
    }
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "role_delete",
            Some(&format!("id={id}")),
            None,
        )
        .await;
    state.role_colors.refresh(&state.db).await;
    Json(build_admin_roles_payload(&state).await).into_response()
}

async fn admin_roles_set_perms(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<SetRolePermsRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "roles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(role) = state.db.get_role(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Rol no encontrado.");
    };
    if role.is_protected() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "No se pueden modificar los permisos del rol protegido Owner.",
        );
    }
    let valid: std::collections::HashSet<&str> = PERMISSIONS.iter().map(|p| p.key).collect();
    let filtered: Vec<String> = req
        .perms
        .into_iter()
        .filter(|p| valid.contains(p.as_str()))
        .collect();
    let _ = state.db.set_role_perms(id, &filtered).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "role_perms",
            Some(&format!("id={id},n={}", filtered.len())),
            None,
        )
        .await;
    Json(build_admin_roles_payload(&state).await).into_response()
}

async fn admin_roles_set_web_perms(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<SetRoleWebPermsRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "roles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(role) = state.db.get_role(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Rol no encontrado.");
    };
    if role.is_protected() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "No se pueden modificar las secciones del rol protegido Owner.",
        );
    }
    let _ = state.db.set_role_web_perms(id, &req.web_ids).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "role_web_perms",
            Some(&format!("id={id},n={}", req.web_ids.len())),
            None,
        )
        .await;
    Json(build_admin_roles_payload(&state).await).into_response()
}

async fn build_admin_titles_payload(state: &AppState) -> AdminTitlesPayload {
    let titles_raw = state.db.list_titles().await.unwrap_or_default();
    let users_raw = state.db.list_users().await.unwrap_or_default();

    let mut user_map: HashMap<i64, (String, String)> = HashMap::new();
    let mut active_users = Vec::new();
    for u in users_raw {
        let disp = u.display();
        user_map.insert(u.id, (u.username.clone(), disp.clone()));
        if u.status == "active" {
            let (_, role_disp) = state.db.role_display(&u).await;
            active_users.push(UserSearchDto {
                id: u.id,
                username: u.username,
                display: disp,
                role_display: role_disp,
            });
        }
    }

    let mut titles = Vec::with_capacity(titles_raw.len());
    for t in titles_raw {
        let holder_rows: Vec<(i64,)> =
            sqlx::query_as("SELECT user_id FROM user_titles WHERE title_id = ? ORDER BY user_id ASC")
                .bind(t.id)
                .fetch_all(&state.db.pool)
                .await
                .unwrap_or_default();
        let holders = holder_rows
            .into_iter()
            .filter_map(|(uid,)| {
                user_map.get(&uid).map(|(uname, disp)| TitleHolderDto {
                    user_id: uid,
                    username: uname.clone(),
                    display: disp.clone(),
                })
            })
            .collect();
        let resolved_color = resolve_hex_color(t.color.as_deref(), "#e0a308");
        titles.push(AdminTitleDto {
            id: t.id,
            name: t.name,
            color: t.color.unwrap_or_default(),
            resolved_color,
            effect: t.effect,
            description: t.description.unwrap_or_default(),
            holders,
        });
    }

    AdminTitlesPayload {
        titles,
        users: active_users,
    }
}

async fn admin_titles_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "titles.manage").await {
        return json_err(
            StatusCode::FORBIDDEN,
            "No tienes permiso para gestionar títulos.",
        );
    }
    Json(build_admin_titles_payload(&state).await).into_response()
}

fn clean_title_req(req: &SaveTitleRequest) -> (String, Option<String>, String, Option<String>) {
    let name = req.name.trim().to_string();
    let color = req
        .color
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty() && c.starts_with('#') && c.len() <= 64)
        .map(String::from);
    let effect = match req.effect.trim() {
        e @ ("none" | "glow" | "shimmer" | "gradient") => e.to_string(),
        _ => "none".to_string(),
    };
    let description = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(String::from);
    (name, color, effect, description)
}

async fn admin_titles_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SaveTitleRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "titles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let (name, color, effect, desc) = clean_title_req(&req);
    if name.is_empty() || name.chars().count() > 32 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "El nombre del título debe tener entre 1 y 32 caracteres.",
        );
    }
    if let Err(e) = state
        .db
        .create_title(&name, color.as_deref(), &effect, desc.as_deref())
        .await
    {
        return json_err(
            StatusCode::BAD_REQUEST,
            format!("Error creando título: {e}"),
        );
    }
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "title_create",
            Some(&format!("name={name}")),
            None,
        )
        .await;
    Json(build_admin_titles_payload(&state).await).into_response()
}

async fn admin_titles_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<SaveTitleRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "titles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(existing) = state.db.get_title(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Título no encontrado.");
    };
    let (name, color_opt, effect, desc) = clean_title_req(&req);
    if name.is_empty() || name.chars().count() > 32 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "El nombre del título debe tener entre 1 y 32 caracteres.",
        );
    }
    let color = color_opt.or(existing.color);
    let _ = state
        .db
        .update_title(id, &name, color.as_deref(), &effect, desc.as_deref())
        .await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "title_update",
            Some(&format!("id={id}")),
            None,
        )
        .await;
    Json(build_admin_titles_payload(&state).await).into_response()
}

async fn admin_titles_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "titles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.delete_title(id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "title_delete",
            Some(&format!("id={id}")),
            None,
        )
        .await;
    Json(build_admin_titles_payload(&state).await).into_response()
}

async fn admin_titles_assign(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<TitleAssignRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "titles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    if state.db.get_title(id).await.ok().flatten().is_none() {
        return json_err(StatusCode::NOT_FOUND, "Título no encontrado.");
    }
    if state
        .db
        .find_user_by_id(req.user_id)
        .await
        .ok()
        .flatten()
        .is_none()
    {
        return json_err(StatusCode::NOT_FOUND, "Usuario no encontrado.");
    }
    let _ = state.db.assign_title(req.user_id, id, actor.id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "title_assign",
            Some(&format!("title_id={id},user_id={}", req.user_id)),
            None,
        )
        .await;
    Json(build_admin_titles_payload(&state).await).into_response()
}

async fn admin_titles_revoke(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<TitleAssignRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "titles.manage").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.revoke_title(req.user_id, id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "title_revoke",
            Some(&format!("title_id={id},user_id={}", req.user_id)),
            None,
        )
        .await;
    Json(build_admin_titles_payload(&state).await).into_response()
}


// ===================== Admin Extra: Users, Webs, APIs Aris, Docs, Descargas =====================

async fn admin_create_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminCreateUserRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let role = req.role.trim().to_string();
    let target = User {
        id: 0,
        username: req.username.trim().to_string(),
        email: req.email.trim().to_string(),
        password_hash: String::new(),
        role: role.clone(),
        avatar_url: None,
        created_at: chrono::Utc::now(),
        last_login_at: None,
        total_seconds: 0,
        display_name: None,
        bio: None,
        status: "active".into(),
        last_ip: None,
        role_id: None,
        primary_title_id: None,
        visible_title_1: None,
        visible_title_2: None,
        visible_title_3: None,
    };
    if !state.db.user_has_perm(&actor, "users.create").await
        || !actor.can_act_on(&target, ActionOnUser::CreateUser)
    {
        return json_err(
            StatusCode::FORBIDDEN,
            format!("No puedes crear usuarios con rol '{role}'."),
        );
    }
    if let Err(e) = validate_username(&target.username) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    if let Err(e) = validate_email(&target.email) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    if let Err(e) = validate_password(&req.password) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    if state
        .db
        .find_user_by_username(&target.username)
        .await
        .ok()
        .flatten()
        .is_some()
    {
        return json_err(
            StatusCode::CONFLICT,
            "Ese nombre de usuario ya está en uso.",
        );
    }
    if state
        .db
        .find_user_by_email(&target.email)
        .await
        .ok()
        .flatten()
        .is_some()
    {
        return json_err(StatusCode::CONFLICT, "Ese email ya está registrado.");
    }
    match state
        .db
        .create_user(&target.username, &target.email, &req.password)
        .await
    {
        Ok(uid) => {
            if role != "usuario" && is_role(&role) {
                let _ = state.db.set_user_role(uid, &role).await;
            }
            let _ = state
                .db
                .audit(
                    Some(actor.id),
                    "user_create",
                    Some(&format!("{} ({})", target.username, role)),
                    None,
                )
                .await;
            Json(serde_json::json!({ "ok": true, "id": uid })).into_response()
        }
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error al crear cuenta: {e}"),
        ),
    }
}

async fn admin_user_ips(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(user_id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "users.ip.view").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let ips = state.db.list_user_ips(user_id).await.unwrap_or_default();
    let out: Vec<UserIpHistoryDto> = ips
        .into_iter()
        .map(|h| UserIpHistoryDto {
            ip: h.ip,
            first_seen: h.first_seen.format("%d/%m/%Y %H:%M").to_string(),
            last_seen: h.last_seen.format("%d/%m/%Y %H:%M").to_string(),
            times_used: h.times_used,
            is_first_time: h.times_used == 1,
        })
        .collect();
    Json(out).into_response()
}

async fn admin_create_web(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminCreateWebRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "webs.create").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let slug = req.slug.trim();
    if let Err(e) = crate::models::validate_slug(slug) {
        return json_err(StatusCode::BAD_REQUEST, e);
    }
    if crate::handlers::admin::is_system_slug(slug) {
        return json_err(
            StatusCode::BAD_REQUEST,
            "No se puede usar un slug reservado del sistema.",
        );
    }
    let name = req.name.trim();
    if name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El nombre es obligatorio.");
    }
    let url_type = req.url_type.trim();
    let (html_content, url_to_save) = match url_type {
        "custom" => {
            let html = req.html_content.as_deref().unwrap_or("").trim();
            if html.is_empty() {
                return json_err(
                    StatusCode::BAD_REQUEST,
                    "El HTML personalizado no puede estar vacío.",
                );
            }
            (Some(html.to_string()), format!("/{slug}"))
        }
        _ => {
            let u = req.url.trim();
            if u.is_empty() {
                return json_err(StatusCode::BAD_REQUEST, "La URL es obligatoria.");
            }
            (None, u.to_string())
        }
    };
    let desc = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let icon = req
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match state
        .db
        .create_web(
            slug,
            name,
            desc,
            icon,
            &url_to_save,
            req.is_public,
            true,
            html_content.as_deref(),
        )
        .await
    {
        Ok(id) => {
            let _ = state
                .db
                .audit(
                    Some(actor.id),
                    "web_create",
                    Some(&format!("{name} ({slug}) [{url_type}]")),
                    None,
                )
                .await;
            Json(serde_json::json!({ "ok": true, "id": id })).into_response()
        }
        Err(e) => json_err(
            StatusCode::BAD_REQUEST,
            format!("Error creando sección: {e}"),
        ),
    }
}

async fn admin_update_web_html(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<AdminWebHtmlRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "webs.html.edit").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(web) = state.db.get_web_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Sección no encontrada.");
    };
    if web.is_custom == 0 {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Solo las secciones personalizadas permiten editar su HTML.",
        );
    }
    let _ = state
        .db
        .update_web_html(id, req.html_content.trim())
        .await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "web_html_updated",
            Some(&format!("id={id}")),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_set_web_tag(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<AdminWebTagRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "webs.tag").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let tag = req
        .tag
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "activo")
        .map(str::to_string);
    let tag_message = req
        .tag_message
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let tag_opens_at = match tag.as_deref() {
        Some(t)
            if matches!(
                t,
                "próximamente" | "proximamente" | "mantenimiento" | "en_proceso" | "proceso"
            ) =>
        {
            req.tag_opens_at
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .and_then(crate::handlers::admin::parse_local_datetime_to_utc)
        }
        _ => None,
    };
    let _ = sqlx::query(
        "UPDATE webs SET tag = ?, tag_message = ?, tag_opens_at = ? WHERE id = ?",
    )
    .bind(tag.as_deref())
    .bind(&tag_message)
    .bind(tag_opens_at)
    .bind(id)
    .execute(&state.db.pool)
    .await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "web_tag_change",
            Some(&format!("id={id} tag={tag:?}")),
            None,
        )
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn admin_delete_web(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "webs.delete").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(web) = state.db.get_web_by_id(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Sección no encontrada.");
    };
    if crate::handlers::admin::is_system_slug(&web.slug) {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Las secciones del sistema no se pueden eliminar.",
        );
    }
    let _ = state.db.delete_web(id).await;
    let _ = state
        .db
        .audit(Some(actor.id), "web_delete", Some(&format!("id={id}")), None)
        .await;
    Json(serde_json::json!({ "ok": true })).into_response()
}

async fn build_admin_apis_payload(state: &AppState) -> AdminApisPayload {
    let keys_raw = state.db.list_api_keys().await.unwrap_or_default();
    let providers_raw = state.db.list_api_providers_full().await.unwrap_or_default();
    let logs_raw = state.db.list_rotation_logs(50).await.unwrap_or_default();

    let rotation_enabled = state
        .db
        .aris_get_config("rotation_enabled")
        .await
        .ok()
        .flatten()
        .map(|v| v.trim() != "0" && v.trim() != "false")
        .unwrap_or(true);
    let rotation_strategy = state
        .db
        .aris_get_config("rotation_strategy")
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| "round_robin".to_string());
    let cooldown_minutes = state
        .db
        .aris_get_config("cooldown_minutes")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(60);
    let local_enabled = state
        .db
        .aris_get_config("local_enabled")
        .await
        .ok()
        .flatten()
        .map(|v| v.trim() != "0" && v.trim() != "false")
        .unwrap_or(true);
    let auto_failover = state
        .db
        .aris_get_config("auto_failover")
        .await
        .ok()
        .flatten()
        .map(|v| v.trim() != "0" && v.trim() != "false")
        .unwrap_or(true);
    let ollama_url = state
        .db
        .aris_get_config("ollama_url")
        .await
        .ok()
        .flatten()
        .unwrap_or_else(|| "http://127.0.0.1:11434".to_string());
    let hourly_limit = state
        .db
        .aris_get_config("hourly_limit")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(30);
    let daily_limit = state
        .db
        .aris_get_config("daily_limit")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(150);
    let daily_credits_limit = state
        .db
        .aris_get_config("daily_credits_limit")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .map(|n| n.max(10))
        .unwrap_or(120);
    let aethramail_url = state
        .db
        .aris_get_config("aethramail_url")
        .await
        .ok()
        .flatten()
        .unwrap_or_default();
    let system_prompt = state
        .db
        .aris_get_config("system_prompt")
        .await
        .ok()
        .flatten()
        .unwrap_or_default();

    AdminApisPayload {
        keys: keys_raw
            .into_iter()
            .map(|k| {
                let masked = k.masked_key();
                AdminApiKeyDto {
                    id: k.id,
                    provider_id: k.provider_id,
                    masked_key: masked,
                    label: k.label,
                    is_active: k.is_active != 0,
                    total_uses: k.total_uses,
                    daily_uses: k.daily_uses,
                    daily_cap: k.daily_cap,
                    rate_limited_until: k.rate_limited_until,
                    last_error: k.last_error,
                    last_used_at: k.last_used_at,
                    provider_name: k.provider_name,
                    provider_type: k.provider_type,
                }
            })
            .collect(),
        providers: providers_raw
            .into_iter()
            .map(|p| AdminApiProviderDto {
                id: p.id,
                name: p.name,
                provider_type: p.provider_type,
                base_url: p.base_url,
                default_model: p.default_model,
                is_preset: p.is_preset != 0,
                priority: p.priority,
                is_active: p.is_active != 0,
            })
            .collect(),
        logs: logs_raw
            .into_iter()
            .map(|l| AdminRotationLogDto {
                id: l.id,
                source: l.source,
                channel_label: l.channel_label,
                provider_name: l.provider_name,
                key_label: l.key_label,
                model: l.model,
                status: l.status,
                latency_ms: l.latency_ms,
                detail: l.detail,
                created_at: l.created_at,
            })
            .collect(),
        config: AdminApisConfigDto {
            local_enabled,
            rotation_enabled,
            rotation_strategy,
            cooldown_minutes,
            auto_failover,
            ollama_url,
            hourly_limit,
            daily_limit,
            daily_credits_limit,
            aethramail_url,
            system_prompt,
        },
    }
}

async fn admin_apis_get(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_add_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminAddApiKeyRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let lines: Vec<&str> = req
        .api_key
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Introduce al menos una API key.");
    }
    let base_label = req
        .label
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .unwrap_or("key")
        .to_string();
    let daily_cap = req.daily_cap.filter(|&c| c > 0);
    if lines.len() == 1 {
        if let Err(e) = state
            .db
            .add_api_key(req.provider_id, lines[0], &base_label, daily_cap)
            .await
        {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error añadiendo key: {e}"),
            );
        }
    } else {
        for (idx, line) in lines.iter().enumerate() {
            let lbl = format!("{} #{}", base_label, idx + 1);
            let _ = state
                .db
                .add_api_key(req.provider_id, line, &lbl, daily_cap)
                .await;
        }
    }
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_toggle_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key_id): Path<i64>,
    Json(req): Json<AdminToggleRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.toggle_api_key(key_id, req.active).await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_update_key_cap(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key_id): Path<i64>,
    Json(req): Json<AdminKeyCapRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let cap = req.daily_cap.filter(|&c| c > 0);
    let _ = state.db.update_api_key_daily_cap(key_id, cap).await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_test_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key_id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    match crate::handlers::aris::external::test_api_key(&state.db.pool, key_id).await {
        Ok((healthy, detail, latency_ms)) => Json(AdminTestApiKeyResult {
            ok: true,
            healthy,
            detail,
            latency_ms,
            error: None,
        })
        .into_response(),
        Err(e) => Json(AdminTestApiKeyResult {
            ok: false,
            healthy: false,
            detail: String::new(),
            latency_ms: 0,
            error: Some(e),
        })
        .into_response(),
    }
}

async fn admin_apis_delete_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(key_id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.delete_api_key(key_id).await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_reset_cooldowns(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.reset_api_cooldowns().await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_add_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminSaveProviderRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let name = req.name.trim();
    let provider_type = req.provider_type.trim();
    let base_url = req.base_url.trim();
    let default_model = req
        .default_model
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or("default");
    if name.is_empty() || base_url.is_empty() || provider_type.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Campos incompletos.");
    }
    if let Err(e) = state
        .db
        .add_api_provider(name, provider_type, base_url, default_model)
        .await
    {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error creando proveedor: {e}"),
        );
    }
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_update_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(provider_id): Path<i64>,
    Json(req): Json<AdminSaveProviderRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let name = req.name.trim();
    let provider_type = req.provider_type.trim();
    let base_url = req.base_url.trim();
    let default_model = req
        .default_model
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or("default");
    if name.is_empty() || base_url.is_empty() || provider_type.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Campos incompletos.");
    }
    let _ = state
        .db
        .update_api_provider(provider_id, name, provider_type, base_url, default_model)
        .await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_toggle_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(provider_id): Path<i64>,
    Json(req): Json<AdminToggleRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.toggle_api_provider(provider_id, req.active).await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_reorder_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(provider_id): Path<i64>,
    Json(req): Json<AdminReorderProviderRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let delta = if req.delta < 0 { -1 } else { 1 };
    let _ = state
        .db
        .move_api_provider_priority(provider_id, delta)
        .await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_delete_provider(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(provider_id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let providers = state
        .db
        .list_api_providers_full()
        .await
        .unwrap_or_default();
    if providers
        .into_iter()
        .any(|p| p.id == provider_id && p.is_preset == 1)
    {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Los proveedores preset no se pueden eliminar.",
        );
    }
    let _ = state.db.delete_api_provider(provider_id).await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_save_config(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminApisConfigDto>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state
        .db
        .aris_set_config(
            "local_enabled",
            if req.local_enabled { "1" } else { "0" },
        )
        .await;
    let _ = state
        .db
        .aris_set_config(
            "rotation_enabled",
            if req.rotation_enabled { "1" } else { "0" },
        )
        .await;
    let strat = match req.rotation_strategy.trim() {
        "least_used" => "least_used",
        "provider_order" => "provider_order",
        _ => "round_robin",
    };
    let _ = state.db.aris_set_config("rotation_strategy", strat).await;
    let _ = state
        .db
        .aris_set_config(
            "cooldown_minutes",
            &req.cooldown_minutes.clamp(1, 1440).to_string(),
        )
        .await;
    let _ = state
        .db
        .aris_set_config("auto_failover", if req.auto_failover { "1" } else { "0" })
        .await;
    if !req.ollama_url.trim().is_empty() {
        let _ = state
            .db
            .aris_set_config("ollama_url", req.ollama_url.trim())
            .await;
    }
    let _ = state
        .db
        .aris_set_config("hourly_limit", &req.hourly_limit.max(1).to_string())
        .await;
    let _ = state
        .db
        .aris_set_config("daily_limit", &req.daily_limit.max(1).to_string())
        .await;
    let _ = state
        .db
        .aris_set_config(
            "daily_credits_limit",
            &req.daily_credits_limit.max(10).to_string(),
        )
        .await;
    let _ = state
        .db
        .aris_set_config("aethramail_url", req.aethramail_url.trim())
        .await;
    if !req.system_prompt.trim().is_empty() {
        let _ = state
            .db
            .aris_set_config("system_prompt", req.system_prompt.trim())
            .await;
    }
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn admin_apis_clear_logs(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "admin.apis").await {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let _ = state.db.clear_rotation_logs().await;
    Json(build_admin_apis_payload(&state).await).into_response()
}

async fn build_docs_dtos(state: &AppState) -> Vec<DocumentDto> {
    let docs = state.db.list_documents().await.unwrap_or_default();
    docs.into_iter()
        .map(|d| DocumentDto {
            id: d.id,
            title: d.title.clone(),
            description: d.description.clone().unwrap_or_default(),
            file_name: d.file_name.clone(),
            file_type: d.file_type.clone(),
            icon: d.icon().to_string(),
            size: d.human_size(),
            created_at: d.created_at.format("%d/%m/%Y").to_string(),
            has_preview: d.has_preview(),
            downloaded: d.downloaded,
        })
        .collect()
}

async fn admin_docs_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminUploadDocRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "docs.create").await
        && !state.db.user_has_perm(&actor, "admin.access").await
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let title = req.title.trim().to_string();
    if title.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El título es obligatorio.");
    }
    let file_name = req.file_name.trim().to_string();
    if file_name.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "Debes seleccionar un archivo.");
    }
    let ftype = crate::docs::FileType::from_filename(&file_name);
    if ftype == crate::docs::FileType::Unknown {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Tipo de archivo no soportado. Solo PDF, DOCX y PPTX.",
        );
    }
    let bytes = match base64_decode(&req.data_base64) {
        Ok(b) if !b.is_empty() => b,
        Ok(_) => return json_err(StatusCode::BAD_REQUEST, "El archivo está vacío."),
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    const MAX_DOC_BYTES: usize = 100 * 1024 * 1024;
    if bytes.len() > MAX_DOC_BYTES {
        return json_err(
            StatusCode::PAYLOAD_TOO_LARGE,
            "El archivo supera el límite de 100 MB.",
        );
    }
    let description = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let doc_id = match state
        .db
        .create_document(
            &title,
            description.as_deref(),
            &file_name,
            "",
            ftype.as_str(),
            bytes.len() as i64,
        )
        .await
    {
        Ok(id) => id,
        Err(e) => {
            return json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error creando documento: {e}"),
            )
        }
    };
    let safe_name = crate::docs::sanitize_filename(&file_name);
    let disk_path = format!("data/files/{doc_id}_{safe_name}");
    if std::fs::create_dir_all("data/files").is_err()
        || std::fs::write(&disk_path, &bytes).is_err()
    {
        let _ = state.db.delete_document(doc_id).await;
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error guardando archivo en disco.",
        );
    }
    let _ = sqlx::query("UPDATE documents SET file_path = ? WHERE id = ?")
        .bind(&disk_path)
        .bind(doc_id)
        .execute(&state.db.pool)
        .await;
    if ftype == crate::docs::FileType::Pdf {
        let _ = state
            .db
            .set_document_preview(doc_id, Some(&disk_path), "ready")
            .await;
    } else {
        let state_clone = state.clone();
        let disk_path_clone = disk_path.clone();
        tokio::spawn(async move {
            let input = std::path::PathBuf::from(&disk_path_clone);
            let out_dir = std::path::PathBuf::from("data/previews");
            match crate::docs::convert_to_pdf(&input, &out_dir) {
                Ok(pdf_path) => {
                    let final_path = out_dir.join(format!("{doc_id}.pdf"));
                    if final_path.exists() {
                        let _ = std::fs::remove_file(&final_path);
                    }
                    if pdf_path != final_path {
                        let _ = std::fs::rename(&pdf_path, &final_path);
                    }
                    let _ = state_clone
                        .db
                        .set_document_preview(
                            doc_id,
                            Some(&format!("data/previews/{doc_id}.pdf")),
                            "ready",
                        )
                        .await;
                }
                Err(_) => {
                    let _ = state_clone
                        .db
                        .set_document_preview(doc_id, None, "failed")
                        .await;
                }
            }
        });
    }
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "doc_upload",
            Some(&format!("id={doc_id} {title}")),
            None,
        )
        .await;
    Json(build_docs_dtos(&state).await).into_response()
}

async fn admin_docs_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<AdminUpdateDocRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "docs.edit").await
        && !state.db.user_has_perm(&actor, "admin.access").await
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let title = req.title.trim();
    if title.is_empty() {
        return json_err(StatusCode::BAD_REQUEST, "El título es obligatorio.");
    }
    let desc = req
        .description
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let _ = state.db.update_document(id, title, desc).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "doc_edit",
            Some(&format!("id={id} {title}")),
            None,
        )
        .await;
    Json(build_docs_dtos(&state).await).into_response()
}

async fn admin_docs_regenerate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if !state.db.user_has_perm(&actor, "docs.edit").await
        && !state.db.user_has_perm(&actor, "admin.access").await
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let Some(doc) = state.db.get_document(id).await.ok().flatten() else {
        return json_err(StatusCode::NOT_FOUND, "Documento no encontrado.");
    };
    if doc.file_type == "pdf" {
        return json_err(StatusCode::BAD_REQUEST, "El documento ya es PDF.");
    }
    let _ = state
        .db
        .set_document_preview(id, None, "converting")
        .await;
    let state_clone = state.clone();
    let disk_path = doc.file_path.clone();
    tokio::spawn(async move {
        let input = std::path::PathBuf::from(&disk_path);
        let out_dir = std::path::PathBuf::from("data/previews");
        match crate::docs::convert_to_pdf(&input, &out_dir) {
            Ok(pdf_path) => {
                let final_path = out_dir.join(format!("{id}.pdf"));
                if final_path.exists() {
                    let _ = std::fs::remove_file(&final_path);
                }
                if pdf_path != final_path {
                    let _ = std::fs::rename(&pdf_path, &final_path);
                }
                let _ = state_clone
                    .db
                    .set_document_preview(
                        id,
                        Some(&format!("data/previews/{id}.pdf")),
                        "ready",
                    )
                    .await;
            }
            Err(_) => {
                let _ = state_clone
                    .db
                    .set_document_preview(id, None, "failed")
                    .await;
            }
        }
    });
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "doc_regenerate_preview",
            Some(&format!("id={id}")),
            None,
        )
        .await;
    Json(build_docs_dtos(&state).await).into_response()
}

async fn build_admin_downloads_dtos(state: &AppState) -> Vec<AdminDownloadRowDto> {
    let rows = state.db.list_all_downloads().await.unwrap_or_default();
    rows.into_iter()
        .map(|r| AdminDownloadRowDto {
            id: r.id,
            platform: r.platform,
            app_slug: r.app_slug,
            app_name: r.app_name,
            version: r.version,
            orig_name: r.orig_name,
            size_bytes: r.size_bytes,
            notes: r.notes.unwrap_or_default(),
            is_active: r.is_active != 0,
            created_at: r.created_at.chars().take(10).collect(),
        })
        .collect()
}

async fn admin_downloads_list(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if actor.role != "owner"
        && actor.role != "admin"
        && !state.db.user_has_perm(&actor, "admin.access").await
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    Json(build_admin_downloads_dtos(&state).await).into_response()
}

async fn admin_downloads_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AdminCreateDownloadRequest>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if actor.role != "owner"
        && actor.role != "admin"
        && !state.db.user_has_perm(&actor, "admin.access").await
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    let platform = req.platform.trim();
    if !["windows", "linux", "android", "macos", "ios"].contains(&platform) {
        return json_err(StatusCode::BAD_REQUEST, "Plataforma inválida.");
    }
    let slug: String = req
        .app_slug
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(48)
        .collect::<String>()
        .to_lowercase();
    let app_name = req.app_name.trim();
    let version = req.version.trim();
    if slug.is_empty() || app_name.is_empty() {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Slug y nombre de aplicación son obligatorios.",
        );
    }
    let base_name = req
        .file_name
        .trim()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("archivo");
    let safe_orig: String = base_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '_' || *c == '-')
        .take(96)
        .collect();
    let lower = safe_orig.to_lowercase();
    const OK_EXT: &[&str] = &[
        ".exe", ".msi", ".deb", ".rpm", ".appimage", ".apk", ".dmg", ".ipa", ".zip", ".tar.gz",
        ".bin",
    ];
    if !OK_EXT.iter().any(|e| lower.ends_with(e)) {
        return json_err(
            StatusCode::BAD_REQUEST,
            "Extensión de archivo no permitida.",
        );
    }
    let bytes = match base64_decode(&req.data_base64) {
        Ok(b) if !b.is_empty() => b,
        Ok(_) => return json_err(StatusCode::BAD_REQUEST, "El archivo está vacío."),
        Err(e) => return json_err(StatusCode::BAD_REQUEST, e),
    };
    const MAX_DL_BYTES: usize = 150 * 1024 * 1024;
    if bytes.len() > MAX_DL_BYTES {
        return json_err(
            StatusCode::PAYLOAD_TOO_LARGE,
            "El archivo supera el límite de 150 MB.",
        );
    }
    let hex = crate::db::random_hex(16);
    let stored = format!("{hex}_{safe_orig}");
    let path = format!("data/downloads/{stored}");
    if std::fs::create_dir_all("data/downloads").is_err() || std::fs::write(&path, &bytes).is_err() {
        return json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Error escribiendo el archivo en disco.",
        );
    }
    let notes = req
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    match state
        .db
        .create_download(
            platform,
            &slug,
            app_name,
            version,
            &stored,
            &safe_orig,
            bytes.len() as i64,
            notes,
        )
        .await
    {
        Ok(id) => {
            let _ = state
                .db
                .audit(
                    Some(actor.id),
                    "download_create",
                    Some(&format!("id={id} platform={platform} app={slug}")),
                    None,
                )
                .await;
            Json(build_admin_downloads_dtos(&state).await).into_response()
        }
        Err(e) => {
            let _ = std::fs::remove_file(&path);
            json_err(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error registrando descarga: {e}"),
            )
        }
    }
}

async fn admin_downloads_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let actor = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    if actor.role != "owner"
        && actor.role != "admin"
        && !state.db.user_has_perm(&actor, "admin.access").await
    {
        return json_err(StatusCode::FORBIDDEN, "No autorizado.");
    }
    if let Ok(Some(row)) = state.db.get_download(id).await {
        let _ = std::fs::remove_file(format!("data/downloads/{}", row.filename));
    }
    let _ = state.db.delete_download(id).await;
    let _ = state
        .db
        .audit(
            Some(actor.id),
            "download_delete",
            Some(&format!("id={id}")),
            None,
        )
        .await;
    Json(build_admin_downloads_dtos(&state).await).into_response()
}


// ============================================================
// ZLibs / Zen Registry (/api/v1/zlibs/*)
// ============================================================

#[derive(Deserialize)]
struct ZLibListQuery {
    #[serde(default)]
    q: String,
}

async fn zlibs_packages(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ZLibListQuery>,
) -> Response {
    let _user = resolve_bearer_or_guest(&state, &headers).await;
    let rows = state
        .db
        .search_zen_packages(&query.q, 60)
        .await
        .unwrap_or_default();
    let mut out: Vec<ZLibPackageDto> = Vec::with_capacity(rows.len());
    for row in rows {
        let vers = state
            .db
            .list_zen_package_versions(row.id)
            .await
            .unwrap_or_default();
        out.push(crate::handlers::zlibs::summary_row_to_dto(row, vers));
    }
    Json(out).into_response()
}

async fn zlibs_package_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Response {
    let _user = resolve_bearer_or_guest(&state, &headers).await;
    let pkg_name = name.trim().to_ascii_lowercase();
    let detail = match state.db.get_zen_package_detail(&pkg_name).await {
        Ok(Some(d)) => d,
        _ => return json_err(StatusCode::NOT_FOUND, "Paquete no encontrado."),
    };
    let manifest = detail
        .versions
        .first()
        .map(|v| v.manifest.clone())
        .unwrap_or_default();
    let package = crate::handlers::zlibs::summary_row_to_dto(detail.package, detail.versions);
    Json(ZLibPackageDetailDto {
        package,
        readme: detail.readme,
        manifest,
    })
    .into_response()
}

async fn zlibs_mine(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let public_url = crate::handlers::zlibs::effective_public_url(&state.cfg, &headers);
    let payload = crate::handlers::zlibs::build_zlib_account_payload(&state, user.id, &public_url).await;
    Json(payload).into_response()
}

async fn zlibs_create_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let label = serde_json::from_slice::<ZLibCreateTokenRequest>(&body)
        .map(|b| b.label)
        .unwrap_or_else(|_| "Zen CLI".to_string());
    let public_url = crate::handlers::zlibs::effective_public_url(&state.cfg, &headers);
    match state.db.create_zen_cli_token(user.id, &label).await {
        Ok((row, raw_token)) => {
            let cli_command = format!("zen login --token {raw_token} --url {public_url}");
            let _ = state
                .db
                .audit(Some(user.id), "zlib_token_create", Some(&row.token_prefix), None)
                .await;
            Json(ZLibCreateTokenResponse {
                token: raw_token,
                cli_command,
                server_url: public_url,
                item: crate::handlers::zlibs::token_row_to_dto(row),
            })
            .into_response()
        }
        Err(e) => json_err(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error creando token CLI: {e}"),
        ),
    }
}

async fn zlibs_revoke_token(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let _ = state.db.revoke_zen_cli_token(user.id, id).await;
    let _ = state
        .db
        .audit(Some(user.id), "zlib_token_revoke", Some(&format!("id={id}")), None)
        .await;
    let public_url = crate::handlers::zlibs::effective_public_url(&state.cfg, &headers);
    let payload = crate::handlers::zlibs::build_zlib_account_payload(&state, user.id, &public_url).await;
    Json(payload).into_response()
}

async fn zlibs_publish(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ZLibPublishRequest>,
) -> Response {
    let user = match require_bearer_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    match crate::handlers::zlibs::publish_zen_package_core(&state, &user, req).await {
        Ok(res) => (StatusCode::CREATED, Json(res)).into_response(),
        Err((status, msg)) => json_err(status, msg),
    }
}

#[derive(Deserialize)]
struct ChatWsQuery {
    token: Option<String>,
}

async fn resolve_ws_or_query_user(
    state: &AppState,
    headers: &HeaderMap,
    cookies: &tower_cookies::Cookies,
    q_token: Option<String>,
) -> Result<User, Response> {
    let tok = extract_bearer_token(headers)
        .or_else(|| {
            q_token
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .or_else(|| {
            cookies
                .get(&state.cfg.cookie_name)
                .map(|c| c.value().to_string())
                .filter(|s| !s.is_empty())
        });
    let Some(tok) = tok else {
        return Err(json_err(StatusCode::UNAUTHORIZED, "Token de sesión requerido."));
    };
    let Ok(Some(user)) = state.db.get_session_user(&tok).await else {
        return Err(json_err(StatusCode::UNAUTHORIZED, "Sesión inválida o expirada."));
    };
    if let Ok(Some(_)) = state.db.is_user_banned(user.id).await {
        return Err(json_err(StatusCode::FORBIDDEN, "Cuenta suspendida o baneada."));
    }
    if let Ok(Some(_)) = state.db.is_user_suspended(user.id).await {
        return Err(json_err(StatusCode::FORBIDDEN, "Cuenta suspendida temporalmente."));
    }
    Ok(user)
}

async fn chat_ws(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
    cookies: tower_cookies::Cookies,
    Query(q): Query<ChatWsQuery>,
) -> Response {
    let user = match resolve_ws_or_query_user(&state, &headers, &cookies, q.token).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    crate::handlers::chat::upgrade_user_socket(ws, state, user.id).await
}

async fn transmit_ws(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
    headers: HeaderMap,
    cookies: tower_cookies::Cookies,
    Query(q): Query<ChatWsQuery>,
) -> Response {
    let user = match resolve_ws_or_query_user(&state, &headers, &cookies, q.token).await {
        Ok(u) => u,
        Err(resp) => return resp,
    };
    let disp = user.display();
    crate::handlers::transmit::upgrade_transmit_socket(ws, state, user.id, disp).await
}

async fn transmit_ice(
    State(state): State<AppState>,
    headers: HeaderMap,
    cookies: tower_cookies::Cookies,
    Query(q): Query<ChatWsQuery>,
) -> Response {
    if let Err(resp) = resolve_ws_or_query_user(&state, &headers, &cookies, q.token).await {
        return resp;
    }
    let raw = crate::handlers::transmit::build_ice_servers_json();
    let val: serde_json::Value = serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!([]));
    Json(val).into_response()
}

async fn transmit_rooms_list(
    State(state): State<AppState>,
    headers: HeaderMap,
    cookies: tower_cookies::Cookies,
    Query(q): Query<ChatWsQuery>,
) -> Response {
    if let Err(resp) = resolve_ws_or_query_user(&state, &headers, &cookies, q.token).await {
        return resp;
    }
    let rooms = state.transmit_rooms.lock().await;
    let mut out: Vec<TransmitRoomSummaryDto> = rooms
        .values()
        .map(|r| TransmitRoomSummaryDto {
            name: r.name.clone(),
            owner_display: r.owner_display.clone(),
            receiver_count: r.receivers.len(),
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Json(out).into_response()
}

async fn rtc_call_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    cookies: tower_cookies::Cookies,
    Query(q): Query<ChatWsQuery>,
) -> Response {
    if resolve_ws_or_query_user(&state, &headers, &cookies, q.token).await.is_err() {
        return (
            StatusCode::UNAUTHORIZED,
            Html("<!doctype html><html><body style='background:#0a0612;color:#f3e8ff;font-family:sans-serif;display:grid;place-items:center;height:100vh'><h2>Sesión requerida para iniciar la llamada WebRTC</h2></body></html>"),
        )
            .into_response();
    }
    let ice_json = crate::handlers::transmit::build_ice_servers_json();
    let html = format!(
        r#"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Aethravox — Llamada WebRTC</title>
<style>
  :root {{ color-scheme: dark; }}
  * {{ box-sizing: border-box; }}
  body {{ margin:0; background:#090611; color:#f3e8ff; font-family:system-ui,-apple-system,sans-serif; height:100vh; display:flex; flex-direction:column; }}
  .bar {{ display:flex; align-items:center; justify-content:space-between; padding:12px 18px; background:#120d1f; border-bottom:1px solid #2a2042; gap:12px; }}
  .title {{ font-weight:700; font-size:15px; display:flex; align-items:center; gap:8px; }}
  .badge {{ font-size:12px; padding:3px 10px; border-radius:999px; background:rgba(168,85,247,0.2); border:1px solid rgba(168,85,247,0.45); color:#e9d5ff; }}
  .stage {{ position:relative; flex:1; min-height:0; background:#05030a; display:flex; align-items:center; justify-content:center; overflow:hidden; }}
  #remote-vid {{ width:100%; height:100%; object-fit:contain; background:#000; }}
  #local-vid {{ position:absolute; right:16px; bottom:16px; width:200px; max-width:34vw; aspect-ratio:16/9; border-radius:12px; object-fit:cover; border:2px solid #a855f7; background:#140f24; }}
  .controls {{ display:flex; align-items:center; justify-content:center; gap:12px; padding:14px 18px; background:#120d1f; border-top:1px solid #2a2042; flex-wrap:wrap; }}
  button {{ border:1px solid #352954; background:#1b1330; color:#f3e8ff; border-radius:10px; padding:10px 16px; font-weight:600; font-size:13px; cursor:pointer; }}
  button:hover {{ background:#271c45; }}
  button.off {{ background:rgba(245,158,11,0.2); border-color:rgba(245,158,11,0.55); color:#fde68a; }}
  button.end {{ background:#dc2626; border-color:#ef4444; color:#fff; }}
  .timer {{ font-variant-numeric:tabular-nums; font-size:13px; color:#c4b5fd; }}
</style>
</head>
<body>
<div class="bar">
  <div class="title"><span id="peer-name">Llamada Aethravox</span> <span class="badge" id="call-status">Conectando…</span></div>
  <div class="timer" id="call-timer">00:00</div>
</div>
<div class="stage">
  <video id="remote-vid" autoplay playsinline></video>
  <video id="local-vid" autoplay playsinline muted hidden></video>
</div>
<div class="controls">
  <button type="button" id="btn-mute">🎤 Silenciar</button>
  <button type="button" id="btn-cam">📷 Cámara</button>
  <button type="button" id="btn-screen">🖥️ Compartir pantalla</button>
  <button type="button" class="end" id="btn-hang">📵 Colgar</button>
</div>
<script>
(function() {{
  const qs = new URLSearchParams(location.search);
  const token = qs.get('token') || '';
  const convId = parseInt(qs.get('conv_id') || '0', 10);
  const mode = qs.get('mode') || 'voice';
  const role = qs.get('role') || 'caller';
  let callId = qs.get('call_id') || '';
  const peerName = qs.get('name') || 'Contacto';
  document.getElementById('peer-name').textContent = peerName;
  const ICE_SERVERS = {ice_json};

  const statusEl = document.getElementById('call-status');
  const timerEl = document.getElementById('call-timer');
  const remoteVid = document.getElementById('remote-vid');
  const localVid = document.getElementById('local-vid');

  let ws = null;
  let pc = null;
  let localStream = null;
  let screenStream = null;
  let remoteStream = new MediaStream();
  remoteVid.srcObject = remoteStream;
  let muted = false;
  let camOff = mode === 'voice';
  let tStart = 0;
  let tInt = null;

  function setStatus(txt) {{ statusEl.textContent = txt; }}
  function startTimer() {{
    if (tInt) return;
    tStart = Date.now();
    tInt = setInterval(() => {{
      const s = Math.floor((Date.now() - tStart) / 1000);
      const mm = String(Math.floor(s / 60)).padStart(2, '0');
      const ss = String(s % 60).padStart(2, '0');
      timerEl.textContent = mm + ':' + ss;
    }}, 1000);
  }}
  function cleanup() {{
    if (tInt) {{ clearInterval(tInt); tInt = null; }}
    if (pc) {{ try {{ pc.close(); }} catch (_) {{}} pc = null; }}
    if (localStream) {{ localStream.getTracks().forEach(t => t.stop()); localStream = null; }}
    if (screenStream) {{ screenStream.getTracks().forEach(t => t.stop()); screenStream = null; }}
  }}
  function createPC() {{
    if (pc) return pc;
    pc = new RTCPeerConnection({{ iceServers: ICE_SERVERS }});
    if (localStream) localStream.getTracks().forEach(t => pc.addTrack(t, localStream));
    if (screenStream) screenStream.getTracks().forEach(t => pc.addTrack(t, screenStream));
    pc.ontrack = (e) => {{
      (e.streams[0] ? e.streams[0].getTracks() : [e.track]).forEach(tr => remoteStream.addTrack(tr));
    }};
    pc.onicecandidate = (e) => {{
      if (e.candidate && ws && ws.readyState === 1 && callId) {{
        ws.send(JSON.stringify({{ type: 'call_ice', call_id: callId, conversation_id: convId, candidate: e.candidate.toJSON() }}));
      }}
    }};
    pc.onconnectionstatechange = () => {{
      if (!pc) return;
      if (pc.connectionState === 'connected') {{ setStatus('Conectado'); startTimer(); }}
      else if (pc.connectionState === 'disconnected') setStatus('Reconectando…');
      else if (pc.connectionState === 'failed') {{ setStatus('Conexión perdida'); cleanup(); }}
    }};
    return pc;
  }}

  async function initMedia() {{
    try {{
      if (mode === 'screen') {{
        const audioSt = await navigator.mediaDevices.getUserMedia({{ audio: true, video: false }}).catch(() => null);
        screenStream = await navigator.mediaDevices.getDisplayMedia({{ video: true, audio: false }});
        localStream = new MediaStream();
        if (audioSt) audioSt.getAudioTracks().forEach(t => localStream.addTrack(t));
        localVid.srcObject = screenStream;
        localVid.hidden = false;
      }} else {{
        localStream = await navigator.mediaDevices.getUserMedia({{ audio: true, video: mode === 'video' ? {{ facingMode: 'user' }} : false }});
        if (mode === 'video') {{ localVid.srcObject = localStream; localVid.hidden = false; }}
      }}
    }} catch (err) {{
      setStatus('Permiso de cámara/micrófono denegado');
      throw err;
    }}
  }}

  async function boot() {{
    if (!convId) {{ setStatus('Conversación inválida'); return; }}
    try {{ await initMedia(); }} catch (_) {{ return; }}
    const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
    const wsUrl = proto + '//' + location.host + '/api/v1/chat/ws' + (token ? ('?token=' + encodeURIComponent(token)) : '');
    ws = new WebSocket(wsUrl);
    ws.onopen = async () => {{
      if (role === 'callee' && callId) {{
        createPC();
        ws.send(JSON.stringify({{ type: 'call_accept', call_id: callId, conversation_id: convId }}));
        setStatus('Esperando conexión…');
      }} else {{
        setStatus('Llamando…');
        ws.send(JSON.stringify({{ type: 'call_start', conversation_id: convId, call_type: mode === 'voice' ? 'voice' : 'video' }}));
      }}
    }};
    ws.onmessage = async (ev) => {{
      let d; try {{ d = JSON.parse(ev.data); }} catch (_) {{ return; }}
      if (d.type === 'call_ringing') {{
        callId = d.call_id;
        createPC();
        setStatus('Sonando…');
      }} else if (d.type === 'call_accepted') {{
        callId = d.call_id || callId;
        createPC();
        const offer = await pc.createOffer({{ offerToReceiveAudio: true, offerToReceiveVideo: true }});
        await pc.setLocalDescription(offer);
        ws.send(JSON.stringify({{ type: 'call_sdp', call_id: callId, conversation_id: convId, sdp_type: 'offer', sdp: offer.sdp }}));
        setStatus('Conectando…');
      }} else if (d.type === 'call_sdp') {{
        createPC();
        await pc.setRemoteDescription(new RTCSessionDescription({{ type: d.sdp_type, sdp: d.sdp }}));
        if (d.sdp_type === 'offer') {{
          const ans = await pc.createAnswer();
          await pc.setLocalDescription(ans);
          ws.send(JSON.stringify({{ type: 'call_sdp', call_id: d.call_id || callId, conversation_id: convId, sdp_type: 'answer', sdp: ans.sdp }}));
        }}
      }} else if (d.type === 'call_ice' && d.candidate && pc) {{
        await pc.addIceCandidate(new RTCIceCandidate(d.candidate)).catch(() => {{}});
      }} else if (d.type === 'call_end' || d.type === 'call_rejected' || d.type === 'call_unavailable') {{
        setStatus(d.type === 'call_unavailable' ? 'Usuario desconectado' : 'Llamada finalizada');
        cleanup();
      }}
    }};
  }}

  document.getElementById('btn-mute').onclick = () => {{
    muted = !muted;
    if (localStream) localStream.getAudioTracks().forEach(t => t.enabled = !muted);
    const b = document.getElementById('btn-mute');
    b.textContent = muted ? '🔇 Silenciado' : '🎤 Silenciar';
    b.classList.toggle('off', muted);
  }};
  document.getElementById('btn-cam').onclick = async () => {{
    if (!localStream) return;
    const vt = localStream.getVideoTracks();
    if (vt.length) {{
      camOff = !camOff;
      vt.forEach(t => t.enabled = !camOff);
      localVid.hidden = camOff;
    }} else {{
      const vs = await navigator.mediaDevices.getUserMedia({{ video: {{ facingMode: 'user' }} }}).catch(() => null);
      if (vs && vs.getVideoTracks()[0]) {{
        const tr = vs.getVideoTracks()[0];
        localStream.addTrack(tr);
        if (pc) {{
          pc.addTrack(tr, localStream);
          if (ws && ws.readyState === 1 && callId) {{
            const off = await pc.createOffer();
            await pc.setLocalDescription(off);
            ws.send(JSON.stringify({{ type: 'call_sdp', call_id: callId, conversation_id: convId, sdp_type: 'offer', sdp: off.sdp }}));
          }}
        }}
        localVid.srcObject = localStream;
        localVid.hidden = false;
        camOff = false;
      }}
    }}
    const b = document.getElementById('btn-cam');
    b.classList.toggle('off', camOff);
  }};
  document.getElementById('btn-screen').onclick = async () => {{
    if (!pc) return;
    if (screenStream) {{
      screenStream.getTracks().forEach(t => t.stop());
      screenStream = null;
      const camTr = localStream?.getVideoTracks()[0] || null;
      const sender = pc.getSenders().find(s => s.track && s.track.kind === 'video');
      if (sender) await sender.replaceTrack(camTr).catch(() => {{}});
      localVid.srcObject = localStream;
      localVid.hidden = !camTr;
      document.getElementById('btn-screen').classList.remove('off');
      return;
    }}
    const ss = await navigator.mediaDevices.getDisplayMedia({{ video: true, audio: false }}).catch(() => null);
    if (!ss || !ss.getVideoTracks()[0]) return;
    screenStream = ss;
    const tr = ss.getVideoTracks()[0];
    const sender = pc.getSenders().find(s => s.track && s.track.kind === 'video');
    if (sender) {{
      await sender.replaceTrack(tr);
    }} else {{
      pc.addTrack(tr, ss);
      if (ws && ws.readyState === 1 && callId) {{
        const off = await pc.createOffer();
        await pc.setLocalDescription(off);
        ws.send(JSON.stringify({{ type: 'call_sdp', call_id: callId, conversation_id: convId, sdp_type: 'offer', sdp: off.sdp }}));
      }}
    }}
    localVid.srcObject = ss;
    localVid.hidden = false;
    document.getElementById('btn-screen').classList.add('off');
    tr.addEventListener('ended', () => {{ if (screenStream === ss) document.getElementById('btn-screen').click(); }});
  }};
  document.getElementById('btn-hang').onclick = () => {{
    if (ws && ws.readyState === 1 && callId) {{
      ws.send(JSON.stringify({{ type: 'call_end', call_id: callId, conversation_id: convId }}));
    }}
    cleanup();
    setStatus('Colgada');
  }};
  window.addEventListener('beforeunload', () => {{
    if (ws && ws.readyState === 1 && callId) {{
      ws.send(JSON.stringify({{ type: 'call_end', call_id: callId, conversation_id: convId }}));
    }}
  }});
  boot();
}})();
</script>
</body>
</html>"#
    );
    Html(html).into_response()
}

async fn rtc_transmit_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    cookies: tower_cookies::Cookies,
    Query(q): Query<ChatWsQuery>,
) -> Response {
    if resolve_ws_or_query_user(&state, &headers, &cookies, q.token).await.is_err() {
        return (
            StatusCode::UNAUTHORIZED,
            Html("<!doctype html><html><body style='background:#0a0612;color:#f3e8ff;font-family:sans-serif;display:grid;place-items:center;height:100vh'><h2>Sesión requerida para transmitir pantalla</h2></body></html>"),
        )
            .into_response();
    }
    let ice_json = crate::handlers::transmit::build_ice_servers_json();
    let html = format!(
        r#"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Aethravox — Transmitir Pantalla</title>
<style>
  :root {{ color-scheme: dark; }}
  * {{ box-sizing: border-box; }}
  body {{ margin:0; background:#090611; color:#f3e8ff; font-family:system-ui,-apple-system,sans-serif; height:100vh; display:flex; flex-direction:column; }}
  .bar {{ display:flex; align-items:center; justify-content:space-between; padding:12px 18px; background:#120d1f; border-bottom:1px solid #2a2042; gap:10px; flex-wrap:wrap; }}
  .title {{ font-weight:700; font-size:15px; display:flex; align-items:center; gap:8px; }}
  .badge {{ font-size:12px; padding:3px 10px; border-radius:999px; background:rgba(168,85,247,0.2); border:1px solid rgba(168,85,247,0.45); color:#e9d5ff; }}
  .stage {{ flex:1; min-height:0; background:#05030a; display:flex; align-items:center; justify-content:center; padding:12px; }}
  video {{ width:100%; height:100%; object-fit:contain; border-radius:10px; background:#000; }}
  .controls {{ display:flex; align-items:center; justify-content:center; gap:10px; padding:12px 18px; background:#120d1f; border-top:1px solid #2a2042; flex-wrap:wrap; }}
  button {{ border:1px solid #352954; background:#1b1330; color:#f3e8ff; border-radius:10px; padding:9px 15px; font-weight:600; font-size:13px; cursor:pointer; }}
  button.primary {{ background:#9333ea; border-color:#a855f7; color:#fff; }}
  button.end {{ background:#dc2626; border-color:#ef4444; color:#fff; }}
</style>
</head>
<body>
<div class="bar">
  <div class="title"><span id="tx-title">Transmitir Pantalla</span> <span class="badge" id="tx-status">Preparando…</span></div>
  <span id="tx-peers" style="font-size:12px;color:#c4b5fd;"></span>
</div>
<div class="stage">
  <video id="tx-video" autoplay playsinline controls></video>
</div>
<div class="controls">
  <button type="button" class="primary" id="tx-start" hidden>📺 Elegir pantalla y emitir</button>
  <button type="button" id="tx-mic" hidden>🎤 Micrófono</button>
  <button type="button" id="tx-fs">⛶ Pantalla completa</button>
  <button type="button" class="end" id="tx-stop">⏹ Detener / Salir</button>
</div>
<script>
(function() {{
  const qs = new URLSearchParams(location.search);
  const token = qs.get('token') || '';
  const role = qs.get('role') === 'receiver' ? 'receiver' : 'sender';
  const room = (qs.get('room') || 'estudio-01').trim();
  const pass = (qs.get('pass') || 'aethra').trim();
  const source = qs.get('source') === 'camera' ? 'camera' : 'screen';
  const ICE_SERVERS = {ice_json};

  const statusEl = document.getElementById('tx-status');
  const peersEl = document.getElementById('tx-peers');
  const videoEl = document.getElementById('tx-video');
  const startBtn = document.getElementById('tx-start');
  const micBtn = document.getElementById('tx-mic');
  document.getElementById('tx-title').textContent = (role === 'sender' ? 'Emitiendo: ' : 'Viendo: ') + room;

  let ws = null;
  let localStream = null;
  const senderPcs = new Map();
  let rxPc = null;
  let micEnabled = false;

  function setStatus(s) {{ statusEl.textContent = s; }}
  function wsConnect(onOpen) {{
    const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
    const url = proto + '//' + location.host + '/api/v1/transmit/ws' + (token ? ('?token=' + encodeURIComponent(token)) : '');
    ws = new WebSocket(url);
    ws.onopen = onOpen;
    ws.onmessage = async (ev) => {{
      let d; try {{ d = JSON.parse(ev.data); }} catch (_) {{ return; }}
      if (d.type === 'error') {{ setStatus('Error: ' + (d.message || '')); }}
      else if (d.type === 'room_created') {{ setStatus('Sala en vivo (' + d.name + ')'); }}
      else if (d.type === 'room_joined') {{ setStatus('Conectado a ' + (d.name || room)); }}
      else if (d.type === 'room_closed') {{ setStatus('Emisor cerró la transmisión'); cleanup(); }}
      else if (d.type === 'peer_joined' && role === 'sender') {{
        const pc = new RTCPeerConnection({{ iceServers: ICE_SERVERS }});
        senderPcs.set(d.peer_id, pc);
        if (localStream) localStream.getTracks().forEach(t => pc.addTrack(t, localStream));
        pc.onicecandidate = (e) => {{
          if (e.candidate && ws.readyState === 1) {{
            ws.send(JSON.stringify({{ type: 'ice_candidate', target: d.peer_id, candidate: e.candidate.toJSON() }}));
          }}
        }};
        const offer = await pc.createOffer();
        await pc.setLocalDescription(offer);
        ws.send(JSON.stringify({{ type: 'sdp_offer', target: d.peer_id, sdp: offer.sdp }}));
        peersEl.textContent = 'Espectadores: ' + senderPcs.size;
      }} else if (d.type === 'peer_left' && role === 'sender') {{
        const pc = senderPcs.get(d.peer_id);
        if (pc) {{ pc.close(); senderPcs.delete(d.peer_id); }}
        peersEl.textContent = 'Espectadores: ' + senderPcs.size;
      }} else if (d.type === 'sdp_answer' && role === 'sender') {{
        const pc = senderPcs.get(d.from);
        if (pc) await pc.setRemoteDescription(new RTCSessionDescription({{ type: 'answer', sdp: d.sdp }}));
      }} else if (d.type === 'sdp_offer' && role === 'receiver') {{
        if (!rxPc) {{
          rxPc = new RTCPeerConnection({{ iceServers: ICE_SERVERS }});
          const rem = new MediaStream();
          videoEl.srcObject = rem;
          rxPc.ontrack = (e) => {{ (e.streams[0] ? e.streams[0].getTracks() : [e.track]).forEach(tr => rem.addTrack(tr)); }};
          rxPc.onicecandidate = (e) => {{
            if (e.candidate && ws.readyState === 1) {{
              ws.send(JSON.stringify({{ type: 'ice_candidate', target: d.from, candidate: e.candidate.toJSON() }}));
            }}
          }};
        }}
        await rxPc.setRemoteDescription(new RTCSessionDescription({{ type: 'offer', sdp: d.sdp }}));
        const ans = await rxPc.createAnswer();
        await rxPc.setLocalDescription(ans);
        ws.send(JSON.stringify({{ type: 'sdp_answer', target: d.from, sdp: ans.sdp }}));
        setStatus('Recibiendo en vivo');
      }} else if (d.type === 'ice_candidate' && d.candidate) {{
        const pc = role === 'sender' ? senderPcs.get(d.from) : rxPc;
        if (pc) await pc.addIceCandidate(new RTCIceCandidate(d.candidate)).catch(() => {{}});
      }}
    }};
  }}

  function cleanup() {{
    senderPcs.forEach(p => p.close());
    senderPcs.clear();
    if (rxPc) {{ rxPc.close(); rxPc = null; }}
    if (localStream) {{ localStream.getTracks().forEach(t => t.stop()); localStream = null; }}
    if (ws) {{ try {{ ws.close(); }} catch (_) {{}} ws = null; }}
  }}

  async function startSenderCapture() {{
    try {{
      if (source === 'screen' && navigator.mediaDevices?.getDisplayMedia) {{
        localStream = await navigator.mediaDevices.getDisplayMedia({{ video: {{ frameRate: {{ ideal: 30 }} }}, audio: false }});
      }} else {{
        localStream = await navigator.mediaDevices.getUserMedia({{ video: true, audio: false }});
      }}
      videoEl.muted = true;
      videoEl.srcObject = localStream;
      startBtn.hidden = true;
      micBtn.hidden = false;
      localStream.getVideoTracks()[0]?.addEventListener('ended', () => {{ cleanup(); setStatus('Transmisión finalizada'); }});
      wsConnect(() => {{
        ws.send(JSON.stringify({{ type: 'create_room', name: room, password: pass }}));
      }});
    }} catch (e) {{
      setStatus('Permiso cancelado. Pulsa "Elegir pantalla y emitir"');
      startBtn.hidden = false;
    }}
  }}

  startBtn.onclick = startSenderCapture;
  micBtn.onclick = async () => {{
    if (!localStream) return;
    micEnabled = !micEnabled;
    if (micEnabled && localStream.getAudioTracks().length === 0) {{
      const au = await navigator.mediaDevices.getUserMedia({{ audio: true }}).catch(() => null);
      if (au && au.getAudioTracks()[0]) {{
        const at = au.getAudioTracks()[0];
        localStream.addTrack(at);
        senderPcs.forEach(async (pc, pid) => {{
          pc.addTrack(at, localStream);
          if (ws && ws.readyState === 1) {{
            const off = await pc.createOffer();
            await pc.setLocalDescription(off);
            ws.send(JSON.stringify({{ type: 'sdp_offer', target: pid, sdp: off.sdp }}));
          }}
        }});
      }}
    }}
    localStream.getAudioTracks().forEach(t => t.enabled = micEnabled);
    micBtn.textContent = micEnabled ? '🔇 Silenciar mic' : '🎤 Micrófono';
  }};
  document.getElementById('tx-fs').onclick = () => videoEl.requestFullscreen?.().catch(() => {{}});
  document.getElementById('tx-stop').onclick = () => {{ cleanup(); setStatus('Detenida'); }};

  if (role === 'sender') {{
    startSenderCapture();
  }} else {{
    setStatus('Uniéndose a ' + room + '…');
    wsConnect(() => {{
      ws.send(JSON.stringify({{ type: 'join_room', name: room, password: pass }}));
    }});
  }}
}})();
</script>
</body>
</html>"#
    );
    Html(html).into_response()
}
