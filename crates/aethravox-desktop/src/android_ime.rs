#[derive(Debug, Clone)]
pub enum AndroidImeEvent {
    Text(String),
    Backspaces(usize),
    Enter,
    KeyboardHidden,
}

#[cfg(target_os = "android")]
mod imp {
    use super::AndroidImeEvent;
    use jni::objects::{JObject, JString};
    use jni::sys::jint;
    use jni::{JNIEnv, JavaVM};
    use std::sync::Mutex;
    use winit::platform::android::activity::AndroidApp;

    static IME_EVENTS: Mutex<Vec<AndroidImeEvent>> = Mutex::new(Vec::new());
    static EGUI_CTX: Mutex<Option<egui::Context>> = Mutex::new(None);

    pub fn set_egui_ctx(ctx: &egui::Context) {
        if let Ok(mut guard) = EGUI_CTX.lock() {
            if guard.is_none() {
                *guard = Some(ctx.clone());
            }
        }
    }

    fn push_event(ev: AndroidImeEvent) {
        if let Ok(mut q) = IME_EVENTS.lock() {
            q.push(ev);
        }
        if let Ok(guard) = EGUI_CTX.lock() {
            if let Some(ctx) = guard.as_ref() {
                ctx.request_repaint();
            }
        }
    }

    pub fn drain_events() -> Vec<AndroidImeEvent> {
        match IME_EVENTS.lock() {
            Ok(mut q) => std::mem::take(&mut *q),
            Err(_) => Vec::new(),
        }
    }

    fn call_activity_void(aa: Option<&AndroidApp>, method: &str) {
        let Some(aa) = aa else { return };
        let Ok(vm) = (unsafe { JavaVM::from_raw(aa.vm_as_ptr().cast()) }) else {
            return;
        };
        let Ok(mut env) = vm.attach_current_thread() else {
            return;
        };
        let activity = unsafe { JObject::from_raw(aa.activity_as_ptr().cast()) };
        if !activity.is_null() {
            let _ = env.call_method(&activity, method, "()V", &[]);
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
        }
    }

    pub fn show_system_keyboard(aa: Option<&AndroidApp>) {
        call_activity_void(aa, "showSystemKeyboard");
    }

    pub fn hide_system_keyboard(aa: Option<&AndroidApp>) {
        call_activity_void(aa, "hideSystemKeyboard");
    }

    #[no_mangle]
    pub extern "system" fn Java_org_aethravox_studio_MainActivity_nativeOnText(
        mut env: JNIEnv,
        _cls: JObject,
        text: JString,
    ) {
        if let Ok(jstr) = env.get_string(&text) {
            let s: String = jstr.into();
            if !s.is_empty() {
                push_event(AndroidImeEvent::Text(s));
            }
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_org_aethravox_studio_MainActivity_nativeOnBackspaces(
        _env: JNIEnv,
        _cls: JObject,
        count: jint,
    ) {
        if count > 0 {
            push_event(AndroidImeEvent::Backspaces(count as usize));
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_org_aethravox_studio_MainActivity_nativeOnEnter(
        _env: JNIEnv,
        _cls: JObject,
    ) {
        push_event(AndroidImeEvent::Enter);
    }

    #[no_mangle]
    pub extern "system" fn Java_org_aethravox_studio_MainActivity_nativeOnKeyboardHidden(
        _env: JNIEnv,
        _cls: JObject,
    ) {
        push_event(AndroidImeEvent::KeyboardHidden);
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    use super::AndroidImeEvent;

    pub fn set_egui_ctx(_ctx: &egui::Context) {}
    pub fn drain_events() -> Vec<AndroidImeEvent> {
        Vec::new()
    }
}

pub use imp::{drain_events, set_egui_ctx};
#[cfg(target_os = "android")]
pub use imp::{hide_system_keyboard, show_system_keyboard};
