//! Núcleo unificado de Aris conectado al backend de Aethravox:
//!   - Exposición de carriles activos según el rol del usuario (`aris.lane.*`).
//!   - Analíticas reales de visitas (`web_visits`) por rango de días.
//!   - Copiloto generador HTML/CSS/JS para Playground (`aris.lane.playground`).
//!   - Constructor de prompt del núcleo con snapshot de datos permitidos.
//!   - Ejecutor seguro de acciones (`send_friend_dm`) validando amistad y rol.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use futures::StreamExt;
use aethravox_core::PlaygroundFileDto;
use serde::{Deserialize, Serialize};

use crate::{
    auth_mw::AuthUser,
    db::analytics::UserArisLanes,
    handlers::aris::{
        external::chat_with_failover,
        ollama::{chat_stream_ollama, OllamaMessage},
    },
    models::User,
    AppState,
};

#[derive(Debug, Deserialize)]
pub struct AnalyticsQuery {
    pub days: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct PlaygroundGenPayload {
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub current_html: String,
    #[serde(default)]
    pub current_css: String,
    #[serde(default)]
    pub current_js: String,
    #[serde(default)]
    pub files: Vec<PlaygroundFileDto>,
    #[serde(default)]
    pub compiler_errors: String,
}

#[derive(Debug, Serialize)]
pub struct PlaygroundGenResponse {
    pub ok: bool,
    pub html: String,
    pub css: String,
    pub js: String,
    pub files: Vec<PlaygroundFileDto>,
    pub entry_file: String,
    pub note: String,
    pub model: String,
    pub provider: String,
}

/// GET /api/aris/core/status (guest-allowed: devuelve estado sin redirigir a /login)
pub async fn api_core_status(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Response {
    let lanes = state.db.user_aris_lanes(&user).await;
    let (role_css_key, role_display) = if user.id == 0 {
        ("invitado".to_string(), "Invitado".to_string())
    } else {
        state.db.role_display(&user).await
    };

    let top_webs_7d = if lanes.analytics {
        state.db.top_webs_in_days(7, 6).await.unwrap_or_default()
    } else {
        Vec::new()
    };

    Json(serde_json::json!({
        "ok": true,
        "is_guest": user.id == 0,
        "username": user.username,
        "display": user.display(),
        "role_css_key": role_css_key,
        "role_display": role_display,
        "lanes": lanes,
        "top_webs_7d": top_webs_7d,
    }))
    .into_response()
}

/// GET /api/aris/core/analytics?days=7 (requiere aris.lane.analytics)
pub async fn api_core_analytics(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Query(q): Query<AnalyticsQuery>,
) -> Response {
    if !state.db.user_has_perm(&user, "aris.lane.analytics").await {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "error": "carril_bloqueado",
                "lane": "aris.lane.analytics",
                "message": "Tu rol no tiene acceso al carril de Analíticas."
            })),
        )
            .into_response();
    }

    let days = q.days.unwrap_or(7).clamp(1, 90);
    let total_visits = state.db.total_visits_in_days(days).await.unwrap_or(0);
    let top_webs = state.db.top_webs_in_days(days, 15).await.unwrap_or_default();

    Json(serde_json::json!({
        "ok": true,
        "days": days,
        "total_visits": total_visits,
        "top_webs": top_webs,
    }))
    .into_response()
}

/// POST /api/aris/playground/generate (requiere aris.lane.playground)
pub async fn api_playground_generate(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<PlaygroundGenPayload>,
) -> Response {
    if !state.db.user_has_perm(&user, "aris.lane.playground").await {
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({
                "error": "carril_bloqueado",
                "lane": "aris.lane.playground",
                "message": "Tu rol no tiene permiso para usar Aris en Playground (aris.lane.playground)."
            })),
        )
            .into_response();
    }

    if payload.prompt.trim().is_empty() && payload.compiler_errors.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "Describe qué quieres construir en Playground." })),
        )
            .into_response();
    }

    let res = run_playground_generation(&state, &payload).await;
    Json(res).into_response()
}

