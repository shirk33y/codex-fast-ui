use dioxus::prelude::*;

use crate::hooks::terminal::{strip_ansi, terminal_preview};

#[component]
pub fn WorkSummaryView(duration_ms: Option<i64>, command_count: usize) -> Element {
    if command_count == 0 {
        return rsx! {};
    }
    let label = duration_ms
        .map(|ms| format!("Worked for {}", crate::duration::fmt_elapsed_compact_ms(ms)))
        .unwrap_or_else(|| "Worked".to_string());

    rsx! {
        article { class: "px-2",
            div { class: "flex items-center gap-2 border-t border-line-soft py-0.5 text-xs text-muted",
                svg {
                    class: "size-4 shrink-0",
                    view_box: "0 0 20 20",
                    fill: "currentColor",
                    path { d: "M7.529 3.779a.625.625 0 01.942 0l5.75 5.75a.625.625 0 010 .942l-5.75 5.75a.625.625 0 01-.942-.942L12.808 10 7.529 4.72a.625.625 0 010-.942z" }
                }
                span { "{label}" }
            }
        }
    }
}

/// Command execution — collapsible, styled like "Thinking" block.
#[component]
pub fn CommandExecView(
    command: String,
    status: String,
    output: Option<String>,
    exit_code: Option<i32>,
    duration_ms: Option<i64>,
    active_elapsed_ms: Option<i64>,
) -> Element {
    let clean_output = output
        .as_deref()
        .map(strip_ansi)
        .filter(|value| !value.trim().is_empty());
    let has_output = clean_output.is_some();
    if command.trim().is_empty() && !has_output && exit_code.is_none() {
        return rsx! {};
    }

    let mut show_full_output = use_signal(|| false);
    let preview = clean_output
        .as_deref()
        .map(|output| terminal_preview(output, 12, 2400));
    let output_is_full = show_full_output();
    let output_text = match (&clean_output, &preview, output_is_full) {
        (Some(output), _, true) => output.clone(),
        (_, Some(preview), false) => preview.text.clone(),
        _ => String::new(),
    };
    let output_truncated = preview
        .as_ref()
        .map(|preview| preview.truncated)
        .unwrap_or(false);
    let live_elapsed_ms = running_duration_ms(&status, duration_ms, active_elapsed_ms);
    let dur = display_duration_ms(&status, duration_ms);
    let label = command_status_label(&command, &status, exit_code, live_elapsed_ms);
    let dot_class = tool_dot_class(&status, exit_code);
    let default_open = matches!(status.as_str(), "running" | "in_progress");
    let output_class = if output_is_full {
        "overflow-auto rounded-b-md bg-code px-3 py-2 font-mono text-[12px] leading-5 text-faint"
    } else {
        "max-h-[15rem] overflow-auto rounded-b-md bg-code px-3 py-2 font-mono text-[12px] leading-5 text-faint"
    };

    rsx! {
        article { class: "cfu-live-chunk px-2 py-1",
            details { class: "group rounded-md border border-line-soft bg-panel/55", open: default_open,
                summary { class: "flex cursor-pointer items-center gap-2 border-b border-line-soft px-2 py-1.5 text-xs text-muted transition-colors list-none hover:text-ink [-webkit-details-marker]:hidden",
                    span { class: "{dot_class}" }
                    span { class: "min-w-0 flex-1 truncate", "{label}" }
                    if let Some(d) = dur {
                        span { class: "shrink-0 text-[11px] text-muted", "{d}" }
                    }
                    svg {
                        class: "size-4 shrink-0 transition-transform group-open:rotate-180",
                        view_box: "0 0 20 20",
                        fill: "currentColor",
                        path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
                    }
                }
                div { class: "space-y-0",
                    if !command.is_empty() {
                        div { class: "border-b border-line-soft bg-code px-3 py-2 font-mono text-[12px] leading-5 text-ink",
                            span { class: "select-none text-accent", "● " }
                            span { class: "whitespace-pre-wrap break-words", "{command}" }
                        }
                    }
                    if has_output {
                        div { class: "relative",
                            pre {
                                class: "{output_class}",
                                "data-scrollable": "true",
                                "data-autoscroll-output": "true",
                                "data-full-output": if output_is_full { "true" } else { "false" },
                                "{output_text}"
                            }
                            if output_truncated {
                                button {
                                    class: "absolute inset-x-0 bottom-0 mx-auto flex h-7 w-12 items-center justify-center rounded-t-md bg-code/90 text-muted hover:text-ink",
                                    aria_label: if output_is_full { "Collapse output" } else { "Expand full output" },
                                    onclick: move |_| show_full_output.toggle(),
                                    svg {
                                        class: if output_is_full { "size-4 rotate-180" } else { "size-4" },
                                        view_box: "0 0 20 20",
                                        fill: "currentColor",
                                        path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(code) = exit_code {
                        div { class: "border-t border-line-soft px-3 py-1 text-[11px] text-muted", "exit {code}" }
                    }
                }
            }
        }
    }
}

fn command_status_label(
    command: &str,
    status: &str,
    exit_code: Option<i32>,
    active_elapsed_ms: Option<i64>,
) -> String {
    let command = command.trim();
    let command = if command.is_empty() {
        "command"
    } else {
        command.lines().next().unwrap_or(command)
    };
    match status {
        "running" | "in_progress" => format_running_label("Running command", active_elapsed_ms),
        "failed" | "error" => format!("Failed: {command}"),
        _ if exit_code.unwrap_or(0) != 0 => format!("Failed: {command}"),
        _ => format!("Ran: {command}"),
    }
}

fn tool_dot_class(status: &str, exit_code: Option<i32>) -> &'static str {
    match status {
        "running" | "in_progress" => "inline-block size-2 shrink-0 rounded-full bg-warn",
        "failed" | "error" => "inline-block size-2 shrink-0 rounded-full bg-bad",
        _ if exit_code.unwrap_or(0) != 0 => "inline-block size-2 shrink-0 rounded-full bg-bad",
        _ => "hidden",
    }
}

/// MCP tool call — collapsible, thin style.
#[component]
pub fn McpToolCallView(
    server: String,
    tool: String,
    arguments: serde_json::Value,
    status: String,
    result: Option<String>,
    error: Option<String>,
    duration_ms: Option<i64>,
    active_elapsed_ms: Option<i64>,
) -> Element {
    let title = mcp_invocation_label(&server, &tool, &arguments);
    let has_body = result
        .as_deref()
        .or(error.as_deref())
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let live_elapsed_ms = running_duration_ms(&status, duration_ms, active_elapsed_ms);
    let dur = display_duration_ms(&status, duration_ms);
    let label = mcp_status_label_for(&server, &tool, &title, &status, live_elapsed_ms);

    rsx! {
        article { class: "cfu-live-chunk px-2 py-0.5",
            if has_body {
                details { class: "group rounded-md border border-line-soft bg-panel/45",
                    summary { class: "flex cursor-pointer items-center gap-2 px-2 py-1.5 text-xs text-muted hover:text-ink transition-colors list-none [-webkit-details-marker]:hidden",
                        span { class: "{tool_dot_class(&status, None)}" }
                        span { class: "min-w-0 flex-1 truncate", "{label}" }
                        if let Some(d) = dur { span { class: "shrink-0 text-[11px] text-muted", "{d}" } }
                        svg { class: "size-4 shrink-0 transition-transform group-open:rotate-180", view_box: "0 0 20 20", fill: "currentColor",
                            path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
                        }
                    }
                    div { class: "border-t border-line-soft",
                        if let Some(e) = error { pre { class: "max-h-[15rem] overflow-auto bg-code px-3 py-2 font-mono text-[12px] leading-5 text-bad", "data-scrollable": "true", "{e}" } }
                        if let Some(r) = result { pre { class: "max-h-[15rem] overflow-auto bg-code px-3 py-2 font-mono text-[12px] leading-5 text-faint", "data-scrollable": "true", "{r}" } }
                    }
                }
            } else {
                div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                    span { class: "{tool_dot_class(&status, None)}" }
                    span { class: "min-w-0 truncate", "{label}" }
                    if let Some(d) = dur { span { class: "shrink-0 text-[11px] text-muted", "{d}" } }
                }
            }
        }
    }
}

fn mcp_invocation_label(server: &str, tool: &str, arguments: &serde_json::Value) -> String {
    let args = if arguments.is_null() {
        String::new()
    } else {
        serde_json::to_string(arguments).unwrap_or_else(|_| arguments.to_string())
    };
    format!("{server}.{tool}({args})")
}

fn mcp_status_label_for(
    server: &str,
    tool: &str,
    title: &str,
    status: &str,
    active_elapsed_ms: Option<i64>,
) -> String {
    if let Some(label) = desktop_mcp_activity_label(server, tool, status) {
        return if matches!(status, "running" | "in_progress") {
            format_running_label(label, active_elapsed_ms)
        } else {
            label.to_string()
        };
    }
    match status {
        "running" | "in_progress" => {
            format_running_label(&format!("Calling {title}"), active_elapsed_ms)
        }
        "completed" | "success" | "failed" | "error" => format!("Called {title}"),
        _ => title.to_string(),
    }
}

fn desktop_mcp_activity_label(server: &str, tool: &str, status: &str) -> Option<&'static str> {
    if tool == "search" && server.to_ascii_lowercase().contains("github") {
        match status {
            "running" | "in_progress" => Some("Searching code"),
            "completed" | "success" => Some("Searched code"),
            _ => None,
        }
    } else {
        None
    }
}

pub(crate) fn mcp_result_display_text(value: &serde_json::Value) -> String {
    if let Some(content) = value.get("content").and_then(serde_json::Value::as_array) {
        let text = content
            .iter()
            .map(mcp_content_block_text)
            .filter(|text| !text.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if !text.is_empty() {
            return text;
        }
    }
    json_display_text(value)
}

pub(crate) fn mcp_error_display_text(value: &serde_json::Value) -> String {
    if let Some(message) = value.get("message").and_then(serde_json::Value::as_str) {
        return format!("Error: {message}");
    }
    if let Some(text) = value.as_str() {
        return format!("Error: {text}");
    }
    json_display_text(value)
}

fn mcp_content_block_text(value: &serde_json::Value) -> String {
    match value.get("type").and_then(serde_json::Value::as_str) {
        Some("text") => value["text"].as_str().unwrap_or_default().to_string(),
        Some("image") => "<image content>".to_string(),
        Some("audio") => "<audio content>".to_string(),
        Some("resource") => value["resource"]["uri"]
            .as_str()
            .map(|uri| format!("embedded resource: {uri}"))
            .unwrap_or_else(|| json_display_text(value)),
        Some("resource_link") | Some("resourceLink") => value["uri"]
            .as_str()
            .map(|uri| format!("link: {uri}"))
            .unwrap_or_else(|| json_display_text(value)),
        _ => json_display_text(value),
    }
}

fn json_display_text(value: &serde_json::Value) -> String {
    value.as_str().map(String::from).unwrap_or_else(|| {
        serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
    })
}

/// Dynamic tool call — thin label.
#[component]
pub fn DynamicToolCallView(
    namespace: Option<String>,
    tool: String,
    status: String,
    success: Option<bool>,
    duration_ms: Option<i64>,
    active_elapsed_ms: Option<i64>,
) -> Element {
    let title = if let Some(ns) = namespace {
        format!("{}/{}", ns, tool)
    } else {
        tool
    };
    let normalized_status = if success == Some(false) {
        "failed"
    } else if success == Some(true) && status.is_empty() {
        "completed"
    } else if status == "running" {
        "running"
    } else {
        status.as_str()
    };
    let live_elapsed_ms = running_duration_ms(normalized_status, duration_ms, active_elapsed_ms);
    let dur = display_duration_ms(normalized_status, duration_ms);
    let label = tool_status_label(&title, normalized_status, live_elapsed_ms);

    rsx! {
        article { class: "cfu-live-chunk px-2 py-0.5",
            div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                span { class: "{tool_dot_class(normalized_status, None)}" }
                span { class: "min-w-0 truncate", "{label}" }
                if let Some(d) = dur { span { class: "shrink-0 text-[11px] text-muted", "{d}" } }
            }
        }
    }
}

fn tool_status_label(title: &str, status: &str, active_elapsed_ms: Option<i64>) -> String {
    match status {
        "running" | "in_progress" => {
            format_running_label(&format!("Running: {title}"), active_elapsed_ms)
        }
        "failed" | "error" => format!("Failed: {title}"),
        "completed" | "success" => format!("Ran: {title}"),
        _ => title.to_string(),
    }
}

fn running_duration_ms(
    status: &str,
    duration_ms: Option<i64>,
    active_elapsed_ms: Option<i64>,
) -> Option<i64> {
    matches!(status, "running" | "in_progress")
        .then_some(duration_ms.or(active_elapsed_ms))
        .flatten()
}

fn display_duration_ms(status: &str, duration_ms: Option<i64>) -> Option<String> {
    if matches!(status, "running" | "in_progress") {
        return None;
    }
    let ms = duration_ms?;
    Some(crate::duration::fmt_elapsed_compact_ms(ms))
}

fn format_running_label(label: &str, active_elapsed_ms: Option<i64>) -> String {
    active_elapsed_ms
        .map(|ms| {
            format!(
                "{label} for {}",
                crate::duration::fmt_elapsed_compact_ms(ms)
            )
        })
        .unwrap_or_else(|| label.to_string())
}

/// Web search — thin label.
#[component]
pub fn WebSearchView(query: String, status: String, action: Option<serde_json::Value>) -> Element {
    let header = web_search_header(&status);
    let detail = web_search_detail(action.as_ref(), &query);
    if header.trim().is_empty() && detail.trim().is_empty() {
        return rsx! {};
    }
    rsx! {
        article { class: "cfu-live-chunk px-2 py-0.5",
            div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                svg { class: "size-4", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                    path { d: "M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" }
                }
                span { class: "shrink-0", "{header}" }
                if !detail.trim().is_empty() {
                    span { class: "min-w-0 truncate text-faint", "{detail}" }
                }
            }
        }
    }
}

pub(crate) fn web_search_header(status: &str) -> &'static str {
    match status {
        "running" | "in_progress" => "Searching the web",
        _ => "Searched the web",
    }
}

