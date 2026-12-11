use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

static WINDOW_FOCUSED: AtomicBool = AtomicBool::new(true);
static ACTIVE_CONV_ID: AtomicI64 = AtomicI64::new(0);
static SELF_USER_ID: AtomicI64 = AtomicI64::new(0);

pub fn set_window_state(focused: bool, active_conv_id: i64) {
    WINDOW_FOCUSED.store(focused, Ordering::Relaxed);
    ACTIVE_CONV_ID.store(active_conv_id, Ordering::Relaxed);
}

pub fn set_self_user_id(user_id: i64) {
    SELF_USER_ID.store(user_id, Ordering::Relaxed);
}

#[cfg(target_os = "android")]
mod platform {
    use jni::objects::{JObject, JString, JValue};
    use jni::JavaVM;
    use std::sync::OnceLock;
    use winit::platform::android::activity::AndroidApp;

    static ANDROID_APP: OnceLock<AndroidApp> = OnceLock::new();

    pub fn set_android_app(app: AndroidApp) {
        let _ = ANDROID_APP.set(app);
    }

    fn with_activity<R>(f: impl FnOnce(&mut jni::JNIEnv<'_>, &JObject<'_>) -> Option<R>) -> Option<R> {
        let aa = ANDROID_APP.get()?;
        let vm = unsafe { JavaVM::from_raw(aa.vm_as_ptr().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let activity = unsafe { JObject::from_raw(aa.activity_as_ptr().cast()) };
        if activity.is_null() {
            return None;
        }
        let res = f(&mut env, &activity);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        res
    }

    pub fn save_session(server_url: &str, token: &str, user_id: i64) {
        with_activity(|env, activity| {
            let j_url = env.new_string(server_url).ok()?;
            let j_tok = env.new_string(token).ok()?;
            let _ = env.call_method(
                activity,
                "syncPushSession",
                "(Ljava/lang/String;Ljava/lang/String;J)V",
                &[
                    JValue::Object(&JObject::from(j_url)),
                    JValue::Object(&JObject::from(j_tok)),
                    JValue::Long(user_id),
                ],
            );
            Some(())
        });
    }

    pub fn clear_session() {
        with_activity(|env, activity| {
            let _ = env.call_method(activity, "clearPushSession", "()V", &[]);
            Some(())
        });
    }

    pub fn load_session() -> Option<(String, String)> {
        with_activity(|env, activity| {
            let url_obj = env
                .call_method(activity, "getSavedServerUrl", "()Ljava/lang/String;", &[])
                .ok()?
                .l()
                .ok()?;
            let tok_obj = env
                .call_method(activity, "getSavedToken", "()Ljava/lang/String;", &[])
                .ok()?
                .l()
                .ok()?;
            let url_jstr = JString::from(url_obj);
            let tok_jstr = JString::from(tok_obj);
            let url: String = env.get_string(&url_jstr).ok()?.into();
            let tok: String = env.get_string(&tok_jstr).ok()?.into();
            if tok.trim().is_empty() {
                None
            } else {
                Some((url, tok))
            }
        })
    }

    pub fn consume_pending_conv_id() -> i64 {
        with_activity(|env, activity| {
            env.call_method(activity, "consumePendingConvId", "()J", &[])
                .ok()?
                .j()
                .ok()
        })
        .unwrap_or(0)
    }

    pub fn is_ignoring_battery_optimizations() -> bool {
        with_activity(|env, activity| {
            env.call_method(activity, "isIgnoringBatteryOptimizations", "()Z", &[])
                .ok()?
                .z()
                .ok()
        })
        .unwrap_or(true)
    }

    pub fn request_ignore_battery_optimizations() {
        with_activity(|env, activity| {
            let _ = env.call_method(activity, "requestIgnoreBatteryOptimizations", "()V", &[]);
            Some(())
        });
    }

    pub fn show_notification(_title: &str, _body: &str) {}

    pub fn start_realtime_listener(
        _rt: &crate::api::AsyncRt,
        _tx: tokio::sync::mpsc::UnboundedSender<crate::api::ApiEvent>,
        _ctx: egui::Context,
        _server_url: String,
        _token: String,
    ) {
        // En Android, AethraPushService (Kotlin + BootReceiver) mantiene la
        // conexión persistente incluso tras cerrar la app o reiniciar el teléfono.
    }

    pub fn get_playground_dir() -> Option<String> {
        with_activity(|env, activity| {
            let obj = env
                .call_method(activity, "getPlaygroundDir", "()Ljava/lang/String;", &[])
                .ok()?
                .l()
                .ok()?;
            let jstr = JString::from(obj);
            let s: String = env.get_string(&jstr).ok()?.into();
            if s.trim().is_empty() { None } else { Some(s) }
        })
    }
    pub fn stop_realtime_listener() {}
}

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
mod platform {
    use super::{ACTIVE_CONV_ID, SELF_USER_ID, WINDOW_FOCUSED};
    use std::sync::atomic::Ordering;
    use crate::api::{ApiEvent, AsyncRt};
    use aethravox_core::{ChatConversationDto, ChatMessageDto};
    use futures_util::{SinkExt, StreamExt};
    use serde::{Deserialize, Serialize};
    use std::collections::HashMap;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering as AtomicOrd};
    use std::sync::Mutex;
    use std::time::Duration;
    use tokio_tungstenite::tungstenite::{
        client::IntoClientRequest,
        http::{header, HeaderValue},
        Message as WsMsg,
    };

    static LISTENER_GEN: AtomicU64 = AtomicU64::new(0);
    static ACTIVE_TASK: Mutex<Option<tokio::task::AbortHandle>> = Mutex::new(None);

    #[derive(Serialize, Deserialize)]
    struct StoredSession {
        server_url: String,
        token: String,
        #[serde(default)]
        user_id: i64,
    }

    fn session_file_path() -> Option<PathBuf> {
        let base = if cfg!(target_os = "windows") {
            std::env::var_os("APPDATA").map(PathBuf::from)
        } else {
            std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        }?;
        Some(base.join("aethravox").join("session.json"))
    }

    pub fn save_session(server_url: &str, token: &str, user_id: i64) {
        let Some(path) = session_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let data = StoredSession {
            server_url: server_url.trim().trim_end_matches('/').to_string(),
            token: token.trim().to_string(),
            user_id,
        };
        if let Ok(json) = serde_json::to_string(&data) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn clear_session() {
        if let Some(path) = session_file_path() {
            let _ = std::fs::remove_file(path);
        }
    }

    pub fn load_session() -> Option<(String, String)> {
        let path = session_file_path()?;
        let raw = std::fs::read_to_string(path).ok()?;
        let parsed: StoredSession = serde_json::from_str(&raw).ok()?;
        if parsed.token.trim().is_empty() {
            None
        } else {
            Some((parsed.server_url, parsed.token))
        }
    }

    pub fn consume_pending_conv_id() -> i64 {
        0
    }

    pub fn is_ignoring_battery_optimizations() -> bool {
        true
    }

    pub fn request_ignore_battery_optimizations() {}

    pub fn show_notification(title: &str, body: &str) {
        let title = title.to_string();
        let body = body.to_string();
        std::thread::spawn(move || {
            let _ = notify_rust::Notification::new()
                .summary(&title)
                .body(&body)
                .appname("Aethravox Studios")
                .show();
        });
    }

    pub fn stop_realtime_listener() {
        LISTENER_GEN.fetch_add(1, AtomicOrd::SeqCst);
        if let Ok(mut guard) = ACTIVE_TASK.lock() {
            if let Some(handle) = guard.take() {
                handle.abort();
            }
        }
    }

    fn build_ws_url(server_url: &str) -> String {
        let trimmed = server_url.trim().trim_end_matches('/');
        let ws_base = if let Some(rest) = trimmed.strip_prefix("https://") {
            format!("wss://{rest}")
        } else if let Some(rest) = trimmed.strip_prefix("http://") {
            format!("ws://{rest}")
        } else {
            format!("wss://{trimmed}")
        };
        format!("{ws_base}/api/v1/chat/ws")
    }

    fn format_preview(raw: &str) -> String {
        if raw.starts_with("[IMAGE]") {
            "📷 Imagen".to_string()
        } else if raw.starts_with("[VOICE]") {
            "🎙️ Nota de voz".to_string()
        } else if raw.starts_with("[FILE]") {
            "📎 Archivo".to_string()
        } else {
            let truncated: String = raw.chars().take(140).collect();
            if raw.chars().count() > 140 {
                format!("{truncated}…")
            } else {
                truncated
            }
        }
    }

    pub fn start_realtime_listener(
        rt: &AsyncRt,
        tx: tokio::sync::mpsc::UnboundedSender<ApiEvent>,
        ctx: egui::Context,
        server_url: String,
        token: String,
    ) {
        stop_realtime_listener();
        let gen = LISTENER_GEN.fetch_add(1, AtomicOrd::SeqCst) + 1;
        let handle = rt.spawn(async move {
            let mut backoff_secs = 2u64;
            let mut fallback_mode = false;
            let mut last_unread: HashMap<i64, i64> = HashMap::new();

            loop {
                if LISTENER_GEN.load(AtomicOrd::SeqCst) != gen {
                    break;
                }

                if fallback_mode {
                    let client = reqwest::Client::new();
                    let url = format!("{}/api/v1/chat/conversations", server_url.trim_end_matches('/'));
                    if let Ok(resp) = client.get(&url).bearer_auth(&token).send().await {
                        if resp.status().as_u16() == 401 || resp.status().as_u16() == 403 {
                            break;
                        }
                        if let Ok(convs) = resp.json::<Vec<ChatConversationDto>>().await {
                            for c in &convs {
                                let prev = last_unread.insert(c.id, c.unread_count);
                                if let Some(p) = prev {
                                    if c.unread_count > p {
                                        let focused = WINDOW_FOCUSED.load(Ordering::Relaxed);
                                        let active_id = ACTIVE_CONV_ID.load(Ordering::Relaxed);
                                        if !focused || active_id != c.id {
                                            show_notification(&c.title, &format_preview(&c.last_message));
                                        }
                                        let _ = tx.send(ApiEvent::ConversationsLoaded(convs.clone()));
                                        ctx.request_repaint();
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    tokio::time::sleep(Duration::from_secs(10)).await;
                    continue;
                }

                let ws_url = build_ws_url(&server_url);
                let Ok(mut req) = ws_url.into_client_request() else {
                    break;
                };
                if let Ok(hv) = HeaderValue::from_str(&format!("Bearer {token}")) {
                    req.headers_mut().insert(header::AUTHORIZATION, hv);
                }

                match tokio_tungstenite::connect_async(req).await {
                    Ok((stream, _)) => {
                        backoff_secs = 2;
                        let (mut write, mut read) = stream.split();
                        let mut ping_iv = tokio::time::interval(Duration::from_secs(25));
                        ping_iv.tick().await;

                        loop {
                            if LISTENER_GEN.load(AtomicOrd::SeqCst) != gen {
                                return;
                            }
                            tokio::select! {
                                _ = ping_iv.tick() => {
                                    if write.send(WsMsg::Text(r#"{"type":"ping"}"#.into())).await.is_err() {
                                        break;
                                    }
                                }
                                item = read.next() => {
                                    match item {
                                        Some(Ok(WsMsg::Text(text))) => {
                                            if let Ok(v) = serde_json::from_str::<serde_json::Value>(text.as_str()) {
                                                let kind = v["type"].as_str().unwrap_or("");
                                                match kind {
                                                    "message" => {
                                                        let is_self = v["is_self"].as_bool().unwrap_or(false);
                                                        let sender_id = v["sender_id"].as_i64().unwrap_or(0);
                                                        let my_id = SELF_USER_ID.load(Ordering::Relaxed);
                                                        let mine = is_self || (my_id > 0 && sender_id == my_id);
                                                        let conv_id = v["conversation_id"].as_i64().unwrap_or(0);
                                                        let sender = v["sender_name"].as_str().unwrap_or("Mensaje").to_string();
                                                        let body = v["body"].as_str().unwrap_or("").to_string();
                                                        let dto = ChatMessageDto {
                                                            id: v["id"].as_i64().unwrap_or(0),
                                                            conversation_id: conv_id,
                                                            sender: sender.clone(),
                                                            content: body.clone(),
                                                            created_at: v["time"].as_str().unwrap_or("").to_string(),
                                                            is_mine: mine,
                                                        };
                                                        let _ = tx.send(ApiEvent::RealtimeChatMessage(dto));
                                                        ctx.request_repaint();
                                                        if !mine {
                                                            let focused = WINDOW_FOCUSED.load(Ordering::Relaxed);
                                                            let active_id = ACTIVE_CONV_ID.load(Ordering::Relaxed);
                                                            if !focused || active_id != conv_id {
                                                                show_notification(&sender, &format_preview(&body));
                                                            }
                                                        }
                                                    }
                                                    "call_incoming" => {
                                                        let call_id = v["call_id"].as_str().unwrap_or("").to_string();
                                                        let conv_id = v["conversation_id"].as_i64().unwrap_or(0);
                                                        let from_name = v["from_name"].as_str().unwrap_or("Llamada").to_string();
                                                        let call_type = v["call_type"].as_str().unwrap_or("voice").to_string();
                                                        let label = if call_type == "video" {
                                                            "📞 Videollamada entrante"
                                                        } else {
                                                            "📞 Llamada de voz entrante"
                                                        };
                                                        show_notification(&from_name, label);
                                                        let _ = tx.send(ApiEvent::RealtimeIncomingCall {
                                                            call_id,
                                                            conversation_id: conv_id,
                                                            from_name,
                                                            call_type,
                                                        });
                                                        ctx.request_repaint();
                                                    }
                                                    "call_end" | "call_rejected" | "call_accepted" => {
                                                        let call_id = v["call_id"].as_str().unwrap_or("").to_string();
                                                        let _ = tx.send(ApiEvent::RealtimeCallEnded { call_id });
                                                        ctx.request_repaint();
                                                    }
                                                    _ => {}
                                                }
                                            }
                                        }
                                        Some(Ok(WsMsg::Close(_))) | None | Some(Err(_)) => break,
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }
                    Err(tokio_tungstenite::tungstenite::Error::Http(resp)) => {
                        let code = resp.status().as_u16();
                        if code == 401 || code == 403 {
                            break;
                        }
                        if code == 404 {
                            fallback_mode = true;
                            continue;
                        }
                    }
                    Err(_) => {}
                }

                tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
                backoff_secs = (backoff_secs * 2).min(30);
            }
        });
        if let Ok(mut guard) = ACTIVE_TASK.lock() {
            *guard = Some(handle.abort_handle());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use crate::api::{ApiEvent, AsyncRt};
    use serde::{Deserialize, Serialize};
    use web_sys::{Notification, NotificationOptions, NotificationPermission};

    const STORAGE_KEY: &str = "aethra_session_v1";

    #[derive(Serialize, Deserialize)]
    struct StoredSession {
        server_url: String,
        token: String,
    }

    pub fn save_session(server_url: &str, token: &str, _user_id: i64) {
        let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
            return;
        };
        let data = StoredSession {
            server_url: server_url.trim().trim_end_matches('/').to_string(),
            token: token.trim().to_string(),
        };
        if let Ok(json) = serde_json::to_string(&data) {
            let _ = storage.set_item(STORAGE_KEY, &json);
        }
    }

    pub fn clear_session() {
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = storage.remove_item(STORAGE_KEY);
        }
    }

    pub fn load_session() -> Option<(String, String)> {
        let storage = web_sys::window().and_then(|w| w.local_storage().ok().flatten())?;
        let raw = storage.get_item(STORAGE_KEY).ok().flatten()?;
        let parsed: StoredSession = serde_json::from_str(&raw).ok()?;
        if parsed.token.trim().is_empty() {
            None
        } else {
            Some((parsed.server_url, parsed.token))
        }
    }

    pub fn consume_pending_conv_id() -> i64 {
        0
    }

    pub fn is_ignoring_battery_optimizations() -> bool {
        true
    }

    pub fn request_ignore_battery_optimizations() {}

    pub fn request_web_permission() {
        if let Ok(p) = Notification::request_permission() {
            let _ = p;
        }
    }

    pub fn web_permission_granted() -> bool {
        Notification::permission() == NotificationPermission::Granted
    }

    pub fn show_notification(title: &str, body: &str) {
        if Notification::permission() != NotificationPermission::Granted {
            return;
        }
        let opts = NotificationOptions::new();
        opts.set_body(body);
        let _ = Notification::new_with_options(title, &opts);
    }

    pub fn start_realtime_listener(
        _rt: &AsyncRt,
        _tx: tokio::sync::mpsc::UnboundedSender<ApiEvent>,
        _ctx: egui::Context,
        _server_url: String,
        _token: String,
    ) {
    }

    pub fn stop_realtime_listener() {}
}

#[cfg(target_os = "android")]
pub use platform::{get_playground_dir, set_android_app};

#[cfg(target_arch = "wasm32")]
pub use platform::{request_web_permission, web_permission_granted};

pub use platform::{
    clear_session, consume_pending_conv_id, is_ignoring_battery_optimizations, load_session,
    request_ignore_battery_optimizations, save_session, show_notification,
    start_realtime_listener, stop_realtime_listener,
};