pub(crate) async fn run_playground_generation(
    state: &AppState,
    payload: &PlaygroundGenPayload,
) -> PlaygroundGenResponse {
    let eff_prompt = if payload.prompt.trim().is_empty() && !payload.compiler_errors.trim().is_empty() {
        "Corrige todos los errores de compilación manteniendo la funcionalidad del proyecto."
    } else {
        payload.prompt.trim()
    };
    let mode = normalize_playground_mode(&payload.mode, &payload.files);

    if mode == "web" {
        let (system_prompt, user_prompt) = build_playground_prompts(
            eff_prompt,
            &payload.current_html,
            &payload.current_css,
            &payload.current_js,
        );
        let (html, css, js, note) = match generate_single_completion(state, &system_prompt, &user_prompt, "playground").await {
            Ok((raw, _, _)) => parse_playground_output(&raw, eff_prompt),
            Err(_) => fallback_playground_template(eff_prompt),
        };
        let mut files = Vec::new();
        if !html.trim().is_empty() {
            files.push(PlaygroundFileDto { path: "index.html".into(), content: html.clone() });
        }
        if !css.trim().is_empty() {
            files.push(PlaygroundFileDto { path: "styles.css".into(), content: css.clone() });
        }
        if !js.trim().is_empty() {
            files.push(PlaygroundFileDto { path: "app.js".into(), content: js.clone() });
        }
        return PlaygroundGenResponse {
            ok: true,
            html,
            css,
            js,
            files,
            entry_file: "index.html".into(),
            note,
            model: "Aris".into(),
            provider: "Aris".into(),
        };
    }

    let (system_prompt, user_prompt) = build_playground_project_prompts(
        eff_prompt,
        mode,
        &payload.files,
        &payload.compiler_errors,
    );
    let (files, entry_file, note) = match generate_single_completion(state, &system_prompt, &user_prompt, "playground").await {
        Ok((raw, _, _)) => parse_playground_project_output(&raw, eff_prompt, mode, &payload.files),
        Err(_) => fallback_playground_project(eff_prompt, mode),
    };
    let (html, css, js) = extract_web_preview_parts(&files);
    PlaygroundGenResponse {
        ok: true,
        html,
        css,
        js,
        files,
        entry_file,
        note,
        model: "Aris".into(),
        provider: "Aris".into(),
    }
}

pub(crate) async fn generate_single_completion(
    state: &AppState,
    system_prompt: &str,
    user_prompt: &str,
    channel_label: &str,
) -> Result<(String, String, String), String> {
    let local_enabled = state
        .db
        .aris_get_config("local_enabled")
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

    let msgs = vec![OllamaMessage {
        role: "user".to_string(),
        content: user_prompt.to_string(),
        images: None,
    }];

    if local_enabled {
        if let Ok(mut stream) =
            chat_stream_ollama(&ollama_url, "Aris", system_prompt, msgs.clone()).await
        {
            let mut out = String::new();
            while let Some(chunk) = stream.next().await {
                if let Ok(txt) = chunk {
                    out.push_str(&txt);
                }
            }
            if !out.trim().is_empty() {
                return Ok((out, "Aris".to_string(), "ollama".to_string()));
            }
        }
    }

    chat_with_failover(&state.db.pool, &msgs, system_prompt, channel_label)
        .await
        .map_err(|e| e.to_string())
}

pub(crate) fn build_playground_prompts(
    prompt: &str,
    current_html: &str,
    current_css: &str,
    current_js: &str,
) -> (String, String) {
    let system_prompt = concat!(
        "Eres Aris, ingeniera creativa senior de frontend web en Aethravox Playground.\n",
        "Tu misión es convertir CUALQUIER petición —incluso si es corta, abierta o general (ej. \"un pong\", \"calculadora\", \"reproductor\", \"juego espacial\", \"dashboard\")— ",
        "en una experiencia web COMPLETA, visualmente impactante, responsiva y 100% funcional desde el primer intento, tomando decisiones creativas completas sin pedir aclaraciones.\n\n",
        "Estándares de calidad:\n",
        "- Diseña una interfaz pulida (tema oscuro elegante por defecto salvo que pidan otro, buen contraste, tipografía limpia, animaciones CSS fluidas, controles claros).\n",
        "- Si es un juego o simulación: implementa bucle completo con requestAnimationFrame, puntuación, reinicio, colisiones/física reales y controles de teclado + ratón/táctil.\n",
        "- Si es una herramienta, visualizador o app: implementa estado real, interacción fluida, feedback inmediato, canvas/SVG o Web Audio API cuando enriquezca el resultado.\n",
        "- Código 100% autocontenido en HTML/CSS/JS puro (sin imports ni fetch a APIs privadas).\n\n",
        "Formato de salida OBLIGATORIO:\n",
        "Responde ÚNICAMENTE con un objeto JSON válido (sin texto fuera del JSON) con las 4 claves exactas:\n",
        "- \"html\": contenido HTML limpio que va dentro de <body> (sin <!DOCTYPE>, <html>, <head>, <body>, <style> ni <script>).\n",
        "- \"css\": hoja de estilos CSS completa.\n",
        "- \"js\": código JavaScript completo y listo para ejecutarse.\n",
        "- \"note\": resumen breve en español de qué se construyó o actualizó."
    )
    .to_string();

    let has_ctx = !current_html.trim().is_empty()
        || !current_css.trim().is_empty()
        || !current_js.trim().is_empty();

    let user_prompt = if !has_ctx {
        format!("Construye una experiencia web completa y lista para usar en Playground sobre: {prompt}")
    } else {
        let h: String = current_html.chars().take(6000).collect();
        let c: String = current_css.chars().take(4500).collect();
        let j: String = current_js.chars().take(6000).collect();
        format!(
            "Solicitud del usuario: {prompt}\n\nCódigo actual en Playground (conserva, mejora o reemplaza lo necesario manteniendo coherencia):\n[HTML]\n{h}\n\n[CSS]\n{c}\n\n[JS]\n{j}"
        )
    };
    (system_prompt, user_prompt)
}