pub(crate) fn web_search_detail(action: Option<&serde_json::Value>, query: &str) -> String {
    let detail = action.map(web_search_action_detail).unwrap_or_default();
    if detail.trim().is_empty() {
        query.to_string()
    } else {
        detail
    }
}

fn web_search_action_detail(action: &serde_json::Value) -> String {
    match action["type"].as_str().unwrap_or_default() {
        "search" => web_search_query_detail(action),
        "openPage" | "open_page" => action["url"].as_str().unwrap_or_default().to_string(),
        "findInPage" | "find_in_page" => match (action["pattern"].as_str(), action["url"].as_str())
        {
            (Some(pattern), Some(url)) => format!("'{pattern}' in {url}"),
            (Some(pattern), None) => format!("'{pattern}'"),
            (None, Some(url)) => url.to_string(),
            (None, None) => String::new(),
        },
        _ => String::new(),
    }
}

fn web_search_query_detail(action: &serde_json::Value) -> String {
    if let Some(query) = action["query"].as_str().filter(|query| !query.is_empty()) {
        return query.to_string();
    }
    let queries = action["queries"].as_array();
    let first = queries
        .and_then(|queries| queries.first())
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if queries.is_some_and(|queries| queries.len() > 1) && !first.is_empty() {
        format!("{first} ...")
    } else {
        first.to_string()
    }
}

