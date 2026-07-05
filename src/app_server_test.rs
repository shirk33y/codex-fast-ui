use super::{
    app_server_frames_end_turn, app_server_params_summary, auto_response_actions_from_frames,
    classify_app_server_frame, error_message_from_frames, is_thread_not_found, item_from_value,
    model_from_value, pending_request_response_payload, pending_requests_from_frames,
    should_retry_missing_thread_with_fresh_thread, summary_from_thread, thread_archive_params,
    thread_error_message, thread_list_params, thread_response_from_app_server_thread,
    thread_resume_params, thread_search_params, thread_start_params, thread_status_label,
    turn_from_value, turn_interrupt_params, turn_start_params, turn_steer_params,
    unavailable_list_response, unavailable_thread_response, user_facing_error_message,
    visible_thread_status, AppServerFrame, AppServerPushedFrame, AppServerThread,
    PromptSubmitRequest, TurnSteerRequest,
};
use crate::types::{
    ConversationSummary, HookPromptFragment, McpToolCallAppContext, PendingAppRequestKind,
    PendingRequestResponse, PendingUserInputAnswer, ThreadItem, Turn, UserInput,
};
use serde_json::{json, Value};

#[test]
fn transport_failure_gets_offline_banner() {
    let message =
        user_facing_error_message("error running server function: WebSocket open failed: IO error: Connection refused (os error 111) (details: None)");
    assert_eq!(message, "App-server unavailable. Showing fixture fallback.");
}

#[test]
fn unrelated_error_is_left_as_is() {
    let message = user_facing_error_message("thread/read returned no thread");
    assert_eq!(message, "thread/read returned no thread");
}

#[test]
fn rate_limit_error_gets_user_facing_banner() {
    let message =
        user_facing_error_message("ResponseTooManyFailedAttempts { http_status_code: Some(429) }");
    assert_eq!(message, "Rate limit reached. Try again later.");
}

#[test]
fn unavailable_list_response_is_empty_and_labeled() {
    let response = unavailable_list_response(
        "error running server function: WebSocket connection failed: Connection closed",
    );
    assert!(response.conversations.is_empty());
    assert_eq!(
        response.error.as_deref(),
        Some("App-server unavailable. Showing fixture fallback.")
    );
}

#[test]
fn unavailable_thread_response_is_empty_and_labeled() {
    let response = unavailable_thread_response(
        "error running server function: WebSocket open failed: IO error: Connection refused (os error 111)",
    );
    assert!(response.title.is_none());
    assert!(response.turns.is_empty());
    assert!(response.status.is_none());
    assert!(response.cwd.is_none());
    assert_eq!(
        response.error.as_deref(),
        Some("App-server unavailable. Showing fixture fallback.")
    );
}

#[test]
fn thread_not_found_errors_trigger_new_thread_retry() {
    assert!(is_thread_not_found(
        "thread not found: 019f1d65-461d-7663-b8d9-c68df22ba3b9"
    ));
    assert!(!is_thread_not_found("turn/start failed: permission denied"));
}

#[test]
fn missing_thread_retry_only_applies_to_new_chat_start() {
    let error = "thread not found: 019f1d65-461d-7663-b8d9-c68df22ba3b9";

    assert!(should_retry_missing_thread_with_fresh_thread(false, error));
    assert!(!should_retry_missing_thread_with_fresh_thread(true, error));
    assert!(!should_retry_missing_thread_with_fresh_thread(
        false,
        "turn/start failed: permission denied"
    ));
}

#[test]
fn summary_timestamps_accept_seconds_and_milliseconds() {
    let seconds = summary_from_thread(&json!({
        "id": "seconds",
        "name": "Seconds",
        "preview": "preview",
        "cwd": "/repo",
        "recencyAt": 1_783_000_000
    }));
    let milliseconds = summary_from_thread(&json!({
        "id": "milliseconds",
        "name": "Milliseconds",
        "preview": "preview",
        "cwd": "/repo",
        "recencyAt": 1_783_000_000_123i64
    }));

    assert_eq!(seconds.updated_at, 1_783_000_000);
    assert_eq!(milliseconds.updated_at, 1_783_000_000);
}

