use dioxus::prelude::*;

fn fmt_duration(ms: i64) -> String {
    let secs = ms / 1000;
    if secs >= 60 {
        format!("{}m {}s", secs / 60, secs % 60)
    } else {
        format!("{}s", secs)
    }
}

fn fmt_duration_u64(ms: u64) -> String {
    let secs = ms / 1000;
    if secs >= 60 {
        format!("{}m {}s", secs / 60, secs % 60)
    } else {
        format!("{}s", secs)
    }
}

/// Shared tool call header with status indicator and collapse toggle.
#[component]
pub fn ToolHeader(title: String, status: String, duration_ms: Option<i64>) -> Element {
    let dot_class = match status.as_str() {
        "running" | "in_progress" => "bg-[#facc15]",
        "completed" | "success" => "bg-[#6ee7b7]",
        "failed" | "error" => "bg-[#fca5a5]",
        "declined" => "bg-[#8b8b8b]",
        _ => "bg-[#8b8b8b]",
    };
    let duration_text = duration_ms.map(fmt_duration);

    rsx! {
        div { class: "flex items-center gap-2 text-sm",
            span { class: "inline-block size-2 rounded-full {dot_class}" }
            span { class: "font-medium text-[#ececec]", "{title}" }
            if let Some(d) = duration_text {
                span { class: "text-xs text-[#8b8b8b]", "{d}" }
            }
        }
    }
}

/// Command execution renderer (function_call + output).
#[component]
pub fn CommandExecView(
    command: String,
    status: String,
    output: Option<String>,
    exit_code: Option<i32>,
    duration_ms: Option<i64>,
) -> Element {
    let is_output = command.is_empty() && output.is_some();
    let title = if is_output {
        "Tool output".to_string()
    } else {
        let truncated: String = command.chars().take(60).collect();
        format!("exec {}", truncated)
    };

    rsx! {
        article { class: "py-2 px-4",
            details { class: "group open:bg-[#262626] rounded-lg transition-colors",
                summary { class: "flex cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b] hover:text-[#ececec] hover:bg-[#262626] transition-colors",
                    ToolHeader { title: title.clone(), status: status.clone(), duration_ms }
                }
                div { class: "px-3 pb-3",
                    if is_output {
                        if let Some(out) = output {
                            pre { class: "mt-2 max-h-80 overflow-auto rounded bg-[#171717] p-3 font-mono text-xs leading-5 text-[#b4b4b4]",
                                "{out}"
                            }
                        }
                    } else {
                        div { class: "mt-2 rounded bg-[#171717] p-3 font-mono text-xs text-[#b4b4b4]",
                            span { class: "text-[#8b8b8b]", "$ " }
                            "{command}"
                        }
                        if let Some(out) = output {
                            pre { class: "mt-1 max-h-80 overflow-auto rounded bg-[#171717] p-3 font-mono text-xs leading-5 text-[#b4b4b4]",
                                "{out}"
                            }
                        }
                        if let Some(code) = exit_code {
                            div { class: "mt-1 text-xs text-[#8b8b8b]",
                                "Exit code: {code}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// MCP tool call renderer.
#[component]
pub fn McpToolCallView(
    server: String,
    tool: String,
    status: String,
    result: Option<String>,
    error: Option<String>,
    duration_ms: Option<i64>,
) -> Element {
    let title = format!("{} / {}", server, tool);

    rsx! {
        article { class: "py-2 px-4",
            details { class: "group open:bg-[#262626] rounded-lg transition-colors",
                summary { class: "flex cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b] hover:text-[#ececec] hover:bg-[#262626] transition-colors",
                    ToolHeader { title, status: status.clone(), duration_ms }
                }
                div { class: "px-3 pb-3",
                    if let Some(err) = error {
                        pre { class: "mt-2 max-h-60 overflow-auto rounded bg-[#171717] p-3 font-mono text-xs leading-5 text-[#fca5a5]",
                            "{err}"
                        }
                    }
                    if let Some(res) = result {
                        pre { class: "mt-2 max-h-60 overflow-auto rounded bg-[#171717] p-3 font-mono text-xs leading-5 text-[#b4b4b4]",
                            "{res}"
                        }
                    }
                }
            }
        }
    }
}

/// Dynamic tool call renderer.
#[component]
pub fn DynamicToolCallView(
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

    let dot_class = if success == Some(true) || status == "completed" {
        "bg-[#6ee7b7]"
    } else if success == Some(false) {
        "bg-[#fca5a5]"
    } else {
        "bg-[#facc15]"
    };

    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded-lg px-3 py-2 text-sm",
                span { class: "inline-block size-2 rounded-full {dot_class}" }
                span { class: "text-[#b4b4b4]", "{title}" }
            }
        }
    }
}

/// Web search renderer.
#[component]
pub fn WebSearchView(query: String) -> Element {
    if query.trim().is_empty() {
        return rsx! {};
    }

    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b]",
                svg {
                    class: "size-4",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    path { d: "M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" }
                }
                span { class: "text-[#b4b4b4]", "Search: {query}" }
            }
        }
    }
}

/// Sleep/duration renderer.
#[component]
pub fn SleepView(duration_ms: u64) -> Element {
    let display = fmt_duration_u64(duration_ms);

    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b]",
                svg {
                    class: "size-4",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    circle { cx: "12", cy: "12", r: "10" }
                    polyline { points: "12 6 12 12 16 14" }
                }
                span { "Worked for {display}" }
            }
        }
    }
}

