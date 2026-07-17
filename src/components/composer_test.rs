use super::{
    attachment_draft_from_file, attachment_draft_key, attachment_inputs, can_submit_prompt,
    composer_attach_button_class, composer_attach_icon_class, composer_attach_menu_class,
    composer_attach_menu_item_class, composer_prompt_min_height_style, composer_prompt_rows,
    composer_status_message, composer_stop_button_visible, composer_surface_class,
    context_chart_style, context_percent, drag_overlay_class, effort_label, effort_select_options,
    estimate_context_usage, file_data_url, filter_select_options, filter_select_options_excluding,
    image_mime_for_name, model_request_value, model_select_options, normalize_prompt_text,
    recent_select_options, select_empty_state_label, select_option_class, select_popup_class,
    selected_effort_label, selected_model_placeholder, AttachmentDraft, ContextUsage, SelectChoice,
};
use crate::components::shell::StopTurnAction;
use crate::types::{ModelSummary, ThreadItem, Turn, UserInput};

#[test]
fn context_percent_caps_at_full() {
    assert_eq!(
        context_percent(&ContextUsage {
            used_tokens: 25,
            max_tokens: Some(100),
        }),
        25
    );
    assert_eq!(
        context_percent(&ContextUsage {
            used_tokens: 250,
            max_tokens: Some(100),
        }),
        100
    );
    assert_eq!(
        context_percent(&ContextUsage {
            used_tokens: 250,
            max_tokens: None,
        }),
        0
    );
}

#[test]
fn context_chart_does_not_force_low_usage_sliver() {
    let style = context_chart_style(&ContextUsage {
        used_tokens: 0,
        max_tokens: Some(100),
    });

    assert!(style.contains("--color-context-used) 0.00deg"));
    assert!(style.contains("--color-context-track) 0.00deg 360deg"));
    assert!(!style.contains("28"));
}

#[test]
fn select_popup_centers_on_mobile_without_changing_desktop_alignment() {
    let popup = select_popup_class(true);

    assert!(popup.contains("right-0"));
    assert!(popup.contains("max-sm:left-1/2"));
    assert!(popup.contains("max-sm:-translate-x-1/2"));
}

#[test]
fn estimate_context_usage_counts_visible_content() {
    let turns = vec![Turn {
        user_message: Some("12345678".to_string()),
        user_inputs: Vec::new(),
        items: vec![
            ThreadItem::AgentMessage {
                id: "a".to_string(),
                text: "12345678".to_string(),
                phase: None,
            },
            ThreadItem::CommandExecution {
                id: "c".to_string(),
                command: "echo hi".to_string(),
                cwd: None,
                status: "completed".to_string(),
                output: Some("ok".to_string()),
                exit_code: Some(0),
                duration_ms: None,
            },
        ],
        turn_id: None,
        status: None,
        work_duration_ms: None,
        active_started_at_ms: None,
    }];

    let usage = estimate_context_usage(&turns, Some(100));

    assert_eq!(usage.used_tokens, 7);
    assert_eq!(usage.max_tokens, Some(100));
}

#[test]
fn composer_allows_attachment_only_submit() {
    let drafts = vec![AttachmentDraft {
        name: "screen.png".to_string(),
        data_url: "data:image/png;base64,abc".to_string(),
    }];

    assert!(can_submit_prompt("   ", &drafts));
    assert_eq!(
        attachment_inputs(drafts),
        vec![UserInput::Image {
            url: "data:image/png;base64,abc".to_string(),
            detail: None,
        }]
    );
}

#[test]
fn composer_surface_is_shorter_rounder_and_has_larger_attach_icon() {
    assert!(composer_surface_class().contains("rounded-xl"));
    assert_eq!(composer_prompt_min_height_style(), "min-height: 3.5rem;");
    assert_eq!(composer_prompt_rows(), "2");
    assert!(composer_attach_button_class().contains("rounded-lg"));
    assert_eq!(composer_attach_icon_class(), "size-5");
}

#[test]
fn composer_attach_menu_opens_above_and_to_the_right() {
    let open_class = composer_attach_menu_class(true);
    let closed_class = composer_attach_menu_class(false);

    assert!(open_class.contains("absolute bottom-9 left-0"));
    assert!(open_class.contains("w-36"));
    assert!(open_class.contains("text-xs"));
    assert!(open_class.contains("block"));
    assert!(closed_class.contains("hidden"));
    assert!(composer_attach_menu_item_class().contains("h-7"));
    assert!(composer_attach_menu_item_class().contains("hover:bg-[#242424]"));
}

#[test]
fn drag_overlay_dims_full_page_with_accent_label() {
    let class = drag_overlay_class(true);

    assert!(class.contains("fixed"));
    assert!(class.contains("inset-0"));
    assert!(class.contains("bg-black/88"));
    assert!(class.contains("text-accent"));
    assert!(!class.contains("hidden"));
    assert!(drag_overlay_class(false).contains("hidden"));
}

