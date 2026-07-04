#!/usr/bin/env python3
# DESCRIPTION: Probe real Codex app-server turn/start streaming over WebSocket.
# USAGE: .agents/scripts/0071-real-app-server-stream-probe.py [ws-url] [prompt]

import asyncio
import base64
import hashlib
import json
import os
import secrets
import socket
import ssl
import struct
import sys
import time
from urllib.parse import urlparse


URL = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("CODEX_APP_SERVER_WS", "ws://127.0.0.1:4500")
PROMPT = (
    sys.argv[2]
    if len(sys.argv) > 2
    else "Reply with exactly REAL_APP_SERVER_STREAM_OK and no other text."
)
MARKER = "REAL_APP_SERVER_STREAM_OK"
ARTIFACT_DIR = ".agents/artifacts/0071-real-app-server-stream-probe"
ARTIFACT_PATH = os.path.join(ARTIFACT_DIR, "probe.json")


class WebSocketClient:
    def __init__(self, url):
        self.url = urlparse(url)
        self.reader = None
        self.writer = None
        self.next_id = 1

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
        if b" 101 " not in headers.split(b"\r\n", 1)[0]:
            raise ConnectionError(headers.decode("utf-8", "replace"))
        accept = base64.b64encode(
            hashlib.sha1((key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").encode()).digest()
        ).decode()
        if f"Sec-WebSocket-Accept: {accept}".lower() not in headers.decode("utf-8", "replace").lower():
            raise ConnectionError("websocket accept header mismatch")

    async def send_json(self, payload):
        await self.send_text(json.dumps(payload))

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
        return json.loads(payload)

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
            if opcode == 0x1:
                return payload.decode()

    async def request(self, method, params=None, timeout=60, pushed=None):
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
            if pushed is not None:
                pushed.append(frame)
            if frame.get("id") and frame.get("method"):
                await self.respond_to_request(frame)

    async def notify(self, method, params=None):
        await self.send_json({"method": method, "params": params or {}})

    async def respond_to_request(self, frame):
        method = frame.get("method")
        if method in {"item/commandExecution/requestApproval", "item/fileChange/requestApproval"}:
            result = {"decision": "accept"}
        elif method == "item/permissions/requestApproval":
            result = {"permissions": frame.get("params", {}).get("permissions") or {}, "scope": "turn"}
        else:
            result = {}
        await self.send_json({"id": frame["id"], "result": result})

    async def close(self):
        if self.writer:
            self.writer.close()
            await self.writer.wait_closed()


def text_contains(value, marker):
    if isinstance(value, str):
        return marker in value
    if isinstance(value, list):
        return any(text_contains(item, marker) for item in value)
    if isinstance(value, dict):
        return any(text_contains(item, marker) for item in value.values())
    return False


async def main():
    os.makedirs(ARTIFACT_DIR, exist_ok=True)
    client = WebSocketClient(URL)
    pushed = []
    started = time.time()
    await client.connect()
    try:
        await client.request(
            "initialize",
            {
                "clientInfo": {
                    "name": "codex_fast_ui_probe",
                    "title": "Codex Fast UI Probe",
                    "version": "0.1.0",
                },
                "capabilities": {"experimentalApi": True},
            },
            timeout=10,
            pushed=pushed,
        )
        await client.notify("initialized")
        thread_result = await client.request(
            "thread/start",
            {
                "cwd": os.getcwd(),
                "model": None,
                "modelProvider": None,
                "approvalPolicy": "never",
                "sandbox": None,
                "experimentalRawEvents": False,
            },
            timeout=30,
            pushed=pushed,
        )
        thread_id = thread_result["thread"]["id"]
        turn_result = await client.request(
            "turn/start",
            {
                "threadId": thread_id,
                "cwd": os.getcwd(),
                "input": [{"type": "text", "text": PROMPT}],
                "model": None,
                "effort": None,
            },
            timeout=180,
            pushed=pushed,
        )
        for _ in range(20):
            try:
                pushed.append(await client.recv_json(timeout=1))
            except asyncio.TimeoutError:
                break
        read_result = await client.request(
            "thread/read",
            {"threadId": thread_id, "includeTurns": True},
            timeout=30,
            pushed=pushed,
        )
        artifact = {
            "url": URL,
            "thread_id": thread_id,
            "turn_id": (turn_result.get("turn") or {}).get("id"),
            "pushed_count": len(pushed),
            "pushed_methods": [frame.get("method") for frame in pushed if frame.get("method")],
            "marker_seen": text_contains(read_result, MARKER),
            "elapsed_seconds": round(time.time() - started, 3),
            "turn_result": turn_result,
            "read_result": read_result,
            "pushed": pushed,
        }
        with open(ARTIFACT_PATH, "w", encoding="utf-8") as handle:
            json.dump(artifact, handle, indent=2, sort_keys=True)
        print(
            json.dumps(
                {
                    "thread_id": artifact["thread_id"],
                    "turn_id": artifact["turn_id"],
                    "pushed_count": artifact["pushed_count"],
                    "pushed_methods": artifact["pushed_methods"][:20],
                    "marker_seen": artifact["marker_seen"],
                    "artifact": ARTIFACT_PATH,
                },
                sort_keys=True,
            )
        )
    finally:
        await client.close()


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except (asyncio.TimeoutError, ConnectionError, OSError, RuntimeError, socket.gaierror) as exc:
        print(f"probe failed: {exc}", file=sys.stderr)
        sys.exit(1)