/// Inline image viewer.
#[component]
pub fn ImageView(path: String) -> Element {
    rsx! {
        article { class: "py-2 px-4",
            div { class: "rounded-lg bg-[#262626] p-3",
                div { class: "text-sm text-[#8b8b8b]", "Image: {path}" }
            }
        }
    }
}

/// Image generation result.
#[component]
pub fn ImageGenerationView(
    status: String,
    revised_prompt: Option<String>,
    result: String,
) -> Element {
    rsx! {
        article { class: "py-2 px-4",
            details { class: "group open:bg-[#262626] rounded-lg transition-colors",
                summary { class: "flex cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b] hover:text-[#ececec] hover:bg-[#262626] transition-colors",
                    ToolHeader { title: "Image generation".to_string(), status, duration_ms: None }
                }
                div { class: "px-3 pb-3 space-y-2",
                    if let Some(prompt) = revised_prompt {
                        div { class: "text-sm text-[#b4b4b4]", "\"{prompt}\"" }
                    }
                    pre { class: "max-h-60 overflow-auto rounded bg-[#171717] p-3 font-mono text-xs leading-5 text-[#b4b4b4]",
                        "{result}"
                    }
                }
            }
        }
    }
}

/// Collab agent tool call.
#[component]
pub fn CollabAgentView(tool: String, status: String) -> Element {
    let dot_class = if status == "completed" || status == "success" {
        "bg-[#6ee7b7]"
    } else if status == "failed" || status == "error" {
        "bg-[#fca5a5]"
    } else {
        "bg-[#facc15]"
    };

    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded-lg px-3 py-2 text-sm",
                span { class: "inline-block size-2 rounded-full {dot_class}" }
                span { class: "font-medium text-[#b4b4b4]", "Agent: {tool}" }
            }
        }
    }
}

/// Sub-agent activity.
#[component]
pub fn SubAgentActivityView(kind: String) -> Element {
    rsx! {
        article { class: "py-2 px-4",
            div { class: "flex items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b]",
                span { "Activity: {kind}" }
            }
        }
    }
}

/// Raw fallback for unknown item types.
#[component]
pub fn RawFallbackView(label: String, data: serde_json::Value) -> Element {
    let text = serde_json::to_string_pretty(&data).unwrap_or_default();

    rsx! {
        article { class: "py-2 px-4",
            details { class: "group open:bg-[#262626] rounded-lg transition-colors",
                summary { class: "flex cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-sm text-[#8b8b8b] hover:text-[#ececec] hover:bg-[#262626] transition-colors",
                    span { "{label}" }
                }
                pre { class: "mt-2 max-h-60 overflow-auto rounded bg-[#171717] p-3 font-mono text-xs leading-5 text-[#b4b4b4]",
                    "{text}"
                }
            }
        }
    }
}
