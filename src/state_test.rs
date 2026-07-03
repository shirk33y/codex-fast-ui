use super::*;
use serde_json::json;

fn record(record_type: &str, payload: serde_json::Value) -> SessionRecord {
    SessionRecord {
        record_type: record_type.to_string(),
        timestamp: None,
        payload,
    }
}

#[test]
fn task_complete_duration_is_attached_to_turn() {
    let records = vec![
        record("turn_context", json!({"turn_id": "turn-1"})),
        record(
            "event_msg",
            json!({"type": "user_message", "message": "run date"}),
        ),
        record(
            "response_item",
            json!({
                "type": "function_call",
                "id": "fc-1",
                "name": "exec_command",
                "arguments": "{\"cmd\":\"date\"}",
                "call_id": "call-1"
            }),
        ),
        record(
            "response_item",
            json!({
                "type": "function_call_output",
                "call_id": "fc-1",
                "output": "Wed Jul  1 07:37:22 CEST 2026"
            }),
        ),
        record(
            "event_msg",
            json!({
                "type": "task_complete",
                "turn_id": "turn-1",
                "duration_ms": 21_413
            }),
        ),
    ];

    let turns = group_turns(&records);

    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].work_duration_ms, Some(21_413));
    assert!(matches!(
        turns[0].items[0],
        ThreadItem::CommandExecution { .. }
    ));
}

#[test]
fn patch_apply_end_becomes_human_file_change_label() {
    let item = map_event_to_item(
        "patch_apply_end",
        &json!({
            "turn_id": "turn-1",
            "changes": {
                "/repo/new.md": {
                    "type": "add",
                    "content": "# New"
                }
            }
        }),
    );

    assert_eq!(
        item,
        Some(ThreadItem::FileChange {
            id: "turn-1".to_string(),
            status: "Created 1 file".to_string(),
            entries: vec![FileChangeEntry {
                path: "/repo/new.md".to_string(),
                change_type: "add".to_string(),
                additions: 1,
                deletions: 0,
            }],
        })
    );
}

#[test]
fn apply_patch_custom_tool_call_is_hidden() {
    let item = map_payload_to_item(&json!({
        "type": "custom_tool_call",
        "id": "patch-1",
        "name": "apply_patch"
    }));

    assert_eq!(item, None);
}

#[test]
fn assistant_message_keeps_only_output_text() {
    let item = map_payload_to_item(&json!({
        "type": "message",
        "role": "assistant",
        "id": "msg-1",
        "content": [
            {"type": "input_text", "text": "internal commentary"},
            {"type": "output_text", "text": "visible reply"},
        ]
    }));

    assert_eq!(
        item,
        Some(ThreadItem::AgentMessage {
            id: "msg-1".to_string(),
            text: "visible reply".to_string(),
            phase: None,
        })
    );
}

#[test]
fn commentary_role_message_is_hidden() {
    let item = map_payload_to_item(&json!({
        "type": "message",
        "role": "commentary",
        "id": "msg-2",
        "content": [
            {"type": "output_text", "text": "should not render"}
        ]
    }));

    assert_eq!(item, None);
}

#[test]
fn assistant_message_discards_phase_metadata() {
    let item = map_payload_to_item(&json!({
        "type": "message",
        "role": "assistant",
        "phase": "final_answer",
        "id": "msg-3",
        "content": [
            {"type": "output_text", "text": "visible reply"}
        ]
    }));

    assert_eq!(
        item,
        Some(ThreadItem::AgentMessage {
            id: "msg-3".to_string(),
            text: "visible reply".to_string(),
            phase: None,
        })
    );
}

#[test]
fn custom_tool_call_preserves_dynamic_arguments() {
    let item = map_payload_to_item(&json!({
        "type": "custom_tool_call",
        "id": "tool-1",
        "namespace": "apps",
        "name": "lookup_item",
        "input": {"id": "123"}
    }));

    assert_eq!(
        item,
        Some(ThreadItem::DynamicToolCall {
            id: "tool-1".to_string(),
            namespace: Some("apps".to_string()),
            tool: "lookup item".to_string(),
            arguments: json!({"id": "123"}),
            status: "running".to_string(),
            content_items: None,
            success: None,
            duration_ms: None,
        })
    );
}
