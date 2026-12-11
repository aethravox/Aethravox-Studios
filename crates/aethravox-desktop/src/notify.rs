use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

static WINDOW_FOCUSED: AtomicBool = AtomicBool::new(true);
static ACTIVE_CONV_ID: AtomicI64 = AtomicI64::new(0);
static SELF_USER_ID: AtomicI64 = AtomicI64::new(0);
static WS_CONNECTED: AtomicBool = AtomicBool::new(false);

pub fn set_window_state(focused: bool, active_conv_id: i64) {
    WINDOW_FOCUSED.store(focused, Ordering::Relaxed);
    ACTIVE_CONV_ID.store(active_conv_id, Ordering::Relaxed);
}

pub fn set_self_user_id(user_id: i64) {
    SELF_USER_ID.store(user_id, Ordering::Relaxed);
}

pub fn is_realtime_connected() -> bool {
    WS_CONNECTED.load(Ordering::Relaxed)
}

#[allow(dead_code)]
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

#[allow(dead_code)]
fn build_ws_endpoint(server_url: &str, path: &str) -> String {
    let trimmed = server_url.trim().trim_end_matches('/');
    let ws_base = if let Some(rest) = trimmed.strip_prefix("https://") {
        format!("wss://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("http://") {
        format!("ws://{rest}")
    } else {
        format!("wss://{trimmed}")
    };
    format!("{ws_base}{path}")
}

fn dispatch_chat_ws_json(
    text: &str,
    tx: &tokio::sync::mpsc::UnboundedSender<crate::api::ApiEvent>,
    ctx: &egui::Context,
    notify_os: impl Fn(&str, &str),
) {
    use crate::api::ApiEvent;
    use aethravox_core::ChatMessageDto;

    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return;
    };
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
                    notify_os(&sender, &format_preview(&body));
                }
            }
        }
        "typing" => {
            let conv_id = v["conversation_id"].as_i64().unwrap_or(0);
            let sender_id = v["sender_id"].as_i64().unwrap_or(0);
            let sender_name = v["sender_name"].as_str().unwrap_or("Alguien").to_string();
            let my_id = SELF_USER_ID.load(Ordering::Relaxed);
            if conv_id > 0 && (my_id == 0 || sender_id != my_id) {
                let _ = tx.send(ApiEvent::RealtimeTyping {
                    conversation_id: conv_id,
                    sender_id,
                    sender_name,
                });
                ctx.request_repaint();
            }
        }
        "user_status" => {
            let user_id = v["user_id"].as_i64().unwrap_or(0);
            let online = v["online"].as_bool().unwrap_or(false);
            if user_id > 0 {
                let _ = tx.send(ApiEvent::RealtimeUserStatus { user_id, online });
                ctx.request_repaint();
            }
        }
        "call_incoming" => {
            let call_id = v["call_id"].as_str().unwrap_or("").to_string();
            let conv_id = v["conversation_id"].as_i64().unwrap_or(0);
            let from_name = v["from_name"].as_str().unwrap_or("Llamada").to_string();
            let call_type = v["call_type"].as_str().unwrap_or("voice").to_string();
            let label = if call_type == "video" {
                "📹 Videollamada entrante"
            } else {
                "📞 Llamada de voz entrante"
            };
            notify_os(&from_name, label);
            let _ = tx.send(ApiEvent::RealtimeIncomingCall {
                call_id,
                conversation_id: conv_id,
                from_name,
                call_type,
            });
            ctx.request_repaint();
        }
        "call_ringing" => {
            let call_id = v["call_id"].as_str().unwrap_or("").to_string();
            let conv_id = v["conversation_id"].as_i64().unwrap_or(0);
            let _ = tx.send(ApiEvent::RealtimeCallRinging {
                call_id,
                conversation_id: conv_id,
            });
            ctx.request_repaint();
        }
        "call_accepted" => {
            let call_id = v["call_id"].as_str().unwrap_or("").to_string();
            let conv_id = v["conversation_id"].as_i64().unwrap_or(0);
            let _ = tx.send(ApiEvent::RealtimeCallAccepted {
                call_id,
                conversation_id: conv_id,
            });
            ctx.request_repaint();
        }
        "call_rejected" => {
            let call_id = v["call_id"].as_str().unwrap_or("").to_string();
            let conv_id = v["conversation_id"].as_i64().unwrap_or(0);
            let reason = v["reason"].as_str().unwrap_or("declined").to_string();
            let _ = tx.send(ApiEvent::RealtimeCallRejected {
                call_id,
                conversation_id: conv_id,
                reason,
            });
            ctx.request_repaint();
        }
        "call_unavailable" => {
            let call_id = v["call_id"].as_str().unwrap_or("").to_string();
            let conv_id = v["conversation_id"].as_i64().unwrap_or(0);
            let _ = tx.send(ApiEvent::RealtimeCallUnavailable {
                call_id,
                conversation_id: conv_id,
            });
            ctx.request_repaint();
        }
        "call_end" => {
            let call_id = v["call_id"].as_str().unwrap_or("").to_string();
            let _ = tx.send(ApiEvent::RealtimeCallEnded { call_id });
            ctx.request_repaint();
        }
        "error" => {
            if let Some(msg) = v["message"].as_str() {
                let _ = tx.send(ApiEvent::RealtimeWsError(msg.to_string()));
                ctx.request_repaint();
            }
        }
        _ => {}
    }
}

