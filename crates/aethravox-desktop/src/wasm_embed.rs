#[derive(Debug, Clone)]
pub enum DeepLinkTarget {
    AuthMode {
        mode: u8,
        reset_token: Option<String>,
        link_code: Option<String>,
    },
    RouteName(String),
    PublicProfile(String),
    ZLibPackage(String),
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::DeepLinkTarget;
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::JsCast;
    use web_sys::{
        Document, Element, HtmlAnchorElement, HtmlButtonElement, HtmlDivElement, HtmlIFrameElement,
        HtmlVideoElement, UrlSearchParams,
    };

    const OVERLAY_ID: &str = "aethra_wasm_overlay";

    pub fn close_overlay() {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        if let Some(el) = doc.get_element_by_id(OVERLAY_ID) {
            el.remove();
        }
    }

    fn create_shell(title: &str, subtitle: Option<&str>, external_url: Option<&str>) -> Option<(Document, Element)> {
        let doc = web_sys::window().and_then(|w| w.document())?;
        let body = doc.body()?;
        close_overlay();

        let overlay = doc
            .create_element("div")
            .ok()?
            .dyn_into::<HtmlDivElement>()
            .ok()?;
        overlay.set_id(OVERLAY_ID);
        let _ = overlay.set_attribute(
            "style",
            "position:fixed;inset:0;z-index:99999;background:rgba(6,3,12,0.88);\
             backdrop-filter:blur(8px);display:flex;align-items:center;justify-content:center;\
             padding:18px;box-sizing:border-box;font-family:system-ui,-apple-system,sans-serif;",
        );

        let card = doc.create_element("div").ok()?;
        let _ = card.set_attribute(
            "style",
            "width:min(1100px,96vw);height:min(86vh,820px);background:#100b1d;\
             border:1px solid rgba(224,163,8,0.45);border-radius:14px;display:flex;\
             flex-direction:column;overflow:hidden;box-shadow:0 24px 64px rgba(0,0,0,0.65);",
        );

        let header = doc.create_element("div").ok()?;
        let _ = header.set_attribute(
            "style",
            "display:flex;align-items:center;justify-content:space-between;gap:12px;\
             padding:12px 16px;background:#161028;border-bottom:1px solid rgba(255,255,255,0.08);",
        );

        let title_wrap = doc.create_element("div").ok()?;
        let _ = title_wrap.set_attribute("style", "display:flex;flex-direction:column;min-width:0;");
        let title_el = doc.create_element("div").ok()?;
        title_el.set_text_content(Some(title));
        let _ = title_el.set_attribute(
            "style",
            "color:#f8f8fc;font-weight:700;font-size:15px;white-space:nowrap;\
             overflow:hidden;text-overflow:ellipsis;",
        );
        let _ = title_wrap.append_child(&title_el);

        if let Some(sub) = subtitle {
            if !sub.trim().is_empty() {
                let sub_el = doc.create_element("div").ok()?;
                sub_el.set_text_content(Some(sub));
                let _ = sub_el.set_attribute("style", "color:#a9a2c4;font-size:12px;margin-top:2px;");
                let _ = title_wrap.append_child(&sub_el);
            }
        }
        let _ = header.append_child(&title_wrap);

        let actions = doc.create_element("div").ok()?;
        let _ = actions.set_attribute("style", "display:flex;align-items:center;gap:8px;flex-shrink:0;");

        if let Some(ext) = external_url {
            if let Some(a) = doc.create_element("a").ok().and_then(|e| e.dyn_into::<HtmlAnchorElement>().ok()) {
                a.set_href(ext);
                a.set_target("_blank");
                a.set_rel("noopener noreferrer");
                a.set_text_content(Some("Abrir aparte ↗"));
                let _ = a.set_attribute(
                    "style",
                    "color:#e0a308;text-decoration:none;font-size:13px;font-weight:600;\
                     padding:6px 12px;border:1px solid rgba(224,163,8,0.4);border-radius:8px;",
                );
                let _ = actions.append_child(&a);
            }
        }

        let close_btn = doc
            .create_element("button")
            .ok()?
            .dyn_into::<HtmlButtonElement>()
            .ok()?;
        close_btn.set_type("button");
        close_btn.set_text_content(Some("✕ Cerrar"));
        let _ = close_btn.set_attribute(
            "style",
            "background:#ef4444;color:#fff;border:none;border-radius:8px;padding:7px 14px;\
             font-weight:700;font-size:13px;cursor:pointer;",
        );
        let cb = Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| {
            close_overlay();
        }));
        close_btn.set_onclick(Some(cb.as_ref().unchecked_ref()));
        cb.forget();
        let _ = actions.append_child(&close_btn);

        let _ = header.append_child(&actions);
        let _ = card.append_child(&header);

        let content = doc.create_element("div").ok()?;
        let _ = content.set_attribute(
            "style",
            "flex:1;min-height:0;background:#000;display:flex;align-items:center;justify-content:center;",
        );
        let _ = card.append_child(&content);
        let _ = overlay.append_child(&card);
        let _ = body.append_child(&overlay);

        Some((doc, content))
    }

    pub fn open_video(title: &str, author: &str, url: &str) {
        let sub = format!("Por @{author}");
        let Some((doc, content)) = create_shell(title, Some(&sub), Some(url)) else {
            return;
        };
        let Ok(el) = doc.create_element("video") else {
            return;
        };
        let Ok(video) = el.dyn_into::<HtmlVideoElement>() else {
            return;
        };
        video.set_src(url);
        video.set_controls(true);
        video.set_autoplay(true);
        let _ = video.set_attribute("playsinline", "");
        let _ = video.set_attribute("style", "width:100%;height:100%;max-height:100%;background:#000;");
        let _ = content.append_child(&video);
    }

    pub fn open_iframe(title: &str, url: &str) {
        let Some((doc, content)) = create_shell(title, None, Some(url)) else {
            return;
        };
        let Ok(el) = doc.create_element("iframe") else {
            return;
        };
        let Ok(iframe) = el.dyn_into::<HtmlIFrameElement>() else {
            return;
        };
        iframe.set_src(url);
        let _ = iframe.set_attribute("style", "width:100%;height:100%;border:none;background:#fff;");
        let _ = content.append_child(&iframe);
    }

    pub fn open_rtc_iframe(title: &str, subtitle: &str, url: &str) {
        let Some((doc, content)) = create_shell(title, Some(subtitle), Some(url)) else {
            return;
        };
        let Ok(el) = doc.create_element("iframe") else {
            return;
        };
        let Ok(iframe) = el.dyn_into::<HtmlIFrameElement>() else {
            return;
        };
        let _ = iframe.set_attribute(
            "allow",
            "camera *; microphone *; display-capture *; autoplay *; fullscreen *",
        );
        iframe.set_src(url);
        let _ = iframe.set_attribute("style", "width:100%;height:100%;border:none;background:#090611;");
        let _ = content.append_child(&iframe);
    }

    pub fn open_srcdoc(title: &str, html: &str) {
        let Some((doc, content)) = create_shell(title, Some("Vista previa en vivo"), None) else {
            return;
        };
        let Ok(el) = doc.create_element("iframe") else {
            return;
        };
        let Ok(iframe) = el.dyn_into::<HtmlIFrameElement>() else {
            return;
        };
        let _ = iframe.set_attribute("sandbox", "allow-scripts allow-modals allow-forms");
        iframe.set_srcdoc(html);
        let _ = iframe.set_attribute("style", "width:100%;height:100%;border:none;background:#fff;");
        let _ = content.append_child(&iframe);
    }

    pub fn detect_deep_link() -> Option<DeepLinkTarget> {
        let loc = web_sys::window().map(|w| w.location())?;
        let path = loc.pathname().ok()?;
        let search = loc.search().ok().unwrap_or_default();
        let params = UrlSearchParams::new_with_str(&search).ok();
        let trimmed = path.trim_matches('/');
        if trimmed.is_empty() || trimmed == "hub" || trimmed == "login" {
            return None;
        }
        if trimmed == "register" {
            return Some(DeepLinkTarget::AuthMode {
                mode: 1,
                reset_token: None,
                link_code: None,
            });
        }
        if trimmed == "recover" || trimmed == "reset" {
            let tok = params.as_ref().and_then(|p| p.get("token"));
            return Some(DeepLinkTarget::AuthMode {
                mode: 2,
                reset_token: tok,
                link_code: None,
            });
        }
        if trimmed == "vincular" {
            let code = params.as_ref().and_then(|p| p.get("code"));
            return Some(DeepLinkTarget::AuthMode {
                mode: 3,
                reset_token: None,
                link_code: code,
            });
        }
        if let Some(username) = trimmed.strip_prefix("u/") {
            let u = username.trim();
            if !u.is_empty() {
                return Some(DeepLinkTarget::PublicProfile(u.to_string()));
            }
        }
        if let Some(pkg) = trimmed.strip_prefix("zlibs/") {
            let p = pkg.trim();
            if !p.is_empty() {
                return Some(DeepLinkTarget::ZLibPackage(p.to_string()));
            }
        }
        Some(DeepLinkTarget::RouteName(trimmed.to_string()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::DeepLinkTarget;

    pub fn open_video(_title: &str, _author: &str, _url: &str) {}
    pub fn open_iframe(_title: &str, _url: &str) {}
    pub fn open_rtc_iframe(_title: &str, _subtitle: &str, _url: &str) {}
    pub fn open_srcdoc(_title: &str, _html: &str) {}
    pub fn close_overlay() {}
    pub fn detect_deep_link() -> Option<DeepLinkTarget> {
        None
    }
}

pub use imp::{close_overlay, detect_deep_link, open_iframe, open_rtc_iframe, open_srcdoc, open_video};
