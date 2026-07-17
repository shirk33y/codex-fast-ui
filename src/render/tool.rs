use dioxus::prelude::*;

use crate::hooks::terminal::{strip_ansi, terminal_preview, terminal_styled_spans};
use crate::types::McpToolCallAppContext;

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
            div { class: tool_class1_row_class(),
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
    let raw_output = output
        .as_deref()
        .filter(|value| !strip_ansi(value).trim().is_empty());
    let clean_output = raw_output.map(strip_ansi);
    let has_output = clean_output.is_some();
    if command.trim().is_empty() && !has_output && exit_code.is_none() {
        return rsx! {};
    }

    let mut show_full_output = use_signal(|| false);
    let preview = raw_output.map(|output| terminal_preview(output, 16, 3200));
    let output_is_full = show_full_output();
    let output_text =
        command_output_display_text(clean_output.as_deref(), preview.as_ref(), output_is_full);
    let output_source = command_output_display_source(raw_output, preview.as_ref(), output_is_full);
    let output_spans = terminal_styled_spans(&output_source);
    let output_truncated = preview
        .as_ref()
        .map(|preview| preview.truncated)
        .unwrap_or(false);
    let live_elapsed_ms = running_duration_ms(&status, duration_ms, active_elapsed_ms);
    let dur = display_duration_ms(&status, duration_ms);
    let label = command_status_label(&command, &status, exit_code, live_elapsed_ms);
    let dot_class = tool_dot_class(&status, exit_code);
    let default_open = matches!(status.as_str(), "running" | "in_progress");
    let output_class = command_output_class(output_is_full);
    let has_body = !command.is_empty() || has_output || exit_code.is_some();

    rsx! {
        article { class: "cfu-live-chunk px-2 py-1",
            details { class: "group", open: default_open,
                summary { class: tool_class1_summary_class(),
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
                if has_body {
                    div { class: tool_terminal_body_class(),
                        if !command.is_empty() {
                            div { class: "border-b border-line-soft px-3 py-2 text-ink",
                                span { class: "select-none text-accent", "● " }
                                span { class: "whitespace-pre-wrap break-words", "{command}" }
                            }
                        }
                        if has_output {
                            div { class: "relative group/terminal-output",
                                pre {
                                    class: "{output_class}",
                                    "data-testid": "command-output",
                                    "data-scrollable": "true",
                                    "data-autoscroll-output": "true",
                                    "data-full-output": if output_is_full { "true" } else { "false" },
                                    "aria-label": "{output_text}",
                                    for span in output_spans {
                                        span { class: "{span.class}", "{span.text}" }
                                    }
                                }
                                if output_truncated {
                                    button {
                                        class: tool_output_expand_class(),
                                        type: "button",
                                        "data-testid": "command-output-expand",
                                        aria_label: if output_is_full { "Show compact output" } else { "Expand output" },
                                        onclick: move |_| show_full_output.toggle(),
                                        svg {
                                            class: if output_is_full { "size-4 rotate-180 opacity-0 transition-opacity group-hover/terminal-output:opacity-100" } else { "size-4 opacity-0 transition-opacity group-hover/terminal-output:opacity-100" },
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
}

fn command_status_label(
    command: &str,
    status: &str,
    exit_code: Option<i32>,
    active_elapsed_ms: Option<i64>,
) -> String {
    let activity = command_activity_label(command);
    match status {
        "running" | "in_progress" => {
            format_running_label(command_activity_running_label(activity), active_elapsed_ms)
        }
        "failed" | "error" => format!("{activity} failed"),
        _ if exit_code.unwrap_or(0) != 0 => format!("{activity} failed"),
        _ => activity.to_string(),
    }
}

fn command_activity_label(command: &str) -> &'static str {
    let command = command.trim().to_ascii_lowercase();
    if command.starts_with("cat ")
        || command.starts_with("sed ")
        || command.starts_with("rg ")
        || command.starts_with("grep ")
        || command.starts_with("fd ")
        || command.starts_with("find ")
        || command.starts_with("ls")
        || command.contains("get_code_snippet")
        || command.contains("search_graph")
    {
        "Read files"
    } else if command.starts_with("cargo test") {
        "Ran tests"
    } else if command.starts_with("git status")
        || command.starts_with("git diff")
        || command.starts_with("git log")
    {
        "Checked repository"
    } else {
        "Ran command"
    }
}

fn command_activity_running_label(activity: &str) -> &'static str {
    match activity {
        "Read files" => "Reading files",
        "Ran tests" => "Running tests",
        "Checked repository" => "Checking repository",
        _ => "Running command",
    }
}

fn command_output_display_text(
    clean_output: Option<&str>,
    preview: Option<&crate::hooks::terminal::TerminalPreview>,
    output_is_full: bool,
) -> String {
    match (clean_output, preview, output_is_full) {
        (Some(output), _, true) => output.to_string(),
        (_, Some(preview), false) => preview.text.clone(),
        _ => String::new(),
    }
}

fn command_output_display_source(
    raw_output: Option<&str>,
    preview: Option<&crate::hooks::terminal::TerminalPreview>,
    output_is_full: bool,
) -> String {
    match (raw_output, preview, output_is_full) {
        (Some(output), _, true) => output.to_string(),
        (_, Some(preview), false) => preview.styled_text.clone(),
        _ => String::new(),
    }
}

fn command_output_class(output_is_full: bool) -> &'static str {
    if output_is_full {
        "cfu-command-output max-h-[20rem] overflow-auto px-3 py-2 font-mono text-[12px] leading-5 text-faint"
    } else {
        "cfu-command-output max-h-[7.5rem] overflow-auto px-3 py-2 font-mono text-[12px] leading-5 text-faint"
    }
}

pub(crate) fn tool_output_expand_class() -> &'static str {
    "absolute inset-x-0 bottom-0 flex h-8 items-end justify-center bg-gradient-to-t from-code via-code/85 to-transparent pb-1 text-muted transition-colors duration-150 ease-out hover:via-code hover:to-code/50 hover:text-ink"
}

pub(crate) fn tool_class1_row_class() -> &'static str {
    "flex items-center gap-2 px-2 py-1 text-xs leading-5 text-muted"
}

pub(crate) fn tool_class1_summary_class() -> &'static str {
    "flex cursor-pointer items-center gap-2 px-2 py-1 text-xs leading-5 text-muted transition-colors list-none hover:text-ink [-webkit-details-marker]:hidden"
}

pub(crate) fn tool_terminal_body_class() -> &'static str {
    "mt-1 overflow-hidden rounded-md border border-line-soft bg-code font-mono text-[12px] leading-5"
}

pub(crate) fn tool_code_body_class() -> &'static str {
    "mt-1 overflow-hidden rounded-md border border-line-soft bg-surface font-mono text-[12px] leading-5"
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
    app_context: Option<McpToolCallAppContext>,
    mcp_app_resource_uri: Option<String>,
    plugin_id: Option<String>,
    result: Option<String>,
    error: Option<String>,
    duration_ms: Option<i64>,
    active_elapsed_ms: Option<i64>,
) -> Element {
    let title = mcp_invocation_label(&server, &tool, &arguments);
    let app_detail = mcp_app_detail_text(
        app_context.as_ref(),
        mcp_app_resource_uri.as_deref(),
        plugin_id.as_deref(),
    );
    let has_body = result
        .as_deref()
        .or(error.as_deref())
        .or(app_detail.as_deref())
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let live_elapsed_ms = running_duration_ms(&status, duration_ms, active_elapsed_ms);
    let dur = display_duration_ms(&status, duration_ms);
    let label = mcp_status_label_for(&server, &tool, &title, &status, live_elapsed_ms);

    rsx! {
        article { class: "cfu-live-chunk px-2 py-0.5",
            if has_body {
                details { class: "group",
                    summary { class: tool_class1_summary_class(),
                        span { class: "{tool_dot_class(&status, None)}" }
                        span { class: "min-w-0 flex-1 truncate", "{label}" }
                        if let Some(d) = dur { span { class: "shrink-0 text-[11px] text-muted", "{d}" } }
                        svg { class: "size-4 shrink-0 transition-transform group-open:rotate-180", view_box: "0 0 20 20", fill: "currentColor",
                            path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
                        }
                    }
                    div { class: tool_code_body_class(),
                        if let Some(detail) = app_detail { pre { class: "max-h-[15rem] overflow-auto px-3 py-2 text-faint", "data-scrollable": "true", "{detail}" } }
                        if let Some(e) = error { pre { class: "max-h-[15rem] overflow-auto px-3 py-2 text-bad", "data-scrollable": "true", "{e}" } }
                        if let Some(r) = result { pre { class: "max-h-[15rem] overflow-auto px-3 py-2 text-faint", "data-scrollable": "true", "{r}" } }
                    }
                }
            } else {
                div { class: tool_class1_row_class(),
                    span { class: "{tool_dot_class(&status, None)}" }
                    span { class: "min-w-0 truncate", "{label}" }
                    if let Some(d) = dur { span { class: "shrink-0 text-[11px] text-muted", "{d}" } }
                }
            }
        }
    }
}

pub(crate) fn mcp_app_detail_text(
    app_context: Option<&McpToolCallAppContext>,
    mcp_app_resource_uri: Option<&str>,
    plugin_id: Option<&str>,
) -> Option<String> {
    let mut lines = Vec::new();

    if let Some(context) = app_context {
        let app = non_blank(context.app_name.as_deref()).unwrap_or(context.connector_id.trim());
        if !app.is_empty() {
            lines.push(format!("App: {app}"));
        }
        if let Some(action) = non_blank(context.action_name.as_deref()) {
            lines.push(format!("Action: {action}"));
        }
        let context_resource = non_blank(context.resource_uri.as_deref());
        if let Some(resource) = context_resource.or_else(|| non_blank(mcp_app_resource_uri)) {
            lines.push(format!("Resource: {resource}"));
        }
        if let Some(resource) =
            non_blank(mcp_app_resource_uri).filter(|resource| context_resource != Some(*resource))
        {
            lines.push(format!("MCP resource: {resource}"));
        }
        if let Some(template) = non_blank(context.template_id.as_deref()) {
            lines.push(format!("Template: {template}"));
        }
        if let Some(link) = non_blank(context.link_id.as_deref()) {
            lines.push(format!("Link: {link}"));
        }
    } else if let Some(resource) = non_blank(mcp_app_resource_uri) {
        lines.push(format!("Resource: {resource}"));
    }

    if let Some(plugin) = non_blank(plugin_id) {
        lines.push(format!("Plugin: {plugin}"));
    }

    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn non_blank(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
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
            div { class: tool_class1_row_class(),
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
            div { class: tool_class1_row_class(),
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
            div { class: tool_class1_row_class(),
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
        command_output_class, command_output_display_source, command_output_display_text,
        command_status_label, mcp_app_detail_text, mcp_error_display_text, mcp_invocation_label,
        mcp_result_display_text, mcp_status_label_for, tool_output_expand_class, tool_status_label,
        web_search_detail, web_search_header,
    };
    use crate::hooks::terminal::{strip_ansi, terminal_preview, terminal_styled_spans};
    use crate::types::McpToolCallAppContext;
    use serde_json::json;

    #[test]
    fn command_status_label_uses_generic_activity() {
        assert_eq!(
            command_status_label("cargo test\nnext", "running", None, Some(61_000)),
            "Running tests for 1m 01s"
        );
        assert_eq!(
            command_status_label("cargo test", "completed", Some(1), None),
            "Ran tests failed"
        );
        assert_eq!(
            command_status_label("rg -n 'needle' src", "completed", Some(0), None),
            "Read files"
        );
    }

    #[test]
    fn command_output_display_text_switches_from_preview_to_full_output() {
        let clean_output = (0..15)
            .map(|i| format!("line{i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let preview = terminal_preview(&clean_output, 12, 2400);

        assert_eq!(
            command_output_display_text(Some(&clean_output), Some(&preview), false)
                .lines()
                .next(),
            Some("line3")
        );
        assert_eq!(
            command_output_display_text(Some(&clean_output), Some(&preview), false)
                .lines()
                .count(),
            12
        );
        assert_eq!(
            command_output_display_text(Some(&clean_output), Some(&preview), true)
                .lines()
                .count(),
            15
        );
    }

    #[test]
    fn command_output_display_source_preserves_vt100_color_spans() {
        let raw_output = (0..15)
            .map(|i| format!("\x1b[32mline{i}\x1b[0m"))
            .collect::<Vec<_>>()
            .join("\n");
        let preview = terminal_preview(&raw_output, 12, 2400);
        let preview_source =
            command_output_display_source(Some(&raw_output), Some(&preview), false);
        let full_source = command_output_display_source(Some(&raw_output), Some(&preview), true);

        assert_eq!(strip_ansi(&preview_source).lines().next(), Some("line3"));
        assert_eq!(strip_ansi(&preview_source).lines().count(), 12);
        assert_eq!(strip_ansi(&full_source).lines().count(), 15);
        assert!(terminal_styled_spans(&preview_source)
            .iter()
            .any(|span| span.class == "cfu-ansi-green"));
    }

    #[test]
    fn command_output_class_uses_terminal_soft_wrap_policy() {
        let class = command_output_class(false);

        assert!(class.contains("cfu-command-output"));
        assert!(!class.contains("whitespace-pre-wrap"));
        assert!(!class.contains("break-words"));
    }

    #[test]
    fn compact_command_output_is_limited_to_six_lines() {
        let class = command_output_class(false);

        assert!(class.contains("max-h-[7.5rem]"));
        assert!(!class.contains("max-h-[20rem]"));
    }

    #[test]
    fn full_command_output_is_limited_to_sixteen_lines_with_hover_fade() {
        assert!(command_output_class(true).contains("max-h-[20rem]"));
        let fade = tool_output_expand_class();
        assert!(fade.contains("duration-150"));
        assert!(fade.contains("hover:to-code/50"));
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
                    {"type": "resource", "resource": {"uri": "mcp://result/document"}},
                    {"type": "resource_link", "uri": "https://example.test/result"}
                ],
                "structuredContent": {"count": 1}
            })),
            "Found styling guidance\n<image content>\nembedded resource: mcp://result/document\nlink: https://example.test/result"
        );
        assert_eq!(
            mcp_error_display_text(&json!({"message": "network timeout"})),
            "Error: network timeout"
        );
    }

    #[test]
    fn mcp_app_detail_text_summarizes_app_resource_context() {
        let context = McpToolCallAppContext {
            connector_id: "calendar".to_string(),
            link_id: Some("link-1".to_string()),
            resource_uri: Some("app://calendar/event-1".to_string()),
            app_name: Some("Calendar".to_string()),
            template_id: Some("template-1".to_string()),
            action_name: Some("Create event".to_string()),
        };

        assert_eq!(
            mcp_app_detail_text(
                Some(&context),
                Some("app://legacy-calendar/event-1"),
                Some("plugin@test"),
            )
            .as_deref(),
            Some(
                "App: Calendar\nAction: Create event\nResource: app://calendar/event-1\nMCP resource: app://legacy-calendar/event-1\nTemplate: template-1\nLink: link-1\nPlugin: plugin@test"
            )
        );
        assert_eq!(
            mcp_app_detail_text(None, Some("app://resource-only"), None).as_deref(),
            Some("Resource: app://resource-only")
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
                summary { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted hover:text-ink hover:bg-panel transition-colors list-none [-webkit-details-marker]:hidden",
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
                summary { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted hover:text-ink hover:bg-panel transition-colors list-none [-webkit-details-marker]:hidden",
                    span { "{label}" }
                }
                pre { class: "mt-1.5 max-h-60 overflow-auto rounded bg-code px-2 py-1 font-mono text-[11px] leading-5 text-faint", "{text}" }
            }
        }
    }
}

#[cfg(test)]
#[path = "tool_test.rs"]
mod tool_class_test;
