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
fn repeated_prompt_turns_keep_lifecycle_and_file_change_items() {
    let prompt = "cover the conversation ui surface";
    let records = vec![
        record("turn_context", json!({"turn_id": "turn-1"})),
        record(
            "event_msg",
            json!({"type": "user_message", "message": prompt}),
        ),
        record(
            "response_item",
            json!({
                "type": "message",
                "role": "assistant",
                "id": "msg-1",
                "content": [{"type": "output_text", "text": "reply 1"}]
            }),
        ),
        record(
            "event_msg",
            json!({"type": "task_complete", "turn_id": "turn-1", "duration_ms": 1_001}),
        ),
        record("turn_context", json!({"turn_id": "turn-2"})),
        record(
            "event_msg",
            json!({"type": "user_message", "message": prompt}),
        ),
        record(
            "event_msg",
            json!({"type": "context_compacted", "turn_id": "turn-2"}),
        ),
        record(
            "event_msg",
            json!({
                "type": "patch_apply_end",
                "turn_id": "turn-2",
                "changes": {
                    "/repo/src/lib.rs": {
                        "type": "modify",
                        "content": "pub fn answer() -> u8 {\n    42\n}\n"
                    }
                }
            }),
        ),
        record(
            "response_item",
            json!({
                "type": "message",
                "role": "assistant",
                "id": "msg-2",
                "content": [{"type": "output_text", "text": "reply 2"}]
            }),
        ),
        record(
            "event_msg",
            json!({"type": "task_complete", "turn_id": "turn-2", "duration_ms": 2_002}),
        ),
        record("turn_context", json!({"turn_id": "turn-3"})),
        record(
            "event_msg",
            json!({"type": "user_message", "message": prompt}),
        ),
        record(
            "response_item",
            json!({
                "type": "message",
                "role": "assistant",
                "id": "msg-3",
                "content": [{"type": "output_text", "text": "reply 3"}]
            }),
        ),
        record(
            "event_msg",
            json!({"type": "task_complete", "turn_id": "turn-3", "duration_ms": 3_003}),
        ),
    ];

    let turns = group_turns(&records);

    assert_eq!(turns.len(), 3);
    assert_eq!(
        turns
            .iter()
            .map(|turn| (
                turn.turn_id.as_deref(),
                turn.user_message.as_deref(),
                turn.work_duration_ms
            ))
            .collect::<Vec<_>>(),
        vec![
            (Some("turn-1"), Some(prompt), Some(1_001)),
            (Some("turn-2"), Some(prompt), Some(2_002)),
            (Some("turn-3"), Some(prompt), Some(3_003)),
        ]
    );
    assert!(matches!(
        turns[1].items[0],
        ThreadItem::ContextCompaction { .. }
    ));
    assert!(matches!(
        &turns[1].items[1],
        ThreadItem::FileChange { status, entries, .. }
            if status == "Edited 1 file"
                && entries.len() == 1
                && entries[0].path == "/repo/src/lib.rs"
    ));
    assert!(matches!(
        &turns[1].items[2],
        ThreadItem::AgentMessage { text, .. } if text == "reply 2"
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
                diff: None,
            }],
        })
    );
}

#[test]
fn patch_apply_end_counts_diff_additions_and_deletions() {
    let item = map_event_to_item(
        "patch_apply_end",
        &json!({
            "turn_id": "turn-1",
            "changes": {
                "/repo/src/lib.rs": {
                    "type": "update",
                    "diff": "--- a/src/lib.rs\n+++ b/src/lib.rs\n-old\n+new\n+extra"
                }
            }
        }),
    );

    assert!(matches!(
        item,
        Some(ThreadItem::FileChange { entries, .. })
            if entries.len() == 1
                && entries[0].additions == 2
                && entries[0].deletions == 1
    ));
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

#[test]
fn task_started_does_not_create_visible_turn_state() {
    let records = vec![
        record("turn_context", json!({"turn_id": "turn-1"})),
        record(
            "event_msg",
            json!({"type": "task_started", "turn_id": "turn-1"}),
        ),
    ];

    assert!(group_turns(&records).is_empty());
    assert_eq!(
        map_event_to_item("task_started", &json!({"turn_id": "turn-1"})),
        None
    );
}

#[test]
fn turn_aborted_marks_current_turn_interrupted_with_duration() {
    let records = vec![
        record("turn_context", json!({"turn_id": "turn-1"})),
        record(
            "event_msg",
            json!({"type": "user_message", "message": "stop"}),
        ),
        record(
            "response_item",
            json!({
                "type": "message",
                "role": "assistant",
                "id": "msg-1",
                "content": [{"type": "output_text", "text": "partial"}]
            }),
        ),
        record(
            "event_msg",
            json!({"type": "turn_aborted", "turn_id": "turn-1", "duration_ms": 4_321}),
        ),
    ];

    let turns = group_turns(&records);

    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].status.as_deref(), Some("interrupted"));
    assert_eq!(turns[0].work_duration_ms, Some(4_321));
}

