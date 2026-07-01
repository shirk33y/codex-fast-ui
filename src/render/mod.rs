use crate::types::*;
use dioxus_native::prelude::*;

mod lifecycle;
mod message;
mod reasoning;
mod tool;

pub use lifecycle::*;
pub use message::*;
pub use reasoning::*;
pub use tool::*;

/// Main dispatcher: renders any ThreadItem as the appropriate component.
pub fn render_item(item: &ThreadItem) -> Element {
    match item {
        ThreadItem::UserMessage { text, .. } => {
            rsx! { UserMessageView { text: text.clone() } }
        }
        ThreadItem::AgentMessage { text, phase, .. } => {
            rsx! { AgentMessageView { text: text.clone(), _phase: phase.clone() } }
        }
        ThreadItem::Reasoning {
            summary, content, ..
        } => {
            rsx! { ReasoningView { summary: summary.clone(), content: content.clone() } }
        }
        ThreadItem::Plan { text, .. } => {
            rsx! { PlanView { text: text.clone() } }
        }
        ThreadItem::CommandExecution {
            command,
            status,
            output,
            exit_code,
            duration_ms,
            ..
        } => {
            rsx! { CommandExecView {
                command: command.clone(),
                status: status.clone(),
                output: output.clone(),
                exit_code: *exit_code,
                duration_ms: *duration_ms,
            } }
        }
        ThreadItem::FileChange {
            status, entries, ..
        } => {
            rsx! { FileChangeView { status: status.clone(), entries: entries.clone() } }
        }
        ThreadItem::McpToolCall {
            server,
            tool,
            status,
            result,
            error,
            duration_ms,
            ..
        } => {
            rsx! { McpToolCallView {
                server: server.clone(),
                tool: tool.clone(),
                status: status.clone(),
                result: result.clone(),
                error: error.clone(),
                duration_ms: *duration_ms,
            } }
        }
        ThreadItem::DynamicToolCall {
            namespace,
            tool,
            status,
            success,
            ..
        } => {
            rsx! { DynamicToolCallView {
                namespace: namespace.clone(),
                tool: tool.clone(),
                status: status.clone(),
                success: *success,
            } }
        }
        ThreadItem::WebSearch { query, .. } => {
            rsx! { WebSearchView { query: query.clone() } }
        }
        ThreadItem::Sleep { duration_ms, .. } => {
            rsx! { SleepView { duration_ms: *duration_ms } }
        }
        ThreadItem::ImageView { path, .. } => {
            rsx! { ImageView { path: path.clone() } }
        }
        ThreadItem::ImageGeneration {
            status,
            revised_prompt,
            result,
            ..
        } => {
            rsx! { ImageGenerationView {
                status: status.clone(),
                revised_prompt: revised_prompt.clone(),
                result: result.clone(),
            } }
        }
        ThreadItem::CollabAgentToolCall { tool, status, .. } => {
            rsx! { CollabAgentView { tool: tool.clone(), status: status.clone() } }
        }
        ThreadItem::SubAgentActivity { kind, .. } => {
            rsx! { SubAgentActivityView { kind: kind.clone() } }
        }
        ThreadItem::ContextCompaction { .. } => {
            rsx! { ContextCompactionView { } }
        }
        ThreadItem::EnteredReviewMode { review, .. }
        | ThreadItem::ExitedReviewMode { review, .. } => {
            rsx! { ReviewModeView { review: review.clone() } }
        }
        ThreadItem::Raw { label, data, .. } => {
            rsx! { RawFallbackView { label: label.clone(), data: data.clone() } }
        }
    }
}
