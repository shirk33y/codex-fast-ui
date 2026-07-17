#!/usr/bin/env python3
# DESCRIPTION: App-server WebSocket fake for conversation UI e2e coverage.
# USAGE: scripts/e2e/fake-live-submit-app-server.py [host] [port]

import asyncio
import base64
import hashlib
import json
import os
import struct
import sys
import time


HOST = sys.argv[1] if len(sys.argv) > 1 else "127.0.0.1"
PORT = int(sys.argv[2]) if len(sys.argv) > 2 else 4567

THREAD_ALPHA = "thread-alpha-e2e"
THREAD_BETA = "thread-beta-e2e"
THREAD_NEW = "thread-new-e2e"
THREAD_LOADING = "thread-loading-e2e"
THREAD_EXTRAS = [f"thread-extra-e2e-{index}" for index in range(7)]

PROMPT_TEXT = "live submit e2e prompt"
EXISTING_PROMPT_TEXT = "prompt existing beta"
NEW_PROMPT_TEXT = "new chat e2e prompt"
NEW_SECOND_PROMPT_TEXT = "new chat second append e2e prompt"
SWITCH_PROMPT_TEXT = "switch while active alpha e2e prompt"
FILE_CHANGE_PROMPT = "file change diff e2e prompt"
TERMINAL_PROMPT = "terminal autoscroll e2e prompt"
ASSISTANT_FINAL = "LIVE_SUBMIT_E2E_ASSISTANT_VISIBLE"
EXISTING_ASSISTANT_FINAL = "EXISTING_THREAD_PROMPT_VISIBLE"
NEW_ASSISTANT_FINAL = "NEW_CHAT_ASSISTANT_VISIBLE"
NEW_SECOND_ASSISTANT_FINAL = "NEW_CHAT_SECOND_APPEND_VISIBLE"
SWITCH_ASSISTANT_FINAL = "SWITCH_DURING_GENERATION_VISIBLE"
FILE_CHANGE_ASSISTANT_FINAL = "FILE_CHANGE_DIFF_E2E_ASSISTANT_VISIBLE"
TERMINAL_ASSISTANT_FINAL = "TERMINAL_AUTOSCROLL_E2E_ASSISTANT_VISIBLE"
TERMINAL_OUTPUT = "".join(
    f"TERMINAL_AUTOSCROLL_LINE_{index:02}\n" for index in range(20)
)
FILE_CHANGE_CONTENT = "\n".join([
    "use super::*;",
    "",
    "fn infer_module() {}",
    "",
    "fn infer_expr() {}",
    "",
    "fn infer_pattern() {}",
    "",
    "fn infer_literal() {}",
    "",
    "fn infer_type() {}",
    "",
    "fn infer_call() {}",
    "",
    "fn infer_match() {}",
    "",
    "fn infer_lambda() {}",
    "",
    "fn infer_record() {}",
    "",
])

state = {
    "turns": {},
    "read_counts": {},
    "stream_text": {},
    "terminal_output": {},
    "completed_turns": set(),
    "new_thread_created": False,
    "loaded_threads": set(),
    "names": {},
}


def now_ms() -> int:
    return int(time.time() * 1000)


def user_item(item_id: str, text: str, content=None):
    if content is None:
        content = [{"type": "text", "text": text}]
    return {
        "type": "userMessage",
        "id": item_id,
        "content": content,
    }


def agent_item(item_id: str, text: str):
    return {"type": "agentMessage", "id": item_id, "text": text}


def command_item(item_id: str, command: str, output: str = ""):
    return {
        "type": "commandExecution",
        "id": item_id,
        "command": command,
        "status": "completed",
        "aggregatedOutput": output,
        "exitCode": 0,
        "durationMs": 1200,
    }


def context_compaction_item(item_id: str):
    return {
        "type": "contextCompaction",
        "id": item_id,
    }