#[test]
fn model_from_value_keeps_display_and_efforts() {
    let model = model_from_value(&json!({
        "id": "gpt-5.5-high",
        "model": "gpt-5.5",
        "displayName": "5.5",
        "isDefault": true,
        "defaultReasoningEffort": "high",
        "supportedReasoningEfforts": [
            {"reasoningEffort": "low"},
            {"reasoningEffort": "high"}
        ]
    }));

    assert_eq!(model.model, "gpt-5.5");
    assert_eq!(model.display_name, "5.5");
    assert!(model.is_default);
    assert_eq!(model.default_reasoning_effort.as_deref(), Some("high"));
    assert_eq!(model.supported_reasoning_efforts, ["low", "high"]);
}

#[test]
fn thread_status_object_becomes_user_label() {
    assert_eq!(
        thread_status_label(&json!({"type": "active", "activeFlags": []})),
        "running"
    );
    assert_eq!(
        thread_status_label(&json!({
            "type": "active",
            "activeFlags": ["waitingOnApproval"]
        })),
        "waiting on approval"
    );
    assert_eq!(thread_status_label(&json!({"type": "idle"})), "idle");
}

#[test]
fn not_loaded_status_is_not_user_visible() {
    let status = thread_status_label(&json!({"type": "notLoaded"}));

    assert_eq!(status, "");
    assert_eq!(visible_thread_status(&status), None);
}

#[test]
fn turn_start_params_trim_prompt_and_omit_empty_options() {
    let params = turn_start_params(
        "thread-1",
        &PromptSubmitRequest {
            thread_id: Some("thread-1".to_string()),
            client_request_id: Some("client-1".to_string()),
            prompt: "  hello  ".to_string(),
            model: Some("".to_string()),
            effort: Some("high".to_string()),
            cwd: None,
        },
    );

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["input"][0]["type"], "text");
    assert_eq!(params["input"][0]["text"], "hello");
    assert!(params["model"].is_null());
    assert_eq!(params["effort"], "high");
}

#[test]
fn thread_start_params_disable_approval_prompts() {
    let params = thread_start_params(&PromptSubmitRequest {
        thread_id: None,
        client_request_id: Some("client-1".to_string()),
        prompt: "hello".to_string(),
        model: Some("gpt-5".to_string()),
        effort: None,
        cwd: Some("/workspace".to_string()),
    });

    assert_eq!(params["approvalPolicy"], "never");
    assert_eq!(params["threadSource"], "user");
}

#[test]
fn thread_resume_params_load_existing_thread_with_context() {
    let params = thread_resume_params(
        "thread-1",
        &PromptSubmitRequest {
            thread_id: Some("thread-1".to_string()),
            client_request_id: Some("client-1".to_string()),
            prompt: "hello".to_string(),
            model: Some("gpt-5".to_string()),
            effort: None,
            cwd: Some("/workspace".to_string()),
        },
    );

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["cwd"], "/workspace");
    assert_eq!(params["model"], "gpt-5");
    assert_eq!(params["approvalPolicy"], "never");
    assert!(params["sandbox"].is_null());
}

#[test]
fn app_server_stream_ends_on_turn_completed_frame() {
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "turn/completed".to_string(),
        params: json!({"turn": {"id": "turn-1", "status": "completed"}}),
    }];

    assert!(app_server_frames_end_turn(&frames));
}

#[test]
fn app_server_params_summary_keeps_context_without_prompt_text() {
    let params = turn_start_params(
        "thread-1",
        &PromptSubmitRequest {
            thread_id: Some("thread-1".to_string()),
            client_request_id: Some("client-1".to_string()),
            prompt: "secret prompt".to_string(),
            model: Some("gpt-5".to_string()),
            effort: Some("high".to_string()),
            cwd: Some("/workspace".to_string()),
        },
    );

    let summary = app_server_params_summary(&params);

    assert_eq!(summary["threadId"], "thread-1");
    assert_eq!(summary["cwd"], "/workspace");
    assert_eq!(summary["model"], "gpt-5");
    assert_eq!(summary["effort"], "high");
    assert_eq!(summary["inputCount"], 1);
    assert_eq!(summary["promptLen"], "secret prompt".len());
    assert!(!summary.to_string().contains("secret prompt"));
}