#[test]
fn attachment_inputs_preserve_preview_order_as_image_inputs() {
    let drafts = vec![
        AttachmentDraft {
            name: "first.png".to_string(),
            data_url: "data:image/png;base64,first".to_string(),
        },
        AttachmentDraft {
            name: "second.webp".to_string(),
            data_url: "data:image/webp;base64,second".to_string(),
        },
    ];

    assert_eq!(
        attachment_inputs(drafts),
        vec![
            UserInput::Image {
                url: "data:image/png;base64,first".to_string(),
                detail: None,
            },
            UserInput::Image {
                url: "data:image/webp;base64,second".to_string(),
                detail: None,
            },
        ]
    );
}

#[test]
fn attachment_draft_keys_are_position_and_payload_scoped() {
    let first = AttachmentDraft {
        name: "screen.png".to_string(),
        data_url: "data:image/png;base64,abc".to_string(),
    };
    let same_name_larger_payload = AttachmentDraft {
        name: "screen.png".to_string(),
        data_url: "data:image/png;base64,abcdef".to_string(),
    };

    assert_eq!(
        attachment_draft_key(&first, 0),
        "draft:0:screen.png:25".to_string()
    );
    assert_ne!(
        attachment_draft_key(&first, 0),
        attachment_draft_key(&first, 1)
    );
    assert_ne!(
        attachment_draft_key(&first, 0),
        attachment_draft_key(&same_name_larger_payload, 0)
    );
}

#[test]
fn composer_image_data_url_uses_filename_mime() {
    assert_eq!(image_mime_for_name("photo.JPG"), "image/jpeg");
    assert_eq!(
        file_data_url("screen.png", b"abc"),
        "data:image/png;base64,YWJj"
    );
}

#[test]
fn composer_image_upload_builds_preview_draft() {
    assert_eq!(
        attachment_draft_from_file("diagram.webp", b"preview"),
        AttachmentDraft {
            name: "diagram.webp".to_string(),
            data_url: "data:image/webp;base64,cHJldmlldw==".to_string(),
        }
    );
}

#[test]
fn composer_status_message_trims_blank_status() {
    assert_eq!(composer_status_message(None), None);
    assert_eq!(composer_status_message(Some("  ")), None);
    assert_eq!(
        composer_status_message(Some("Failed to submit.")).as_deref(),
        Some("Failed to submit.")
    );
}

#[test]
fn composer_status_message_hides_non_error_status() {
    assert_eq!(composer_status_message(Some(" Sending response... ")), None);
    assert_eq!(composer_status_message(Some("Streaming response...")), None);
    assert_eq!(composer_status_message(Some("Streaming message...")), None);
    assert_eq!(composer_status_message(Some("Generating response")), None);
    assert_eq!(composer_status_message(Some("Archived chat.")), None);
}

#[test]
fn composer_stop_button_visible_only_for_active_stop_action() {
    assert!(composer_stop_button_visible(Some(&StopTurnAction {
        thread_id: "thread-1".to_string(),
        turn_id: "turn-1".to_string(),
    })));
    assert!(!composer_stop_button_visible(None));
}

#[test]
fn effort_label_humanizes_machine_values() {
    assert_eq!(effort_label("extra_high"), "Extra High");
    assert_eq!(effort_label("very-high"), "Very High");
}

#[test]
fn model_request_value_prefers_wire_model() {
    let model = ModelSummary {
        id: "catalog-id".to_string(),
        model: "wire-model".to_string(),
        display_name: "Wire".to_string(),
        is_default: false,
        default_reasoning_effort: None,
        supported_reasoning_efforts: Vec::new(),
    };

    assert_eq!(model_request_value(&model), "wire-model");
}

#[test]
fn selected_model_placeholder_uses_display_name_when_known() {
    let model = ModelSummary {
        id: "catalog-id".to_string(),
        model: "wire-model".to_string(),
        display_name: "Readable Model".to_string(),
        is_default: false,
        default_reasoning_effort: None,
        supported_reasoning_efforts: Vec::new(),
    };

    assert_eq!(
        selected_model_placeholder(&[model], "wire-model"),
        "Readable Model"
    );
}

#[test]
fn selected_model_placeholder_keeps_unknown_model_value() {
    assert_eq!(
        selected_model_placeholder(&[], "opencode-zen/big-pickle"),
        "opencode-zen/big-pickle"
    );
    assert_eq!(selected_model_placeholder(&[], " "), "Select model");
}

#[test]
fn model_select_options_keep_wire_value_and_display_label() {
    let model = ModelSummary {
        id: "catalog-id".to_string(),
        model: "wire-model".to_string(),
        display_name: "Readable Model".to_string(),
        is_default: false,
        default_reasoning_effort: None,
        supported_reasoning_efforts: Vec::new(),
    };

    assert_eq!(
        model_select_options(&[model]),
        [SelectChoice {
            value: "wire-model".to_string(),
            label: "Readable Model".to_string(),
        }]
    );
}