fn extract_tag_inner(html: &str, tag: &str) -> (String, String) {
    let lower = html.to_ascii_lowercase();
    let open = format!("<{}", tag);
    let close = format!("</{}>", tag);
    let mut extracted = Vec::new();
    let mut cleaned = String::new();
    let mut pos = 0usize;
    while let Some(rel_start) = lower[pos..].find(&open) {
        let start = pos + rel_start;
        cleaned.push_str(&html[pos..start]);
        if let Some(rel_gt) = html[start..].find('>') {
            let content_start = start + rel_gt + 1;
            if let Some(rel_end) = lower[content_start..].find(&close) {
                let end = content_start + rel_end;
                let inner = html[content_start..end].trim();
                if !inner.is_empty() {
                    extracted.push(inner.to_string());
                }
                pos = end + close.len();
                continue;
            }
        }
        cleaned.push_str(&html[start..]);
        pos = html.len();
        break;
    }
    if pos < html.len() {
        cleaned.push_str(&html[pos..]);
    }
    (cleaned, extracted.join("\n\n"))
}

fn normalize_playground_parts(mut html: String, mut css: String, mut js: String) -> (String, String, String) {
    if html.to_ascii_lowercase().contains("<style") {
        let (clean_h, inline_css) = extract_tag_inner(&html, "style");
        html = clean_h;
        if css.trim().is_empty() && !inline_css.is_empty() {
            css = inline_css;
        }
    }
    if html.to_ascii_lowercase().contains("<script") {
        let (clean_h, inline_js) = extract_tag_inner(&html, "script");
        html = clean_h;
        if js.trim().is_empty() && !inline_js.is_empty() {
            js = inline_js;
        }
    }
    let lower = html.to_ascii_lowercase();
    if let Some(b_start) = lower.find("<body") {
        if let Some(rel_gt) = html[b_start..].find('>') {
            let inner_start = b_start + rel_gt + 1;
            let inner_end = lower[inner_start..]
                .find("</body>")
                .map(|e| inner_start + e)
                .unwrap_or(html.len());
            html = html[inner_start..inner_end].trim().to_string();
        }
    }
    (html.trim().to_string(), css.trim().to_string(), js.trim().to_string())
}