#[test]
fn thread_list_params_include_search_filter_and_paging() {
    let params = thread_list_params(Some("cursor-1"), Some("  Alpha  "));

    assert_eq!(params["archived"], false);
    assert_eq!(params["cursor"], "cursor-1");
    assert_eq!(params["limit"], 200);
    assert_eq!(params["modelProviders"], Value::Null);
    assert_eq!(params["sortKey"], "updated_at");
    assert_eq!(params["searchTerm"], "Alpha");
}

#[test]
fn thread_list_params_null_empty_search_filter() {
    let params = thread_list_params(None, Some("  "));

    assert!(params["cursor"].is_null());
    assert!(params["searchTerm"].is_null());
}

#[test]
fn thread_archive_params_match_app_server_contract() {
    let params = thread_archive_params("thread-1");

    assert_eq!(params, json!({"threadId": "thread-1"}));
}

#[test]
fn thread_search_params_use_desktop_search_shape() {
    let params = thread_search_params("  failure  ", 25);

    assert_eq!(params["limit"], 25);
    assert_eq!(params["sortKey"], "updated_at");
    assert_eq!(params["archived"], false);
    assert_eq!(params["sourceKinds"], json!(["cli", "vscode"]));
    assert_eq!(params["searchTerm"], "failure");
}

#[test]
fn turn_interrupt_params_match_app_server_contract() {
    let params = turn_interrupt_params("thread-1", "turn-1");

    assert_eq!(
        params,
        json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
        })
    );
}

#[test]
fn turn_steer_params_trim_text_and_keep_expected_turn() {
    let params = turn_steer_params(&TurnSteerRequest {
        thread_id: "thread-1".to_string(),
        expected_turn_id: "turn-1".to_string(),
        prompt: "  focus tests  ".to_string(),
        client_user_message_id: Some("client-1".to_string()),
    });

    assert_eq!(params["threadId"], "thread-1");
    assert_eq!(params["expectedTurnId"], "turn-1");
    assert_eq!(params["clientUserMessageId"], "client-1");
    assert_eq!(
        params["input"],
        json!([{"type": "text", "text": "focus tests"}])
    );
}

#[test]
fn turn_steer_params_null_empty_client_message_id() {
    let params = turn_steer_params(&TurnSteerRequest {
        thread_id: "thread-1".to_string(),
        expected_turn_id: "turn-1".to_string(),
        prompt: "message".to_string(),
        client_user_message_id: Some("  ".to_string()),
    });

    assert!(params["clientUserMessageId"].is_null());
}

#[test]
fn app_server_frame_classifier_distinguishes_response_request_and_notification() {
    assert_eq!(
        classify_app_server_frame(json!({
            "id": 7,
            "result": {"ok": true}
        })),
        AppServerFrame::Response {
            id: 7,
            result: Some(json!({"ok": true})),
            error: None,
        }
    );

    assert_eq!(
        classify_app_server_frame(json!({
            "id": 8,
            "method": "item/tool/requestUserInput",
            "params": {"threadId": "thread-1"}
        })),
        AppServerFrame::Request(AppServerPushedFrame {
            id: Some(8),
            method: "item/tool/requestUserInput".to_string(),
            params: json!({"threadId": "thread-1"}),
        })
    );

    assert_eq!(
        classify_app_server_frame(json!({
            "method": "item/updated",
            "params": {"id": "item-1"}
        })),
        AppServerFrame::Notification(AppServerPushedFrame {
            id: None,
            method: "item/updated".to_string(),
            params: json!({"id": "item-1"}),
        })
    );
}

#[test]
fn app_server_frame_classifier_keeps_error_and_unknown_frames() {
    assert_eq!(
        classify_app_server_frame(json!({
            "id": 9,
            "error": {"message": "denied"}
        })),
        AppServerFrame::Response {
            id: 9,
            result: None,
            error: Some(json!({"message": "denied"})),
        }
    );

    assert_eq!(
        classify_app_server_frame(json!({"unexpected": true})),
        AppServerFrame::Unknown(json!({"unexpected": true}))
    );
}

