use crate::render::{
    clear_markdown_cache_for_tests, render_item, render_markdown, render_markdown_cached,
};
use crate::state::group_turns;
use crate::types::*;
use serde_json::json;
use std::time::{Duration, Instant};

#[derive(Debug)]
struct Metric {
    label: &'static str,
    count: usize,
    bytes: usize,
    total: Duration,
    min: Duration,
    p50: Duration,
    p95: Duration,
    max: Duration,
}

impl Metric {
    fn from_samples(label: &'static str, samples: &[Duration], bytes: usize) -> Self {
        let mut sorted = samples.to_vec();
        sorted.sort_unstable();
        let total_nanos: u128 = sorted.iter().map(Duration::as_nanos).sum();
        let count = sorted.len();
        Self {
            label,
            count,
            bytes,
            total: Duration::from_nanos(total_nanos as u64),
            min: *sorted.first().unwrap_or(&Duration::ZERO),
            p50: percentile(&sorted, 50),
            p95: percentile(&sorted, 95),
            max: *sorted.last().unwrap_or(&Duration::ZERO),
        }
    }

    fn avg(&self) -> Duration {
        if self.count == 0 {
            Duration::ZERO
        } else {
            self.total / self.count as u32
        }
    }

    fn line(&self) -> String {
        format!(
            "{:<24} n={:<4} bytes={:<7} total={:>6}ms avg={:>6}us min={:>6}us p50={:>6}us p95={:>6}us max={:>6}us",
            self.label,
            self.count,
            self.bytes,
            self.total.as_millis(),
            self.avg().as_micros(),
            self.min.as_micros(),
            self.p50.as_micros(),
            self.p95.as_micros(),
            self.max.as_micros(),
        )
    }
}

fn percentile(samples: &[Duration], pct: usize) -> Duration {
    if samples.is_empty() {
        return Duration::ZERO;
    }
    let idx = ((samples.len() - 1) * pct) / 100;
    samples[idx]
}