pub(crate) fn parse_playground_output(raw: &str, prompt: &str) -> (String, String, String, String) {
    let trimmed = raw.trim();
    let fenced_json = extract_code_fence(trimmed, "json");
    let json_candidate = fenced_json.as_deref().or_else(|| {
        if let (Some(start), Some(end)) = (trimmed.find('{'), trimmed.rfind('}')) {
            if end > start {
                Some(&trimmed[start..=end])
            } else {
                None
            }
        } else {
            None
        }
    });

    if let Some(candidate) = json_candidate {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(candidate) {
            let raw_html = val["html"].as_str().unwrap_or("").trim().to_string();
            let raw_css = val["css"].as_str().unwrap_or("").trim().to_string();
            let raw_js = val["js"].as_str().unwrap_or("").trim().to_string();
            let (html, css, js) = normalize_playground_parts(raw_html, raw_css, raw_js);
            let note = val["note"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Código generado por Aris e inyectado en el editor.")
                .to_string();
            if !html.is_empty() || !css.is_empty() || !js.is_empty() {
                return (html, css, js, note);
            }
        }
    }

    // 2) Fallback: extraer bloques ```html / ```css / ```js
    let raw_html = extract_code_fence(raw, "html").unwrap_or_default();
    let raw_css = extract_code_fence(raw, "css").unwrap_or_default();
    let raw_js = extract_code_fence(raw, "js")
        .or_else(|| extract_code_fence(raw, "javascript"))
        .unwrap_or_default();

    let (html, css, js) = normalize_playground_parts(raw_html, raw_css, raw_js);
    if !html.is_empty() || !css.is_empty() || !js.is_empty() {
        return (
            html,
            css,
            js,
            "Bloques HTML/CSS/JS extraídos por Aris.".to_string(),
        );
    }

    // 3) Si devolvió HTML crudo sin fences
    if trimmed.contains('<') && trimmed.contains('>') {
        let (h, c, j) = normalize_playground_parts(trimmed.to_string(), String::new(), String::new());
        if !h.is_empty() || !c.is_empty() || !j.is_empty() {
            return (
                h,
                c,
                j,
                "Código web extraído por Aris.".to_string(),
            );
        }
    }

    fallback_playground_template(prompt)
}

fn extract_code_fence(text: &str, lang: &str) -> Option<String> {
    let marker = format!("```{}", lang);
    let lower = text.to_ascii_lowercase();
    let start = lower.find(&marker)?;
    let after = &text[start + marker.len()..];
    let body_start = after.find('\n').map(|i| i + 1).unwrap_or(0);
    let rest = &after[body_start..];
    let end = rest.find("```")?;
    Some(rest[..end].trim().to_string())
}

pub(crate) fn fallback_playground_template(prompt: &str) -> (String, String, String, String) {
    let safe_title: String = prompt
        .chars()
        .filter(|&c| c != '<' && c != '>')
        .take(64)
        .collect();
    let html = format!(
        "<main class=\"card\">\n  <span class=\"tag\">ARiS · PLAYGROUND</span>\n  <h1>{}</h1>\n  <p>Prototipo interactivo listo para personalizar en HTML, CSS y JS.</p>\n  <div class=\"counter-box\">\n    <button id=\"btn-action\">Ejecutar acción</button>\n    <span id=\"counter\">0 interacciones</span>\n  </div>\n</main>",
        if safe_title.is_empty() { "Proyecto Aethravox".to_string() } else { safe_title }
    );
    let css = "body {\n  margin: 0;\n  min-height: 100vh;\n  display: grid;\n  place-items: center;\n  background: #06030C;\n  color: #F4F4F5;\n  font-family: system-ui, sans-serif;\n}\n.card {\n  width: min(440px, 90vw);\n  padding: 28px;\n  border-radius: 16px;\n  background: #0D0818;\n  border: 1px solid #2A2140;\n  box-shadow: 0 20px 50px rgba(0,0,0,.45);\n}\n.tag {\n  font-size: 11px;\n  letter-spacing: .12em;\n  color: #e0a308;\n  font-weight: 700;\n}\nh1 { margin: 10px 0 8px; font-size: 1.4rem; }\np { color: #b0b0c0; line-height: 1.5; }\n.counter-box { display: flex; align-items: center; gap: 12px; margin-top: 18px; }\nbutton {\n  padding: 10px 16px;\n  border: none;\n  border-radius: 10px;\n  background: #e0a308;\n  color: #06030C;\n  font-weight: 700;\n  cursor: pointer;\n}".to_string();
    let js = "let count = 0;\ndocument.getElementById('btn-action').addEventListener('click', () => {\n  count += 1;\n  document.getElementById('counter').textContent = `${count} ${count === 1 ? 'interacción' : 'interacciones'}`;\n});".to_string();
    let note = "Plantilla base generada por Aris.".to_string();
    (html, css, js, note)
}

pub(crate) fn normalize_playground_mode(mode: &str, files: &[PlaygroundFileDto]) -> &'static str {
    match mode.trim().to_ascii_lowercase().as_str() {
        "rust" | "cargo" => "rust",
        "multi" | "files" | "project" | "libre" => "multi",
        "web" | "html" => "web",
        _ => {
            if files.iter().any(|f| {
                let p = f.path.to_ascii_lowercase();
                p == "cargo.toml" || p.ends_with(".rs")
            }) {
                "rust"
            } else if !files.is_empty() {
                "multi"
            } else {
                "web"
            }
        }
    }
}

