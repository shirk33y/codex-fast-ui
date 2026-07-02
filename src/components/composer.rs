use crate::types::{ModelSummary, ThreadItem, Turn};
use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextUsage {
    pub used_tokens: u64,
    pub max_tokens: Option<u64>,
}

#[component]
pub fn Composer(
    models: Vec<ModelSummary>,
    selected_model: String,
    selected_effort: String,
    context_usage: ContextUsage,
    sending: bool,
    status: Option<String>,
    error: Option<String>,
    on_select_model: EventHandler<String>,
    on_select_effort: EventHandler<String>,
    on_submit_prompt: EventHandler<String>,
) -> Element {
    let mut prompt_text = use_signal(String::new);
    let current_text = prompt_text.read().clone();
    let can_submit = !current_text.trim().is_empty() && !sending;
    let percent = context_percent(&context_usage);
    let degrees = f32::from(percent) * 3.6;
    let chart_style = format!(
        "background: conic-gradient(var(--color-good) {degrees}deg, var(--color-line-soft) 0deg);"
    );
    let context_title = context_title(&context_usage);
    let effort_options = effort_options(&models, &selected_model);
    let selected_effort_label = if selected_effort.trim().is_empty() {
        "Auto".to_string()
    } else {
        effort_label(&selected_effort)
    };
    let model_count = models.len();

    rsx! {
        div {
            class: "space-y-1.5",
            "data-testid": "composer",
            "data-cfu-sending": if sending { "true" } else { "false" },
            if status.is_some() || error.is_some() {
                div { class: "flex items-center justify-between gap-3 px-1 text-xs",
                    if let Some(status) = status {
                        div { class: "min-w-0 truncate text-muted", "{status}" }
                    }
                    if let Some(error) = error {
                        div { class: "min-w-0 truncate text-bad", "{error}" }
                    }
                }
            }
            div { class: "rounded-lg border border-line bg-input-surface shadow-[0_8px_24px_rgba(0,0,0,0.22)]",
                div { class: "flex items-end gap-2 px-2 py-2",
                    button {
                        class: "flex size-8 shrink-0 items-center justify-center rounded-md text-muted hover:bg-panel-soft hover:text-ink",
                        aria_label: "Attach context",
                        svg {
                            class: "size-4",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            line { x1: "12", y1: "5", x2: "12", y2: "19" }
                            line { x1: "5", y1: "12", x2: "19", y2: "12" }
                        }
                    }
                    textarea {
                        class: "max-h-40 min-h-8 flex-1 resize-none bg-transparent py-1.5 text-sm leading-5 text-ink outline-none placeholder:text-muted",
                        rows: "1",
                        value: "{current_text}",
                        placeholder: "Ask Codex",
                        oninput: move |event| prompt_text.set(event.value()),
                    }
                    button {
                        class: if can_submit {
                            "flex size-8 shrink-0 items-center justify-center rounded-md bg-ink text-page hover:bg-faint"
                        } else {
                            "flex size-8 shrink-0 items-center justify-center rounded-md bg-panel-soft text-muted"
                        },
                        disabled: !can_submit,
                        aria_label: "Send prompt",
                        onclick: move |_| {
                            let prompt = { prompt_text.peek().trim().to_string() };
                            if prompt.is_empty() {
                                return;
                            }
                            prompt_text.set(String::new());
                            on_submit_prompt.call(prompt);
                        },
                        if sending {
                            span { class: "size-3 rounded-full border border-page/30 border-t-page animate-spin" }
                        } else {
                            svg {
                                class: "size-4",
                                view_box: "0 0 24 24",
                                fill: "currentColor",
                                path { d: "M2.01 21 23 12 2.01 3 2 10l15 2-15 2z" }
                            }
                        }
                    }
                }
                div { class: "flex items-center justify-between gap-2 border-t border-line-soft px-2 py-1.5",
                    div { class: "flex min-w-0 items-center gap-2",
                        div {
                            class: "relative size-4 shrink-0 rounded-full",
                            style: "{chart_style}",
                            title: "{context_title}",
                            aria_label: "{context_title}",
                            div { class: "absolute left-1/2 top-1/2 size-2 -translate-x-1/2 -translate-y-1/2 rounded-full bg-input-surface" }
                        }
                        select {
                            class: "max-w-40 bg-transparent text-xs text-ink outline-none hover:text-faint",
                            value: "{selected_model}",
                            disabled: model_count == 0,
                            onchange: move |event| on_select_model.call(event.value()),
                            for model in models {
                                option {
                                    value: "{model_request_value(&model)}",
                                    "{model.display_name}"
                                }
                            }
                        }
                        select {
                            class: "max-w-32 bg-transparent text-xs text-muted outline-none hover:text-ink",
                            value: "{selected_effort}",
                            title: "{selected_effort_label}",
                            onchange: move |event| on_select_effort.call(event.value()),
                            option { value: "", "Auto" }
                            for effort in effort_options {
                                option { value: "{effort}", "{effort_label(&effort)}" }
                            }
                        }
                    }
                    div { class: "shrink-0 text-[11px] tabular-nums text-muted", "{percent}%" }
                }
            }
        }
    }
}

