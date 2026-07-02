use serde::{Deserialize, Serialize};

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
    pub items: Vec<ThreadItem>,
    pub turn_id: Option<String>,
    pub work_duration_ms: Option<i64>,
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

/// Canonical thread item types matching Codex protocol v2.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(dead_code)]
pub enum ThreadItem {
    UserMessage {
        id: String,
        text: String,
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
        result: Option<String>,
        error: Option<String>,
        duration_ms: Option<i64>,
    },
    DynamicToolCall {
        id: String,
        namespace: Option<String>,
        tool: String,
        status: String,
        success: Option<bool>,
        duration_ms: Option<i64>,
    },
    WebSearch {
        id: String,
        query: String,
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
    },
    SubAgentActivity {
        id: String,
        kind: String,
    },
    ContextCompaction {
        id: String,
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
pub struct Item {
    pub kind: ItemKind,
    pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