pub(crate) fn sanitize_playground_rel_path(raw: &str) -> Option<String> {
    let norm = raw.trim().replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in norm.split('/') {
        let s = seg.trim();
        if s.is_empty() || s == "." {
            continue;
        }
        if s == ".." || s.contains(':') || s.contains('\0') {
            return None;
        }
        parts.push(s);
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

fn format_files_context(files: &[PlaygroundFileDto]) -> String {
    if files.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let mut used_chars = 0usize;
    const MAX_TOTAL_CHARS: usize = 26_000;
    for f in files {
        let Some(clean_path) = sanitize_playground_rel_path(&f.path) else {
            continue;
        };
        let snippet: String = if f.content.chars().count() > 6500 {
            let head: String = f.content.chars().take(6500).collect();
            format!("{head}\n// ... (truncado)")
        } else {
            f.content.clone()
        };
        let block = format!("--- FILE: {} ---\n{}\n\n", clean_path, snippet);
        if used_chars + block.len() > MAX_TOTAL_CHARS {
            break;
        }
        used_chars += block.len();
        out.push_str(&block);
    }
    out
}

pub(crate) fn build_playground_project_prompts(
    prompt: &str,
    mode: &str,
    current_files: &[PlaygroundFileDto],
    compiler_errors: &str,
) -> (String, String) {
    let system_prompt = if mode == "rust" {
        concat!(
            "Eres Aris, arquitecta senior de Rust y Cargo en Aethravox Playground.\n",
            "Tu misión es generar o actualizar proyectos Rust MULTI-ARCHIVO completos, bien organizados y que COMPILEN limpio con `cargo check` y `cargo run`.\n\n",
            "Estándares obligatorios:\n",
            "- Incluye siempre un `Cargo.toml` válido (`edition = \"2021\"`, nombre en snake_case minúsculas) y `src/main.rs`.\n",
            "- Organiza el proyecto de forma modular en varios archivos (`src/main.rs`, `src/app.rs`, `src/engine.rs`, `src/models.rs`, `README.md`, etc.) cuando aporte claridad.\n",
            "- Usa preferentemente la biblioteca estándar de Rust (`std`) para que compile rápido y sin depender de librerías pesadas o de sistema, SALVO que el usuario pida explícitamente una crate concreta.\n",
            "- Prohibido dejar `todo!()`, `unimplemented!()` o stubs vacíos: implementa lógica real, interactiva y completa.\n",
            "- Usa rutas relativas limpias (ej. `Cargo.toml`, `src/main.rs`, `src/game.rs`). Nunca uses `..` ni rutas absolutas.\n",
            "- Si se te entregan errores de compilación (`cargo`), corrige TODOS los errores sin romper la estructura del proyecto.\n\n",
            "Formato de salida OBLIGATORIO: responde ÚNICAMENTE con un objeto JSON válido (sin markdown ni texto fuera del JSON) con exactamente estas claves:\n",
            "{\"entry_file\": \"src/main.rs\", \"files\": [{\"path\": \"Cargo.toml\", \"content\": \"...\"}, {\"path\": \"src/main.rs\", \"content\": \"...\"}], \"note\": \"Resumen breve en español\"}"
        ).to_string()
    } else {
        concat!(
            "Eres Aris, arquitecta senior de software multi-archivo en Aethravox Playground.\n",
            "Tu misión es crear o mejorar proyectos completos en varios archivos en el lenguaje o stack que pida el usuario (Rust, HTML/CSS/JS modular, Python, JSON, etc.).\n\n",
            "Estándares obligatorios:\n",
            "- Devuelve la lista completa de archivos del proyecto con código funcional, limpio y sin placeholders ni `TODO`.\n",
            "- Usa rutas relativas limpias (ej. `index.html`, `src/main.rs`, `src/styles.css`, `src/app.js`). Nunca uses `..` ni rutas absolutas.\n",
            "- Si es un proyecto web con HTML/CSS/JS, usa referencias relativas limpias (`styles.css`, `app.js`) o autocontenidas para que la vista previa funcione al instante.\n",
            "- Si el proyecto tiene archivos Rust y llegan errores de compilación, corrígelos todos.\n\n",
            "Formato de salida OBLIGATORIO: responde ÚNICAMENTE con un objeto JSON válido (sin markdown ni texto fuera del JSON) con exactamente estas claves:\n",
            "{\"entry_file\": \"ruta/archivo_principal\", \"files\": [{\"path\": \"archivo1\", \"content\": \"...\"}], \"note\": \"Resumen breve en español\"}"
        ).to_string()
    };

    let files_ctx = format_files_context(current_files);
    let err_trim = compiler_errors.trim();
    let mut user_prompt = format!("Solicitud del usuario:\n{prompt}");
    if !files_ctx.is_empty() {
        user_prompt.push_str(&format!(
            "\n\nArchivos actuales del proyecto (conserva, mejora o agrega archivos manteniendo coherencia):\n{files_ctx}"
        ));
    }
    if !err_trim.is_empty() {
        let err_snippet: String = err_trim.chars().take(6000).collect();
        user_prompt.push_str(&format!(
            "\n\nErrores del compilador a corregir:\n{err_snippet}"
        ));
    }

    (system_prompt, user_prompt)
}

fn infer_fence_blocks(raw: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = raw;
    while let Some(start) = rest.find("```") {
        let after = &rest[start + 3..];
        let Some(nl) = after.find('\n') else {
            break;
        };
        let lang = after[..nl].trim().to_ascii_lowercase();
        let body_rest = &after[nl + 1..];
        let Some(end) = body_rest.find("```") else {
            break;
        };
        let body = body_rest[..end].trim().to_string();
        if !body.is_empty() {
            out.push((lang, body));
        }
        rest = &body_rest[end + 3..];
    }
    out
}

pub(crate) fn parse_playground_project_output(
    raw: &str,
    prompt: &str,
    mode: &str,
    _existing: &[PlaygroundFileDto],
) -> (Vec<PlaygroundFileDto>, String, String) {
    let trimmed = raw.trim();
    let fenced_json = extract_code_fence(trimmed, "json");
    let json_candidate = fenced_json.as_deref().or_else(|| {
        if let (Some(start), Some(end)) = (trimmed.find('{'), trimmed.rfind('}')) {
            if end > start {
                Some(&trimmed[start..=end])
            } else {
                None
            }
        } else {
            None
        }
    });

    if let Some(candidate) = json_candidate {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(candidate) {
            let mut files: Vec<PlaygroundFileDto> = Vec::new();
            if let Some(arr) = val["files"].as_array() {
                for item in arr {
                    let Some(raw_path) = item["path"].as_str() else {
                        continue;
                    };
                    let Some(clean_path) = sanitize_playground_rel_path(raw_path) else {
                        continue;
                    };
                    let content = item["content"].as_str().unwrap_or("").to_string();
                    if let Some(existing) = files.iter_mut().find(|f| f.path == clean_path) {
                        existing.content = content;
                    } else {
                        files.push(PlaygroundFileDto { path: clean_path, content });
                    }
                }
            }
            // Fallback si el modelo devolvió formato web {html, css, js}
            if files.is_empty() {
                let h = val["html"].as_str().unwrap_or("").trim();
                let c = val["css"].as_str().unwrap_or("").trim();
                let j = val["js"].as_str().unwrap_or("").trim();
                if !h.is_empty() || !c.is_empty() || !j.is_empty() {
                    if !h.is_empty() {
                        files.push(PlaygroundFileDto { path: "index.html".into(), content: h.into() });
                    }
                    if !c.is_empty() {
                        files.push(PlaygroundFileDto { path: "styles.css".into(), content: c.into() });
                    }
                    if !j.is_empty() {
                        files.push(PlaygroundFileDto { path: "app.js".into(), content: j.into() });
                    }
                }
            }

            if !files.is_empty() {
                let entry_file = val["entry_file"]
                    .as_str()
                    .and_then(sanitize_playground_rel_path)
                    .filter(|ep| files.iter().any(|f| f.path == *ep))
                    .unwrap_or_else(|| files[0].path.clone());
                let note = val["note"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("Proyecto multi-archivo generado por Aris.")
                    .to_string();
                return (files, entry_file, note);
            }
        }
    }

    // Fallback: extraer bloques markdown (```toml, ```rust, ```html, etc.)
    let blocks = infer_fence_blocks(raw);
    if !blocks.is_empty() {
        let mut files: Vec<PlaygroundFileDto> = Vec::new();
        let mut rust_idx = 0usize;
        for (lang, body) in blocks {
            let first_line = body.lines().next().unwrap_or("").trim();
            let hinted_path = first_line
                .strip_prefix("//")
                .or_else(|| first_line.strip_prefix('#'))
                .map(|s| s.trim())
                .and_then(|s| {
                    if s.contains('.') && !s.contains(' ') && s.len() < 80 {
                        sanitize_playground_rel_path(s)
                    } else {
                        None
                    }
                });

            let path = hinted_path.unwrap_or_else(|| match lang.as_str() {
                "toml" => "Cargo.toml".into(),
                "rust" | "rs" => {
                    rust_idx += 1;
                    if rust_idx == 1 {
                        "src/main.rs".into()
                    } else {
                        format!("src/mod_{}.rs", rust_idx)
                    }
                }
                "html" => "index.html".into(),
                "css" => "styles.css".into(),
                "js" | "javascript" => "app.js".into(),
                "python" | "py" => "main.py".into(),
                "json" => "data.json".into(),
                "md" | "markdown" => "README.md".into(),
                _ => format!("archivo_{}.txt", files.len() + 1),
            });

            if let Some(existing) = files.iter_mut().find(|f| f.path == path) {
                existing.content = body;
            } else {
                files.push(PlaygroundFileDto { path, content: body });
            }
        }
        if !files.is_empty() {
            if mode == "rust" && !files.iter().any(|f| f.path.eq_ignore_ascii_case("cargo.toml")) {
                files.insert(
                    0,
                    PlaygroundFileDto {
                        path: "Cargo.toml".into(),
                        content: default_cargo_toml(),
                    },
                );
            }
            let entry = files
                .iter()
                .find(|f| f.path == "src/main.rs" || f.path == "index.html")
                .map(|f| f.path.clone())
                .unwrap_or_else(|| files[0].path.clone());
            return (
                files,
                entry,
                "Archivos extraídos por Aris.".into(),
            );
        }
    }

    fallback_playground_project(prompt, mode)
}

fn default_cargo_toml() -> String {
    "[package]\nname = \"aethravox_playground\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n".to_string()
}

pub(crate) fn fallback_playground_project(
    prompt: &str,
    mode: &str,
) -> (Vec<PlaygroundFileDto>, String, String) {
    let safe_title: String = prompt
        .chars()
        .filter(|&c| c != '"' && c != '\\' && c != '\n' && c != '\r')
        .take(64)
        .collect();
    let title = if safe_title.is_empty() {
        "Proyecto Aethravox".to_string()
    } else {
        safe_title
    };

    if mode == "rust" {
        let cargo = default_cargo_toml();
        let app_rs = format!(
            "pub struct ProjectInfo {{\n    pub title: &'static str,\n    pub items: Vec<String>,\n}}\n\npub fn build_demo() -> ProjectInfo {{\n    ProjectInfo {{\n        title: \"{}\",\n        items: vec![\n            \"Estructura modular lista en src/\".to_string(),\n            \"Compila 100% local con cargo run\".to_string(),\n        ],\n    }}\n}}\n",
            title
        );
        let main_rs = "mod app;\n\nfn main() {\n    let info = app::build_demo();\n    println!(\"=== {} ===\", info.title);\n    for (idx, item) in info.items.iter().enumerate() {\n        println!(\"{}. {}\", idx + 1, item);\n    }\n}\n".to_string();
        return (
            vec![
                PlaygroundFileDto { path: "Cargo.toml".into(), content: cargo },
                PlaygroundFileDto { path: "src/main.rs".into(), content: main_rs },
                PlaygroundFileDto { path: "src/app.rs".into(), content: app_rs },
            ],
            "src/main.rs".into(),
            "Proyecto base Rust listo para compilar con cargo.".into(),
        );
    }

    let (html, css, js, note) = fallback_playground_template(prompt);
    (
        vec![
            PlaygroundFileDto { path: "index.html".into(), content: html },
            PlaygroundFileDto { path: "styles.css".into(), content: css },
            PlaygroundFileDto { path: "app.js".into(), content: js },
        ],
        "index.html".into(),
        note,
    )
}

pub(crate) fn extract_web_preview_parts(files: &[PlaygroundFileDto]) -> (String, String, String) {
    let html = files
        .iter()
        .find(|f| f.path.eq_ignore_ascii_case("index.html"))
        .or_else(|| files.iter().find(|f| f.path.to_ascii_lowercase().ends_with(".html")))
        .map(|f| f.content.clone())
        .unwrap_or_default();
    let css = files
        .iter()
        .find(|f| f.path.to_ascii_lowercase().ends_with(".css"))
        .map(|f| f.content.clone())
        .unwrap_or_default();
    let js = files
        .iter()
        .find(|f| f.path.to_ascii_lowercase().ends_with(".js"))
        .map(|f| f.content.clone())
        .unwrap_or_default();
    (html, css, js)
}

/// Detecta cuántos días solicita el usuario en su consulta de analítica.
pub fn detect_requested_days(text: &str) -> i64 {
    let lower = text.to_ascii_lowercase();
    if lower.contains("hoy") {
        return 1;
    }
    if lower.contains("ayer") {
        return 2;
    }
    if lower.contains("semana") {
        return 7;
    }
    if lower.contains("mes") {
        return 30;
    }
    // Buscar "<numero> dia" / "<numero> día"
    let tokens: Vec<&str> = lower.split_whitespace().collect();
    for i in 0..tokens.len() {
        if let Ok(n) = tokens[i].trim_matches(|c: char| !c.is_ascii_digit()).parse::<i64>() {
            if let Some(next) = tokens.get(i + 1) {
                if next.starts_with("dia") || next.starts_with("día") {
                    return n.clamp(1, 90);
                }
            }
        }
    }
    7
}

/// Construye el system prompt enriquecido con los datos reales permitidos para el rol.
pub async fn build_core_system_prompt(
    state: &AppState,
    user: &User,
    lanes: &UserArisLanes,
    base_prompt: &str,
    user_msg: &str,
) -> String {
    let days = detect_requested_days(user_msg);
    let snapshot = state.db.build_aris_core_snapshot(user, lanes, days).await;

    format!(
        "{}\n\n\
=== NÚCLEO AETHRAVOX (CONTEXTO REAL Y PERMISOS POR ROL) ===\n\
{}\n\n\
REGLAS ESTRICTAS DE SEGURIDAD Y CARRILES:\n\
1. Responde siempre como Aris (nunca digas 'Aris IA').\n\
2. Para conteos de usuarios, visitas, secciones más usadas o analíticas, usa EXCLUSIVAMENTE los datos reales del bloque ANALÍTICA EN VIVO anterior. Nunca inventes cifras.\n\
3. Si el usuario pide analíticas/visitas y el carril `aris.lane.analytics` está bloqueado para su rol, indícale amablemente que su rol no tiene acceso al carril de Analíticas.\n\
4. Si el usuario pide enviar un mensaje directo (DM) a un amigo y `aris.lane.social` está activo:\n\
   - Verifica que el destinatario esté en la lista de `amigos aceptados` de SOCIAL DEL USUARIO.\n\
   - Si SÍ es su amigo aceptado, al FINAL de tu respuesta incluye una línea exacta con formato:\n\
     [[ARIS_ACTION:send_friend_dm|to=username_exacto|text=mensaje exacto a enviar]]\n\
   - Si NO es amigo aceptado o falta el contenido, NO incluyas la etiqueta y explica por qué.\n\
5. Si `aris.lane.social` está bloqueado y pide enviar mensajes por chat, explica que su rol no tiene habilitado el carril Social.",
        base_prompt.trim(),
        snapshot
    )
}

/// Ejecuta acciones seguras emitidas por Aris (`[[ARIS_ACTION:send_friend_dm|to=...|text=...]]`)
/// y limpia cualquier etiqueta interna antes de guardar/mostrar al usuario.
pub async fn process_aris_core_actions(
    state: &AppState,
    user: &User,
    lanes: &UserArisLanes,
    raw_reply: &str,
) -> String {
    let mut clean_lines: Vec<&str> = Vec::new();
    let mut actions: Vec<(String, String)> = Vec::new();

    for line in raw_reply.lines() {
        let trimmed = line.trim();
        if let Some(inner) = trimmed
            .strip_prefix("[[ARIS_ACTION:")
            .and_then(|s| s.strip_suffix("]]"))
        {
            if let Some(rest) = inner.strip_prefix("send_friend_dm|") {
                let mut to = String::new();
                let mut text = String::new();
                for part in rest.splitn(2, '|') {
                    if let Some(v) = part.strip_prefix("to=") {
                        to = v.trim().to_string();
                    } else if let Some(v) = part.strip_prefix("text=") {
                        text = v.trim().to_string();
                    }
                }
                if !to.is_empty() && !text.is_empty() {
                    actions.push((to, text));
                }
            }
            continue;
        }
        clean_lines.push(line);
    }

    let mut clean_text = clean_lines.join("\n").trim().to_string();

    for (to, body) in actions {
        if !lanes.social {
            clean_text.push_str("\n\n🔒 Tu rol no tiene permiso en el carril Social (`aris.lane.social`).");
            continue;
        }
        match state.db.send_dm_via_aris(user, &to, &body).await {
            Ok((conv_id, target, msg_id)) => {
                // Notificar en tiempo real por WebSocket o Web Push al amigo destinatario
                let created_at = chrono::Utc::now().format("%H:%M").to_string();
                let created_iso = chrono::Utc::now().to_rfc3339();
                let sender_name = user.display();
                let sender_avatar = user.avatar();

                let target_online = {
                    let conns = state.ws_connections.lock().await;
                    if let Some(tx) = conns.get(&target.id) {
                        let _ = tx.send(
                            serde_json::json!({
                                "type": "message",
                                "id": msg_id,
                                "conversation_id": conv_id,
                                "sender_id": user.id,
                                "sender_name": sender_name,
                                "sender_avatar": sender_avatar,
                                "body": body,
                                "time": created_at,
                                "created_iso": created_iso,
                                "status": "delivered"
                            })
                            .to_string(),
                        );
                        true
                    } else {
                        false
                    }
                };

                if !target_online {
                    let push_arc = state.push.clone();
                    let db = state.db.clone();
                    let target_id = target.id;
                    let preview: String = body.chars().take(120).collect();
                    let payload = serde_json::json!({
                        "title": sender_name,
                        "body": preview,
                        "tag": format!("msg-{}", conv_id),
                        "type": "message",
                        "conversation_id": conv_id,
                        "url": "/chat",
                        "requireInteraction": false
                    });
                    tokio::spawn(async move {
                        if let Some(pm) = push_arc.as_ref() {
                            pm.send_to_user(&db, target_id, &payload).await;
                        }
                    });
                }

                clean_text.push_str(&format!(
                    "\n\n✅ Mensaje enviado por chat directo a @{}.",
                    target.username
                ));
            }
            Err(err) => {
                clean_text.push_str(&format!("\n\n⚠️ No se pudo enviar el DM: {}", err));
            }
        }
    }

    clean_text
}
