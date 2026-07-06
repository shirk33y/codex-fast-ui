#!/usr/bin/env python3
# DESCRIPTION: Capture three real Codex CLI JSON runs for conversation event parity analysis.
# USAGE: .agents/scripts/0125-codex-cli-json-long-conversation-capture.py [--out-dir .agents/artifacts/0125-codex-cli-json-long-conversation-capture] [--codex-bin codex]

import argparse
from collections import Counter
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import subprocess
import sys


DEFAULT_MODEL = "gpt-5.4-mini"
DEFAULT_EFFORT = "low"
DEFAULT_OUT_DIR = Path(".agents/artifacts/0125-codex-cli-json-long-conversation-capture")
PROMPTS = [
    "This is Codex CLI JSON capture run 1. Inspect one small repo file, run one tiny read-only command, and answer with two short paragraphs plus a fenced code block. Do not modify files.",
    "This is Codex CLI JSON capture run 2. Exercise visible conversation surfaces: brief reasoning summary if available, one read-only shell command, and a concise final answer. Do not modify files.",
    "This is Codex CLI JSON capture run 3. Produce a longer streaming-style answer with several short paragraphs, mention any warnings or limitations observed, and do not modify files.",
]


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out-dir", type=Path, default=DEFAULT_OUT_DIR)
    parser.add_argument("--codex-bin", default=os.environ.get("CODEX_BIN", "codex"))
    parser.add_argument("--model", default=DEFAULT_MODEL)
    parser.add_argument("--effort", default=DEFAULT_EFFORT)
    parser.add_argument("--cwd", default=os.getcwd())
    parser.add_argument("--timeout", type=float, default=300.0)
    return parser.parse_args()


def event_key(event):
    if not isinstance(event, dict):
        return "non_object"
    if isinstance(event.get("type"), str):
        return event["type"]
    msg = event.get("msg")
    if isinstance(msg, dict) and isinstance(msg.get("type"), str):
        return f"msg.{msg['type']}"
    event_msg = event.get("event")
    if isinstance(event_msg, dict) and isinstance(event_msg.get("type"), str):
        return f"event.{event_msg['type']}"
    return "unknown"


def summarize_jsonl(path):
    counts = Counter()
    decoded = 0
    parse_errors = 0
    final_event = None
    with path.open("r", encoding="utf-8") as handle:
        for line in handle:
            text = line.strip()
            if not text:
                continue
            try:
                event = json.loads(text)
            except json.JSONDecodeError:
                parse_errors += 1
                continue
            decoded += 1
            counts[event_key(event)] += 1
            final_event = event
    return {
        "decoded_events": decoded,
        "parse_errors": parse_errors,
        "event_counts": dict(sorted(counts.items())),
        "final_event": final_event,
    }


def run_capture(args, run_dir, index, prompt):
    raw_path = run_dir / f"run-{index:02d}.jsonl"
    stderr_path = run_dir / f"run-{index:02d}.stderr.txt"
    final_path = run_dir / f"run-{index:02d}.final.md"
    command = [
        args.codex_bin,
        "exec",
        "--json",
        "--ephemeral",
        "-m",
        args.model,
        "-c",
        f'model_reasoning_effort="{args.effort}"',
        "-s",
        "read-only",
        "-C",
        args.cwd,
        "-o",
        str(final_path),
        prompt,
    ]
    completed = subprocess.run(
        command,
        cwd=args.cwd,
        text=True,
        capture_output=True,
        timeout=args.timeout,
        check=False,
    )
    raw_path.write_text(completed.stdout, encoding="utf-8")
    stderr_path.write_text(completed.stderr, encoding="utf-8")
    summary = summarize_jsonl(raw_path)
    summary.update(
        {
            "run": index,
            "prompt": prompt,
            "returncode": completed.returncode,
            "raw_jsonl": str(raw_path),
            "stderr": str(stderr_path),
            "final_message": str(final_path),
        }
    )
    return summary


def main():
    args = parse_args()
    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    run_dir = args.out_dir / run_id
    run_dir.mkdir(parents=True, exist_ok=True)

    summaries = []
    for index, prompt in enumerate(PROMPTS, start=1):
        print(f"run {index}/3: codex exec --json", flush=True)
        summaries.append(run_capture(args, run_dir, index, prompt))

    summary = {
        "run_id": run_id,
        "model": args.model,
        "effort": args.effort,
        "cwd": args.cwd,
        "runs": summaries,
    }
    summary_path = run_dir / "summary.json"
    summary_path.write_text(json.dumps(summary, indent=2, sort_keys=True), encoding="utf-8")
    failures = [run for run in summaries if run["returncode"] != 0]
    print(f"summary: {summary_path}")
    if failures:
        print(f"failed runs: {', '.join(str(run['run']) for run in failures)}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