pub fn estimate_context_usage(turns: &[Turn], max_tokens: Option<u64>) -> ContextUsage {
    let chars = turns
        .iter()
        .map(turn_visible_chars)
        .sum::<usize>()
        .try_into()
        .unwrap_or(u64::MAX);
    ContextUsage {
        used_tokens: chars.saturating_add(3) / 4,
        max_tokens,
    }
}

pub fn context_percent(usage: &ContextUsage) -> u8 {
    let Some(max_tokens) = usage.max_tokens.filter(|max| *max > 0) else {
        return 0;
    };
    usage
        .used_tokens
        .saturating_mul(100)
        .checked_div(max_tokens)
        .unwrap_or(0)
        .min(100) as u8
}

fn context_title(usage: &ContextUsage) -> String {
    match usage.max_tokens {
        Some(max) if max > 0 => format!("{} / {} tokens", usage.used_tokens, max),
        _ => format!("{} tokens", usage.used_tokens),
    }
}

fn turn_visible_chars(turn: &Turn) -> usize {
    let user_chars = turn.user_message.as_deref().map(str::len).unwrap_or(0);
    user_chars + turn.items.iter().map(item_visible_chars).sum::<usize>()
}

fn item_visible_chars(item: &ThreadItem) -> usize {
    match item {
        ThreadItem::UserMessage { text, .. } | ThreadItem::AgentMessage { text, .. } => text.len(),
        ThreadItem::Reasoning {
            summary, content, ..
        } => summary.iter().chain(content.iter()).map(String::len).sum(),
        ThreadItem::Plan { text, .. } => text.len(),
        ThreadItem::CommandExecution {
            command, output, ..
        } => command.len() + output.as_deref().map(str::len).unwrap_or(0),
        ThreadItem::McpToolCall {
            result,
            error,
            server,
            tool,
            ..
        } => {
            server.len()
                + tool.len()
                + result.as_deref().map(str::len).unwrap_or(0)
                + error.as_deref().map(str::len).unwrap_or(0)
        }
        ThreadItem::DynamicToolCall {
            namespace, tool, ..
        } => namespace.as_deref().map(str::len).unwrap_or(0) + tool.len(),
        ThreadItem::WebSearch { query, .. } => query.len(),
        ThreadItem::FileChange { entries, .. } => {
            entries.iter().map(|entry| entry.path.len()).sum()
        }
        ThreadItem::Raw { label, data, .. } => label.len() + data.to_string().len(),
        _ => 0,
    }
}

fn effort_options(models: &[ModelSummary], selected_model: &str) -> Vec<String> {
    let mut options = models
        .iter()
        .find(|model| model_request_value(model) == selected_model)
        .map(|model| model.supported_reasoning_efforts.clone())
        .unwrap_or_default();
    if options.is_empty() {
        options = vec!["low".to_string(), "medium".to_string(), "high".to_string()];
    }
    options.sort();
    options.dedup();
    options
}

pub fn effort_label(effort: &str) -> String {
    effort
        .split(['_', '-'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn model_request_value(model: &ModelSummary) -> &str {
    if model.model.trim().is_empty() {
        &model.id
    } else {
        &model.model
    }
}

#[cfg(test)]
#[path = "composer_test.rs"]
mod composer_test;