fn measure<T, F>(label: &'static str, samples: &[T], mut f: F) -> Metric
where
    F: FnMut(&T) -> usize,
{
    let mut durations = Vec::with_capacity(samples.len());
    let mut bytes = 0usize;
    for sample in samples {
        let start = Instant::now();
        bytes += f(sample);
        durations.push(start.elapsed());
    }
    Metric::from_samples(label, &durations, bytes)
}

fn measure_item(label: &'static str, item: &ThreadItem, repeats: &[usize]) -> Metric {
    measure(label, repeats, |_| {
        let _ = render_item(item);
        item_payload_size(item)
    })
}

fn measure_item_bundle(label: &'static str, items: &[ThreadItem], repeats: &[usize]) -> Metric {
    measure(label, repeats, |_| {
        let mut bytes = 0usize;
        for item in items {
            let _ = render_item(item);
            bytes += item_payload_size(item);
        }
        bytes
    })
}

fn measure_turn_frame(
    label: &'static str,
    turns: &[Turn],
    repeats: &[usize],
    include_empty_turns: bool,
) -> Metric {
    measure(label, repeats, |_| {
        let mut bytes = 0usize;
        for turn in turns {
            if let Some(text) = &turn.user_message {
                let _ = render_markdown_cached(text);
                bytes += text.len();
            }
            if include_empty_turns || turn.user_message.is_some() || !turn.items.is_empty() {
                for item in &turn.items {
                    let _ = render_item(item);
                    bytes += item_payload_size(item);
                }
            }
        }
        bytes
    })
}

fn measure_turn_window(
    label: &'static str,
    turns: &[Turn],
    window_size: usize,
    offsets: &[usize],
) -> Metric {
    measure(label, offsets, |offset| {
        let start = (*offset).min(turns.len());
        let end = (start + window_size).min(turns.len());
        let mut bytes = 0usize;
        for turn in &turns[start..end] {
            if let Some(text) = &turn.user_message {
                let _ = render_markdown_cached(text);
                bytes += text.len();
            }
            for item in &turn.items {
                let _ = render_item(item);
                bytes += item_payload_size(item);
            }
        }
        bytes
    })
}

fn markdown_sample(idx: usize) -> String {
    format!(
        "# Heading {idx}\n\n- alpha\n- beta\n- gamma\n\n| name | value |\n|---|---:|\n| rows | {} |\n| cols | {} |\n\n```rust\nfn sample_{idx}() -> usize {{ {value} }}\n```\n\nParagraph {idx} with **bold** text and a [link](https://example.com/{idx}).",
        idx + 3,
        idx + 5,
        value = idx * 7 + 11
    )
}

fn markdown_corpus() -> Vec<String> {
    (0..64).map(markdown_sample).collect()
}

fn repeated_markdown_sample(sample: &str, count: usize) -> Vec<String> {
    std::iter::repeat_with(|| sample.to_string())
        .take(count)
        .collect()
}

fn long_markdown_sample(seed: usize, sections: usize) -> String {
    let mut text = String::new();
    text.push_str(&format!("# Long markdown {seed}\n\n"));
    text.push_str("This sample is intentionally large enough to separate single-render cost from repeated render loops.\n\n");
    for section in 0..sections {
        text.push_str(&format!("## Section {seed}.{section}\n\n"));
        text.push_str(
            "- alpha with **bold** text and [link](https://example.com/alpha)\n\
             - beta with `inline_code` and ~~deleted text~~\n\
             - gamma with enough prose to exercise markdown parsing and HTML escaping\n\n",
        );
        text.push_str("| name | value | note |\n|---|---:|---|\n");
        for row in 0..4 {
            text.push_str(&format!(
                "| row-{row} | {} | generated table cell {seed}-{section}-{row} |\n",
                seed * 1000 + section * 10 + row
            ));
        }
        text.push_str("\n```rust\n");
        text.push_str(&format!(
            "pub fn long_sample_{seed}_{section}(input: usize) -> usize {{\n"
        ));
        for line in 0..18 {
            text.push_str(&format!(
                "    let value_{line} = input.wrapping_mul({}).wrapping_add({});\n",
                line + 3,
                seed + section + line
            ));
        }
        text.push_str("    value_17\n}\n");
        text.push_str("```\n\n");
        text.push_str("> quoted text with punctuation, numbers, and enough words to avoid tiny-block fast paths.\n\n");
    }
    text
}

fn long_markdown_corpus(count: usize, sections: usize) -> Vec<String> {
    (0..count)
        .map(|seed| long_markdown_sample(seed, sections))
        .collect()
}

fn sample_items() -> Vec<ThreadItem> {
    vec![
        ThreadItem::UserMessage {
            id: "u1".into(),
            client_id: None,
            content: vec![UserInput::Text {
                text: "run status".into(),
                text_elements: Vec::new(),
            }],
        },
        ThreadItem::Steered { id: "st1".into() },
        ThreadItem::HookPrompt {
            id: "h1".into(),
            fragments: vec![HookPromptFragment {
                text: "hook says continue".into(),
                hook_run_id: "hook-run-1".into(),
            }],
        },
        ThreadItem::AgentMessage {
            id: "a1".into(),
            text: markdown_sample(1),
            phase: None,
        },
        ThreadItem::Reasoning {
            id: "r1".into(),
            summary: vec!["summ".into()],
            content: vec!["content".into()],
        },
        ThreadItem::Plan {
            id: "p1".into(),
            text: "1. do thing\n2. do next thing".into(),
        },
        ThreadItem::CommandExecution {
            id: "c1".into(),
            command: "cargo check".into(),
            cwd: Some("/workspace".into()),
            status: "completed".into(),
            output: Some("ok".into()),
            exit_code: Some(0),
            duration_ms: Some(12),
        },
        ThreadItem::FileChange {
            id: "f1".into(),
            status: "Edited 2 files".into(),
            entries: vec![],
        },
        ThreadItem::McpToolCall {
            id: "m1".into(),
            server: "files".into(),
            tool: "read".into(),
            status: "completed".into(),
            arguments: json!({"path": "README.md"}),
            app_context: None,
            mcp_app_resource_uri: None,
            plugin_id: None,
            result: Some(json!({"content": [{"type": "text", "text": "ok"}]})),
            error: None,
            duration_ms: Some(5),
        },
        ThreadItem::DynamicToolCall {
            id: "d1".into(),
            namespace: Some("fs".into()),
            tool: "copy".into(),
            arguments: json!({"from": "a", "to": "b"}),
            status: "completed".into(),
            content_items: Some(vec![json!({"type": "input_text", "text": "ok"})]),
            success: Some(true),
            duration_ms: Some(7),
        },
        ThreadItem::WebSearch {
            id: "w1".into(),
            query: "dioxus native clipboard".into(),
            status: "completed".into(),
            action: Some(json!({"type": "search", "query": "dioxus native clipboard"})),
        },
        ThreadItem::Sleep {
            id: "s1".into(),
            duration_ms: 1000,
        },
        ThreadItem::ImageView {
            id: "i1".into(),
            path: "/tmp/example.png".into(),
        },
        ThreadItem::ImageGeneration {
            id: "ig1".into(),
            status: "done".into(),
            revised_prompt: Some("better image".into()),
            result: "generated.png".into(),
        },
        ThreadItem::CollabAgentToolCall {
            id: "ca1".into(),
            tool: "wait".into(),
            status: "inProgress".into(),
            sender_thread_id: "root".into(),
            receiver_thread_ids: vec!["agent-1".into(), "agent-2".into()],
            prompt: None,
            model: None,
            reasoning_effort: None,
            agents_states: Default::default(),
        },
        ThreadItem::SubAgentActivity {
            id: "sa1".into(),
            kind: "started".into(),
            agent_thread_id: "agent-1".into(),
            agent_path: "explorer".into(),
        },
        ThreadItem::ContextCompaction { id: "cc1".into() },
        ThreadItem::LifecycleNotice {
            id: "ln1".into(),
            text: "Model changed to gpt-5".into(),
        },
        ThreadItem::EnteredReviewMode {
            id: "er1".into(),
            review: "review".into(),
        },
        ThreadItem::ExitedReviewMode {
            id: "xr1".into(),
            review: "review".into(),
        },
        ThreadItem::Raw {
            id: Some("raw1".into()),
            label: "raw".into(),
            data: json!({"kind":"raw"}),
        },
    ]
}

fn sample_item_cases() -> Vec<(&'static str, ThreadItem)> {
    sample_items()
        .into_iter()
        .enumerate()
        .map(|(idx, item)| {
            let label = match idx {
                0 => "render_item_user",
                1 => "render_item_steered",
                2 => "render_item_hook_prompt",
                3 => "render_item_agent",
                4 => "render_item_reasoning",
                5 => "render_item_plan",
                6 => "render_item_command",
                7 => "render_item_file_change",
                8 => "render_item_mcp",
                9 => "render_item_dynamic",
                10 => "render_item_web_search",
                11 => "render_item_sleep",
                12 => "render_item_image_view",
                13 => "render_item_image_generation",
                14 => "render_item_collab",
                15 => "render_item_subagent",
                16 => "render_item_context_compaction",
                17 => "render_item_lifecycle_notice",
                18 => "render_item_review_entered",
                19 => "render_item_review_exited",
                _ => "render_item_raw",
            };
            (label, item)
        })
        .collect()
}

fn item_payload_size(item: &ThreadItem) -> usize {
    match item {
        ThreadItem::UserMessage { content, .. } => user_input_text(content).len(),
        ThreadItem::SteeringUserMessage { content, .. } => user_input_text(content).len(),
        ThreadItem::Steered { .. } => 1,
        ThreadItem::HookPrompt { fragments, .. } => {
            fragments.iter().map(|fragment| fragment.text.len()).sum()
        }
        ThreadItem::AgentMessage { text, phase, .. } => {
            text.len() + phase.as_deref().unwrap_or("").len()
        }
        ThreadItem::Reasoning {
            summary, content, ..
        } => {
            summary.iter().map(String::len).sum::<usize>()
                + content.iter().map(String::len).sum::<usize>()
        }
        ThreadItem::Plan { text, .. } => text.len(),
        ThreadItem::CommandExecution {
            command,
            cwd,
            status,
            output,
            ..
        } => {
            command.len()
                + cwd.as_deref().unwrap_or("").len()
                + status.len()
                + output.as_deref().unwrap_or("").len()
        }
        ThreadItem::FileChange {
            status, entries, ..
        } => {
            status.len()
                + entries
                    .iter()
                    .map(|entry| entry.path.len() + entry.change_type.len())
                    .sum::<usize>()
        }
        ThreadItem::McpToolCall {
            server,
            tool,
            status,
            result,
            error,
            ..
        } => {
            server.len()
                + tool.len()
                + status.len()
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
            namespace,
            tool,
            status,
            ..
        } => namespace.as_deref().unwrap_or("").len() + tool.len() + status.len(),
        ThreadItem::WebSearch { query, .. } => query.len(),
        ThreadItem::Sleep { .. } => 8,
        ThreadItem::ImageView { path, .. } => path.len(),
        ThreadItem::ImageGeneration {
            status,
            revised_prompt,
            result,
            ..
        } => status.len() + revised_prompt.as_deref().unwrap_or("").len() + result.len(),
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
            tool.len()
                + status.len()
                + receiver_thread_ids.iter().map(String::len).sum::<usize>()
                + prompt.as_deref().unwrap_or("").len()
                + model.as_deref().unwrap_or("").len()
                + reasoning_effort.as_deref().unwrap_or("").len()
                + agents_states.len()
        }
        ThreadItem::SubAgentActivity {
            kind, agent_path, ..
        } => kind.len() + agent_path.len(),
        ThreadItem::ContextCompaction { .. } => 1,
        ThreadItem::LifecycleNotice { text, .. } => text.len(),
        ThreadItem::EnteredReviewMode { review, .. }
        | ThreadItem::ExitedReviewMode { review, .. } => review.len(),
        ThreadItem::Raw { label, data, .. } => label.len() + data.to_string().len(),
    }
}