#[test]
fn late_turn_aborted_does_not_interrupt_active_turn() {
    let records = vec![
        record("turn_context", json!({"turn_id": "turn-1"})),
        record(
            "event_msg",
            json!({"type": "user_message", "message": "first"}),
        ),
        record(
            "response_item",
            json!({
                "type": "message",
                "role": "assistant",
                "id": "msg-1",
                "content": [{"type": "output_text", "text": "one"}]
            }),
        ),
        record("turn_context", json!({"turn_id": "turn-2"})),
        record(
            "event_msg",
            json!({"type": "user_message", "message": "second"}),
        ),
        record(
            "response_item",
            json!({
                "type": "message",
                "role": "assistant",
                "id": "msg-2",
                "content": [{"type": "output_text", "text": "two"}]
            }),
        ),
        record(
            "event_msg",
            json!({"type": "turn_aborted", "turn_id": "turn-1", "duration_ms": 9_000}),
        ),
    ];

    let turns = group_turns(&records);

    assert_eq!(turns.len(), 2);
    assert_eq!(turns[0].status.as_deref(), Some("interrupted"));
    assert_eq!(turns[0].work_duration_ms, Some(9_000));
    assert_eq!(turns[1].status, None);
    assert_eq!(turns[1].work_duration_ms, None);
}

#[test]
fn mcp_tool_call_end_preserves_invocation_result_context_and_duration() {
    let item = map_event_to_item(
        "mcp_tool_call_end",
        &json!({
            "call_id": "call-1",
            "invocation": {
                "server": "github",
                "tool": "read_issue",
                "arguments": {"owner": "openai", "repo": "codex"}
            },
            "duration": {"secs": 2, "nanos": 345_000_000},
            "result": {
                "Ok": {
                    "content": [{"type": "text", "text": "issue"}],
                    "structuredContent": {"number": 7},
                    "meta": {"cached": true}
                }
            },
            "connector_id": "conn-1",
            "link_id": "link-1",
            "mcp_app_resource_uri": "mcp://resource",
            "app_name": "GitHub",
            "template_id": "template-1",
            "action_name": "Read issue",
            "plugin_id": "plugin-1"
        }),
    );

    assert_eq!(
        item,
        Some(ThreadItem::McpToolCall {
            id: "call-1".to_string(),
            server: "github".to_string(),
            tool: "read_issue".to_string(),
            status: "completed".to_string(),
            arguments: json!({"owner": "openai", "repo": "codex"}),
            app_context: Some(McpToolCallAppContext {
                connector_id: "conn-1".to_string(),
                link_id: Some("link-1".to_string()),
                resource_uri: Some("mcp://resource".to_string()),
                app_name: Some("GitHub".to_string()),
                template_id: Some("template-1".to_string()),
                action_name: Some("Read issue".to_string()),
            }),
            mcp_app_resource_uri: Some("mcp://resource".to_string()),
            plugin_id: Some("plugin-1".to_string()),
            result: Some(json!({
                "content": [{"type": "text", "text": "issue"}],
                "structuredContent": {"number": 7},
                "meta": {"cached": true}
            })),
            error: None,
            duration_ms: Some(2_345),
        })
    );
}

#[test]
fn mcp_tool_call_end_preserves_error_result() {
    let item = map_event_to_item(
        "mcp_tool_call_end",
        &json!({
            "call_id": "call-err",
            "invocation": {"server": "fs", "tool": "read", "arguments": {"path": "missing"}},
            "duration_ms": 15,
            "result": {"Err": "file missing"}
        }),
    );

    assert_eq!(
        item,
        Some(ThreadItem::McpToolCall {
            id: "call-err".to_string(),
            server: "fs".to_string(),
            tool: "read".to_string(),
            status: "failed".to_string(),
            arguments: json!({"path": "missing"}),
            app_context: None,
            mcp_app_resource_uri: None,
            plugin_id: None,
            result: None,
            error: Some(json!({"message": "file missing"})),
            duration_ms: Some(15),
        })
    );
}

#[test]
fn warning_and_error_events_are_visible_raw_items() {
    assert_eq!(
        map_event_to_item(
            "warning",
            &json!({"turn_id": "turn-1", "message": "rate limit soon"})
        ),
        Some(ThreadItem::Raw {
            id: Some("turn-1".to_string()),
            label: "warning".to_string(),
            data: json!({"turn_id": "turn-1", "message": "rate limit soon"}),
        })
    );
    assert_eq!(
        map_event_to_item("error", &json!({"message": "boom"})),
        Some(ThreadItem::Raw {
            id: None,
            label: "error".to_string(),
            data: json!({"message": "boom"}),
        })
    );
}
