use dioxus::prelude::*;
use crate::types::Turn;

fn item_type_label(item: &crate::types::ThreadItem) -> &'static str {
    match item {
        crate::types::ThreadItem::UserMessage { .. } => "user_message",
        crate::types::ThreadItem::AgentMessage { .. } => "agent_message",
        crate::types::ThreadItem::Reasoning { .. } => "reasoning",
        crate::types::ThreadItem::Plan { .. } => "plan",
        crate::types::ThreadItem::CommandExecution { .. } => "exec",
        crate::types::ThreadItem::FileChange { .. } => "file_change",
        crate::types::ThreadItem::McpToolCall { .. } => "mcp_tool",
        crate::types::ThreadItem::DynamicToolCall { .. } => "dynamic_tool",
        crate::types::ThreadItem::WebSearch { .. } => "web_search",
        crate::types::ThreadItem::Sleep { .. } => "sleep",
        crate::types::ThreadItem::ImageView { .. } => "image",
        crate::types::ThreadItem::ImageGeneration { .. } => "image_gen",
        crate::types::ThreadItem::CollabAgentToolCall { .. } => "collab_agent",
        crate::types::ThreadItem::SubAgentActivity { .. } => "sub_agent",
        crate::types::ThreadItem::ContextCompaction { .. } => "compaction",
        crate::types::ThreadItem::EnteredReviewMode { .. } => "review",
        crate::types::ThreadItem::ExitedReviewMode { .. } => "review",
        crate::types::ThreadItem::Raw { .. } => "raw",
    }
}

/// Sidebar showing conversation list and metadata.
#[component]
pub fn Sidebar(turns: Vec<Turn>, title: Option<String>) -> Element {
    let thread_title = title.unwrap_or_else(|| "Codex Session".to_string());
    let turn_count = turns.len();

    // Extract unique item types for the stats
    let mut type_counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for turn in &turns {
        for item in &turn.items {
            let label = item_type_label(item);
            *type_counts.entry(label.to_string()).or_insert(0) += 1;
        }
    }

    rsx! {
        aside { class: "hidden lg:flex lg:flex-col w-[260px] border-r border-[#2f2f2f] bg-[#171717] h-screen sticky top-0 overflow-y-auto",
            div { class: "px-5 py-6",
                div { class: "text-sm font-semibold text-[#ececec]", "Codex Fast UI" }
                div { class: "mt-1 text-xs text-[#8b8b8b]", "session viewer" }
            }

            div { class: "px-5 pb-4 space-y-1",
                div { class: "text-xs font-medium text-[#b4b4b4] truncate", "{thread_title}" }
                div { class: "text-xs text-[#8b8b8b]", "{turn_count} turns" }
            }

            nav { class: "px-5 space-y-1",
                div { class: "mb-2 font-mono text-[11px] uppercase tracking-wider text-[#8b8b8b]", "Items" }
                for (key, count) in type_counts.iter() {
                    div { class: "flex justify-between gap-3 text-xs text-[#8b8b8b] hover:text-[#ececec] transition-colors px-2 py-1 rounded",
                        span { "{key}" }
                        span { class: "font-mono text-[10px] text-[#5f5f5f]", "{count}" }
                    }
                }
            }
        }
    }
}
