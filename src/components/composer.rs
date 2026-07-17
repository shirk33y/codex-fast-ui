use crate::components::attachments::{
    draft_preview, AttachmentDraft, AttachmentGallery, AttachmentPreview, AttachmentThumb,
};
use crate::components::popup::use_outside_dismiss;
use crate::platform;
use crate::types::{user_input_text, ModelSummary, ThreadItem, Turn, UserInput};
use base64::Engine as _;
use dioxus::html::{FileData, HasFileData, Key, Modifiers};
use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct PromptSubmission {
    pub prompt: String,
    pub attachments: Vec<UserInput>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextUsage {
    pub used_tokens: u64,
    pub max_tokens: Option<u64>,
}

const COMPOSER_FILE_INPUT_ID: &str = "composer-file-input";

#[component]
pub fn Composer(
    models: Vec<ModelSummary>,
    selected_model: String,
    recent_models: Vec<String>,
    selected_effort: String,
    draft_key: String,
    prompt_text: String,
    context_usage: ContextUsage,
    sending: bool,
    disabled: bool,
    status: Option<String>,
    error: Option<String>,
    stop_turn: Option<crate::components::shell::StopTurnAction>,
    file_drag_visible: bool,
    on_select_model: EventHandler<String>,
    on_select_effort: EventHandler<String>,
    on_prompt_change: EventHandler<String>,
    on_submit_prompt: EventHandler<PromptSubmission>,
    on_stop_turn: EventHandler<crate::components::shell::StopTurnAction>,
    on_file_drag_visible_change: EventHandler<bool>,
) -> Element {
    let mut attachment_drafts = use_signal(Vec::<AttachmentDraft>::new);
    let mut preview_attachment = use_signal(|| None::<AttachmentPreview>);
    let mut active_draft_key = use_signal(|| draft_key.clone());
    let mut attach_menu_open = use_signal(|| false);
    use_outside_dismiss(
        "composer-attach-menu".to_string(),
        attach_menu_open,
        move || {
            attach_menu_open.set(false);
        },
    );
    use_effect(|| {
        platform::ensure_file_drag_overlay_listeners();
    });
    use_effect({
        let draft_key = draft_key.clone();
        move || {
            if active_draft_key.peek().as_str() != draft_key.as_str() {
                active_draft_key.set(draft_key.clone());
                attachment_drafts.set(Vec::new());
            }
        }
    });
    let current_text = prompt_text;
    let current_attachments = attachment_drafts.read().clone();
    let can_submit =
        can_submit_prompt(&current_text, &current_attachments) && !sending && !disabled;
    let show_stop_button = composer_stop_button_visible(stop_turn.as_ref());
    let chart_style = context_chart_style(&context_usage);
    let context_title = context_title(&context_usage);
    let model_options = model_select_options(&models);
    let recent_model_options = recent_select_options(&model_options, &recent_models, 4);
    let effort_options = effort_select_options(&models, &selected_model);
    let status_message = composer_status_message(status.as_deref());
    let prompt_for_enter = current_text.clone();
    let prompt_for_click = current_text.clone();
    let drag_overlay_class = drag_overlay_class(file_drag_visible);

    rsx! {
        div {
            class: "space-y-1.5",
            "data-testid": "composer",
            "data-cfu-sending": if sending { "true" } else { "false" },
            div {
                class: "{drag_overlay_class}",
                "data-testid": "composer-drag-overlay",
                ondragover: move |event| event.prevent_default(),
                ondrop: move |event| {
                    event.prevent_default();
                    if platform::file_drop_canceled() {
                        platform::set_file_drop_canceled(false);
                        on_file_drag_visible_change.call(false);
                        return;
                    }
                    append_dropped_attachment_files(event, attachment_drafts);
                    platform::set_file_drop_canceled(false);
                    on_file_drag_visible_change.call(false);
                },
                div { "Drop files here" }
            }
            if let Some(error) = error {
                div { class: "flex items-center justify-between gap-3 px-1 text-xs",
                    div { class: "min-w-0 truncate text-bad", "{error}" }
                }
            } else if let Some(status_message) = status_message {
                div {
                    class: "flex items-center justify-between gap-3 px-1 text-xs text-bad",
                    "data-testid": "composer-status",
                    div { class: "min-w-0 truncate", "{status_message}" }
                }
            }
            div {
                class: "{composer_surface_class()}",
                "data-testid": "composer-drop-zone",
                ondragover: move |event| event.prevent_default(),
                ondrop: move |event| {
                    event.prevent_default();
                    if platform::file_drop_canceled() {
                        platform::set_file_drop_canceled(false);
                        on_file_drag_visible_change.call(false);
                        return;
                    }
                    append_dropped_attachment_files(event, attachment_drafts);
                    platform::set_file_drop_canceled(false);
                    on_file_drag_visible_change.call(false);
                },
                input {
                    id: "{COMPOSER_FILE_INPUT_ID}",
                    class: "sr-only",
                    r#type: "file",
                    accept: "image/*",
                    multiple: true,
                    name: "attachments",
                    "data-testid": "composer-file-input",
                    onchange: move |event| {
                        append_selected_attachment_files(event.files(), attachment_drafts);
                        attach_menu_open.set(false);
                    },
                }
                if !current_attachments.is_empty() {
                    div { class: "flex flex-wrap gap-2 px-2 pt-2", "data-testid": "composer-attachments",
                        for (index, attachment) in current_attachments.iter().cloned().enumerate() {
                            AttachmentThumb {
                                key: "{attachment_draft_key(&attachment, index)}",
                                attachment: draft_preview(&attachment),
                                on_remove: move |_| {
                                    let mut drafts = attachment_drafts.write();
                                    if index < drafts.len() {
                                        drafts.remove(index);
                                    }
                                },
                                on_preview: move |attachment| preview_attachment.set(Some(attachment)),
                            }
                        }
                    }
                }
                div { class: "px-3 pt-2",
                    textarea {
                        id: "composer-prompt",
                        class: "max-h-40 w-full resize-none bg-transparent py-1.5 text-sm leading-5 text-ink outline-none placeholder:text-muted",
                        style: "{composer_prompt_min_height_style()}",
                        "data-testid": "composer-prompt",
                        rows: "{composer_prompt_rows()}",
                        value: "{current_text}",
                        placeholder: "Ask Codex",
                        disabled,
                        autofocus: true,
                        onpaste: move |event| {
                            #[cfg(not(target_arch = "wasm32"))]
                            {
                                let _ = event;
                            }
                            #[cfg(target_arch = "wasm32")]
                            {
                                if !platform::clipboard_event_has_files(&event) {
                                    return;
                                }
                                event.prevent_default();
                                append_pasted_attachment_files(event, attachment_drafts);
                            }
                        },
                        oninput: move |event| on_prompt_change.call(normalize_prompt_text(&event.value())),
                        onkeydown: move |event| {
                            if disabled {
                                event.prevent_default();
                                return;
                            }
                            if event.key() == Key::Enter
                                && !event.modifiers().contains(Modifiers::SHIFT)
                            {
                                event.prevent_default();
                                let prompt = prompt_for_enter.clone();
                                let drafts = { attachment_drafts.peek().clone() };
                                if !can_submit_prompt(&prompt, &drafts) {
                                    return;
                                }
                                on_prompt_change.call(String::new());
                                attachment_drafts.set(Vec::new());
                                on_submit_prompt.call(PromptSubmission {
                                    prompt,
                                    attachments: attachment_inputs(drafts),
                                });
                            }
                        },
                    }
                }
                div { class: "flex items-center justify-between gap-2 px-2 pb-2 pt-1.5",
                    div {
                        id: "composer-attach-menu",
                        class: "relative shrink-0",
                        button {
                            class: "{composer_attach_button_class()}",
                            type: "button",
                            aria_label: "Add attachment",
                            aria_expanded: attach_menu_open(),
                            aria_haspopup: "menu",
                            "data-testid": "composer-attach-button",
                            onclick: move |event| {
                                event.stop_propagation();
                                attach_menu_open.toggle();
                            },
                            onkeydown: move |event| {
                                if event.key() == Key::Escape {
                                    event.stop_propagation();
                                    attach_menu_open.set(false);
                                }
                            },
                            svg {
                                class: "{composer_attach_icon_class()}",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                line { x1: "12", y1: "5", x2: "12", y2: "19" }
                                line { x1: "5", y1: "12", x2: "19", y2: "12" }
                            }
                        }
                        div {
                            class: "{composer_attach_menu_class(attach_menu_open())}",
                            role: "menu",
                            "data-testid": "composer-attach-menu",
                            div { class: "px-2.5 pb-1 pt-1 text-xs text-muted", "Add" }
                            button {
                                class: "{composer_attach_menu_item_class()}",
                                type: "button",
                                role: "menuitem",
                                "data-testid": "composer-attach-files",
                                onclick: move |event| {
                                    event.stop_propagation();
                                    platform::click_element_by_id(COMPOSER_FILE_INPUT_ID);
                                    attach_menu_open.set(false);
                                },
                                onkeydown: move |event| {
                                    if event.key() == Key::Escape {
                                        event.stop_propagation();
                                        attach_menu_open.set(false);
                                    }
                                },
                                svg {
                                    class: "size-4 shrink-0",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    path { d: "m21.44 11.05-9.19 9.19a6 6 0 0 1-8.49-8.49l9.19-9.19a4 4 0 0 1 5.66 5.66l-9.2 9.19a2 2 0 0 1-2.83-2.83l8.49-8.48" }
                                }
                                span { "Files and folders" }
                            }
                        }
                    }
                    div { class: "ml-auto flex min-w-0 items-center justify-end gap-2",
                        ComposerPopupSelect {
                            label: "Model",
                            selected_value: selected_model.clone(),
                            selected_label: selected_model_placeholder(&models, &selected_model),
                            options: model_options,
                            recent_options: recent_model_options,
                            searchable: true,
                            width_style: "width: max-content; max-width: 12rem;",
                            on_select: on_select_model,
                        }
                        ComposerPopupSelect {
                            label: "Effort",
                            selected_value: selected_effort.clone(),
                            selected_label: selected_effort_label(&selected_effort),
                            options: effort_options,
                            recent_options: Vec::new(),
                            searchable: false,
                            width_style: "width: max-content; max-width: 7rem;",
                            on_select: on_select_effort,
                        }
                        div {
                            class: "relative size-3.5 shrink-0 rounded-full",
                            style: "{chart_style}",
                            title: "{context_title}",
                            aria_label: "{context_title}",
                            "data-testid": "context-usage-chart",
                            div { class: "absolute left-1/2 top-1/2 size-2 -translate-x-1/2 -translate-y-1/2 rounded-full bg-input-surface" }
                        }
                        button {
                            class: if show_stop_button {
                                "flex size-8 shrink-0 items-center justify-center rounded-md bg-bad text-page hover:bg-bad/90"
                            } else if can_submit {
                                "flex size-8 shrink-0 items-center justify-center rounded-md bg-ink text-page hover:bg-faint"
                            } else {
                                "flex size-8 shrink-0 items-center justify-center rounded-md bg-panel-soft text-muted"
                            },
                            disabled: !show_stop_button && !can_submit,
                            type: "button",
                            aria_label: if show_stop_button { "Stop response" } else { "Send prompt" },
                            title: if show_stop_button {
                                "Stop response (Esc)"
                            } else {
                                "Send prompt"
                            },
                            "data-testid": "composer-send-button",
                            onclick: move |_| {
                                if let Some(stop_turn) = stop_turn.clone() {
                                    on_stop_turn.call(stop_turn);
                                    return;
                                }
                                let prompt = prompt_for_click.clone();
                                let drafts = { attachment_drafts.peek().clone() };
                                if !can_submit_prompt(&prompt, &drafts) {
                                    return;
                                }
                                on_prompt_change.call(String::new());
                                attachment_drafts.set(Vec::new());
                                on_submit_prompt.call(PromptSubmission {
                                    prompt,
                                    attachments: attachment_inputs(drafts),
                                });
                            },
                            if show_stop_button {
                                svg {
                                    class: "size-4",
                                    view_box: "0 0 20 20",
                                    fill: "currentColor",
                                    rect { x: "5", y: "5", width: "10", height: "10", rx: "1.5" }
                                }
                            } else if sending {
                                span { class: "cfu-delayed-spinner size-3 rounded-full border border-page/30 border-t-page animate-spin" }
                            } else {
                                svg {
                                    class: "size-4",
                                    view_box: "0 0 24 24",
                                    fill: "currentColor",
                                    path { d: "M2.01 21 23 12 2.01 3 2 10l15 2-15 2z" }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(attachment) = preview_attachment.read().clone() {
                AttachmentGallery {
                    attachment,
                    on_close: move |_| preview_attachment.set(None),
                }
            }
        }
    }
}

fn composer_surface_class() -> &'static str {
    "rounded-xl border border-line bg-input-surface shadow-[0_8px_24px_rgba(0,0,0,0.22)]"
}

fn composer_prompt_min_height_style() -> &'static str {
    "min-height: 3.5rem;"
}

fn composer_prompt_rows() -> &'static str {
    "2"
}

fn composer_attach_button_class() -> &'static str {
    "flex size-8 shrink-0 items-center justify-center rounded-lg text-muted hover:bg-panel-soft hover:text-ink"
}

fn composer_attach_icon_class() -> &'static str {
    "size-5"
}

fn composer_attach_menu_class(open: bool) -> String {
    let display = if open { "block" } else { "hidden" };
    format!(
        "absolute bottom-9 left-0 z-50 {display} w-36 rounded-lg border border-sidebar-line bg-[#171717] p-1 text-xs shadow-2xl shadow-black/40"
    )
}

fn composer_attach_menu_item_class() -> &'static str {
    "flex h-7 w-full cursor-pointer items-center gap-1.5 rounded-md px-2 text-left text-xs text-sidebar-ink hover:bg-[#242424]"
}

fn drag_overlay_class(visible: bool) -> String {
    let visibility = if visible { "" } else { " hidden" };
    format!(
        "fixed inset-0 z-[90] flex items-center justify-center bg-black/88 px-4 text-center text-2xl font-medium text-accent backdrop-blur-sm{visibility}"
    )
}

fn can_submit_prompt(prompt: &str, attachments: &[AttachmentDraft]) -> bool {
    !prompt.trim().is_empty() || !attachments.is_empty()
}

fn attachment_draft_key(attachment: &AttachmentDraft, index: usize) -> String {
    format!(
        "draft:{index}:{}:{}",
        attachment.name,
        attachment.data_url.len()
    )
}

fn append_attachment_files(
    files: Vec<FileData>,
    mut attachment_drafts: Signal<Vec<AttachmentDraft>>,
    clear_file_input: bool,
) {
    if files.is_empty() {
        return;
    }
    spawn(async move {
        for file in files {
            let name = file.name();
            if let Ok(bytes) = file.read_bytes().await {
                attachment_drafts
                    .write()
                    .push(attachment_draft_from_file(&name, &bytes));
            }
        }
        if clear_file_input {
            crate::platform::clear_input_value_by_id(COMPOSER_FILE_INPUT_ID);
        }
    });
}

#[cfg(target_arch = "wasm32")]
fn append_selected_attachment_files(
    files: Vec<FileData>,
    mut attachment_drafts: Signal<Vec<AttachmentDraft>>,
) {
    spawn(async move {
        let raw_files = platform::read_file_input_files_by_id(COMPOSER_FILE_INPUT_ID).await;
        if !raw_files.is_empty() {
            append_raw_attachment_files(raw_files, attachment_drafts);
        } else {
            for file in files {
                let name = file.name();
                if let Ok(bytes) = file.read_bytes().await {
                    attachment_drafts
                        .write()
                        .push(attachment_draft_from_file(&name, &bytes));
                }
            }
        }
        platform::clear_input_value_by_id(COMPOSER_FILE_INPUT_ID);
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn append_selected_attachment_files(
    files: Vec<FileData>,
    attachment_drafts: Signal<Vec<AttachmentDraft>>,
) {
    append_attachment_files(files, attachment_drafts, true);
}

#[cfg(target_arch = "wasm32")]
fn append_raw_attachment_files(
    files: Vec<(String, Vec<u8>)>,
    mut attachment_drafts: Signal<Vec<AttachmentDraft>>,
) {
    if files.is_empty() {
        return;
    }
    for (name, bytes) in files {
        attachment_drafts
            .write()
            .push(attachment_draft_from_file(&name, &bytes));
    }
}

#[cfg(target_arch = "wasm32")]
fn append_dropped_attachment_files(
    event: dioxus::html::DragEvent,
    attachment_drafts: Signal<Vec<AttachmentDraft>>,
) {
    let files = event.files();
    if !files.is_empty() {
        append_attachment_files(files, attachment_drafts, false);
        return;
    }

    let native_event = event.data.downcast::<web_sys::DragEvent>().cloned();
    let Some(native_event) = native_event else {
        return;
    };
    spawn(async move {
        append_raw_attachment_files(
            platform::read_drag_event_files(native_event).await,
            attachment_drafts,
        );
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn append_dropped_attachment_files(
    event: dioxus::html::DragEvent,
    attachment_drafts: Signal<Vec<AttachmentDraft>>,
) {
    append_attachment_files(event.files(), attachment_drafts, false);
}

#[cfg(target_arch = "wasm32")]
fn append_pasted_attachment_files(
    event: dioxus::html::ClipboardEvent,
    attachment_drafts: Signal<Vec<AttachmentDraft>>,
) {
    let Some(native_event) = platform::web_clipboard_event(&event) else {
        return;
    };
    spawn(async move {
        append_raw_attachment_files(
            platform::read_clipboard_event_files(native_event).await,
            attachment_drafts,
        );
    });
}

fn attachment_inputs(attachments: Vec<AttachmentDraft>) -> Vec<UserInput> {
    attachments
        .into_iter()
        .map(|attachment| UserInput::Image {
            url: attachment.data_url,
            detail: None,
        })
        .collect()
}

fn attachment_draft_from_file(name: &str, bytes: &[u8]) -> AttachmentDraft {
    AttachmentDraft {
        name: name.to_string(),
        data_url: file_data_url(name, bytes),
    }
}

fn file_data_url(name: &str, bytes: &[u8]) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    format!("data:{};base64,{encoded}", image_mime_for_name(name))
}

fn image_mime_for_name(name: &str) -> &'static str {
    match name
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "avif" => "image/avif",
        "gif" => "image/gif",
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectChoice {
    pub value: String,
    pub label: String,
}

#[component]
pub fn ComposerPopupSelect(
    label: &'static str,
    selected_value: String,
    selected_label: String,
    options: Vec<SelectChoice>,
    recent_options: Vec<SelectChoice>,
    searchable: bool,
    width_style: &'static str,
    on_select: EventHandler<String>,
) -> Element {
    let mut open = use_signal(|| false);
    let mut query = use_signal(String::new);
    let is_open = open();
    let query_value = query.read().clone();
    let recent_options = if query_value.trim().is_empty() {
        recent_options
    } else {
        Vec::new()
    };
    let recent_values = recent_options
        .iter()
        .map(|choice| choice.value.clone())
        .collect::<Vec<_>>();
    let visible_options =
        filter_select_options_excluding(&options, &query_value, 12, &recent_values);
    let empty_state_label =
        select_empty_state_label(&query_value, visible_options.len() + recent_options.len());
    let button_label = if selected_label.trim().is_empty() {
        label.to_string()
    } else {
        selected_label
    };
    let search_id = format!("composer-{}-search", label.to_ascii_lowercase());
    let root_id = format!("composer-{}-select", label.to_ascii_lowercase());
    let toggle_open = move |_| {
        let next_open = !open();
        query.set(String::new());
        open.set(next_open);
    };
    {
        let search_id = search_id.clone();
        let search_focus_open = open;
        use_effect(move || {
            if !search_focus_open() || !searchable {
                return;
            }
            platform::focus_element_by_id_deferred(search_id.clone());
        });
    }
    use_outside_dismiss(root_id.clone(), open, move || {
        query.set(String::new());
        open.set(false);
    });

    rsx! {
        div {
            id: "{root_id}",
            class: "relative inline-block",
            style: "{width_style}",
            "data-testid": "composer-select",
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    event.stop_propagation();
                    query.set(String::new());
                    open.set(false);
                }
            },
            button {
                class: "relative z-30 inline-flex h-6 w-full items-center justify-between gap-1.5 rounded-md bg-transparent px-1.5 text-left text-[0.6875rem] text-muted outline-none hover:bg-panel-soft hover:text-ink",
                type: "button",
                aria_label: "{label}",
                aria_expanded: is_open,
                aria_haspopup: "listbox",
                "data-testid": "composer-select-trigger",
                onclick: toggle_open,
                span { class: "min-w-0 flex-1 truncate", "{button_label}" }
                SelectChevron { open: is_open }
            }
            if is_open {
                div {
                    class: "{select_popup_class(searchable)}",
                    role: "listbox",
                    "data-testid": "composer-popup-select",
                    if searchable {
                        div {
                            class: "mb-1 flex h-7 cursor-text items-center gap-1.5 rounded-md bg-[#202020] px-2 text-ink",
                            onclick: {
                                let search_id = search_id.clone();
                                move |_| platform::focus_element_by_id_deferred(search_id.clone())
                            },
                            svg {
                                class: "size-3 shrink-0 text-muted",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "1.8",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                circle { cx: "11", cy: "11", r: "7" }
                                path { d: "m20 20-3.5-3.5" }
                            }
                            input {
                                id: "{search_id}",
                                class: "min-w-0 flex-1 cursor-text bg-transparent text-xs text-ink outline-none placeholder:text-muted",
                                value: "{query_value}",
                                placeholder: "Search {label}",
                                autofocus: true,
                                aria_label: "Search {label}",
                                "data-testid": "composer-select-search",
                                oninput: move |event| query.set(event.value()),
                                onkeydown: move |event| {
                                    if event.key() == Key::Escape {
                                        event.stop_propagation();
                                        query.set(String::new());
                                        open.set(false);
                                    }
                                },
                            }
                        }
                    }
                    div { class: "max-h-56 overflow-y-auto py-0.5",
                        if let Some(label) = empty_state_label {
                            div {
                                class: "px-2 py-1.5 text-xs text-muted",
                                "data-testid": "composer-select-no-results",
                                "{label}"
                            }
                        } else {
                            for choice in recent_options.into_iter() {
                                button {
                                    key: "recent-{choice.value}",
                                    class: "{select_option_class(choice.value == selected_value)}",
                                    type: "button",
                                    role: "option",
                                    aria_selected: choice.value == selected_value,
                                    "data-testid": "composer-select-recent-option",
                                    onclick: move |_| {
                                        on_select.call(choice.value.clone());
                                        query.set(String::new());
                                        open.set(false);
                                    },
                                    onkeydown: move |event| {
                                        if event.key() == Key::Escape {
                                            event.stop_propagation();
                                            query.set(String::new());
                                            open.set(false);
                                        }
                                    },
                                    span { class: "min-w-0 flex-1 truncate", "{choice.label}" }
                                    span { class: "flex size-3 shrink-0 items-center justify-center text-ink",
                                        if choice.value == selected_value {
                                            CheckIcon {}
                                        }
                                    }
                                }
                            }
                            if !recent_values.is_empty() && !visible_options.is_empty() {
                                div {
                                    class: "my-1 border-t border-line-soft",
                                    role: "separator",
                                    "data-testid": "composer-select-recent-separator",
                                }
                            }
                            for choice in visible_options.into_iter() {
                                button {
                                    key: "{choice.value}",
                                    class: "{select_option_class(choice.value == selected_value)}",
                                    type: "button",
                                    role: "option",
                                    aria_selected: choice.value == selected_value,
                                    "data-testid": "composer-select-option",
                                    onclick: move |_| {
                                        on_select.call(choice.value.clone());
                                        query.set(String::new());
                                        open.set(false);
                                    },
                                    onkeydown: move |event| {
                                        if event.key() == Key::Escape {
                                            event.stop_propagation();
                                            query.set(String::new());
                                            open.set(false);
                                        }
                                    },
                                    span { class: "min-w-0 flex-1 truncate", "{choice.label}" }
                                    span { class: "flex size-3 shrink-0 items-center justify-center text-ink",
                                        if choice.value == selected_value {
                                            CheckIcon {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn select_popup_class(searchable: bool) -> &'static str {
    if searchable {
        "absolute bottom-7 right-0 z-50 w-56 select-none rounded-lg border border-line bg-[#171717] p-1 text-xs shadow-2xl shadow-black/40 max-sm:left-1/2 max-sm:right-auto max-sm:-translate-x-1/2"
    } else {
        "absolute bottom-7 right-0 z-50 min-w-full w-max select-none rounded-lg border border-line bg-[#171717] p-1 text-xs shadow-2xl shadow-black/40 max-sm:left-1/2 max-sm:right-auto max-sm:-translate-x-1/2"
    }
}

fn select_option_class(selected: bool) -> &'static str {
    if selected {
        "flex h-7 w-full items-center gap-1.5 rounded-md bg-[#2a2a2a] px-2 text-left text-xs text-ink"
    } else {
        "flex h-7 w-full items-center gap-1.5 rounded-md px-2 text-left text-xs text-muted hover:bg-[#242424] hover:text-ink"
    }
}

fn composer_status_message(status: Option<&str>) -> Option<String> {
    status
        .map(str::trim)
        .filter(|status| !status.is_empty())
        .filter(|status| !composer_non_error_status(status))
        .map(str::to_string)
}

fn composer_non_error_status(status: &str) -> bool {
    matches!(
        status.to_ascii_lowercase().as_str(),
        "archiving chat..."
            | "archived chat."
            | "auto-approving requests..."
            | "generating response"
            | "sending response..."
            | "steering response..."
            | "stopping response..."
            | "streaming message..."
            | "streaming response..."
            | "submitting..."
    )
}

#[component]
fn CheckIcon() -> Element {
    rsx! {
        svg {
            class: "size-4",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            path { d: "M20 6 9 17l-5-5" }
        }
    }
}

#[component]
fn SelectChevron(open: bool) -> Element {
    rsx! {
        svg {
            class: if open { "size-3 shrink-0 rotate-180" } else { "size-3 shrink-0" },
            view_box: "0 0 20 20",
            fill: "currentColor",
            path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
        }
    }
}

fn normalize_prompt_text(value: &str) -> String {
    value.replace("\r\n", " ").replace(['\r', '\n'], " ")
}

pub(crate) fn composer_stop_button_visible(
    stop_turn: Option<&crate::components::shell::StopTurnAction>,
) -> bool {
    stop_turn.is_some()
}

pub fn estimate_context_usage(turns: &[Turn], max_tokens: Option<u64>) -> ContextUsage {
    let chars = turns
        .iter()
        .map(turn_visible_chars)
        .sum::<usize>()
        .try_into()
        .unwrap_or(u64::MAX);
    ContextUsage {
        used_tokens: chars.saturating_add(3) / 4,
        max_tokens,
    }
}

pub fn context_percent(usage: &ContextUsage) -> u8 {
    let Some(max_tokens) = usage.max_tokens.filter(|max| *max > 0) else {
        return 0;
    };
    usage
        .used_tokens
        .saturating_mul(100)
        .checked_div(max_tokens)
        .unwrap_or(0)
        .min(100) as u8
}

pub fn context_chart_style(usage: &ContextUsage) -> String {
    let degrees = context_degrees(usage);
    format!(
        "background: conic-gradient(var(--color-context-used) {degrees:.2}deg, var(--color-context-track) {degrees:.2}deg 360deg);"
    )
}

fn context_degrees(usage: &ContextUsage) -> f32 {
    f32::from(context_percent(usage)) * 3.6
}

fn context_title(usage: &ContextUsage) -> String {
    match usage.max_tokens {
        Some(max) if max > 0 => format!("{} / {} tokens", usage.used_tokens, max),
        _ => format!("{} tokens", usage.used_tokens),
    }
}

fn turn_visible_chars(turn: &Turn) -> usize {
    let user_chars = if turn.user_inputs.is_empty() {
        turn.user_message.as_deref().map(str::len).unwrap_or(0)
    } else {
        user_input_text(&turn.user_inputs).len()
    };
    user_chars + turn.items.iter().map(item_visible_chars).sum::<usize>()
}

fn item_visible_chars(item: &ThreadItem) -> usize {
    match item {
        ThreadItem::UserMessage { content, .. } => user_input_text(content).len(),
        ThreadItem::HookPrompt { fragments, .. } => {
            fragments.iter().map(|item| item.text.len()).sum()
        }
        ThreadItem::AgentMessage { text, .. } => text.len(),
        ThreadItem::Reasoning {
            summary, content, ..
        } => summary.iter().chain(content.iter()).map(String::len).sum(),
        ThreadItem::Plan { text, .. } => text.len(),
        ThreadItem::CommandExecution {
            command, output, ..
        } => command.len() + output.as_deref().map(str::len).unwrap_or(0),
        ThreadItem::McpToolCall {
            result,
            error,
            server,
            tool,
            ..
        } => {
            server.len()
                + tool.len()
                + result
                    .as_ref()
                    .map(|value| value.to_string().len())
                    .unwrap_or(0)
                + error
                    .as_ref()
                    .map(|value| value.to_string().len())
                    .unwrap_or(0)
        }
        ThreadItem::DynamicToolCall {
            namespace, tool, ..
        } => namespace.as_deref().map(str::len).unwrap_or(0) + tool.len(),
        ThreadItem::WebSearch { query, .. } => query.len(),
        ThreadItem::FileChange { entries, .. } => {
            entries.iter().map(|entry| entry.path.len()).sum()
        }
        ThreadItem::Raw { label, data, .. } => label.len() + data.to_string().len(),
        _ => 0,
    }
}

fn effort_options(models: &[ModelSummary], selected_model: &str) -> Vec<String> {
    let mut options = models
        .iter()
        .find(|model| model_request_value(model) == selected_model)
        .map(|model| model.supported_reasoning_efforts.clone())
        .unwrap_or_default();
    if options.is_empty() {
        options = vec!["low".to_string(), "medium".to_string(), "high".to_string()];
    }
    options.sort_by(|left, right| {
        effort_sort_rank(left)
            .cmp(&effort_sort_rank(right))
            .then_with(|| left.cmp(right))
    });
    options.dedup();
    options
}

fn effort_sort_rank(effort: &str) -> u8 {
    match effort.trim().to_ascii_lowercase().as_str() {
        "none" => 0,
        "minimal" => 1,
        "low" => 2,
        "medium" => 3,
        "high" => 4,
        "xhigh" | "extra_high" | "extra-high" => 5,
        _ => 6,
    }
}

pub fn model_select_options(models: &[ModelSummary]) -> Vec<SelectChoice> {
    models
        .iter()
        .map(|model| SelectChoice {
            value: model_request_value(model).to_string(),
            label: if model.display_name.trim().is_empty() {
                model_request_value(model).to_string()
            } else {
                model.display_name.clone()
            },
        })
        .filter(|choice| !choice.value.trim().is_empty())
        .collect()
}

pub fn effort_select_options(models: &[ModelSummary], selected_model: &str) -> Vec<SelectChoice> {
    effort_options(models, selected_model)
        .into_iter()
        .map(|effort| SelectChoice {
            label: effort_label(&effort),
            value: effort,
        })
        .collect()
}

#[cfg_attr(not(test), allow(dead_code))]
pub fn filter_select_options(
    options: &[SelectChoice],
    query: &str,
    limit: usize,
) -> Vec<SelectChoice> {
    filter_select_options_excluding(options, query, limit, &[])
}

pub fn filter_select_options_excluding(
    options: &[SelectChoice],
    query: &str,
    limit: usize,
    excluded_values: &[String],
) -> Vec<SelectChoice> {
    let query = query.trim().to_ascii_lowercase();
    options
        .iter()
        .filter(|choice| !excluded_values.iter().any(|value| value == &choice.value))
        .filter(|choice| {
            query.is_empty()
                || choice.value.to_ascii_lowercase().contains(&query)
                || choice.label.to_ascii_lowercase().contains(&query)
        })
        .take(limit)
        .cloned()
        .collect()
}

pub fn recent_select_options(
    options: &[SelectChoice],
    recent_values: &[String],
    limit: usize,
) -> Vec<SelectChoice> {
    let mut selected = Vec::new();
    for recent_value in recent_values {
        let recent_value = recent_value.trim();
        if recent_value.is_empty()
            || selected
                .iter()
                .any(|choice: &SelectChoice| choice.value == recent_value)
        {
            continue;
        }
        if let Some(choice) = options.iter().find(|choice| choice.value == recent_value) {
            selected.push(choice.clone());
        }
        if selected.len() >= limit {
            break;
        }
    }
    selected
}

fn select_empty_state_label(query: &str, visible_options: usize) -> Option<&'static str> {
    if visible_options == 0 && !query.trim().is_empty() {
        Some("No results")
    } else {
        None
    }
}

pub fn selected_effort_label(selected_effort: &str) -> String {
    if selected_effort.trim().is_empty() {
        effort_label("medium")
    } else {
        effort_label(selected_effort)
    }
}

pub fn effort_label(effort: &str) -> String {
    effort
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn model_request_value(model: &ModelSummary) -> &str {
    if model.model.trim().is_empty() {
        &model.id
    } else {
        &model.model
    }
}

pub fn selected_model_placeholder(models: &[ModelSummary], selected_model: &str) -> String {
    let selected_model = selected_model.trim();
    if selected_model.is_empty() {
        return "Select model".to_string();
    }
    models
        .iter()
        .find(|model| model_request_value(model) == selected_model)
        .map(|model| model.display_name.clone())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| selected_model.to_string())
}

#[cfg(test)]
#[path = "composer_test.rs"]
mod composer_test;
