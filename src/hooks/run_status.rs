use crate::types::ThreadItem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum RunStatusKind {
    Running,
    Ran,
    Thinking,
    Thought,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub struct RunStatus {
    pub kind: RunStatusKind,
    pub label: String,
    pub duration_ms: Option<u64>,
}

/// Port of simple-codex-client's deriveRunStatus
/// Extracts tool command and derives dynamic status from ThreadItem enum
#[allow(dead_code)]
pub fn derive_run_status(thread_item: &ThreadItem) -> Option<RunStatus> {
    match thread_item {
        ThreadItem::CommandExecution {
            command,
            status,
            duration_ms,
            ..
        } => {
            let (kind, label) = match status.as_str() {
                "running" => (
                    RunStatusKind::Running,
                    format!("Running: {}", truncate_command(command)),
                ),
                "completed" | "success" => (
                    RunStatusKind::Ran,
                    format!("Ran: {}", truncate_command(command)),
                ),
                "failed" | "error" => (
                    RunStatusKind::Error,
                    format!("Failed: {}", truncate_command(command)),
                ),
                _ => return None,
            };

            Some(RunStatus {
                kind,
                label,
                duration_ms: duration_ms.map(|d| d as u64),
            })
        }
        ThreadItem::McpToolCall {
            server,
            tool,
            status,
            duration_ms,
            ..
        } => {
            let label = format!("{}:{}", server, tool);
            let (kind, prefix) = match status.as_str() {
                "running" => (RunStatusKind::Running, "Running:"),
                "completed" | "success" => (RunStatusKind::Ran, "Ran:"),
                "failed" | "error" => (RunStatusKind::Error, "Failed:"),
                _ => return None,
            };

            Some(RunStatus {
                kind,
                label: format!("{} {}", prefix, truncate_command(&label)),
                duration_ms: duration_ms.map(|d| d as u64),
            })
        }
        ThreadItem::DynamicToolCall {
            namespace,
            tool,
            status,
            duration_ms,
            ..
        } => {
            let label = match namespace {
                Some(ns) => format!("{}:{}", ns, tool),
                None => tool.clone(),
            };
            let (kind, prefix) = match status.as_str() {
                "running" => (RunStatusKind::Running, "Running:"),
                "completed" | "success" => (RunStatusKind::Ran, "Ran:"),
                "failed" | "error" => (RunStatusKind::Error, "Failed:"),
                _ => return None,
            };

            Some(RunStatus {
                kind,
                label: format!("{} {}", prefix, truncate_command(&label)),
                duration_ms: duration_ms.map(|d| d as u64),
            })
        }
        ThreadItem::WebSearch { query, status, .. } => {
            let (kind, header) = match status.as_str() {
                "running" | "in_progress" => (RunStatusKind::Running, "Searching the web"),
                _ => (RunStatusKind::Ran, "Searched the web"),
            };
            let label = if query.trim().is_empty() {
                header.to_string()
            } else {
                format!("{}: {}", header, truncate_command(query))
            };
            Some(RunStatus {
                kind,
                label,
                duration_ms: None,
            })
        }
        ThreadItem::Reasoning {
            summary, content, ..
        } => {
            let text = if summary.is_empty() {
                content.join("\n")
            } else {
                summary.join("\n")
            };
            if !text.is_empty() {
                Some(RunStatus {
                    kind: RunStatusKind::Thought,
                    label: truncate_command(&text),
                    duration_ms: None,
                })
            } else {
                None
            }
        }
        ThreadItem::Plan { text, .. } => Some(RunStatus {
            kind: RunStatusKind::Thought,
            label: truncate_command(text),
            duration_ms: None,
        }),
        _ => None,
    }
}

/// Truncate long commands to 80 chars max
fn truncate_command(command: &str) -> String {
    if command.len() > 80 {
        format!("{}...", &command[..77])
    } else {
        command.to_string()
    }
}
