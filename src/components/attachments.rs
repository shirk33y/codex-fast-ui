use dioxus::html::Key;
use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentPreview {
    pub label: String,
    pub source: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentDraft {
    pub name: String,
    pub data_url: String,
}

#[component]
pub fn AttachmentThumb(
    attachment: AttachmentPreview,
    on_remove: Option<EventHandler<()>>,
    on_preview: EventHandler<AttachmentPreview>,
) -> Element {
    let source = attachment.source.clone();
    let removable = on_remove.is_some();
    rsx! {
        div {
            class: "group relative flex h-20 w-20 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-line-soft bg-panel text-[11px] leading-4 text-muted hover:border-line hover:bg-panel-soft focus:outline-none focus:ring-2 focus:ring-ink/40",
            title: "{attachment.label}",
            role: "button",
            tabindex: "0",
            aria_label: "Preview {attachment.label}",
            "data-testid": "attachment-thumb",
            onclick: move |_| on_preview.call(attachment.clone()),
            if let Some(source) = source {
                img {
                    class: "h-full w-full object-cover",
                    src: "{source}",
                    alt: "{attachment.label}",
                    loading: "lazy",
                }
            } else {
                div { class: "flex h-full w-full flex-col items-center justify-center gap-1 px-1 pb-5 text-center",
                    div {
                        class: "flex size-8 items-center justify-center rounded-md bg-panel-soft text-faint",
                        "data-testid": "attachment-image-icon-shell",
                        AttachmentImageIcon {}
                    }
                }
            }
            div {
                class: "absolute inset-x-0 bottom-0 flex items-center gap-1 bg-input-surface/90 px-1.5 py-1 text-[10px] leading-3 text-ink backdrop-blur",
                "data-testid": "attachment-label",
                AttachmentImageIcon {}
                span { class: "min-w-0 flex-1 truncate", "{attachment.label}" }
            }
            if removable {
                button {
                    class: "absolute right-1 top-1 z-10 flex size-5 items-center justify-center rounded-full bg-ink text-page shadow-lg hover:bg-faint focus:outline-none focus:ring-2 focus:ring-page/70",
                    type: "button",
                    aria_label: "Remove attachment",
                    "data-testid": "attachment-remove",
                    onclick: move |event| {
                        event.stop_propagation();
                        if let Some(on_remove) = on_remove {
                            on_remove.call(());
                        }
                    },
                    CloseIcon { class: "size-3" }
                }
            }
        }
    }
}

#[component]
pub fn AttachmentGallery(attachment: AttachmentPreview, on_close: EventHandler<()>) -> Element {
    let source = attachment.source.clone();
    use_effect(move || {
        crate::platform::focus_element_by_id_deferred("attachment-gallery".to_string());
    });
    rsx! {
        div {
            id: "attachment-gallery",
            class: "fixed inset-0 z-[100] flex items-center justify-center bg-black/88 px-4 pb-8 pt-20 backdrop-blur-sm",
            role: "dialog",
            aria_modal: "true",
            aria_label: "Attachment preview",
            tabindex: "0",
            "data-testid": "attachment-gallery",
            onclick: move |_| on_close.call(()),
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    event.prevent_default();
                    on_close.call(());
                }
            },
            button {
                class: "fixed right-4 top-4 z-[101] flex size-10 items-center justify-center rounded-full border border-line bg-panel text-ink shadow-xl hover:bg-panel-soft focus:outline-none focus:ring-2 focus:ring-ink/40",
                type: "button",
                aria_label: "Close attachment preview",
                "data-testid": "attachment-gallery-close",
                onclick: move |event| {
                    event.stop_propagation();
                    on_close.call(());
                },
                CloseIcon { class: "size-5" }
            }
            div {
                class: "max-h-full max-w-full overflow-hidden rounded-lg bg-panel shadow-2xl",
                onclick: move |event| event.stop_propagation(),
                if let Some(source) = source {
                    img {
                        class: "block max-h-[calc(100vh-8rem)] max-w-[calc(100vw-2rem)] object-contain",
                        src: "{source}",
                        alt: "{attachment.label}",
                        "data-testid": "attachment-gallery-image",
                    }
                } else {
                    div {
                        class: "flex h-72 w-72 flex-col items-center justify-center gap-3 text-muted",
                        "data-testid": "attachment-gallery-missing",
                        AttachmentImageIcon {}
                        span { class: "max-w-56 truncate text-sm", "{attachment.label}" }
                    }
                }
            }
        }
    }
}

#[component]
fn AttachmentImageIcon() -> Element {
    rsx! {
        svg {
            class: "size-3 shrink-0",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "data-testid": "attachment-image-icon",
            rect { x: "3", y: "3", width: "18", height: "18", rx: "2", ry: "2" }
            circle { cx: "8.5", cy: "8.5", r: "1.5" }
            path { d: "m21 15-5-5L5 21" }
        }
    }
}

#[component]
fn CloseIcon(class: &'static str) -> Element {
    rsx! {
        svg {
            class,
            view_box: "0 0 20 20",
            fill: "currentColor",
            path { d: "M5.28 4.22a.75.75 0 0 0-1.06 1.06L8.94 10l-4.72 4.72a.75.75 0 1 0 1.06 1.06L10 11.06l4.72 4.72a.75.75 0 1 0 1.06-1.06L11.06 10l4.72-4.72a.75.75 0 1 0-1.06-1.06L10 8.94 5.28 4.22Z" }
        }
    }
}

pub fn draft_preview(attachment: &AttachmentDraft) -> AttachmentPreview {
    AttachmentPreview {
        label: attachment.name.clone(),
        source: Some(attachment.data_url.clone()),
    }
}

pub fn non_empty_image_source(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else if value.starts_with("data:")
        || value.starts_with("http://")
        || value.starts_with("https://")
    {
        Some(value.to_string())
    } else {
        None
    }
}

pub fn attachment_label(value: &str) -> String {
    let value = value.trim();
    if value.starts_with("data:") {
        return "image".to_string();
    }
    value
        .rsplit(['/', '\\'])
        .next()
        .filter(|label| !label.is_empty())
        .unwrap_or("image")
        .to_string()
}

#[cfg(test)]
#[path = "attachments_test.rs"]
mod attachments_test;
