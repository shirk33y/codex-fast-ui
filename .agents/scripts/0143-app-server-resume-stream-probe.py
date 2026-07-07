#!/usr/bin/env python3
# DESCRIPTION: Probe direct app-server WS streaming after thread/resume on an existing thread.
# USAGE: .agents/scripts/0143-app-server-resume-stream-probe.py THREAD_ID [--ws-url ws://127.0.0.1:4500]

import argparse
import asyncio
from collections import Counter
import importlib.util
import json
from pathlib import Path
import time


ROOT = Path(__file__).resolve().parents[2]
CLIENT_PATH = ROOT / ".agents/scripts/0123-codex-long-conversation-capture.py"
ARTIFACT_ROOT = ROOT / ".agents/artifacts/0143-app-server-resume-stream-probe"


def load_client_class():
    spec = importlib.util.spec_from_file_location("capture_0123", CLIENT_PATH)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.WebSocketClient


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("thread_id")
    parser.add_argument("--ws-url", default="ws://127.0.0.1:4500")
    parser.add_argument("--model", default="gpt-5.4-mini")
    parser.add_argument("--effort", default="low")
    parser.add_argument(
        "--prompt",
        default="Write a short four-line poem about realtime UI streaming. Output slowly if possible.",
    )
    parser.add_argument("--timeout", type=float, default=90.0)
    parser.add_argument("--start-before-resume", action="store_true")
    return parser.parse_args()


async def main():
    args = parse_args()
    run_dir = ARTIFACT_ROOT / time.strftime("%Y%m%d-%H%M%S")
    run_dir.mkdir(parents=True, exist_ok=True)
    client = load_client_class()(args.ws_url)
    await client.connect()
    turn_id = None
    started_at = time.monotonic()
    try:
        await client.request(
            "initialize",
            {
                "clientInfo": {
                    "name": "codex_fast_ui_resume_probe",
                    "title": "Codex Fast UI Resume Probe",
                    "version": "0.1.0",
                },
                "capabilities": {"experimentalApi": True},
            },
            timeout=10,
        )
        await client.notify("initialized")
        if args.start_before_resume:
            try:
                await client.request(
                    "turn/start",
                    {
                        "threadId": args.thread_id,
                        "input": [{"type": "text", "text": args.prompt}],
                        "model": args.model,
                        "effort": args.effort,
                    },
                    timeout=10,
                )
            except Exception:
                pass
        await client.request("thread/resume", {"threadId": args.thread_id}, timeout=30)
        turn = await client.request(
            "turn/start",
            {
                "threadId": args.thread_id,
                "input": [{"type": "text", "text": args.prompt}],
                "model": args.model,
                "effort": args.effort,
            },
            timeout=30,
        )
        turn_id = ((turn.get("turn") or {}).get("id")) or turn.get("turnId")
        deadline = time.monotonic() + args.timeout
        while time.monotonic() < deadline:
            frame = await client.recv_json(timeout=max(0.1, deadline - time.monotonic()))
            if frame.get("id") and frame.get("method"):
                await client.respond_to_request(frame)
            if frame.get("method") in {"turn/completed", "turn/aborted"}:
                frame_turn = ((frame.get("params") or {}).get("turn") or {}).get("id")
                if not turn_id or (frame.get("params") or {}).get("turnId") == turn_id or frame_turn == turn_id:
                    break
    finally:
        await client.close()

    records = [
        {
            "elapsed_ms": round((record["at"] - started_at) * 1000, 1),
            "frame": record["frame"],
        }
        for record in client.received
    ]
    methods = Counter(record["frame"].get("method") for record in records if record["frame"].get("method"))
    deltas = [
        record
        for record in records
        if record["frame"].get("method") == "item/agentMessage/delta"
    ]
    summary = {
        "thread_id": args.thread_id,
        "turn_id": turn_id,
        "method_counts": dict(sorted(methods.items())),
        "agent_delta_count": len(deltas),
        "first_agent_delta_elapsed_ms": deltas[0]["elapsed_ms"] if deltas else None,
        "last_agent_delta_elapsed_ms": deltas[-1]["elapsed_ms"] if deltas else None,
    }
    (run_dir / "raw.json").write_text(json.dumps(records, indent=2), encoding="utf-8")
    (run_dir / "summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    asyncio.run(main())
