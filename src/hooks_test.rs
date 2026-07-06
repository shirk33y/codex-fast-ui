#[cfg(test)]
mod tests {
    use crate::hooks::run_status::{derive_run_status, RunStatusKind};
    use crate::types::ThreadItem;

    #[test]
    fn test_derive_exec_command_running() {
        let item = ThreadItem::CommandExecution {
            id: "test".to_string(),
            command: "ls -la".to_string(),
            cwd: None,
            status: "running".to_string(),
            output: None,
            exit_code: None,
            duration_ms: None,
        };

        let status = derive_run_status(&item).unwrap();
        assert_eq!(status.kind, RunStatusKind::Running);
        assert_eq!(status.label, "Running: ls -la");
    }

    #[test]
    fn test_derive_exec_command_ran() {
        let item = ThreadItem::CommandExecution {
            id: "test".to_string(),
            command: "cargo build".to_string(),
            cwd: None,
            status: "completed".to_string(),
            output: None,
            exit_code: Some(0),
            duration_ms: Some(2500),
        };

        let status = derive_run_status(&item).unwrap();
        assert_eq!(status.kind, RunStatusKind::Ran);
        assert_eq!(status.label, "Ran: cargo build");
        assert_eq!(status.duration_ms, Some(2500));
    }

    #[test]
    fn test_derive_mcp_tool_running() {
        let item = ThreadItem::McpToolCall {
            id: "test".to_string(),
            server: "filesystem".to_string(),
            tool: "read_file".to_string(),
            status: "running".to_string(),
            arguments: serde_json::Value::Null,
            app_context: None,
            mcp_app_resource_uri: None,
            plugin_id: None,
            result: None,
            error: None,
            duration_ms: None,
        };

        let status = derive_run_status(&item).unwrap();
        assert_eq!(status.kind, RunStatusKind::Running);
        assert_eq!(status.label, "Running: filesystem:read_file");
    }

    #[test]
    fn test_derive_reasoning() {
        let item = ThreadItem::Reasoning {
            id: "test".to_string(),
            summary: vec!["Plan created".to_string()],
            content: vec!["Step 1: ...".to_string()],
        };

        let status = derive_run_status(&item).unwrap();
        assert_eq!(status.kind, RunStatusKind::Thought);
        assert_eq!(status.label, "Plan created");
    }

    #[test]
    fn test_derive_web_search_running_and_completed() {
        let running = ThreadItem::WebSearch {
            id: "web-1".to_string(),
            query: "codex tui".to_string(),
            status: "running".to_string(),
            action: None,
        };
        let status = derive_run_status(&running).unwrap();
        assert_eq!(status.kind, RunStatusKind::Running);
        assert_eq!(status.label, "Searching the web: codex tui");

        let completed = ThreadItem::WebSearch {
            id: "web-1".to_string(),
            query: "codex tui".to_string(),
            status: "completed".to_string(),
            action: None,
        };
        let status = derive_run_status(&completed).unwrap();
        assert_eq!(status.kind, RunStatusKind::Ran);
        assert_eq!(status.label, "Searched the web: codex tui");
    }

    #[test]
    fn test_strip_ansi_colors() {
        use crate::hooks::terminal::strip_ansi;
        let input = "\x1b[31mError:\x1b[0m \x1b[1mbold\x1b[0m text";
        let result = strip_ansi(input);
        assert_eq!(result, "Error: bold text");
    }

    #[test]
    fn test_strip_ansi_csi() {
        use crate::hooks::terminal::strip_ansi;
        let input = "Normal\x1b[2K\x1b[1Gtext";
        let result = strip_ansi(input);
        assert_eq!(result, "Normaltext");
    }

    #[test]
    fn test_strip_ansi_osc() {
        use crate::hooks::terminal::strip_ansi;
        let input = "Text\x1b]0;Window Title\x07more";
        let result = strip_ansi(input);
        assert_eq!(result, "Textmore");
    }

    #[test]
    fn test_collapse_short_output() {
        use crate::hooks::terminal::collapse_tool_output;
        let input = "line1\nline2\nline3";
        let (result, collapsed) = collapse_tool_output(input);
        assert!(!collapsed);
        assert_eq!(result, input);
    }

    #[test]
    fn test_collapse_long_lines() {
        use crate::hooks::terminal::collapse_tool_output;
        let input = (0..15)
            .map(|i| format!("line{}", i))
            .collect::<Vec<_>>()
            .join("\n");
        let (result, collapsed) = collapse_tool_output(&input);
        assert!(collapsed);
        assert_eq!(result.lines().count(), 10);
    }

    #[test]
    fn test_collapse_long_chars() {
        use crate::hooks::terminal::collapse_tool_output;
        let input = "a".repeat(2500);
        let (result, collapsed) = collapse_tool_output(&input);
        assert!(collapsed);
        assert!(result.len() <= 2000);
        assert!(result.ends_with("..."));
    }
}