/// Sleep view.
#[component]
pub fn SleepView(duration_ms: u64) -> Element {
    let display = crate::duration::fmt_elapsed_compact_ms_u64(duration_ms);
    rsx! {
        article { class: "px-2",
            div { class: "flex items-center gap-2 rounded px-2 py-1.5 text-sm text-muted",
                svg { class: "size-4", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                    circle { cx: "12", cy: "12", r: "10" }
                    polyline { points: "12 6 12 12 16 14" }
                }
                span { "Worked for {display}" }
            }
        }
    }
}

#[cfg(test)]
mod tool_test {
    use super::{
        command_status_label, mcp_error_display_text, mcp_invocation_label,
        mcp_result_display_text, mcp_status_label_for, tool_status_label, web_search_detail,
        web_search_header,
    };
    use serde_json::json;

    #[test]
    fn command_status_label_uses_first_command_line() {
        assert_eq!(
            command_status_label("cargo test\nnext", "running", None, Some(61_000)),
            "Running command for 1m 01s"
        );
        assert_eq!(
            command_status_label("cargo test", "completed", Some(1), None),
            "Failed: cargo test"
        );
    }

    #[test]
    fn tool_status_label_adds_dynamic_prefixes() {
        assert_eq!(
            tool_status_label("web/search", "running", Some(3_605_000)),
            "Running: web/search for 1h 00m 05s"
        );
        assert_eq!(
            tool_status_label("web/search", "completed", None),
            "Ran: web/search"
        );
        assert_eq!(
            tool_status_label("web/search", "failed", None),
            "Failed: web/search"
        );
    }

