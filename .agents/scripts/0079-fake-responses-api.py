#!/usr/bin/env python3
# DESCRIPTION: Minimal fake OpenAI Responses API for real app-server UI smoke tests.
# USAGE: .agents/scripts/0079-fake-responses-api.py [host] [port]

from __future__ import annotations

import json
import re
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any


HOST = "127.0.0.1"
DEFAULT_PORT = 10120
MARKER_RE = re.compile(r"REAL_APP_SERVER_FAKE_LLM_[A-Z0-9_]+")


def usage() -> dict[str, int]:
    return {"input_tokens": 1, "output_tokens": 1, "total_tokens": 2}


def sse_event(kind: str, payload: dict[str, Any]) -> bytes:
    return f"event: {kind}\ndata: {json.dumps(payload, separators=(',', ':'))}\n\n".encode()


def extract_marker(payload: Any) -> str:
    text = json.dumps(payload, ensure_ascii=False)
    matches = MARKER_RE.findall(text)
    if matches:
        return matches[-1]
    return "REAL_APP_SERVER_FAKE_LLM_DEFAULT"


class Handler(BaseHTTPRequestHandler):
    server_version = "fake-responses-api/1"

    def log_message(self, fmt: str, *args: Any) -> None:
        sys.stdout.write(f"[{time.strftime('%H:%M:%S')}] {fmt % args}\n")
        sys.stdout.flush()

    def do_GET(self) -> None:
        if self.path == "/healthz":
            self.send_response(200)
            self.end_headers()
            self.wfile.write(b"ok")
            return
        self.send_response(404)
        self.end_headers()

    def do_POST(self) -> None:
        if not self.path.endswith("/responses"):
            self.send_response(404)
            self.end_headers()
            return

        length = int(self.headers.get("content-length", "0"))
        raw = self.rfile.read(length) if length else b"{}"
        try:
            payload = json.loads(raw.decode("utf-8"))
        except json.JSONDecodeError:
            payload = {}
        marker = extract_marker(payload)
        response_id = f"resp-{int(time.time() * 1000)}"
        message_id = f"msg-{int(time.time() * 1000)}"

        sys.stdout.write(
            f"[{time.strftime('%H:%M:%S')}] responses request marker={marker}\n"
        )
        sys.stdout.flush()

        events = [
            sse_event("response.created", {"type": "response.created", "response": {"id": response_id}}),
        ]
        if "_FAIL_" in marker:
            events.append(
                sse_event(
                    "response.failed",
                    {
                        "type": "response.failed",
                        "response": {
                            "id": response_id,
                            "error": {
                                "code": "server_error",
                                "message": "simulated failure",
                            },
                        },
                    },
                )
            )
        else:
            events.extend(
                [
                    sse_event(
                        "response.output_item.done",
                        {
                            "type": "response.output_item.done",
                            "item": {
                                "type": "message",
                                "role": "assistant",
                                "id": message_id,
                                "content": [{"type": "output_text", "text": marker}],
                            },
                        },
                    ),
                    sse_event(
                        "response.completed",
                        {
                            "type": "response.completed",
                            "response": {"id": response_id, "usage": usage()},
                        },
                    ),
                ]
            )
        body = b"".join(events)
        self.send_response(200)
        self.send_header("content-type", "text/event-stream")
        self.send_header("cache-control", "no-cache")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


def main() -> int:
    host = sys.argv[1] if len(sys.argv) > 1 else HOST
    port = int(sys.argv[2]) if len(sys.argv) > 2 else DEFAULT_PORT
    server = ThreadingHTTPServer((host, port), Handler)
    bound_host, bound_port = server.server_address
    print(f"fake responses api listening on http://{bound_host}:{bound_port}", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        return 0
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
