use crate::types::*;
use dioxus::prelude::*;

mod agent;
mod lifecycle;
mod message;
mod reasoning;
mod tool;

pub use agent::*;
pub use lifecycle::*;
pub use message::*;
pub use reasoning::*;
pub use tool::*;

/// Main dispatcher: renders any ThreadItem as the appropriate component.
#[allow(dead_code)]
pub fn render_item(item: &ThreadItem) -> Element {
    render_item_with_timing(item, None)
}

/// Renders a ThreadItem with optional active-turn elapsed time for live status rows.
pub fn render_item_with_timing(item: &ThreadItem, active_elapsed_ms: Option<i64>) -> Element {
    match item {
        ThreadItem::UserMessage { content, .. } => {
            let text = user_input_text(content);
            rsx! { UserMessageView { text: text.clone(), content: content.clone() } }
        }
        ThreadItem::SteeringUserMessage { content, .. } => {
            let text = user_input_text(content);
            rsx! { UserMessageView { text: text.clone(), content: content.clone() } }
        }
        ThreadItem::Steered { .. } => {
            rsx! { SteeredConversationView {} }
        }
        ThreadItem::HookPrompt { fragments, .. } => {
            rsx! { HookPromptView { fragments: fragments.clone() } }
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
                active_elapsed_ms,
            } }
        }
        ThreadItem::FileChange {
            status, entries, ..
        } => {
            rsx! { FileChangeView {
                status: status.clone(),
                entries: entries.clone(),
                is_turn_active: active_elapsed_ms.is_some(),
            } }
        }
        ThreadItem::McpToolCall {
            server,
            tool,
            status,
            arguments,
            app_context,
            mcp_app_resource_uri,
            plugin_id,
            result,
            error,
            duration_ms,
            ..
        } => {
            rsx! { McpToolCallView {
                server: server.clone(),
                tool: tool.clone(),
                arguments: arguments.clone(),
                status: status.clone(),
                app_context: app_context.clone(),
                mcp_app_resource_uri: mcp_app_resource_uri.clone(),
                plugin_id: plugin_id.clone(),
                result: result.as_ref().map(mcp_result_display_text),
                error: error.as_ref().map(mcp_error_display_text),
                duration_ms: *duration_ms,
                active_elapsed_ms,
            } }
        }
        ThreadItem::DynamicToolCall {
            namespace,
            tool,
            status,
            success,
            duration_ms,
            ..
        } => {
            rsx! { DynamicToolCallView {
                namespace: namespace.clone(),
                tool: tool.clone(),
                status: status.clone(),
                success: *success,
                duration_ms: *duration_ms,
                active_elapsed_ms,
            } }
        }
        ThreadItem::WebSearch {
            query,
            status,
            action,
            ..
        } => {
            rsx! { WebSearchView {
                query: query.clone(),
                status: status.clone(),
                action: action.clone(),
            } }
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
        ThreadItem::CollabAgentToolCall {
            tool,
            status,
            receiver_thread_ids,
            prompt,
            model,
            reasoning_effort,
            agents_states,
            ..
        } => {
            rsx! { CollabAgentView {
                tool: tool.clone(),
                status: status.clone(),
                receiver_thread_ids: receiver_thread_ids.clone(),
                prompt: prompt.clone(),
                model: model.clone(),
                reasoning_effort: reasoning_effort.clone(),
                agents_states: agents_states.clone(),
            } }
        }
        ThreadItem::SubAgentActivity {
            kind, agent_path, ..
        } => {
            rsx! { SubAgentActivityView { kind: kind.clone(), agent_path: agent_path.clone() } }
        }
        ThreadItem::ContextCompaction { .. } => {
            rsx! { ContextCompactionView { } }
        }
        ThreadItem::LifecycleNotice { text, .. } => {
            rsx! { LifecycleNoticeView { text: text.clone() } }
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