    #[test]
    fn mcp_status_label_matches_tui_called_calling_headers() {
        let invocation = mcp_invocation_label(
            "search",
            "find_docs",
            &json!({"limit": 3, "query": "ratatui styling"}),
        );

        assert_eq!(
            invocation,
            r#"search.find_docs({"limit":3,"query":"ratatui styling"})"#
        );
        assert_eq!(
            mcp_status_label_for("", "", &invocation, "running", Some(1_420)),
            r#"Calling search.find_docs({"limit":3,"query":"ratatui styling"}) for 1s"#
        );
        assert_eq!(
            mcp_status_label_for("", "", &invocation, "completed", None),
            r#"Called search.find_docs({"limit":3,"query":"ratatui styling"})"#
        );
        assert_eq!(
            mcp_status_label_for("", "", &invocation, "failed", None),
            r#"Called search.find_docs({"limit":3,"query":"ratatui styling"})"#
        );
        assert_eq!(
            mcp_status_label_for("github", "search", "github.search({})", "running", None),
            "Searching code"
        );
        assert_eq!(
            mcp_status_label_for(
                "github",
                "search",
                "github.search({})",
                "running",
                Some(1_200),
            ),
            "Searching code for 1s"
        );
        assert_eq!(
            mcp_status_label_for("github", "search", "github.search({})", "completed", None),
            "Searched code"
        );
    }

