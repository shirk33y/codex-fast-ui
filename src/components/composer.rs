use crate::types::{user_input_text, ModelSummary, ThreadItem, Turn};
use dioxus::html::{Key, Modifiers};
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
    disabled: bool,
    status: Option<String>,
    error: Option<String>,
    on_select_model: EventHandler<String>,
    on_select_effort: EventHandler<String>,
    on_submit_prompt: EventHandler<String>,
) -> Element {
    let mut prompt_text = use_signal(String::new);
    let current_text = prompt_text.read().clone();
    let can_submit = !current_text.trim().is_empty() && !sending && !disabled;
    let chart_style = context_chart_style(&context_usage);
    let context_title = context_title(&context_usage);
    let model_options = model_select_options(&models);
    let effort_options = effort_select_options(&models, &selected_model);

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
                        "data-testid": "composer-attach-button",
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
                        id: "composer-prompt",
                        class: "max-h-40 min-h-8 flex-1 resize-none bg-transparent py-1.5 text-sm leading-5 text-ink outline-none placeholder:text-muted",
                        "data-testid": "composer-prompt",
                        rows: "1",
                        value: "{current_text}",
                        placeholder: "Ask Codex",
                        disabled,
                        autofocus: true,
                        oninput: move |event| prompt_text.set(normalize_prompt_text(&event.value())),
                        onkeydown: move |event| {
                            if disabled {
                                event.prevent_default();
                                return;
                            }
                            if event.key() == Key::Enter
                                && !event.modifiers().contains(Modifiers::SHIFT)
                            {
                                event.prevent_default();
                                let prompt = { prompt_text.peek().trim().to_string() };
                                if prompt.is_empty() {
                                    return;
                                }
                                prompt_text.set(String::new());
                                on_submit_prompt.call(prompt);
                            }
                        },
                    }
                    button {
                        class: if can_submit {
                            "flex size-8 shrink-0 items-center justify-center rounded-md bg-ink text-page hover:bg-faint"
                        } else {
                            "flex size-8 shrink-0 items-center justify-center rounded-md bg-panel-soft text-muted"
                        },
                        disabled: !can_submit,
                        aria_label: "Send prompt",
                        "data-testid": "composer-send-button",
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
                div { class: "flex items-center justify-end gap-2 border-t border-line-soft px-2 py-1.5",
                    div { class: "ml-auto flex min-w-0 items-center justify-end gap-2",
                        ComposerPopupSelect {
                            label: "Model",
                            selected_value: selected_model.clone(),
                            selected_label: selected_model_placeholder(&models, &selected_model),
                            options: model_options,
                            searchable: true,
                            width_class: "w-52",
                            on_select: on_select_model,
                        }
                        ComposerPopupSelect {
                            label: "Effort",
                            selected_value: selected_effort.clone(),
                            selected_label: selected_effort_label(&selected_effort),
                            options: effort_options,
                            searchable: false,
                            width_class: "w-28",
                            on_select: on_select_effort,
                        }
                        div {
                            class: "relative size-4 shrink-0 rounded-full",
                            style: "{chart_style}",
                            title: "{context_title}",
                            aria_label: "{context_title}",
                            "data-testid": "context-usage-chart",
                            div { class: "absolute left-1/2 top-1/2 size-2 -translate-x-1/2 -translate-y-1/2 rounded-full bg-input-surface" }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectChoice {
    pub value: String,
    pub label: String,
}

#[component]
fn ComposerPopupSelect(
    label: &'static str,
    selected_value: String,
    selected_label: String,
    options: Vec<SelectChoice>,
    searchable: bool,
    width_class: &'static str,
    on_select: EventHandler<String>,
) -> Element {
    let mut open = use_signal(|| false);
    let mut query = use_signal(String::new);
    let is_open = open();
    let query_value = query.read().clone();
    let visible_options = filter_select_options(&options, &query_value, 12);
    let button_label = if selected_label.trim().is_empty() {
        label.to_string()
    } else {
        selected_label
    };
    let search_id = format!("composer-{}-search", label.to_ascii_lowercase());

    rsx! {
        div { class: "relative {width_class}", "data-testid": "composer-select",
            if is_open {
                button {
                    class: "fixed inset-0 z-40 cursor-default bg-transparent",
                    type: "button",
                    tabindex: "-1",
                    aria_label: "Close {label} menu",
                    onclick: move |_| {
                        query.set(String::new());
                        open.set(false);
                    },
                }
            }
            if is_open && searchable {
                div { class: "relative z-50 flex h-7 items-center gap-1 rounded-md bg-panel-soft px-1.5 text-xs text-ink",
                    input {
                        id: "{search_id}",
                        class: "min-w-0 flex-1 bg-transparent text-xs text-ink outline-none placeholder:text-muted",
                        value: "{query_value}",
                        placeholder: "{button_label}",
                        autofocus: true,
                        aria_label: "Search {label}",
                        "data-testid": "composer-select-search",
                        oninput: move |event| query.set(event.value()),
                        onkeydown: move |event| {
                            if event.key() == Key::Escape {
                                query.set(String::new());
                                open.set(false);
                            }
                        },
                    }
                    SelectChevron { open: true }
                }
            } else {
                button {
                    class: "relative z-30 inline-flex h-7 w-full items-center justify-between gap-2 rounded-md bg-transparent px-1.5 text-left text-xs text-muted outline-none hover:bg-panel-soft hover:text-ink",
                    type: "button",
                    aria_label: "{label}",
                    "data-testid": "composer-select-trigger",
                    onclick: move |_| {
                        query.set(String::new());
                        open.set(true);
                    },
                    span { class: "min-w-0 flex-1 truncate", "{button_label}" }
                    SelectChevron { open: false }
                }
            }
            if is_open {
                div {
                    class: "absolute bottom-8 right-0 z-50 w-72 rounded-md border border-line bg-panel p-1 shadow-lg",
                    "data-testid": "composer-popup-select",
                    div { class: "max-h-72 overflow-y-auto py-0.5",
                        for choice in visible_options {
                            button {
                                class: if choice.value == selected_value {
                                    "flex w-full items-center rounded px-2 py-1.5 text-left text-xs text-ink bg-panel-soft"
                                } else {
                                    "flex w-full items-center rounded px-2 py-1.5 text-left text-xs text-muted hover:bg-panel-soft hover:text-ink"
                                },
                                type: "button",
                                onclick: move |_| {
                                    on_select.call(choice.value.clone());
                                    query.set(String::new());
                                    open.set(false);
                                },
                                span { class: "min-w-0 truncate", "{choice.label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SelectChevron(open: bool) -> Element {
    rsx! {
        svg {
            class: if open { "size-3 shrink-0 rotate-180" } else { "size-3 shrink-0" },
            view_box: "0 0 20 20",
            fill: "currentColor",
            path { d: "M5.22 7.22a.75.75 0 0 1 1.06 0L10 10.94l3.72-3.72a.75.75 0 1 1 1.06 1.06l-4.25 4.25a.75.75 0 0 1-1.06 0L5.22 8.28a.75.75 0 0 1 0-1.06Z" }
        }
    }
}

fn normalize_prompt_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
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

pub fn context_chart_style(usage: &ContextUsage) -> String {
    let percent = context_percent(usage);
    let degrees = if percent == 0 {
        28.0
    } else {
        f32::from(percent) * 3.6
    };
    format!(
        "background: conic-gradient(var(--color-context-used) {degrees}deg, var(--color-context-track) 0deg);"
    )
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
        ThreadItem::UserMessage { content, .. } => user_input_text(content).len(),
        ThreadItem::HookPrompt { fragments, .. } => {
            fragments.iter().map(|item| item.text.len()).sum()
        }
        ThreadItem::AgentMessage { text, .. } => text.len(),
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
                + result
                    .as_ref()
                    .map(|value| value.to_string().len())
                    .unwrap_or(0)
                + error
                    .as_ref()
                    .map(|value| value.to_string().len())
                    .unwrap_or(0)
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

pub fn model_select_options(models: &[ModelSummary]) -> Vec<SelectChoice> {
    models
        .iter()
        .map(|model| SelectChoice {
            value: model_request_value(model).to_string(),
            label: if model.display_name.trim().is_empty() {
                model_request_value(model).to_string()
            } else {
                model.display_name.clone()
            },
        })
        .filter(|choice| !choice.value.trim().is_empty())
        .collect()
}

pub fn effort_select_options(models: &[ModelSummary], selected_model: &str) -> Vec<SelectChoice> {
    effort_options(models, selected_model)
        .into_iter()
        .map(|effort| SelectChoice {
            label: effort_label(&effort),
            value: effort,
        })
        .collect()
}

pub fn filter_select_options(
    options: &[SelectChoice],
    query: &str,
    limit: usize,
) -> Vec<SelectChoice> {
    let query = query.trim().to_ascii_lowercase();
    options
        .iter()
        .filter(|choice| {
            query.is_empty()
                || choice.value.to_ascii_lowercase().contains(&query)
                || choice.label.to_ascii_lowercase().contains(&query)
        })
        .take(limit)
        .cloned()
        .collect()
}

pub fn selected_effort_label(selected_effort: &str) -> String {
    if selected_effort.trim().is_empty() {
        "Effort".to_string()
    } else {
        effort_label(selected_effort)
    }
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

pub fn selected_model_placeholder(models: &[ModelSummary], selected_model: &str) -> String {
    let selected_model = selected_model.trim();
    if selected_model.is_empty() {
        return "Select model".to_string();
    }
    models
        .iter()
        .find(|model| model_request_value(model) == selected_model)
        .map(|model| model.display_name.clone())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| selected_model.to_string())
}

#[cfg(test)]
#[path = "composer_test.rs"]
mod composer_test;