fn sample_turns() -> Vec<Turn> {
    (0..128)
        .map(|idx| Turn {
            user_message: if idx % 3 == 0 {
                Some(format!("user message {idx}"))
            } else {
                None
            },
            user_inputs: Vec::new(),
            items: if idx % 5 == 0 {
                Vec::new()
            } else {
                sample_items()
            },
            turn_id: Some(format!("turn-{idx}")),
            status: None,
            work_duration_ms: Some((idx * 13) as i64),
            active_started_at_ms: None,
        })
        .collect()
}

fn sample_records() -> Vec<SessionRecord> {
    let mut records = Vec::new();
    for idx in 0..96 {
        records.push(SessionRecord {
            record_type: "turn_context".into(),
            timestamp: None,
            payload: json!({"turn_id": format!("turn-{idx}")}),
        });
        records.push(SessionRecord {
            record_type: "event_msg".into(),
            timestamp: None,
            payload: json!({"type": "user_message", "message": format!("question {idx}")}),
        });
        records.push(SessionRecord {
            record_type: "response_item".into(),
            timestamp: None,
            payload: json!({
                "type": "message",
                "role": "assistant",
                "id": format!("msg-{idx}"),
                "content": [{"type": "output_text", "text": markdown_sample(idx)}]
            }),
        });
        records.push(SessionRecord {
            record_type: "event_msg".into(),
            timestamp: None,
            payload: json!({"type": "task_complete", "turn_id": format!("turn-{idx}"), "duration_ms": idx * 17}),
        });
    }
    records
}

