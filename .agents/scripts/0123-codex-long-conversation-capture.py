#!/usr/bin/env python3
# DESCRIPTION: Capture real Codex app-server WS events for three low-effort gpt-5.4-mini turns.
# USAGE: .agents/scripts/0123-codex-long-conversation-capture.py [--no-start] [--ws-url ws://127.0.0.1:10130]

import argparse
import asyncio
import base64
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import secrets
import shutil
import signal
import socket
import ssl
import struct
import subprocess
import sys
import time
from urllib.parse import urlparse


DEFAULT_WS_URL = "ws://127.0.0.1:10130"
DEFAULT_MODEL = "gpt-5.4-mini"
DEFAULT_EFFORT = "low"
ARTIFACT_DIR = Path(".agents/artifacts/0123-codex-long-conversation-capture")
PROMPT = """You are testing a Codex conversation UI. Please exercise the full Codex conversation surface in one turn: think briefly, inspect one small file or directory, run one tiny read-only command, include one fenced code block in the final answer, mention whether subagent or collaboration tools are available, and finish with a concise summary. Prefer small incremental output chunks over a single final paragraph. Do not modify files."""


class WebSocketClient:
    def __init__(self, url):
        self.url = urlparse(url)
        self.reader = None
        self.writer = None
        self.next_id = 1
        self.received = []

    async def connect(self):
        if self.url.scheme not in {"ws", "wss"}:
            raise ValueError(f"unsupported websocket scheme: {self.url.scheme}")
        host = self.url.hostname or "127.0.0.1"
        port = self.url.port or (443 if self.url.scheme == "wss" else 80)
        ssl_context = ssl.create_default_context() if self.url.scheme == "wss" else None
        self.reader, self.writer = await asyncio.open_connection(host, port, ssl=ssl_context)
        key = base64.b64encode(secrets.token_bytes(16)).decode()
        path = self.url.path or "/"
        if self.url.query:
            path += f"?{self.url.query}"
        request = (
            f"GET {path} HTTP/1.1\r\n"
            f"Host: {host}:{port}\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n"
            "\r\n"
        )
        self.writer.write(request.encode())
        await self.writer.drain()
        headers = await self.reader.readuntil(b"\r\n\r\n")
        status = headers.split(b"\r\n", 1)[0]
        if b" 101 " not in status:
            raise ConnectionError(headers.decode("utf-8", "replace"))
        accept = base64.b64encode(
            hashlib.sha1((key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").encode()).digest()
        ).decode()
        if f"Sec-WebSocket-Accept: {accept}".lower() not in headers.decode(
            "utf-8", "replace"
        ).lower():
            raise ConnectionError("websocket accept header mismatch")

    async def send_json(self, payload):
        await self.send_text(json.dumps(payload, separators=(",", ":")))

    async def send_text(self, payload):
        data = payload.encode()
        mask = secrets.token_bytes(4)
        if len(data) < 126:
            header = bytes([0x81, 0x80 | len(data)])
        elif len(data) < 65536:
            header = bytes([0x81, 0x80 | 126]) + struct.pack("!H", len(data))
        else:
            header = bytes([0x81, 0x80 | 127]) + struct.pack("!Q", len(data))
        masked = bytes(byte ^ mask[index % 4] for index, byte in enumerate(data))
        self.writer.write(header + mask + masked)
        await self.writer.drain()

    async def recv_json(self, timeout=None):
        payload = await asyncio.wait_for(self.recv_text(), timeout=timeout)
        frame = json.loads(payload)
        self.received.append({"at": time.time(), "frame": frame})
        return frame

    async def recv_text(self):
        while True:
            header = await self.reader.readexactly(2)
            opcode = header[0] & 0x0F
            masked = bool(header[1] & 0x80)
            length = header[1] & 0x7F
            if length == 126:
                length = struct.unpack("!H", await self.reader.readexactly(2))[0]
            elif length == 127:
                length = struct.unpack("!Q", await self.reader.readexactly(8))[0]
            mask = await self.reader.readexactly(4) if masked else b""
            payload = await self.reader.readexactly(length)
            if masked:
                payload = bytes(byte ^ mask[index % 4] for index, byte in enumerate(payload))
            if opcode == 0x8:
                raise ConnectionError("websocket closed")
            if opcode == 0x9:
                await self.send_pong(payload)
                continue
            if opcode == 0x1:
                return payload.decode()

    async def send_pong(self, payload):
        self.writer.write(bytes([0x8A, len(payload)]) + payload)
        await self.writer.drain()

    async def request(self, method, params=None, timeout=60):
        request_id = self.next_id
        self.next_id += 1
        await self.send_json({"id": request_id, "method": method, "params": params or {}})
        deadline = time.monotonic() + timeout
        while True:
            remaining = max(0.1, deadline - time.monotonic())
            frame = await self.recv_json(timeout=remaining)
            if frame.get("id") == request_id and "method" not in frame:
                if frame.get("error"):
                    raise RuntimeError(frame["error"])
                return frame.get("result") or {}
            if frame.get("id") and frame.get("method"):
                await self.respond_to_request(frame)

    async def notify(self, method, params=None):
        await self.send_json({"method": method, "params": params or {}})

    async def respond_to_request(self, frame):
        method = frame.get("method")
        if method in {"item/commandExecution/requestApproval", "item/fileChange/requestApproval"}:
            result = {"decision": "accept"}
        elif method == "item/permissions/requestApproval":
            result = {
                "permissions": frame.get("params", {}).get("permissions") or {},
                "scope": "turn",
            }
        elif method == "request/userInput":
            result = {"answers": []}
        else:
            result = {}
        await self.send_json({"id": frame["id"], "result": result})

    async def close(self):
        if self.writer:
            self.writer.close()
            await self.writer.wait_closed()


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("--ws-url", default=DEFAULT_WS_URL)
    parser.add_argument("--no-start", action="store_true")
    parser.add_argument("--model", default=DEFAULT_MODEL)
    parser.add_argument("--effort", default=DEFAULT_EFFORT)
    parser.add_argument("--turns", type=int, default=3)
    parser.add_argument("--turn-timeout", type=float, default=240.0)
    parser.add_argument("--prompt", default=PROMPT)
    return parser.parse_args()


def prepare_isolated_codex_home(run_dir):
    source = Path(os.environ.get("CODEX_HOME", Path.home() / ".codex"))
    target = run_dir / "codex-home"
    target.mkdir(parents=True, exist_ok=True)
    for name in ["auth.json", "config.toml", "AGENTS.md", "version.json"]:
        source_path = source / name
        if source_path.exists():
            destination = target / name
            if source_path.is_symlink():
                destination.symlink_to(os.readlink(source_path))
            elif source_path.is_file():
                shutil.copy2(source_path, destination)
    return target


def start_app_server(ws_url, run_dir):
    parsed = urlparse(ws_url)
    if parsed.scheme not in {"ws", "wss"}:
        raise ValueError(f"unsupported app-server URL: {ws_url}")
    if parsed.port == 10000:
        raise ValueError("refusing to use interactive UI port 10000")

    codex_home = prepare_isolated_codex_home(run_dir)
    log_path = run_dir / "app-server.log"
    log = log_path.open("w", encoding="utf-8")
    env = os.environ.copy()
    env["CODEX_HOME"] = str(codex_home)
    process = subprocess.Popen(
        ["codex", "app-server", "--listen", ws_url],
        cwd=os.getcwd(),
        env=env,
        stdout=log,
        stderr=subprocess.STDOUT,
        text=True,
        start_new_session=True,
    )
    wait_for_port(parsed.hostname or "127.0.0.1", parsed.port or 80, process)
    return process, log


def wait_for_port(host, port, process):
    deadline = time.monotonic() + 20
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"app-server exited early with {process.returncode}")
        try:
            with socket.create_connection((host, port), timeout=0.25):
                return
        except OSError:
            time.sleep(0.25)
    raise TimeoutError(f"app-server did not listen on {host}:{port}")


def stop_process(process, log):
    if process is None:
        return
    if process.poll() is None:
        os.killpg(process.pid, signal.SIGTERM)
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait(timeout=5)
    log.close()


async def wait_for_turn_completion(client, turn_id, timeout):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = await client.recv_json(timeout=max(0.1, deadline - time.monotonic()))
        if frame.get("id") and frame.get("method"):
            await client.respond_to_request(frame)
            continue
        if frame.get("method") in {"turn/completed", "turn/aborted"} and frame_turn_id(frame) == turn_id:
            return frame
    raise TimeoutError(f"turn {turn_id} did not complete within {timeout}s")


def frame_turn_id(frame):
    params = frame.get("params") or {}
    turn = params.get("turn") or {}
    return params.get("turnId") or turn.get("id")


def summarize_events(records):
    pushed = [record for record in records if record["frame"].get("method")]
    methods = Counter(record["frame"].get("method") for record in pushed)
    delta_records = [
        record
        for record in pushed
        if record["frame"].get("method")
        in {
            "item/agentMessage/delta",
            "item/plan/delta",
            "item/reasoning/textDelta",
            "item/reasoning/summaryTextDelta",
            "item/commandExecution/outputDelta",
        }
    ]
    agent_delta_records = [
        record for record in pushed if record["frame"].get("method") == "item/agentMessage/delta"
    ]
    turn_completed_at = first_method_time(pushed, "turn/completed")
    first_agent_delta_at = agent_delta_records[0]["at"] if agent_delta_records else None
    last_agent_delta_at = agent_delta_records[-1]["at"] if agent_delta_records else None
    return {
        "method_counts": dict(sorted(methods.items())),
        "pushed_count": len(pushed),
        "delta_count": len(delta_records),
        "agent_delta_count": len(agent_delta_records),
        "agent_delta_span_ms": span_ms(first_agent_delta_at, last_agent_delta_at),
        "first_agent_delta_before_turn_completed": bool(
            first_agent_delta_at and turn_completed_at and first_agent_delta_at < turn_completed_at
        ),
        "agent_delta_sizes": [
            len(str((record["frame"].get("params") or {}).get("delta") or ""))
            for record in agent_delta_records
        ],
        "streaming_evidence": classify_streaming(agent_delta_records, turn_completed_at),
    }


def first_method_time(records, method):
    for record in records:
        if record["frame"].get("method") == method:
            return record["at"]
    return None


def span_ms(start, end):
    if start is None or end is None:
        return None
    return round((end - start) * 1000, 1)


def classify_streaming(agent_delta_records, turn_completed_at):
    if len(agent_delta_records) < 2:
        return "missing_or_single_delta"
    first = agent_delta_records[0]["at"]
    last = agent_delta_records[-1]["at"]
    if turn_completed_at and first >= turn_completed_at:
        return "deltas_after_completion"
    if (last - first) < 0.05:
        return "batched_deltas"
    return "incremental_deltas"


async def capture(args, run_dir):
    client = WebSocketClient(args.ws_url)
    await client.connect()
    try:
        await client.request(
            "initialize",
            {
                "clientInfo": {
                    "name": "codex_fast_ui_long_capture",
                    "title": "Codex Fast UI Long Capture",
                    "version": "0.1.0",
                },
                "capabilities": {"experimentalApi": True},
            },
            timeout=10,
        )
        await client.notify("initialized")
        thread_result = await client.request(
            "thread/start",
            {
                "cwd": os.getcwd(),
                "model": args.model,
                "modelProvider": None,
                "approvalPolicy": "never",
                "sandbox": "read-only",
                "experimentalRawEvents": True,
            },
            timeout=30,
        )
        thread_id = thread_result["thread"]["id"]
        turns = []
        for index in range(args.turns):
            before = len(client.received)
            turn_result = await client.request(
                "turn/start",
                {
                    "threadId": thread_id,
                    "cwd": os.getcwd(),
                    "input": [{"type": "text", "text": args.prompt}],
                    "model": args.model,
                    "effort": args.effort,
                },
                timeout=args.turn_timeout,
            )
            turn_id = (turn_result.get("turn") or {}).get("id")
            completed = None
            if turn_id:
                completed = await wait_for_turn_completion(client, turn_id, args.turn_timeout)
            after = len(client.received)
            turn_records = client.received[before:after]
            turns.append(
                {
                    "index": index + 1,
                    "turn_id": turn_id,
                    "turn_result": turn_result,
                    "completion_frame": completed,
                    "summary": summarize_events(turn_records),
                }
            )
        read_result = await client.request(
            "thread/read",
            {"threadId": thread_id, "includeTurns": True},
            timeout=30,
        )
        artifact = {
            "thread_id": thread_id,
            "model": args.model,
            "effort": args.effort,
            "prompt": args.prompt,
            "turns": turns,
            "overall_summary": summarize_events(client.received),
            "thread_read": read_result,
        }
        write_json(run_dir / "capture.json", artifact)
        write_jsonl(run_dir / "frames.jsonl", client.received)
        return artifact
    finally:
        await client.close()


def write_json(path, data):
    with path.open("w", encoding="utf-8") as handle:
        json.dump(data, handle, indent=2, sort_keys=True)
        handle.write("\n")


def write_jsonl(path, records):
    with path.open("w", encoding="utf-8") as handle:
        for record in records:
            handle.write(json.dumps(record, sort_keys=True))
            handle.write("\n")


async def main():
    args = parse_args()
    run_id = time.strftime("%Y%m%d-%H%M%S")
    run_dir = ARTIFACT_DIR / run_id
    run_dir.mkdir(parents=True, exist_ok=True)
    process = None
    log = None
    try:
        if not args.no_start:
            process, log = start_app_server(args.ws_url, run_dir)
        artifact = await capture(args, run_dir)
        summary = {
            "artifact": str(run_dir / "capture.json"),
            "frames": str(run_dir / "frames.jsonl"),
            "thread_id": artifact["thread_id"],
            "turn_summaries": [turn["summary"] for turn in artifact["turns"]],
        }
        print(json.dumps(summary, indent=2, sort_keys=True))
    finally:
        stop_process(process, log)


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except (asyncio.TimeoutError, ConnectionError, OSError, RuntimeError, socket.gaierror) as exc:
        print(f"capture failed: {exc}", file=sys.stderr)
        sys.exit(1)
