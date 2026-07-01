#!/usr/bin/env node
// DESCRIPTION: Smoke-test Codex app-server WebSocket JSON-RPC for thread list/read.
// USAGE: node .agents/scripts/0041-smoke-app-server-ws.mjs [ws://127.0.0.1:4500]

const url = process.argv[2] ?? "ws://127.0.0.1:4500";
let nextId = 1;

const ws = new WebSocket(url);
const pending = new Map();

function request(method, params = {}) {
  const id = nextId++;
  ws.send(JSON.stringify({ id, method, params }));
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject, method });
  });
}

function notify(method, params = {}) {
  ws.send(JSON.stringify({ method, params }));
}

ws.addEventListener("message", (event) => {
  const payload = JSON.parse(event.data);
  if (!payload.id || !pending.has(payload.id)) {
    return;
  }
  const { resolve, reject, method } = pending.get(payload.id);
  pending.delete(payload.id);
  if (payload.error) {
    reject(new Error(`${method}: ${payload.error.message ?? JSON.stringify(payload.error)}`));
  } else {
    resolve(payload.result ?? null);
  }
});

ws.addEventListener("error", () => {
  for (const { reject, method } of pending.values()) {
    reject(new Error(`${method}: websocket error`));
  }
  pending.clear();
});

ws.addEventListener("open", async () => {
  try {
    await request("initialize", {
      clientInfo: {
        name: "codex_fast_ui_smoke",
        title: "Codex Fast UI smoke",
        version: "0",
      },
      capabilities: { experimentalApi: true },
    });
    notify("initialized");
    const list = await request("thread/list", {
      limit: 5,
      sortKey: "recency_at",
      sortDirection: "desc",
      useStateDbOnly: true,
    });
    const threads = Array.isArray(list?.data) ? list.data : [];
    const first = threads[0];
    const read = first
      ? await request("thread/read", { threadId: first.id, includeTurns: true })
      : null;
    const turns = Array.isArray(read?.thread?.turns) ? read.thread.turns.length : 0;
    console.log(
      JSON.stringify(
        {
          url,
          threads: threads.length,
          firstThreadId: first?.id ?? null,
          firstThreadName: first?.name ?? null,
          firstThreadCwd: first?.cwd ?? null,
          firstThreadTurns: turns,
        },
        null,
        2,
      ),
    );
    ws.close();
  } catch (error) {
    console.error(error instanceof Error ? error.message : String(error));
    ws.close();
    process.exitCode = 1;
  }
});