#[test]
fn perf_report_many_metrics() {
    clear_markdown_cache_for_tests();

    let markdown = markdown_corpus();
    let replay_markdown = repeated_markdown_sample(&markdown[0], 64);
    let long_markdown = long_markdown_sample(0, 160);
    let long_markdown_one = vec![long_markdown.clone()];
    let long_markdown_hot = repeated_markdown_sample(&long_markdown, 16);
    let long_markdown_unique = long_markdown_corpus(4, 160);
    let items = sample_items();
    let item_cases = sample_item_cases();
    let turns = sample_turns();
    let records = sample_records();
    let repeats = vec![0usize; 32];
    let scroll_offsets = vec![0usize, 8, 16, 24, 32, 40, 48, 56];

    let uncached = measure("markdown_uncached", &markdown, |text| {
        render_markdown(text).len()
    });

    for text in &markdown {
        let _ = render_markdown_cached(text);
    }

    let cached = measure("markdown_cached", &markdown, |text| {
        render_markdown_cached(text).len()
    });

    let cached_replay = measure("markdown_cache_replay", &replay_markdown, |text| {
        render_markdown_cached(text).len()
    });

    let long_uncached_one = measure("long_markdown_uncached_one", &long_markdown_one, |text| {
        render_markdown(text).len()
    });

    clear_markdown_cache_for_tests();
    let long_cached_cold_one = measure(
        "long_markdown_cached_cold_one",
        &long_markdown_one,
        |text| render_markdown_cached(text).len(),
    );

    let long_cached_hot = measure("long_markdown_cached_hot", &long_markdown_hot, |text| {
        render_markdown_cached(text).len()
    });

    clear_markdown_cache_for_tests();
    let long_unique_cached_cold =
        measure("long_markdown_unique_cold", &long_markdown_unique, |text| {
            render_markdown_cached(text).len()
        });

    let item_render = measure_item_bundle("thread_item_render_all", &items, &repeats);
    let item_case_metrics: Vec<Metric> = item_cases
        .iter()
        .map(|(label, item)| measure_item(label, item, &repeats))
        .collect();

    let turn_filter = measure("turn_filter", &repeats, |_| {
        turns
            .iter()
            .filter(|turn| turn.user_message.is_some() || !turn.items.is_empty())
            .count()
    });

    let turn_grouping = measure("session_group_turns", &repeats, |_| {
        group_turns(&records).len()
    });

    let frame_messages = measure("conversation_frame_messages", &repeats, |_| {
        let mut bytes = 0usize;
        for turn in &turns {
            if let Some(text) = &turn.user_message {
                let _ = render_markdown_cached(text);
                bytes += text.len();
            }
        }
        bytes
    });

    let frame_items = measure("conversation_frame_items", &repeats, |_| {
        let mut bytes = 0usize;
        for turn in &turns {
            if turn.user_message.is_some() || !turn.items.is_empty() {
                for item in &turn.items {
                    let _ = render_item(item);
                    bytes += item_payload_size(item);
                }
            }
        }
        bytes
    });

    let frame_render = measure_turn_frame("conversation_frame_full", &turns, &repeats, false);
    let scroll_window_24 = measure_turn_window("scroll_window_24", &turns, 24, &scroll_offsets);
    let scroll_window_64 = measure_turn_window("scroll_window_64", &turns, 64, &scroll_offsets);
    let resize_reflow_full = measure_turn_frame("resize_reflow_full", &turns, &repeats, true);

    eprintln!("{}", uncached.line());
    eprintln!("{}", cached.line());
    eprintln!("{}", cached_replay.line());
    eprintln!("{}", long_uncached_one.line());
    eprintln!("{}", long_cached_cold_one.line());
    eprintln!("{}", long_cached_hot.line());
    eprintln!("{}", long_unique_cached_cold.line());
    eprintln!("{}", item_render.line());
    for metric in item_case_metrics {
        eprintln!("{}", metric.line());
    }
    eprintln!("{}", turn_filter.line());
    eprintln!("{}", turn_grouping.line());
    eprintln!("{}", frame_messages.line());
    eprintln!("{}", frame_items.line());
    eprintln!("{}", frame_render.line());
    eprintln!("{}", scroll_window_24.line());
    eprintln!("{}", scroll_window_64.line());
    eprintln!("{}", resize_reflow_full.line());

    assert!(
        cached.total <= uncached.total,
        "markdown cache did not improve total time"
    );
    assert!(cached_replay.bytes > 0, "expected cache replay samples");
    assert!(
        long_cached_hot.avg() <= long_cached_cold_one.avg(),
        "long markdown hot cache should be cheaper than a cold render"
    );
    assert!(
        long_unique_cached_cold.bytes > long_cached_cold_one.bytes,
        "expected multiple long cold samples"
    );
    assert!(turn_grouping.bytes > 0, "expected grouped turns");
    assert!(item_render.count > 0, "expected items to render");
    assert!(frame_render.count > 0, "expected frame render samples");
}
