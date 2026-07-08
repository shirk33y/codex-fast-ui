use super::{
    attachment_label, draft_preview, non_empty_image_source, AttachmentDraft, AttachmentGallery,
    AttachmentPreview, AttachmentThumb,
};
use dioxus::prelude::*;

fn count_html_occurrences(html: &str, needle: &str) -> usize {
    html.match_indices(needle).count()
}

#[component]
fn ThumbNoRemoveFixture() -> Element {
    rsx! {
        AttachmentThumb {
            attachment: AttachmentPreview {
                label: "screen.png".to_string(),
                source: Some("data:image/png;base64,abc".to_string()),
            },
            on_remove: None,
            on_preview: move |_| {},
        }
    }
}

#[component]
fn ThumbWithRemoveFixture() -> Element {
    rsx! {
        AttachmentThumb {
            attachment: AttachmentPreview {
                label: "screen.png".to_string(),
                source: Some("data:image/png;base64,abc".to_string()),
            },
            on_remove: Some(EventHandler::new(move |_| {})),
            on_preview: move |_| {},
        }
    }
}

#[component]
fn GalleryImageFixture() -> Element {
    rsx! {
        AttachmentGallery {
            attachment: AttachmentPreview {
                label: "screen.png".to_string(),
                source: Some("data:image/png;base64,abc".to_string()),
            },
            on_close: move |_| {},
        }
    }
}

#[component]
fn GalleryMissingFixture() -> Element {
    rsx! {
        AttachmentGallery {
            attachment: AttachmentPreview {
                label: "local.png".to_string(),
                source: None,
            },
            on_close: move |_| {},
        }
    }
}

#[test]
fn draft_preview_uses_filename_label_and_data_url_source() {
    let draft = AttachmentDraft {
        name: "screen.png".to_string(),
        data_url: "data:image/png;base64,abc".to_string(),
    };

    assert_eq!(
        draft_preview(&draft),
        AttachmentPreview {
            label: "screen.png".to_string(),
            source: Some("data:image/png;base64,abc".to_string()),
        }
    );
}

#[test]
fn attachment_label_keeps_browser_safe_display_names() {
    assert_eq!(attachment_label("data:image/png;base64,abc"), "image");
    assert_eq!(
        attachment_label("https://example.com/screens/a.png"),
        "a.png"
    );
    assert_eq!(attachment_label(r"C:\work\screens\b.webp"), "b.webp");
    assert_eq!(attachment_label(""), "image");
}

#[test]
fn non_empty_image_source_accepts_only_browser_renderable_sources() {
    assert_eq!(
        non_empty_image_source("data:image/png;base64,abc").as_deref(),
        Some("data:image/png;base64,abc")
    );
    assert_eq!(
        non_empty_image_source("https://example.com/a.png").as_deref(),
        Some("https://example.com/a.png")
    );
    assert_eq!(non_empty_image_source("/workspace/a.png"), None);
    assert_eq!(non_empty_image_source("  "), None);
}

#[test]
fn attachment_thumb_renders_preview_button_without_remove_control() {
    let html = dioxus_ssr::render_element(rsx! {
        ThumbNoRemoveFixture {}
    });

    assert!(html.contains(r#"data-testid="attachment-thumb""#), "{html}");
    assert!(
        html.contains(r#"aria-label="Preview screen.png""#),
        "{html}"
    );
    assert!(
        html.contains(r#"src="data:image/png;base64,abc""#),
        "{html}"
    );
    assert_eq!(
        count_html_occurrences(&html, r#"data-testid="attachment-remove""#),
        0,
        "{html}"
    );
}

#[test]
fn attachment_thumb_renders_remove_control_only_when_requested() {
    let html = dioxus_ssr::render_element(rsx! {
        ThumbWithRemoveFixture {}
    });

    assert_eq!(
        count_html_occurrences(&html, r#"data-testid="attachment-remove""#),
        1,
        "{html}"
    );
}

#[test]
fn attachment_gallery_renders_image_and_window_safe_close_position() {
    let html = dioxus_ssr::render_element(rsx! {
        GalleryImageFixture {}
    });

    assert!(
        html.contains(r#"data-testid="attachment-gallery""#),
        "{html}"
    );
    assert!(
        html.contains(r#"data-testid="attachment-gallery-image""#),
        "{html}"
    );
    assert!(
        html.contains(r#"data-testid="attachment-gallery-close""#),
        "{html}"
    );
    assert!(html.contains("bg-black/88"), "{html}");
    assert!(html.contains("right-4 top-4"), "{html}");
    assert!(html.contains(r#"tabindex="0""#), "{html}");
    assert!(
        html.contains(r#"src="data:image/png;base64,abc""#),
        "{html}"
    );
}

#[test]
fn attachment_gallery_has_missing_source_fallback() {
    let html = dioxus_ssr::render_element(rsx! {
        GalleryMissingFixture {}
    });

    assert!(
        html.contains(r#"data-testid="attachment-gallery-missing""#),
        "{html}"
    );
    assert!(html.contains("local.png"), "{html}");
}