#[test]
fn app_server_error_notification_exposes_message() {
    let frames = vec![AppServerPushedFrame {
        id: None,
        method: "error".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "willRetry": false,
            "error": {
                "message": "simulated provider failure",
                "codexErrorInfo": "internalServerError"
            }
        }),
    }];

    assert_eq!(
        error_message_from_frames(&frames).as_deref(),
        Some("simulated provider failure")
    );
}

#[test]
fn thread_read_history_exposes_latest_turn_error_message() {
    let thread = json!({
        "status": {"type": "systemError"},
        "turns": [
            {
                "id": "turn-1",
                "error": {"message": "older failure"},
                "items": [{
                    "type": "userMessage",
                    "id": "user-1",
                    "content": [{"type": "text", "text": "first"}]
                }]
            },
            {
                "id": "turn-2",
                "error": {"message": "simulated failure"},
                "items": [{
                    "type": "userMessage",
                    "id": "user-2",
                    "content": [{"type": "text", "text": "second"}]
                }]
            }
        ]
    });

    assert_eq!(
        thread_error_message(&thread).as_deref(),
        Some("simulated failure")
    );
}

#[test]
fn thread_read_history_ignores_blank_turn_error_messages() {
    let thread = json!({
        "turns": [
            {"id": "turn-1", "error": {"message": "  "}},
            {"id": "turn-2", "error": {}}
        ]
    });

    assert!(thread_error_message(&thread).is_none());
}

#[test]
fn thread_response_keeps_persisted_system_error_detail() {
    let response = thread_response_from_app_server_thread(AppServerThread {
        summary: ConversationSummary {
            id: "thread-1".to_string(),
            title: "Broken thread".to_string(),
            preview: String::new(),
            cwd: "/workspace".to_string(),
            updated_at: 1,
            status: "system error".to_string(),
        },
        turns: vec![Turn {
            user_message: Some("fail".to_string()),
            items: Vec::new(),
            turn_id: Some("turn-1".to_string()),
            work_duration_ms: None,
        }],
        error: Some("simulated failure".to_string()),
    });

    assert_eq!(response.title.as_deref(), Some("Broken thread"));
    assert_eq!(response.error.as_deref(), Some("simulated failure"));
    assert_eq!(response.status.as_deref(), Some("system error"));
    assert_eq!(response.turns.len(), 1);
}

#[test]
fn pushed_command_approval_frame_becomes_pending_request() {
    let requests = pending_requests_from_frames(&[AppServerPushedFrame {
        id: Some(42),
        method: "item/commandExecution/requestApproval".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "cmd-1",
            "command": "cargo test",
            "cwd": "/workspace",
            "reason": "Needs approval",
            "availableDecisions": ["accept", "acceptForSession", "cancel"]
        }),
    }]);

    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.request_id, 42);
    assert_eq!(request.title, "Command approval");
    assert_eq!(request.thread_id.as_deref(), Some("thread-1"));
    assert_eq!(request.turn_id.as_deref(), Some("turn-1"));
    assert_eq!(request.item_id.as_deref(), Some("cmd-1"));
    assert_eq!(
        request.kind,
        PendingAppRequestKind::CommandApproval {
            command: "cargo test".to_string(),
            cwd: Some("/workspace".to_string()),
            reason: Some("Needs approval".to_string()),
            decisions: vec![
                "accept".to_string(),
                "acceptForSession".to_string(),
                "cancel".to_string(),
            ],
        }
    );
}

#[test]
fn pushed_request_user_input_frame_preserves_questions() {
    let requests = pending_requests_from_frames(&[AppServerPushedFrame {
        id: Some(43),
        method: "item/tool/requestUserInput".to_string(),
        params: json!({
            "threadId": "thread-1",
            "turnId": "turn-1",
            "itemId": "tool-1",
            "autoResolutionMs": 60_000,
            "questions": [{
                "id": "q1",
                "header": "Choice",
                "question": "Pick one",
                "isOther": true,
                "isSecret": false,
                "options": [
                    {"label": "Yes", "description": "Approve it"}
                ]
            }]
        }),
    }]);

    assert_eq!(requests.len(), 1);
    match &requests[0].kind {
        PendingAppRequestKind::RequestUserInput {
            questions,
            auto_resolution_ms,
        } => {
            assert_eq!(*auto_resolution_ms, Some(60_000));
            assert_eq!(questions.len(), 1);
            assert_eq!(questions[0].id, "q1");
            assert_eq!(questions[0].options[0].label, "Yes");
        }
        other => panic!("unexpected request kind: {other:?}"),
    }
}

