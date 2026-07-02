use super::{
    context_percent, effort_label, estimate_context_usage, model_request_value, ContextUsage,
};
use crate::types::{ModelSummary, ThreadItem, Turn};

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
fn estimate_context_usage_counts_visible_content() {
    let turns = vec![Turn {
        user_message: Some("12345678".to_string()),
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
        work_duration_ms: None,
    }];

    let usage = estimate_context_usage(&turns, Some(100));

    assert_eq!(usage.used_tokens, 7);
    assert_eq!(usage.max_tokens, Some(100));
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
