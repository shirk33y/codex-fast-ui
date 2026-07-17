#[cfg(not(target_arch = "wasm32"))]
use arboard::Clipboard;
use dioxus::html::HasFileData;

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

#[cfg(target_arch = "wasm32")]
pub fn confirm_and_reload(message: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if window.confirm_with_message(message).unwrap_or(false) {
        let _ = window.location().reload();
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn confirm_and_reload(_message: &str) {}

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
pub fn drag_event_has_files(event: &dioxus::html::DragEvent) -> bool {
    let native_event = event.data.downcast::<web_sys::DragEvent>().cloned();
    let Some(native_event) = native_event else {
        return !event.files().is_empty();
    };
    let Some(data_transfer) = native_event.data_transfer() else {
        return !event.files().is_empty();
    };
    data_transfer_has_files(&data_transfer)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn drag_event_has_files(event: &dioxus::html::DragEvent) -> bool {
    !event.files().is_empty()
}

#[cfg(target_arch = "wasm32")]
fn data_transfer_has_files(data_transfer: &web_sys::DataTransfer) -> bool {
    let types = data_transfer.types();
    for index in 0..types.length() {
        if types.get(index).as_string().as_deref() == Some("Files") {
            return true;
        }
    }

    let items = data_transfer.items();
    for index in 0..items.length() {
        if items.get(index).is_some_and(|item| item.kind() == "file") {
            return true;
        }
    }

    data_transfer
        .files()
        .is_some_and(|files| files.length() > 0)
}

#[cfg(target_arch = "wasm32")]
pub fn drag_event_left_window(event: &dioxus::html::DragEvent) -> bool {
    let native_event = event.data.downcast::<web_sys::DragEvent>().cloned();
    let Some(native_event) = native_event else {
        return false;
    };
    let Some(window) = web_sys::window() else {
        return false;
    };
    let width = window
        .inner_width()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0) as i32;
    let height = window
        .inner_height()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0) as i32;
    native_event.client_x() <= 0
        || native_event.client_y() <= 0
        || native_event.client_x() >= width
        || native_event.client_y() >= height
}

#[cfg(not(target_arch = "wasm32"))]
pub fn drag_event_left_window(_event: &dioxus::html::DragEvent) -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
pub fn ensure_file_drag_overlay_listeners() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let installed = js_sys::Reflect::get(
        window.as_ref(),
        &wasm_bindgen::JsValue::from_str("__cfuFileDragOverlayInstalled"),
    )
    .ok()
    .and_then(|value| value.as_bool())
    .unwrap_or(false);
    if installed {
        return;
    }

    let function = js_sys::Function::new_no_args(include_str!("../public/file-drag-overlay.js"));
    if let Err(err) = function.call0(&wasm_bindgen::JsValue::NULL) {
        tracing::warn!("file drag overlay listener install failed: {:?}", err);
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn ensure_file_drag_overlay_listeners() {}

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

    read_file_list(files).await
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub async fn read_file_input_files_by_id(_id: &str) -> Vec<(String, Vec<u8>)> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
pub async fn read_drag_event_files(event: web_sys::DragEvent) -> Vec<(String, Vec<u8>)> {
    let Some(data_transfer) = event.data_transfer() else {
        return Vec::new();
    };

    read_data_transfer_files(&data_transfer).await
}

#[cfg(target_arch = "wasm32")]
pub fn web_clipboard_event(
    event: &dioxus::html::ClipboardEvent,
) -> Option<web_sys::ClipboardEvent> {
    use wasm_bindgen::JsCast;

    event
        .data
        .downcast::<web_sys::Event>()
        .cloned()
        .and_then(|event| event.dyn_into::<web_sys::ClipboardEvent>().ok())
}

#[cfg(target_arch = "wasm32")]
pub fn clipboard_event_has_files(event: &dioxus::html::ClipboardEvent) -> bool {
    let Some(native_event) = web_clipboard_event(event) else {
        return false;
    };
    native_event
        .clipboard_data()
        .is_some_and(|data_transfer| data_transfer_has_files(&data_transfer))
}

#[cfg(target_arch = "wasm32")]
pub async fn read_clipboard_event_files(event: web_sys::ClipboardEvent) -> Vec<(String, Vec<u8>)> {
    let Some(data_transfer) = event.clipboard_data() else {
        return Vec::new();
    };

    read_data_transfer_files(&data_transfer).await
}

#[cfg(target_arch = "wasm32")]
async fn read_data_transfer_files(data_transfer: &web_sys::DataTransfer) -> Vec<(String, Vec<u8>)> {
    let mut result = read_data_transfer_item_files(data_transfer).await;
    if result.is_empty() {
        if let Some(files) = data_transfer.files() {
            result = read_file_list(files).await;
        }
    }
    result
}

#[cfg(target_arch = "wasm32")]
async fn read_data_transfer_item_files(
    data_transfer: &web_sys::DataTransfer,
) -> Vec<(String, Vec<u8>)> {
    let items = data_transfer.items();
    let mut result = Vec::new();
    for index in 0..items.length() {
        let Some(item) = items.get(index) else {
            continue;
        };
        if item.kind() != "file" {
            continue;
        }
        let Ok(Some(file)) = item.get_as_file() else {
            continue;
        };
        if let Some(file) = read_web_file(file).await {
            result.push(file);
        }
    }
    result
}

#[cfg(target_arch = "wasm32")]
async fn read_file_list(files: web_sys::FileList) -> Vec<(String, Vec<u8>)> {
    let mut result = Vec::new();
    for index in 0..files.length() {
        let Some(file) = files.get(index) else {
            continue;
        };
        if let Some(file) = read_web_file(file).await {
            result.push(file);
        }
    }
    result
}

#[cfg(target_arch = "wasm32")]
async fn read_web_file(file: web_sys::File) -> Option<(String, Vec<u8>)> {
    let name = file.name();
    let Ok(buffer) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await else {
        return None;
    };
    let array = js_sys::Uint8Array::new(&buffer);
    let mut bytes = vec![0; array.length() as usize];
    array.copy_to(&mut bytes);
    Some((name, bytes))
}

#[cfg(target_arch = "wasm32")]
pub fn file_drop_canceled() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Ok(value) = js_sys::Reflect::get(
        window.as_ref(),
        &wasm_bindgen::JsValue::from_str("__cfuFileDropCanceled"),
    ) else {
        return false;
    };
    value.as_bool().unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn file_drop_canceled() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
pub fn set_file_drop_canceled(canceled: bool) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let _ = js_sys::Reflect::set(
        window.as_ref(),
        &wasm_bindgen::JsValue::from_str("__cfuFileDropCanceled"),
        &wasm_bindgen::JsValue::from_bool(canceled),
    );
}

#[cfg(not(target_arch = "wasm32"))]
pub fn set_file_drop_canceled(_canceled: bool) {}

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
