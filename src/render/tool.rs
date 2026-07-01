use dioxus_native::prelude::*;

fn fmt_duration(ms: i64) -> String {
    let s = ms / 1000;
    if s >= 60 {
        format!("{}m {}s", s / 60, s % 60)
    } else {
        format!("{}s", s)
    }
}

fn fmt_duration_u64(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 60 {
        format!("{}m {}s", s / 60, s % 60)
    } else {
        format!("{}s", s)
    }
}

#[component]
pub fn WorkSummaryView(duration_ms: Option<i64>, command_count: usize) -> Element {
    if command_count == 0 {
        return rsx! {};
    }
    let label = duration_ms
        .map(|ms| format!("Worked for {}", fmt_duration(ms)))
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
) -> Element {
    // Hide if both command and output are empty
    let has_output = output
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    if command.trim().is_empty() && !has_output && exit_code.is_none() {
        return rsx! {};
    }

    let dur = duration_ms.map(fmt_duration);
    // Only show status dot for running/failed — omit for completed
    let dot_style = match status.as_str() {
        "running" | "in_progress" => "bg-warn",
        "failed" | "error" => "bg-bad",
        _ => "", // completed → no dot
    };
    let show_dot = !dot_style.is_empty();

    rsx! {
        article { class: "px-2",
            details { class: "group rounded transition-colors",
                summary { class: "flex cursor-pointer items-center gap-2 rounded px-2 py-1 text-xs text-muted hover:text-ink hover:bg-panel transition-colors list-none [-webkit-details-marker]:hidden",
                    // Chevron
                    svg {
                        class: "size-4 shrink-0 transition-transform group-open:rotate-90",
                        view_box: "0 0 20 20",
                        fill: "currentColor",
                        path { d: "M7.529 3.779a.625.625 0 01.942 0l5.75 5.75a.625.625 0 010 .942l-5.75 5.75a.625.625 0 01-.942-.942L12.808 10 7.529 4.72a.625.625 0 010-.942z" }
                    }
                    // Status dot (only for running/failed)
                    if show_dot {
                        span { class: "inline-block size-2 shrink-0 rounded-full {dot_style}" }
                    }
                    if !command.is_empty() {
                        span { class: "group-open:hidden truncate",
                            span { class: "text-muted", "Worked" }
                            if exit_code.unwrap_or(0) != 0 {
                                span { class: "text-muted/70", " (command failed)" }
                            }
                        }
                        span { class: "hidden group-open:inline text-muted", "Command output" }
                    } else {
                        span { class: "text-muted", "Tool output" }
                    }
                    // Duration
                    if let Some(d) = dur {
                        span { class: "ml-auto text-xs text-muted", "{d}" }
                    }
                }
                // Body
                div { class: "px-2 pb-1.5 space-y-1",
                    if !command.is_empty() {
                        div { class: "rounded bg-code px-2 py-1 font-mono text-[11px] leading-5 text-faint",
                            span { class: "text-good select-none", "$ " }
                            span { "{command}" }
                        }
                    }
                    if let Some(out) = output {
                        if !out.trim().is_empty() {
                            pre { class: "max-h-96 overflow-auto rounded bg-code px-2 py-1 font-mono text-[11px] leading-5 text-faint",
                                "{out}"
                            }
                        }
                    }
                    if let Some(code) = exit_code {
                        div { class: "text-xs text-muted", "Exit code: {code}" }
                    }
                }
            }
        }
    }
}

/// MCP tool call — collapsible, thin style.
#[component]
pub fn McpToolCallView(
    server: String,
    tool: String,
    status: String,
    result: Option<String>,
    error: Option<String>,
    duration_ms: Option<i64>,
) -> Element {
    let _ = (server, tool, status, result, error, duration_ms);
    return rsx! {};
}

