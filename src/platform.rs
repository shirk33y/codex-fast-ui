#[cfg(not(target_arch = "wasm32"))]
use arboard::Clipboard;

#[allow(dead_code)]
pub fn copy_text(text: String) {
    if text.trim().is_empty() {
        return;
    }

    let result = copy_text_impl(text);
    if let Err(err) = result {
        tracing::warn!("clipboard copy failed: {err}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_text_impl(text: String) -> Result<(), String> {
    let mut clipboard = Clipboard::new().map_err(|err| err.to_string())?;
    clipboard.set_text(text).map_err(|err| err.to_string())
}

#[cfg(target_arch = "wasm32")]
fn copy_text_impl(text: String) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "window unavailable".to_string())?;
    let clipboard = window.navigator().clipboard();

    wasm_bindgen_futures::spawn_local(async move {
        if let Err(err) = wasm_bindgen_futures::JsFuture::from(clipboard.write_text(&text)).await {
            tracing::warn!("clipboard copy failed: {:?}", err);
        }
    });

    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub fn focus_prompt() {
    focus_element_by_id("composer-prompt");
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn focus_prompt() {}

#[cfg(target_arch = "wasm32")]
pub fn focus_element_by_id(id: &str) {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(element) = document.get_element_by_id(id) else {
        return;
    };
    let Ok(element) = element.dyn_into::<web_sys::HtmlElement>() else {
        return;
    };
    let _ = element.focus();
}

#[cfg(not(target_arch = "wasm32"))]
pub fn focus_element_by_id(_id: &str) {}

#[cfg(target_arch = "wasm32")]
pub fn focus_element_by_id_deferred(id: String) {
    gloo_timers::callback::Timeout::new(0, move || focus_element_by_id(&id)).forget();
}

#[cfg(not(target_arch = "wasm32"))]
pub fn focus_element_by_id_deferred(id: String) {
    focus_element_by_id(&id);
}

#[cfg(target_arch = "wasm32")]
pub async fn yield_to_browser_render() {
    use wasm_bindgen::{closure::Closure, JsCast, JsValue};

    let Some(window) = web_sys::window() else {
        gloo_timers::future::TimeoutFuture::new(0).await;
        return;
    };

    let window_for_request = window.clone();
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        let resolve_on_frame = resolve.clone();
        let callback = Closure::once_into_js(move |_timestamp: f64| {
            let _ = resolve_on_frame.call0(&JsValue::NULL);
        });
        let function = callback.unchecked_ref::<js_sys::Function>();
        if window_for_request
            .request_animation_frame(function)
            .is_err()
        {
            let _ = resolve.call0(&JsValue::NULL);
        }
    });

    if wasm_bindgen_futures::JsFuture::from(promise).await.is_ok() {
        return;
    }

    gloo_timers::future::TimeoutFuture::new(0).await;
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn yield_to_browser_render() {}

#[cfg(target_arch = "wasm32")]
pub fn click_element_by_id(id: &str) {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(element) = document.get_element_by_id(id) else {
        return;
    };
    let Ok(element) = element.dyn_into::<web_sys::HtmlElement>() else {
        return;
    };
    element.click();
}

#[cfg(not(target_arch = "wasm32"))]
pub fn click_element_by_id(_id: &str) {}

#[cfg(target_arch = "wasm32")]
pub fn clear_input_value_by_id(id: &str) {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(element) = document.get_element_by_id(id) else {
        return;
    };
    let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() else {
        return;
    };
    input.set_value("");
}

#[cfg(not(target_arch = "wasm32"))]
pub fn clear_input_value_by_id(_id: &str) {}

#[cfg(target_arch = "wasm32")]
pub async fn read_file_input_files_by_id(id: &str) -> Vec<(String, Vec<u8>)> {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return Vec::new();
    };
    let Some(document) = window.document() else {
        return Vec::new();
    };
    let Some(element) = document.get_element_by_id(id) else {
        return Vec::new();
    };
    let Ok(input) = element.dyn_into::<web_sys::HtmlInputElement>() else {
        return Vec::new();
    };
    let Some(files) = input.files() else {
        return Vec::new();
    };

    let mut result = Vec::new();
    for index in 0..files.length() {
        let Some(file) = files.get(index) else {
            continue;
        };
        let name = file.name();
        let Ok(buffer) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await else {
            continue;
        };
        let array = js_sys::Uint8Array::new(&buffer);
        let mut bytes = vec![0; array.length() as usize];
        array.copy_to(&mut bytes);
        result.push((name, bytes));
    }
    result
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn read_file_input_files_by_id(_id: &str) -> Vec<(String, Vec<u8>)> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
pub fn scroll_conversation_to_bottom() {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(value) = js_sys::Reflect::get(
        window.as_ref(),
        &wasm_bindgen::JsValue::from_str("cfuScrollToBottom"),
    ) else {
        return;
    };
    let Some(function) = value.dyn_ref::<js_sys::Function>() else {
        return;
    };
    let _ = function.call0(&wasm_bindgen::JsValue::NULL);
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn scroll_conversation_to_bottom() {}