fn dispatch_transmit_ws_json(
    text: &str,
    tx: &tokio::sync::mpsc::UnboundedSender<crate::api::ApiEvent>,
    ctx: &egui::Context,
) {
    use crate::api::ApiEvent;
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return;
    };
    let kind = v["type"].as_str().unwrap_or("");
    match kind {
        "room_created" => {
            let name = v["name"].as_str().unwrap_or("").to_string();
            let _ = tx.send(ApiEvent::TransmitRoomCreated { name });
            ctx.request_repaint();
        }
        "room_joined" => {
            let name = v["name"].as_str().unwrap_or("").to_string();
            let owner_display = v["owner_display"].as_str().unwrap_or("Emisor").to_string();
            let _ = tx.send(ApiEvent::TransmitRoomJoined {
                name,
                owner_display,
            });
            ctx.request_repaint();
        }
        "peer_joined" => {
            let peer_id = v["peer_id"].as_i64().unwrap_or(0);
            let display = v["display"].as_str().unwrap_or("Espectador").to_string();
            let _ = tx.send(ApiEvent::TransmitPeerJoined { peer_id, display });
            ctx.request_repaint();
        }
        "peer_left" => {
            let peer_id = v["peer_id"].as_i64().unwrap_or(0);
            let _ = tx.send(ApiEvent::TransmitPeerLeft { peer_id });
            ctx.request_repaint();
        }
        "room_closed" => {
            let name = v["name"].as_str().unwrap_or("").to_string();
            let _ = tx.send(ApiEvent::TransmitRoomClosed { name });
            ctx.request_repaint();
        }
        "control_requested" => {
            let peer_id = v["peer_id"].as_i64().unwrap_or(0);
            let display = v["display"].as_str().unwrap_or("Usuario").to_string();
            let _ = tx.send(ApiEvent::TransmitControlRequested { peer_id, display });
            ctx.request_repaint();
        }
        "controller_changed" => {
            let controller_id = v["controller_id"].as_i64();
            let controller_display = v["controller_display"].as_str().unwrap_or("").to_string();
            let _ = tx.send(ApiEvent::TransmitControllerChanged {
                controller_id,
                controller_display,
            });
            ctx.request_repaint();
        }
        "error" => {
            let msg = v["message"].as_str().unwrap_or("Error en sala").to_string();
            let _ = tx.send(ApiEvent::TransmitWsErr(msg));
            ctx.request_repaint();
        }
        _ => {}
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native_ws {
    use super::{
        build_ws_endpoint, dispatch_chat_ws_json, dispatch_transmit_ws_json, format_preview,
        ACTIVE_CONV_ID, WINDOW_FOCUSED, WS_CONNECTED,
    };
    use crate::api::{ApiEvent, AsyncRt};
    use aethravox_core::ChatConversationDto;
    use futures_util::{SinkExt, StreamExt};
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU64, Ordering as AtomicOrd};
    use std::sync::Mutex;
    use std::time::Duration;
    use tokio::sync::mpsc::UnboundedSender;
    use tokio_tungstenite::tungstenite::{
        client::IntoClientRequest,
        http::{header, HeaderValue},
        Message as WsMsg,
    };

    static LISTENER_GEN: AtomicU64 = AtomicU64::new(0);
    static ACTIVE_TASK: Mutex<Option<tokio::task::AbortHandle>> = Mutex::new(None);
    static CHAT_OUT_TX: Mutex<Option<UnboundedSender<String>>> = Mutex::new(None);

    static TX_GEN: AtomicU64 = AtomicU64::new(0);
    static TX_TASK: Mutex<Option<tokio::task::AbortHandle>> = Mutex::new(None);
    static TX_OUT_TX: Mutex<Option<UnboundedSender<String>>> = Mutex::new(None);

    pub fn stop_realtime_listener() {
        LISTENER_GEN.fetch_add(1, AtomicOrd::SeqCst);
        WS_CONNECTED.store(false, AtomicOrd::Relaxed);
        if let Ok(mut out) = CHAT_OUT_TX.lock() {
            *out = None;
        }
        if let Ok(mut guard) = ACTIVE_TASK.lock() {
            if let Some(handle) = guard.take() {
                handle.abort();
            }
        }
    }

    pub fn send_realtime_json(payload: String) -> bool {
        if !WS_CONNECTED.load(AtomicOrd::Relaxed) {
            return false;
        }
        if let Ok(guard) = CHAT_OUT_TX.lock() {
            if let Some(tx) = guard.as_ref() {
                return tx.send(payload).is_ok();
            }
        }
        false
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
                                        let focused = WINDOW_FOCUSED.load(AtomicOrd::Relaxed);
                                        let active_id = ACTIVE_CONV_ID.load(AtomicOrd::Relaxed);
                                        if !focused || active_id != c.id {
                                            super::platform::show_notification(
                                                &c.title,
                                                &format_preview(&c.last_message),
                                            );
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

                let ws_url = build_ws_endpoint(&server_url, "/api/v1/chat/ws");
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
                        let (out_tx, mut out_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
                        if let Ok(mut guard) = CHAT_OUT_TX.lock() {
                            *guard = Some(out_tx);
                        }
                        WS_CONNECTED.store(true, AtomicOrd::Relaxed);
                        let _ = tx.send(ApiEvent::RealtimeWsConnected(true));
                        ctx.request_repaint();

                        let mut ping_iv = tokio::time::interval(Duration::from_secs(25));
                        ping_iv.tick().await;

                        loop {
                            if LISTENER_GEN.load(AtomicOrd::SeqCst) != gen {
                                WS_CONNECTED.store(false, AtomicOrd::Relaxed);
                                return;
                            }
                            tokio::select! {
                                _ = ping_iv.tick() => {
                                    if write.send(WsMsg::Text(r#"{"type":"ping"}"#.into())).await.is_err() {
                                        break;
                                    }
                                }
                                out_item = out_rx.recv() => {
                                    match out_item {
                                        Some(msg) => {
                                            if write.send(WsMsg::Text(msg)).await.is_err() {
                                                break;
                                            }
                                        }
                                        None => break,
                                    }
                                }
                                item = read.next() => {
                                    match item {
                                        Some(Ok(WsMsg::Text(text))) => {
                                            dispatch_chat_ws_json(text.as_str(), &tx, &ctx, |t, b| {
                                                super::platform::show_notification(t, b);
                                            });
                                        }
                                        Some(Ok(WsMsg::Close(_))) | None | Some(Err(_)) => break,
                                        _ => {}
                                    }
                                }
                            }
                        }

                        WS_CONNECTED.store(false, AtomicOrd::Relaxed);
                        if let Ok(mut guard) = CHAT_OUT_TX.lock() {
                            *guard = None;
                        }
                        let _ = tx.send(ApiEvent::RealtimeWsConnected(false));
                        ctx.request_repaint();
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

    pub fn stop_transmit_ws() {
        TX_GEN.fetch_add(1, AtomicOrd::SeqCst);
        if let Ok(mut g) = TX_OUT_TX.lock() {
            *g = None;
        }
        if let Ok(mut g) = TX_TASK.lock() {
            if let Some(h) = g.take() {
                h.abort();
            }
        }
    }

    pub fn send_transmit_json(payload: String) -> bool {
        if let Ok(g) = TX_OUT_TX.lock() {
            if let Some(tx) = g.as_ref() {
                return tx.send(payload).is_ok();
            }
        }
        false
    }

    pub fn start_transmit_ws(
        rt: &AsyncRt,
        tx: tokio::sync::mpsc::UnboundedSender<ApiEvent>,
        ctx: egui::Context,
        server_url: String,
        token: String,
        initial_payload: Option<String>,
    ) {
        stop_transmit_ws();
        let gen = TX_GEN.fetch_add(1, AtomicOrd::SeqCst) + 1;
        let handle = rt.spawn(async move {
            let ws_url = build_ws_endpoint(&server_url, "/api/v1/transmit/ws");
            let Ok(mut req) = ws_url.into_client_request() else {
                let _ = tx.send(ApiEvent::TransmitWsErr("URL WebSocket inválida".into()));
                return;
            };
            if let Ok(hv) = HeaderValue::from_str(&format!("Bearer {token}")) {
                req.headers_mut().insert(header::AUTHORIZATION, hv);
            }
            match tokio_tungstenite::connect_async(req).await {
                Ok((stream, _)) => {
                    let (mut write, mut read) = stream.split();
                    let (out_tx, mut out_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
                    if let Ok(mut g) = TX_OUT_TX.lock() {
                        *g = Some(out_tx.clone());
                    }
                    let _ = tx.send(ApiEvent::TransmitWsConnected(true));
                    if let Some(init) = initial_payload {
                        let _ = out_tx.send(init);
                    }
                    ctx.request_repaint();

                    let mut ping_iv = tokio::time::interval(Duration::from_secs(25));
                    ping_iv.tick().await;
                    loop {
                        if TX_GEN.load(AtomicOrd::SeqCst) != gen {
                            break;
                        }
                        tokio::select! {
                            _ = ping_iv.tick() => {
                                if write.send(WsMsg::Text(r#"{"type":"ping"}"#.into())).await.is_err() {
                                    break;
                                }
                            }
                            out_item = out_rx.recv() => {
                                match out_item {
                                    Some(msg) => {
                                        if write.send(WsMsg::Text(msg)).await.is_err() {
                                            break;
                                        }
                                    }
                                    None => break,
                                }
                            }
                            item = read.next() => {
                                match item {
                                    Some(Ok(WsMsg::Text(text))) => {
                                        dispatch_transmit_ws_json(text.as_str(), &tx, &ctx);
                                    }
                                    Some(Ok(WsMsg::Close(_))) | None | Some(Err(_)) => break,
                                    _ => {}
                                }
                            }
                        }
                    }
                    if let Ok(mut g) = TX_OUT_TX.lock() {
                        *g = None;
                    }
                    let _ = tx.send(ApiEvent::TransmitWsConnected(false));
                    ctx.request_repaint();
                }
                Err(e) => {
                    let _ = tx.send(ApiEvent::TransmitWsErr(format!("No se pudo conectar WS de Transmitir: {e}")));
                    let _ = tx.send(ApiEvent::TransmitWsConnected(false));
                    ctx.request_repaint();
                }
            }
        });
        if let Ok(mut g) = TX_TASK.lock() {
            *g = Some(handle.abort_handle());
        }
    }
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

    pub use super::native_ws::{
        send_realtime_json, send_transmit_json, start_realtime_listener, start_transmit_ws,
        stop_realtime_listener, stop_transmit_ws,
    };
}

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
mod platform {
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;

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

    pub use super::native_ws::{
        send_realtime_json, send_transmit_json, start_realtime_listener, start_transmit_ws,
        stop_realtime_listener, stop_transmit_ws,
    };
}

#[cfg(target_arch = "wasm32")]
mod platform {
    use super::{build_ws_endpoint, dispatch_chat_ws_json, dispatch_transmit_ws_json, WS_CONNECTED};
    use crate::api::{ApiEvent, AsyncRt};
    use serde::{Deserialize, Serialize};
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicU64, Ordering};
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use web_sys::{
        CloseEvent, MessageEvent, Notification, NotificationOptions, NotificationPermission,
        WebSocket,
    };

    const STORAGE_KEY: &str = "aethra_session_v1";
    static WASM_CHAT_GEN: AtomicU64 = AtomicU64::new(0);
    static WASM_TX_GEN: AtomicU64 = AtomicU64::new(0);

    struct WasmSocketSlot {
        ws: WebSocket,
        ping_interval_id: Option<i32>,
    }

    thread_local! {
        static CHAT_WS: RefCell<Option<WasmSocketSlot>> = const { RefCell::new(None) };
        static TX_WS: RefCell<Option<WasmSocketSlot>> = const { RefCell::new(None) };
    }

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

    fn close_slot(slot: WasmSocketSlot) {
        if let Some(id) = slot.ping_interval_id {
            if let Some(win) = web_sys::window() {
                win.clear_interval_with_handle(id);
            }
        }
        slot.ws.set_onopen(None);
        slot.ws.set_onmessage(None);
        slot.ws.set_onclose(None);
        slot.ws.set_onerror(None);
        let _ = slot.ws.close();
    }

    pub fn stop_realtime_listener() {
        WASM_CHAT_GEN.fetch_add(1, Ordering::SeqCst);
        WS_CONNECTED.store(false, Ordering::Relaxed);
        CHAT_WS.with(|cell| {
            if let Some(slot) = cell.borrow_mut().take() {
                close_slot(slot);
            }
        });
    }

    pub fn send_realtime_json(payload: String) -> bool {
        CHAT_WS.with(|cell| {
            if let Some(slot) = cell.borrow().as_ref() {
                if slot.ws.ready_state() == WebSocket::OPEN {
                    return slot.ws.send_with_str(&payload).is_ok();
                }
            }
            false
        })
    }

    fn connect_wasm_chat(
        gen: u64,
        tx: tokio::sync::mpsc::UnboundedSender<ApiEvent>,
        ctx: egui::Context,
        server_url: String,
        token: String,
    ) {
        if WASM_CHAT_GEN.load(Ordering::SeqCst) != gen {
            return;
        }
        let enc_tok = String::from(js_sys::encode_uri_component(&token));
        let ws_url = format!(
            "{}?token={}",
            build_ws_endpoint(&server_url, "/api/v1/chat/ws"),
            enc_tok
        );
        let Ok(ws) = WebSocket::new(&ws_url) else {
            return;
        };

        let tx_open = tx.clone();
        let ctx_open = ctx.clone();
        let ws_open = ws.clone();
        let onopen = Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| {
            if WASM_CHAT_GEN.load(Ordering::SeqCst) != gen {
                return;
            }
            WS_CONNECTED.store(true, Ordering::Relaxed);
            let _ = tx_open.send(ApiEvent::RealtimeWsConnected(true));
            ctx_open.request_repaint();
            let ws_ping = ws_open.clone();
            let ping_cb = Closure::<dyn FnMut()>::wrap(Box::new(move || {
                if WASM_CHAT_GEN.load(Ordering::SeqCst) == gen
                    && ws_ping.ready_state() == WebSocket::OPEN
                {
                    let _ = ws_ping.send_with_str(r#"{"type":"ping"}"#);
                }
            }));
            if let Some(win) = web_sys::window() {
                if let Ok(iv_id) = win.set_interval_with_callback_and_timeout_and_arguments_0(
                    ping_cb.as_ref().unchecked_ref(),
                    25_000,
                ) {
                    CHAT_WS.with(|cell| {
                        if let Some(slot) = cell.borrow_mut().as_mut() {
                            slot.ping_interval_id = Some(iv_id);
                        }
                    });
                }
            }
            ping_cb.forget();
        }));
        ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
        onopen.forget();

        let tx_msg = tx.clone();
        let ctx_msg = ctx.clone();
        let onmessage = Closure::<dyn FnMut(MessageEvent)>::wrap(Box::new(move |ev: MessageEvent| {
            if WASM_CHAT_GEN.load(Ordering::SeqCst) != gen {
                return;
            }
            if let Some(txt) = ev.data().as_string() {
                dispatch_chat_ws_json(&txt, &tx_msg, &ctx_msg, show_notification);
            }
        }));
        ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        onmessage.forget();

        let tx_close = tx;
        let ctx_close = ctx;
        let srv_c = server_url;
        let tok_c = token;
        let onclose = Closure::<dyn FnMut(CloseEvent)>::wrap(Box::new(move |_| {
            if WASM_CHAT_GEN.load(Ordering::SeqCst) != gen {
                return;
            }
            WS_CONNECTED.store(false, Ordering::Relaxed);
            CHAT_WS.with(|cell| {
                if let Some(slot) = cell.borrow_mut().take() {
                    if let Some(id) = slot.ping_interval_id {
                        if let Some(win) = web_sys::window() {
                            win.clear_interval_with_handle(id);
                        }
                    }
                }
            });
            let _ = tx_close.send(ApiEvent::RealtimeWsConnected(false));
            ctx_close.request_repaint();
            let tx_r = tx_close.clone();
            let ctx_r = ctx_close.clone();
            let s_r = srv_c.clone();
            let t_r = tok_c.clone();
            let retry_cb = Closure::<dyn FnMut()>::once(move || {
                connect_wasm_chat(gen, tx_r, ctx_r, s_r, t_r);
            });
            if let Some(win) = web_sys::window() {
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    retry_cb.as_ref().unchecked_ref(),
                    3_000,
                );
            }
            retry_cb.forget();
        }));
        ws.set_onclose(Some(onclose.as_ref().unchecked_ref()));
        onclose.forget();

        CHAT_WS.with(|cell| {
            *cell.borrow_mut() = Some(WasmSocketSlot {
                ws,
                ping_interval_id: None,
            });
        });
    }

    pub fn start_realtime_listener(
        _rt: &AsyncRt,
        tx: tokio::sync::mpsc::UnboundedSender<ApiEvent>,
        ctx: egui::Context,
        server_url: String,
        token: String,
    ) {
        stop_realtime_listener();
        let gen = WASM_CHAT_GEN.fetch_add(1, Ordering::SeqCst) + 1;
        connect_wasm_chat(gen, tx, ctx, server_url, token);
    }

    pub fn stop_transmit_ws() {
        WASM_TX_GEN.fetch_add(1, Ordering::SeqCst);
        TX_WS.with(|cell| {
            if let Some(slot) = cell.borrow_mut().take() {
                close_slot(slot);
            }
        });
    }

    pub fn send_transmit_json(payload: String) -> bool {
        TX_WS.with(|cell| {
            if let Some(slot) = cell.borrow().as_ref() {
                if slot.ws.ready_state() == WebSocket::OPEN {
                    return slot.ws.send_with_str(&payload).is_ok();
                }
            }
            false
        })
    }

    pub fn start_transmit_ws(
        _rt: &AsyncRt,
        tx: tokio::sync::mpsc::UnboundedSender<ApiEvent>,
        ctx: egui::Context,
        server_url: String,
        token: String,
        initial_payload: Option<String>,
    ) {
        stop_transmit_ws();
        let gen = WASM_TX_GEN.fetch_add(1, Ordering::SeqCst) + 1;
        let enc_tok = String::from(js_sys::encode_uri_component(&token));
        let ws_url = format!(
            "{}?token={}",
            build_ws_endpoint(&server_url, "/api/v1/transmit/ws"),
            enc_tok
        );
        let Ok(ws) = WebSocket::new(&ws_url) else {
            let _ = tx.send(ApiEvent::TransmitWsErr("No se pudo abrir WebSocket".into()));
            return;
        };

        let tx_open = tx.clone();
        let ctx_open = ctx.clone();
        let ws_open = ws.clone();
        let onopen = Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| {
            if WASM_TX_GEN.load(Ordering::SeqCst) != gen {
                return;
            }
            let _ = tx_open.send(ApiEvent::TransmitWsConnected(true));
            if let Some(init) = &initial_payload {
                let _ = ws_open.send_with_str(init);
            }
            ctx_open.request_repaint();
        }));
        ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
        onopen.forget();

        let tx_msg = tx.clone();
        let ctx_msg = ctx.clone();
        let onmessage = Closure::<dyn FnMut(MessageEvent)>::wrap(Box::new(move |ev: MessageEvent| {
            if WASM_TX_GEN.load(Ordering::SeqCst) != gen {
                return;
            }
            if let Some(txt) = ev.data().as_string() {
                dispatch_transmit_ws_json(&txt, &tx_msg, &ctx_msg);
            }
        }));
        ws.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        onmessage.forget();

        let tx_close = tx;
        let ctx_close = ctx;
        let onclose = Closure::<dyn FnMut(CloseEvent)>::wrap(Box::new(move |_| {
            if WASM_TX_GEN.load(Ordering::SeqCst) != gen {
                return;
            }
            let _ = tx_close.send(ApiEvent::TransmitWsConnected(false));
            ctx_close.request_repaint();
        }));
        ws.set_onclose(Some(onclose.as_ref().unchecked_ref()));
        onclose.forget();

        TX_WS.with(|cell| {
            *cell.borrow_mut() = Some(WasmSocketSlot {
                ws,
                ping_interval_id: None,
            });
        });
    }
}

#[cfg(target_os = "android")]
pub use platform::{get_playground_dir, set_android_app};

#[cfg(target_arch = "wasm32")]
pub use platform::{request_web_permission, web_permission_granted};

pub use platform::{
    clear_session, consume_pending_conv_id, is_ignoring_battery_optimizations, load_session,
    request_ignore_battery_optimizations, save_session, send_realtime_json, send_transmit_json,
    show_notification, start_realtime_listener, start_transmit_ws, stop_realtime_listener,
    stop_transmit_ws,
};