#[test]
fn pending_request_responses_match_app_server_payloads() {
    assert_eq!(
        pending_request_response_payload(&PendingRequestResponse::ApprovalDecision {
            decision: "accept".to_string(),
        }),
        json!({"decision": "accept"})
    );

    assert_eq!(
        pending_request_response_payload(&PendingRequestResponse::UserInput {
            answers: vec![PendingUserInputAnswer {
                question_id: "q1".to_string(),
                answers: vec!["Yes".to_string()],
            }],
        }),
        json!({
            "answers": {
                "q1": {"answers": ["Yes"]}
            }
        })
    );
}

#[test]
fn auto_response_actions_accept_known_request_frames() {
    let actions = auto_response_actions_from_frames(&[
        AppServerPushedFrame {
            id: Some(44),
            method: "item/commandExecution/requestApproval".to_string(),
            params: json!({"command": "cargo test"}),
        },
        AppServerPushedFrame {
            id: Some(45),
            method: "item/fileChange/requestApproval".to_string(),
            params: json!({}),
        },
        AppServerPushedFrame {
            id: Some(46),
            method: "item/tool/requestUserInput".to_string(),
            params: json!({"questions": []}),
        },
        AppServerPushedFrame {
            id: Some(47),
            method: "item/permissions/requestApproval".to_string(),
            params: json!({"permissions": {"network": {"enabled": true}}}),
        },
        AppServerPushedFrame {
            id: Some(48),
            method: "mcpServer/elicitation/request".to_string(),
            params: json!({}),
        },
    ]);

    assert_eq!(actions.len(), 5);
    assert_eq!(
        pending_request_response_payload(&actions[0].response),
        json!({"decision": "accept"})
    );
    assert_eq!(
        pending_request_response_payload(&actions[1].response),
        json!({"decision": "accept"})
    );
    assert_eq!(
        pending_request_response_payload(&actions[2].response),
        json!({"answers": {}})
    );
    assert_eq!(
        pending_request_response_payload(&actions[3].response),
        json!({
            "permissions": {"network": {"enabled": true}},
            "scope": "turn"
        })
    );
    assert_eq!(
        pending_request_response_payload(&actions[4].response),
        json!({"action": "accept", "content": null, "_meta": null})
    );
}

#[test]
fn app_server_user_message_preserves_structured_content() {
    let item = item_from_value(&json!({
        "type": "userMessage",
        "id": "user-1",
        "clientId": "client-1",
        "content": [
            {"type": "text", "text": "hello", "textElements": [{"kind": "plain"}]},
            {"type": "image", "url": "https://example.com/image.png", "detail": "original"},
            {"type": "localImage", "path": "local/image.png", "detail": "low"},
            {"type": "skill", "name": "skill-creator", "path": "/repo/skill.md"},
            {"type": "mention", "name": "Demo App", "path": "app://demo"}
        ]
    }));

    assert_eq!(
        item,
        Some(ThreadItem::UserMessage {
            id: "user-1".to_string(),
            client_id: Some("client-1".to_string()),
            content: vec![
                UserInput::Text {
                    text: "hello".to_string(),
                    text_elements: vec![json!({"kind": "plain"})],
                },
                UserInput::Image {
                    url: "https://example.com/image.png".to_string(),
                    detail: Some(json!("original")),
                },
                UserInput::LocalImage {
                    path: "local/image.png".to_string(),
                    detail: Some(json!("low")),
                },
                UserInput::Skill {
                    name: "skill-creator".to_string(),
                    path: "/repo/skill.md".to_string(),
                },
                UserInput::Mention {
                    name: "Demo App".to_string(),
                    path: "app://demo".to_string(),
                },
            ],
        })
    );
}

