use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Raw session record from the JSON transcript file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionFile {
    pub title: Option<String>,
    pub thread_id: Option<String>,
    pub records: Vec<SessionRecord>,
}

/// A record in the session file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    #[serde(rename = "type")]
    pub record_type: String,
    pub timestamp: Option<String>,
    pub payload: serde_json::Value,
}

/// A parsed conversation turn: user message + agent response items.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Turn {
    pub user_message: Option<String>,
    #[serde(default)]
    pub user_inputs: Vec<UserInput>,
    pub items: Vec<ThreadItem>,
    pub turn_id: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    pub work_duration_ms: Option<i64>,
    #[serde(default)]
    pub active_started_at_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConversationSummary {
    pub id: String,
    pub title: String,
    pub preview: String,
    pub cwd: String,
    pub updated_at: i64,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConversationProject {
    pub cwd: String,
    pub label: String,
    pub threads: Vec<ConversationSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelSummary {
    pub id: String,
    pub model: String,
    pub display_name: String,
    pub is_default: bool,
    pub default_reasoning_effort: Option<String>,
    pub supported_reasoning_efforts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileChangeEntry {
    pub path: String,
    pub change_type: String,
    pub additions: usize,
    pub deletions: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum UserInput {
    Text {
        text: String,
        #[serde(default)]
        text_elements: Vec<serde_json::Value>,
    },
    Image {
        url: String,
        #[serde(default)]
        detail: Option<serde_json::Value>,
    },
    LocalImage {
        path: String,
        #[serde(default)]
        detail: Option<serde_json::Value>,
    },
    Skill {
        name: String,
        path: String,
    },
    Mention {
        name: String,
        path: String,
    },
    Other {
        kind: String,
        #[serde(default)]
        data: serde_json::Value,
    },
}

impl UserInput {
    pub fn visible_text(&self) -> Option<&str> {
        match self {
            UserInput::Text { text, .. } => Some(text),
            UserInput::Image { .. } | UserInput::LocalImage { .. } => None,
            UserInput::Skill { name, .. } | UserInput::Mention { name, .. } => Some(name),
            UserInput::Other { .. } => None,
        }
    }
}

pub fn user_input_text(content: &[UserInput]) -> String {
    content
        .iter()
        .filter_map(UserInput::visible_text)
        .filter(|text| !text.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HookPromptFragment {
    pub text: String,
    pub hook_run_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolCallAppContext {
    pub connector_id: String,
    pub link_id: Option<String>,
    pub resource_uri: Option<String>,
    pub app_name: Option<String>,
    pub template_id: Option<String>,
    pub action_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollabAgentState {
    pub status: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingAppRequest {
    pub request_id: i64,
    pub method: String,
    pub title: String,
    pub body: String,
    pub thread_id: Option<String>,
    pub turn_id: Option<String>,
    pub item_id: Option<String>,
    pub kind: PendingAppRequestKind,
    pub raw_params: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PendingAppRequestKind {
    CommandApproval {
        command: String,
        cwd: Option<String>,
        reason: Option<String>,
        decisions: Vec<String>,
    },
    FileChangeApproval {
        reason: Option<String>,
        grant_root: Option<String>,
        decisions: Vec<String>,
    },
    PermissionsApproval {
        reason: Option<String>,
    },
    McpElicitation {
        server_name: Option<String>,
        message: Option<String>,
    },
    RequestUserInput {
        questions: Vec<PendingRequestQuestion>,
        auto_resolution_ms: Option<u64>,
    },
    Raw {
        method: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingRequestQuestion {
    pub id: String,
    pub header: String,
    pub question: String,
    pub is_other: bool,
    pub is_secret: bool,
    pub options: Vec<PendingRequestOption>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingRequestOption {
    pub label: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingRequestAction {
    pub request_id: i64,
    pub method: String,
    pub response: PendingRequestResponse,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PendingRequestResponse {
    ApprovalDecision {
        decision: String,
    },
    UserInput {
        answers: Vec<PendingUserInputAnswer>,
    },
    Elicitation {
        action: String,
        content: Option<serde_json::Value>,
        meta: Option<serde_json::Value>,
    },
    Raw {
        result: serde_json::Value,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingUserInputAnswer {
    pub question_id: String,
    pub answers: Vec<String>,
}

#[cfg_attr(not(feature = "server"), allow(dead_code))]
pub fn pending_user_input_answer_map(
    answers: &[PendingUserInputAnswer],
) -> HashMap<String, serde_json::Value> {
    answers
        .iter()
        .map(|answer| {
            (
                answer.question_id.clone(),
                serde_json::json!({ "answers": answer.answers }),
            )
        })
        .collect()
}

/// Canonical thread item types matching Codex protocol v2.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code, clippy::large_enum_variant)]
pub enum ThreadItem {
    UserMessage {
        id: String,
        client_id: Option<String>,
        content: Vec<UserInput>,
    },
    HookPrompt {
        id: String,
        fragments: Vec<HookPromptFragment>,
    },
    AgentMessage {
        id: String,
        text: String,
        phase: Option<String>,
    },
    Reasoning {
        id: String,
        summary: Vec<String>,
        content: Vec<String>,
    },
    Plan {
        id: String,
        text: String,
    },
    CommandExecution {
        id: String,
        command: String,
        cwd: Option<String>,
        status: String,
        output: Option<String>,
        exit_code: Option<i32>,
        duration_ms: Option<i64>,
    },
    FileChange {
        id: String,
        status: String,
        entries: Vec<FileChangeEntry>,
    },
    McpToolCall {
        id: String,
        server: String,
        tool: String,
        status: String,
        arguments: serde_json::Value,
        app_context: Option<McpToolCallAppContext>,
        mcp_app_resource_uri: Option<String>,
        plugin_id: Option<String>,
        result: Option<serde_json::Value>,
        error: Option<serde_json::Value>,
        duration_ms: Option<i64>,
    },
    DynamicToolCall {
        id: String,
        namespace: Option<String>,
        tool: String,
        arguments: serde_json::Value,
        status: String,
        content_items: Option<Vec<serde_json::Value>>,
        success: Option<bool>,
        duration_ms: Option<i64>,
    },
    WebSearch {
        id: String,
        query: String,
        status: String,
        action: Option<serde_json::Value>,
    },
    Sleep {
        id: String,
        duration_ms: u64,
    },
    ImageView {
        id: String,
        path: String,
    },
    ImageGeneration {
        id: String,
        status: String,
        revised_prompt: Option<String>,
        result: String,
    },
    CollabAgentToolCall {
        id: String,
        tool: String,
        status: String,
        sender_thread_id: String,
        receiver_thread_ids: Vec<String>,
        prompt: Option<String>,
        model: Option<String>,
        reasoning_effort: Option<String>,
        agents_states: HashMap<String, CollabAgentState>,
    },
    SubAgentActivity {
        id: String,
        kind: String,
        agent_thread_id: String,
        agent_path: String,
    },
    ContextCompaction {
        id: String,
    },
    LifecycleNotice {
        id: String,
        text: String,
    },
    EnteredReviewMode {
        id: String,
        review: String,
    },
    ExitedReviewMode {
        id: String,
        review: String,
    },
    Raw {
        id: Option<String>,
        label: String,
        data: serde_json::Value,
    },
}

/// Item type for run status derivation (matches simple-codex-client pattern)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct Item {
    pub kind: ItemKind,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum ItemKind {
    ToolCall {
        name: String,
        input: serde_json::Value,
        state: String,
        output: Option<String>,
    },
    Thought {
        state: String,
        content: Option<String>,
    },
    UserMessage {
        text: String,
    },
    AssistantMessage {
        text: String,
    },
}