#[test]
fn filter_select_options_keeps_popup_populated_for_empty_query() {
    let options = (0..16)
        .map(|idx| SelectChoice {
            value: format!("model-{idx:02}"),
            label: format!("Model {idx:02}"),
        })
        .collect::<Vec<_>>();

    let filtered = filter_select_options(&options, "", 12);

    assert_eq!(filtered.len(), 12);
    assert_eq!(filtered[0].value, "model-00");
    assert_eq!(filtered[11].value, "model-11");
}

#[test]
fn filter_select_options_matches_label_or_value() {
    let options = vec![
        SelectChoice {
            value: "opencode-zen/big-pickle".to_string(),
            label: "Big Pickle".to_string(),
        },
        SelectChoice {
            value: "other".to_string(),
            label: "Small".to_string(),
        },
    ];

    assert_eq!(
        filter_select_options(&options, "pickle", 12),
        [options[0].clone()]
    );
}

#[test]
fn filter_select_options_excluding_skips_recent_values() {
    let options = vec![
        SelectChoice {
            value: "model-a".to_string(),
            label: "Model A".to_string(),
        },
        SelectChoice {
            value: "model-b".to_string(),
            label: "Model B".to_string(),
        },
    ];

    assert_eq!(
        filter_select_options_excluding(&options, "", 12, &["model-a".to_string()]),
        [options[1].clone()]
    );
    assert_eq!(
        filter_select_options_excluding(&options, "model", 12, &[]),
        options
    );
}

#[test]
fn recent_select_options_keeps_recent_catalog_matches_only() {
    let options = vec![
        SelectChoice {
            value: "model-a".to_string(),
            label: "Model A".to_string(),
        },
        SelectChoice {
            value: "model-b".to_string(),
            label: "Model B".to_string(),
        },
        SelectChoice {
            value: "model-c".to_string(),
            label: "Model C".to_string(),
        },
    ];

    assert_eq!(
        recent_select_options(
            &options,
            &[
                "model-b".to_string(),
                "missing".to_string(),
                "model-a".to_string(),
                "model-b".to_string(),
                "model-c".to_string(),
            ],
            2,
        ),
        [options[1].clone(), options[0].clone()]
    );
}

#[test]
fn filter_select_options_returns_empty_for_no_match() {
    let options = vec![SelectChoice {
        value: "gpt-5.4-mini".to_string(),
        label: "GPT 5.4 Mini".to_string(),
    }];

    assert!(filter_select_options(&options, "not-a-real-model", 12).is_empty());
}

#[test]
fn select_empty_state_only_appears_for_non_empty_queries_without_matches() {
    assert_eq!(
        select_empty_state_label("not-a-real-model", 0),
        Some("No results")
    );
    assert_eq!(select_empty_state_label("", 0), None);
    assert_eq!(select_empty_state_label("   ", 0), None);
    assert_eq!(select_empty_state_label("gpt", 1), None);
}

#[test]
fn select_options_do_not_force_pointer_cursor() {
    let pointer_cursor_class = ["cursor", "pointer"].join("-");
    for class in [select_option_class(false), select_option_class(true)] {
        assert!(!class.contains(&pointer_cursor_class));
        assert!(!class.contains("cursor-text"));
    }
}

#[test]
fn effort_select_options_drop_auto_and_sort_values() {
    let model = ModelSummary {
        id: "m".to_string(),
        model: "m".to_string(),
        display_name: "M".to_string(),
        is_default: false,
        default_reasoning_effort: None,
        supported_reasoning_efforts: vec![
            "custom".to_string(),
            "medium".to_string(),
            "low".to_string(),
            "xhigh".to_string(),
            "high".to_string(),
            "minimal".to_string(),
        ],
    };

    let options = effort_select_options(&[model], "m");

    assert_eq!(
        options
            .iter()
            .map(|option| option.value.as_str())
            .collect::<Vec<_>>(),
        ["minimal", "low", "medium", "high", "xhigh", "custom"]
    );
    assert!(!options.iter().any(|option| option.value.is_empty()));
}

#[test]
fn selected_effort_label_has_no_auto_fallback() {
    assert_eq!(selected_effort_label(""), "Medium");
    assert_eq!(selected_effort_label("extra_high"), "Extra High");
}

#[test]
fn normalize_prompt_text_removes_line_breaks() {
    assert_eq!(normalize_prompt_text("hello\nworld"), "hello world");
    assert_eq!(normalize_prompt_text("hello\r\nworld"), "hello world");
    assert_eq!(normalize_prompt_text("hello "), "hello ");
    assert_eq!(normalize_prompt_text("hello  world"), "hello  world");
}