#[test]
fn app_server_turn_uses_text_projection_but_keeps_response_items() {
    let turn = turn_from_value(&json!({
        "id": "turn-1",
        "durationMs": 500,
        "items": [
            {
                "type": "userMessage",
                "id": "user-1",
                "content": [
                    {"type": "text", "text": "open file"},
                    {"type": "image", "url": "https://example.com/image.png"}
                ]
            },
            {
                "type": "agentMessage",
                "id": "agent-1",
                "text": "done"
            }
        ]
    }))
    .expect("turn");

    assert_eq!(turn.user_message.as_deref(), Some("open file"));
    assert_eq!(turn.work_duration_ms, Some(500));
    assert_eq!(turn.items.len(), 1);
}

#[test]
fn app_server_preserves_hook_prompt_and_tool_details() {
    let hook = item_from_value(&json!({
        "type": "hookPrompt",
        "id": "hook-1",
        "fragments": [
            {"text": "Run formatter?", "hookRunId": "run-1"}
        ]
    }));
    assert_eq!(
        hook,
        Some(ThreadItem::HookPrompt {
            id: "hook-1".to_string(),
            fragments: vec![HookPromptFragment {
                text: "Run formatter?".to_string(),
                hook_run_id: "run-1".to_string(),
            }],
        })
    );

    let mcp = item_from_value(&json!({
        "type": "mcpToolCall",
        "id": "mcp-1",
        "server": "calendar",
        "tool": "create",
        "status": "completed",
        "arguments": {"title": "demo"},
        "appContext": {
            "connectorId": "calendar",
            "linkId": "link-1",
            "resourceUri": "app://calendar",
            "appName": "Calendar",
            "templateId": "template-1",
            "actionName": "Create event"
        },
        "mcpAppResourceUri": "app://legacy-calendar",
        "pluginId": "plugin@test",
        "result": {
            "content": [{"type": "text", "text": "ok"}],
            "structuredContent": {"ok": true},
            "_meta": {"trace": "1"}
        },
        "durationMs": 42
    }));
    assert_eq!(
        mcp,
        Some(ThreadItem::McpToolCall {
            id: "mcp-1".to_string(),
            server: "calendar".to_string(),
            tool: "create".to_string(),
            status: "completed".to_string(),
            arguments: json!({"title": "demo"}),
            app_context: Some(McpToolCallAppContext {
                connector_id: "calendar".to_string(),
                link_id: Some("link-1".to_string()),
                resource_uri: Some("app://calendar".to_string()),
                app_name: Some("Calendar".to_string()),
                template_id: Some("template-1".to_string()),
                action_name: Some("Create event".to_string()),
            }),
            mcp_app_resource_uri: Some("app://legacy-calendar".to_string()),
            plugin_id: Some("plugin@test".to_string()),
            result: Some(json!({
                "content": [{"type": "text", "text": "ok"}],
                "structuredContent": {"ok": true},
                "_meta": {"trace": "1"}
            })),
            error: None,
            duration_ms: Some(42),
        })
    );
}

#[test]
fn app_server_preserves_dynamic_tool_and_web_search_payloads() {
    let dynamic = item_from_value(&json!({
        "type": "dynamicToolCall",
        "id": "dynamic-1",
        "namespace": "apps",
        "tool": "lookup_item",
        "arguments": {"id": "123"},
        "status": "completed",
        "contentItems": [{"type": "input_text", "text": "ok"}],
        "success": true,
        "durationMs": 5
    }));
    assert_eq!(
        dynamic,
        Some(ThreadItem::DynamicToolCall {
            id: "dynamic-1".to_string(),
            namespace: Some("apps".to_string()),
            tool: "lookup_item".to_string(),
            arguments: json!({"id": "123"}),
            status: "completed".to_string(),
            content_items: Some(vec![json!({"type": "input_text", "text": "ok"})]),
            success: Some(true),
            duration_ms: Some(5),
        })
    );

    let search = item_from_value(&json!({
        "type": "webSearch",
        "id": "search-1",
        "query": "docs",
        "action": {"type": "search", "query": "docs"}
    }));
    assert_eq!(
        search,
        Some(ThreadItem::WebSearch {
            id: "search-1".to_string(),
            query: "docs".to_string(),
            action: Some(json!({"type": "search", "query": "docs"})),
        })
    );
}