    #[test]
    fn mcp_result_display_text_matches_tui_content_blocks() {
        assert_eq!(
            mcp_result_display_text(&json!({
                "content": [
                    {"type": "text", "text": "Found styling guidance"},
                    {"type": "image", "data": "ignored"},
                    {"type": "resource", "resource": {"uri": "file:///tmp/result.md"}},
                    {"type": "resource_link", "uri": "https://example.test/result"}
                ],
                "structuredContent": {"count": 1}
            })),
            "Found styling guidance\n<image content>\nembedded resource: file:///tmp/result.md\nlink: https://example.test/result"
        );
        assert_eq!(
            mcp_error_display_text(&json!({"message": "network timeout"})),
            "Error: network timeout"
        );
    }

    #[test]
    fn web_search_labels_match_tui_active_and_completed_headers() {
        assert_eq!(web_search_header("running"), "Searching the web");
        assert_eq!(web_search_header("in_progress"), "Searching the web");
        assert_eq!(web_search_header("completed"), "Searched the web");
        assert_eq!(web_search_header(""), "Searched the web");
    }

    #[test]
    fn web_search_detail_matches_tui_action_fallbacks() {
        assert_eq!(
            web_search_detail(Some(&json!({"type": "search", "query": "codex tui"})), ""),
            "codex tui"
        );
        assert_eq!(
            web_search_detail(
                Some(&json!({"type": "search", "queries": ["first", "second"]})),
                ""
            ),
            "first ..."
        );
        assert_eq!(
            web_search_detail(
                Some(&json!({"type": "openPage", "url": "https://example.test"})),
                ""
            ),
            "https://example.test"
        );
        assert_eq!(
            web_search_detail(
                Some(
                    &json!({"type": "findInPage", "pattern": "needle", "url": "https://example.test"})
                ),
                ""
            ),
            "'needle' in https://example.test"
        );
        assert_eq!(
            web_search_detail(Some(&json!({"type": "other"})), "fallback"),
            "fallback"
        );
    }
}