def initial_partial_text(final_text: str) -> str:
    return final_text[: max(8, len(final_text) // 3)]


def visible_generated_text(turn, is_latest: bool) -> str:
    turn_id = turn["turn_id"]
    final_text = turn["final_text"]
    if turn_id in state["completed_turns"]:
        return final_text
    if is_latest:
        return state["stream_text"].get(turn_id) or initial_partial_text(final_text)
    return final_text


def generated_turns(thread_id: str):
    turns = []
    generated = state["turns"].get(thread_id, [])
    if not generated:
        return turns

    for index, turn in enumerate(generated):
        visible_text = visible_generated_text(turn, index == len(generated) - 1)
        items = [
            user_item(
                f"user-{turn['turn_id']}",
                turn["prompt"],
                turn.get("content"),
            ),
            agent_item(f"agent-{turn['turn_id']}", visible_text),
        ]
        if turn.get("file_changes"):
            items.insert(1, {
                "type": "fileChange",
                "id": f"file-change-{turn['turn_id']}",
                "status": "completed",
                "changes": turn["file_changes"],
            })
        if turn.get("terminal_output"):
            output = state["terminal_output"].get(turn["turn_id"], "")
            completed = turn["turn_id"] in state["completed_turns"]
            items.insert(1, {
                "type": "commandExecution",
                "id": f"command-{turn['turn_id']}",
                "command": "printf terminal-autoscroll",
                "status": "completed" if completed else "running",
                "aggregatedOutput": output,
                "exitCode": 0 if completed else None,
                "durationMs": 100 if completed else None,
            })
        turn_payload = {
            "id": turn["turn_id"],
            "items": items,
        }
        if turn["turn_id"] in state["completed_turns"]:
            turn_payload["status"] = "completed"
            turn_payload["durationMs"] = 100
        else:
            turn_payload["status"] = "active"
        turns.append(turn_payload)
    return turns


def alpha_turns():
    turns = []
    for index in range(34):
        assistant_text = f"Alpha history assistant line {index:02}"
        if index == 0:
            assistant_text += (
                "\n\nInline `src/render/message.rs` sample.\n\n"
                "```text\ncopy-code-e2e\nline-02\nline-03\nline-04\nline-05\n"
                "line-06\nline-07\nline-08\nline-09\nline-10\nline-11\n"
                "line-12\nline-13\nline-14\nline-15\nline-16\nline-17\n"
                "line-18\nline-19\nline-20\n```\n\n"
                "| Key | Value |\n"
                "| --- | --- |\n"
                "| copy | table-e2e |\n"
            )
        turns.append(
            {
                "id": f"alpha-history-{index}",
                "durationMs": 50,
                "items": [
                    user_item(f"alpha-user-{index}", f"Alpha history user line {index:02}"),
                    agent_item(f"alpha-agent-{index}", assistant_text),
                ],
            }
        )
    turns.append(
        {
            "id": "alpha-command-turn",
            "durationMs": 1200,
            "items": [
                user_item("alpha-command-user", "run a command"),
                command_item(
                    "alpha-command",
                    "printf 'alpha command output'",
                    "\n".join(f"alpha command output {index:02}" for index in range(20)),
                ),
            ],
        }
    )
    turns.extend(generated_turns(THREAD_ALPHA))
    return turns


def beta_turns():
    turns = [
        {
            "id": "beta-seed",
            "durationMs": 70,
            "items": [
                user_item("beta-user", "open beta thread"),
                agent_item("beta-agent", "BETA_THREAD_VISIBLE"),
                context_compaction_item("beta-context-compaction"),
            ],
        }
    ]
    turns.extend(generated_turns(THREAD_BETA))
    return turns


def new_turns():
    return generated_turns(THREAD_NEW)


def thread_summary(thread_id: str, name: str, preview: str, offset: int = 0, cwd=None):
    has_active_turn = any(
        turn["turn_id"] not in state["completed_turns"]
        for turn in state["turns"].get(thread_id, [])
    )
    status = (
        "active"
        if has_active_turn
        else "idle"
    )
    return {
        "id": thread_id,
        "name": state["names"].get(thread_id, name),
        "preview": preview,
        "cwd": cwd or os.getcwd(),
        "recencyAt": now_ms() - offset,
        "status": {"type": status, "activeFlags": []},
    }


def thread_payload(thread_id: str):
    if thread_id == THREAD_ALPHA:
        payload = thread_summary(THREAD_ALPHA, "Alpha long scroll", "alpha history", 0)
        payload["turns"] = alpha_turns()
        return payload
    if thread_id == THREAD_BETA:
        payload = thread_summary(
            THREAD_BETA,
            "Beta prompt target",
            "beta thread",
            10_000,
            "/workspace/jisp",
        )
        payload["turns"] = beta_turns()
        return payload
    if thread_id == THREAD_NEW:
        payload = thread_summary(THREAD_NEW, "New chat e2e", NEW_PROMPT_TEXT, 20_000)
        payload["turns"] = new_turns()
        return payload
    if thread_id == THREAD_LOADING:
        payload = thread_summary(
            THREAD_LOADING,
            "Slow loading thread",
            "delayed thread read",
            25_000,
        )
        payload["turns"] = []
        return payload
    if thread_id in THREAD_EXTRAS:
        index = THREAD_EXTRAS.index(thread_id)
        payload = thread_summary(
            thread_id,
            f"Extra thread {index}",
            "extra sidebar coverage",
            30_000 + (index * 1000),
        )
        payload["turns"] = [
            {
                "id": f"extra-{index}",
                "durationMs": 40,
                "items": [
                    user_item(f"extra-user-{index}", f"open extra thread {index}"),
                    agent_item(f"extra-agent-{index}", f"EXTRA_THREAD_{index}_VISIBLE"),
                ],
            }
        ]
        return payload
    raise KeyError(thread_id)


def thread_list_payload():
    threads = [
        thread_payload(THREAD_ALPHA),
        thread_payload(THREAD_BETA),
        thread_payload(THREAD_LOADING),
    ]
    threads.extend(thread_payload(thread_id) for thread_id in THREAD_EXTRAS)
    if state["new_thread_created"]:
        threads.insert(0, thread_payload(THREAD_NEW))
    return threads


def start_turn(thread_id: str, prompt: str, content=None):
    if prompt == EXISTING_PROMPT_TEXT:
        final_text = EXISTING_ASSISTANT_FINAL
    elif prompt == NEW_PROMPT_TEXT:
        final_text = NEW_ASSISTANT_FINAL
    elif prompt == NEW_SECOND_PROMPT_TEXT:
        final_text = NEW_SECOND_ASSISTANT_FINAL
    elif prompt == SWITCH_PROMPT_TEXT:
        final_text = SWITCH_ASSISTANT_FINAL
    elif prompt == FILE_CHANGE_PROMPT:
        final_text = FILE_CHANGE_ASSISTANT_FINAL
    elif prompt == TERMINAL_PROMPT:
        final_text = TERMINAL_ASSISTANT_FINAL
    else:
        final_text = ASSISTANT_FINAL
    turns = state["turns"].setdefault(thread_id, [])
    turn = {
        "turn_id": f"turn-{thread_id}-{len(turns)}",
        "prompt": prompt,
        "content": content,
        "final_text": final_text,
    }
    if prompt == FILE_CHANGE_PROMPT:
        turn["file_changes"] = [
            {
                "path": "/repo/src/infer_test.rs",
                "kind": "add",
                "diff": FILE_CHANGE_CONTENT,
            },
            {
                "path": "/repo/src/infer_extra_test.rs",
                "kind": "add",
                "diff": FILE_CHANGE_CONTENT,
            },
        ]
    if prompt == TERMINAL_PROMPT:
        turn["terminal_output"] = True
    turns.append(turn)
    state["read_counts"][thread_id] = 0
    state["stream_text"][turns[-1]["turn_id"]] = ""
    state["terminal_output"][turns[-1]["turn_id"]] = ""
    return turns[-1]["turn_id"]


def error_response(request_id, code, message):
    return {
        "id": request_id,
        "error": {
            "code": code,
            "message": message,
        },
    }


def prompt_from_params(params) -> str:
    direct = params.get("prompt")
    if isinstance(direct, str) and direct.strip():
        return direct
    for item in params.get("input") or []:
        if item.get("type") == "text" and isinstance(item.get("text"), str):
            return item["text"]
    return PROMPT_TEXT


def user_content_from_params(params, prompt: str):
    content = params.get("input")
    if isinstance(content, list) and content:
        return content
    return [{"type": "text", "text": prompt}]


async def response_for(message):
    method = message.get("method")
    request_id = message.get("id")
    params = message.get("params") or {}
    print(f"{method} id={request_id} params={json.dumps(params, sort_keys=True)}", flush=True)
    if request_id is None:
        return None
    if method == "initialize":
        result = {}
    elif method == "model/list":
        result = {
            "data": [
                {
                    "id": "e2e-model",
                    "model": "opencode-zen/big-pickle",
                    "displayName": "E2E Model",
                    "isDefault": True,
                    "supportedReasoningEfforts": ["low", "medium", "high"],
                },
                {
                    "id": "e2e-mini",
                    "model": "opencode-zen/mini-pickle",
                    "displayName": "E2E Mini",
                    "isDefault": False,
                    "supportedReasoningEfforts": ["low", "medium"],
                },
                {
                    "id": "e2e-reasoner",
                    "model": "opencode-zen/reasoner-pickle",
                    "displayName": "E2E Reasoner",
                    "isDefault": False,
                    "supportedReasoningEfforts": ["medium", "high"],
                },
                {
                    "id": "e2e-coder",
                    "model": "opencode-zen/coder-pickle",
                    "displayName": "E2E Coder",
                    "isDefault": False,
                    "supportedReasoningEfforts": ["low", "medium", "high"],
                },
                {
                    "id": "e2e-long",
                    "model": "opencode-zen/long-pickle",
                    "displayName": "E2E Long",
                    "isDefault": False,
                    "supportedReasoningEfforts": ["medium", "high"],
                },
            ],
            "nextCursor": None,
        }
    elif method == "thread/list":
        result = {"data": thread_list_payload(), "nextCursor": None}
    elif method == "thread/read":
        thread_id = params.get("threadId") or THREAD_ALPHA
        if thread_id == THREAD_LOADING:
            await asyncio.sleep(1.5)
        state["read_counts"][thread_id] = state["read_counts"].get(thread_id, 0) + 1
        result = {"thread": thread_payload(thread_id)}
    elif method == "thread/resume":
        thread_id = params.get("threadId") or THREAD_ALPHA
        state["loaded_threads"].add(thread_id)
        result = {"thread": thread_payload(thread_id)}
    elif method == "thread/loaded/list":
        result = {
            "data": [
                thread_payload(thread_id)
                for thread_id in sorted(state["loaded_threads"])
                if thread_id in {THREAD_ALPHA, THREAD_BETA, THREAD_NEW, THREAD_LOADING}
            ],
            "nextCursor": None,
        }
    elif method == "thread/start":
        if params.get("threadSource") != "user":
            return error_response(
                request_id,
                -32600,
                "thread/start missing threadSource=user",
            )
        state["new_thread_created"] = True
        state["loaded_threads"].add(THREAD_NEW)
        result = {"thread": thread_payload(THREAD_NEW)}
    elif method == "thread/name/set":
        thread_id = params.get("threadId")
        name = params.get("name")
        if thread_id not in {THREAD_ALPHA, THREAD_BETA, THREAD_NEW, THREAD_LOADING, *THREAD_EXTRAS}:
            return error_response(request_id, -32600, f"thread not found: {thread_id}")
        if not isinstance(name, str) or not name.strip():
            return error_response(request_id, -32600, "thread/name/set missing name")
        state["names"][thread_id] = name.strip()
        result = {}
    elif method == "turn/start":
        thread_id = params.get("threadId") or THREAD_NEW
        if thread_id not in state["loaded_threads"]:
            return error_response(request_id, -32600, f"thread not found: {thread_id}")
        prompt = prompt_from_params(params)
        turn_id = start_turn(thread_id, prompt, user_content_from_params(params, prompt))
        result = {"turn": {"id": turn_id}}
    elif method == "turn/steer":
        thread_id = params.get("threadId") or THREAD_NEW
        if thread_id not in state["loaded_threads"]:
            return error_response(request_id, -32600, f"thread not found: {thread_id}")
        prompt = prompt_from_params(params)
        turn_id = start_turn(thread_id, prompt, user_content_from_params(params, prompt))
        result = {"turnId": turn_id}
    else:
        result = {}
    return {"id": request_id, "result": result}


async def read_http_headers(reader):
    data = b""
    while b"\r\n\r\n" not in data:
        chunk = await reader.read(1024)
        if not chunk:
            raise ConnectionError("connection closed during handshake")
        data += chunk
    return data.decode("utf-8", "replace")


async def write_handshake(writer, headers):
    key = None
    for line in headers.split("\r\n"):
        if line.lower().startswith("sec-websocket-key:"):
            key = line.split(":", 1)[1].strip()
            break
    if not key:
        raise ValueError("missing websocket key")
    accept = base64.b64encode(
        hashlib.sha1((key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").encode()).digest()
    ).decode()
    writer.write(
        (
            "HTTP/1.1 101 Switching Protocols\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            f"Sec-WebSocket-Accept: {accept}\r\n"
            "\r\n"
        ).encode()
    )
    await writer.drain()


async def read_frame(reader):
    header = await reader.readexactly(2)
    opcode = header[0] & 0x0F
    masked = bool(header[1] & 0x80)
    length = header[1] & 0x7F
    if length == 126:
        length = struct.unpack("!H", await reader.readexactly(2))[0]
    elif length == 127:
        length = struct.unpack("!Q", await reader.readexactly(8))[0]
    mask = await reader.readexactly(4) if masked else b""
    payload = await reader.readexactly(length)
    if masked:
        payload = bytes(byte ^ mask[index % 4] for index, byte in enumerate(payload))
    return opcode, payload


async def write_text_frame(writer, payload):
    data = payload.encode()
    if len(data) < 126:
        header = bytes([0x81, len(data)])
    elif len(data) < 65536:
        header = bytes([0x81, 126]) + struct.pack("!H", len(data))
    else:
        header = bytes([0x81, 127]) + struct.pack("!Q", len(data))
    writer.write(header + data)
    await writer.drain()


async def push_turn_notifications(writer, thread_id: str, turn_id: str):
    turn = next(
        (
            candidate
            for candidate in state["turns"].get(thread_id, [])
            if candidate["turn_id"] == turn_id
        ),
        None,
    )
    final_text = turn["final_text"] if turn else ASSISTANT_FINAL
    first_cut = max(8, len(final_text) // 3)
    second_cut = max(first_cut + 1, (len(final_text) * 2) // 3)
    frames = []
    delays = []
    if turn and turn.get("terminal_output"):
        frames.extend([
            {
                "method": "item/started",
                "params": {
                    "threadId": thread_id,
                    "turnId": turn_id,
                    "item": {
                        "id": f"command-{turn_id}",
                        "type": "commandExecution",
                        "command": "printf terminal-autoscroll",
                        "status": "running",
                    },
                },
            },
            {
                "method": "item/commandExecution/outputDelta",
                "params": {
                    "threadId": thread_id,
                    "turnId": turn_id,
                    "itemId": f"command-{turn_id}",
                    "delta": TERMINAL_OUTPUT[:len(TERMINAL_OUTPUT) // 2],
                },
            },
            {
                "method": "item/commandExecution/outputDelta",
                "params": {
                    "threadId": thread_id,
                    "turnId": turn_id,
                    "itemId": f"command-{turn_id}",
                    "delta": TERMINAL_OUTPUT[len(TERMINAL_OUTPUT) // 2:],
                },
            },
        ])
        delays.extend([0.2, 0.6, 1.2])
    frames.extend([
        {
            "method": "item/agentMessage/delta",
            "params": {
                "threadId": thread_id,
                "turnId": turn_id,
                "itemId": f"agent-{turn_id}",
                "delta": final_text[:first_cut],
            },
        },
        {
            "method": "item/agentMessage/delta",
            "params": {
                "threadId": thread_id,
                "turnId": turn_id,
                "itemId": f"agent-{turn_id}",
                "delta": final_text[first_cut:second_cut],
            },
        },
        {
            "method": "item/agentMessage/delta",
            "params": {
                "threadId": thread_id,
                "turnId": turn_id,
                "itemId": f"agent-{turn_id}",
                "delta": final_text[second_cut:],
            },
        },
        {
            "method": "turn/completed",
            "params": {
                "threadId": thread_id,
                "turn": {
                    "id": turn_id,
                    "status": "completed",
                    "durationMs": 100,
                },
            },
        },
    ])
    if turn and turn.get("file_changes"):
        frames.insert(1, {
            "method": "item/fileChange/patchUpdated",
            "params": {
                "threadId": thread_id,
                "turnId": turn_id,
                "itemId": f"file-change-{turn_id}",
                "changes": turn["file_changes"],
            },
        })
    sent_text = ""
    first_agent_delay = 1.0 if turn and turn.get("terminal_output") else 0.2
    delays.extend([first_agent_delay] + ([0.2] if turn and turn.get("file_changes") else []) + [1.2, 1.2, 0.2])
    for delay, frame in zip(delays, frames):
        await asyncio.sleep(delay)
        if frame["method"] == "item/agentMessage/delta":
            sent_text += frame["params"]["delta"]
            state["stream_text"][turn_id] = sent_text
        if frame["method"] == "item/commandExecution/outputDelta":
            state["terminal_output"][turn_id] += frame["params"]["delta"]
        print(
            f"push {frame['method']} thread={thread_id} turn={turn_id}",
            flush=True,
        )
        try:
            await write_text_frame(writer, json.dumps(frame))
        except (ConnectionError, OSError, RuntimeError):
            return
        if frame["method"] == "turn/completed":
            state["completed_turns"].add(turn_id)


async def handle_connection(reader, writer):
    peer = writer.get_extra_info("peername")
    print(f"connection opened peer={peer}", flush=True)
    try:
        headers = await read_http_headers(reader)
        request_line = headers.split("\r\n", 1)[0]
        print(f"handshake {request_line}", flush=True)
        await write_handshake(writer, headers)
        while True:
            opcode, payload = await read_frame(reader)
            if opcode == 0x8:
                break
            if opcode != 0x1:
                continue
            message = json.loads(payload.decode())
            response = await response_for(message)
            if response is not None:
                await write_text_frame(writer, json.dumps(response))
                if message.get("method") == "turn/start" and response.get("result"):
                    thread_id = (message.get("params") or {}).get("threadId") or THREAD_NEW
                    turn_id = response["result"]["turn"]["id"]
                    asyncio.create_task(push_turn_notifications(writer, thread_id, turn_id))
                if message.get("method") == "turn/steer" and response.get("result"):
                    thread_id = (message.get("params") or {}).get("threadId") or THREAD_NEW
                    turn_id = response["result"]["turnId"]
                    asyncio.create_task(push_turn_notifications(writer, thread_id, turn_id))
    except (asyncio.IncompleteReadError, ConnectionError, KeyError):
        pass
    finally:
        print(f"connection closed peer={peer}", flush=True)
        writer.close()
        await writer.wait_closed()


async def main():
    server = await asyncio.start_server(handle_connection, HOST, PORT)
    print(f"fake app-server listening on ws://{HOST}:{PORT}", flush=True)
    async with server:
        await server.serve_forever()


if __name__ == "__main__":
    asyncio.run(main())