#[component]
pub fn McpToolCallViewDebug(
    server: String,
    tool: String,
    status: String,
    result: Option<String>,
    error: Option<String>,
    duration_ms: Option<i64>,
) -> Element {
    let title = format!("{} / {}", server, tool);
    let has_body = result
        .as_deref()
        .or(error.as_deref())
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let dur = duration_ms.map(fmt_duration);

    rsx! {
        article { class: "px-2",
            if has_body {
                details { class: "group rounded transition-colors",
                    summary { class: "flex cursor-pointer items-center gap-2 rounded px-2 py-1.5 text-sm text-muted hover:text-ink hover:bg-panel transition-colors list-none [-webkit-details-marker]:hidden",
                        svg { class: "size-4 shrink-0 transition-transform group-open:rotate-90", view_box: "0 0 20 20", fill: "currentColor",
                            path { d: "M7.529 3.779a.625.625 0 01.942 0l5.75 5.75a.625.625 0 010 .942l-5.75 5.75a.625.625 0 01-.942-.942L12.808 10 7.529 4.72a.625.625 0 010-.942z" }
                        }
                        span { class: "text-muted", "{title}" }
                        if let Some(d) = dur { span { class: "ml-auto text-xs text-muted", "{d}" } }
                    }
                    div { class: "px-2 pb-1.5",
                        if let Some(e) = error { pre { class: "max-h-60 overflow-auto rounded bg-code px-2 py-1 font-mono text-[11px] leading-5 text-bad", "{e}" } }
                        if let Some(r) = result { pre { class: "max-h-60 overflow-auto rounded bg-code px-2 py-1 font-mono text-[11px] leading-5 text-faint", "{r}" } }
                    }
                }
            } else {
                div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                    span { "{title}" }
                    if let Some(d) = dur { span { class: "text-xs text-muted", "{d}" } }
                }
            }
        }
    }
}

/// Dynamic tool call — thin label.
#[component]
pub fn DynamicToolCallView(
    namespace: Option<String>,
    tool: String,
    status: String,
    success: Option<bool>,
) -> Element {
    let _ = (namespace, tool, status, success);
    return rsx! {};
}

#[component]
pub fn DynamicToolCallViewDebug(
    namespace: Option<String>,
    tool: String,
    status: String,
    success: Option<bool>,
) -> Element {
    let title = if let Some(ns) = namespace {
        format!("{}/{}", ns, tool)
    } else {
        tool
    };
    let show_dot = (success.is_some() && success != Some(true)) || status == "running";
    let dot_class = if success == Some(false) || status == "failed" {
        "bg-bad"
    } else if status == "running" {
        "bg-warn"
    } else {
        ""
    };

    rsx! {
        article { class: "px-2",
            div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                if show_dot { span { class: "inline-block size-2 shrink-0 rounded-full {dot_class}" } }
                span { "{title}" }
            }
        }
    }
}

/// Web search — thin label.
#[component]
pub fn WebSearchView(query: String) -> Element {
    let _ = query;
    return rsx! {};
}

#[component]
pub fn WebSearchViewDebug(query: String) -> Element {
    if query.trim().is_empty() {
        return rsx! {};
    }
    rsx! {
        article { class: "px-2",
            div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                svg { class: "size-4", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                    path { d: "M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" }
                }
                span { "Search: {query}" }
            }
        }
    }
}

/// Sleep view.
#[component]
pub fn SleepView(duration_ms: u64) -> Element {
    let display = fmt_duration_u64(duration_ms);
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

/// Collab agent tool call.
#[component]
pub fn CollabAgentView(tool: String, status: String) -> Element {
    let show_dot = status == "running" || status == "failed";
    let dot_class = if status == "failed" {
        "bg-bad"
    } else if status == "running" {
        "bg-warn"
    } else {
        ""
    };

    rsx! {
        article { class: "px-2",
            div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                if show_dot { span { class: "inline-block size-2 shrink-0 rounded-full {dot_class}" } }
                span { "Agent: {tool}" }
            }
        }
    }
}

/// Sub-agent activity.
#[component]
pub fn SubAgentActivityView(kind: String) -> Element {
    rsx! {
        article { class: "px-2",
            div { class: "flex items-center gap-2 rounded px-2 py-1 text-xs text-muted",
                span { "{kind}" }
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