/// Image viewer.
#[component]
pub fn ImageView(path: String) -> Element {
    rsx! {
        article { class: "px-2",
            div { class: "rounded bg-panel p-3",
                div { class: "text-sm text-muted", "Image: {path}" }
            }
        }
    }
}

/// Image generation.
#[component]
pub fn ImageGenerationView(
    status: String,
    revised_prompt: Option<String>,
    result: String,
) -> Element {
    rsx! {
        article { class: "px-2",
            details { class: "group rounded transition-colors",
                summary { class: "flex cursor-pointer items-center gap-2 rounded px-2 py-1 text-xs text-muted hover:text-ink hover:bg-panel transition-colors list-none [-webkit-details-marker]:hidden",
                    svg { class: "size-4 shrink-0 transition-transform group-open:rotate-90", view_box: "0 0 20 20", fill: "currentColor",
                        path { d: "M7.529 3.779a.625.625 0 01.942 0l5.75 5.75a.625.625 0 010 .942l-5.75 5.75a.625.625 0 01-.942-.942L12.808 10 7.529 4.72a.625.625 0 010-.942z" }
                    }
                    span { "Image generation" }
                }
                div { class: "px-2 pb-1.5 space-y-1",
                    if let Some(p) = revised_prompt { div { class: "text-sm text-faint", "\"{p}\"" } }
                    pre { class: "max-h-60 overflow-auto rounded bg-code px-2 py-1 font-mono text-[11px] leading-5 text-faint", "{result}" }
                }
            }
        }
    }
}

/// Raw fallback.
#[component]
pub fn RawFallbackView(label: String, data: serde_json::Value) -> Element {
    let text = serde_json::to_string_pretty(&data).unwrap_or_default();
    // Hide empty raws
    if text.trim() == "null" || text.trim().is_empty() {
        return rsx! {};
    }
    rsx! {
        article { class: "px-2",
            details { class: "group rounded transition-colors",
                summary { class: "flex cursor-pointer items-center gap-2 rounded px-2 py-1 text-xs text-muted hover:text-ink hover:bg-panel transition-colors list-none [-webkit-details-marker]:hidden",
                    span { "{label}" }
                }
                pre { class: "mt-1.5 max-h-60 overflow-auto rounded bg-code px-2 py-1 font-mono text-[11px] leading-5 text-faint", "{text}" }
            }
        }
    }
}
