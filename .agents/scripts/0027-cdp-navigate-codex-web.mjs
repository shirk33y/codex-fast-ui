#!/usr/bin/env node
//DESCRIPTION: Navigate the Codex Desktop CDP page (port 9222) to a URL and dump the live DOM.
//USAGE: node .agents/scripts/0027-cdp-navigate-codex-web.mjs --url URL [--out PATH] [--selector CSS] [--wait MS]
import { writeFileSync } from "node:fs";

const CDP_LIST = "http://127.0.0.1:9222/json/list";
const DEFAULT_WAIT = 6000;
const args = process.argv.slice(2);
function getArg(name, fallback) {
  const i = args.indexOf("--" + name);
  return i >= 0 ? args[i + 1] : fallback;
}
const url = getArg("url", "");
const out = getArg("out", "");
const selector = getArg("selector", "body");
const wait = parseInt(getArg("wait", String(DEFAULT_WAIT)), 10);
if (!url) {
  console.error("usage: node .agents/scripts/0027-cdp-navigate-codex-web.mjs --url URL [--out PATH] [--selector CSS] [--wait MS]");
  process.exit(1);
}

const resp = await fetch(CDP_LIST);
const targets = await resp.json();
const page = targets.find(function (t) { return t.type === "page"; });
if (!page) { console.error("no page target on CDP 9222"); process.exit(1); }
const wsUrl = page.webSocketDebuggerUrl;
console.log("connecting to " + wsUrl);

const ws = new WebSocket(wsUrl);
let msgId = 0;
const pending = new Map();
function send(method, params) {
  const id = ++msgId;
  return new Promise(function (resolve, reject) {
    pending.set(id, { resolve: resolve, reject: reject });
    ws.send(JSON.stringify({ id: id, method: method, params: params || {} }));
  });
}
ws.addEventListener("message", function (ev) {
  const data = JSON.parse(ev.data);
  if (data.id && pending.has(data.id)) {
    const p = pending.get(data.id);
    pending.delete(data.id);
    if (data.error) p.reject(new Error(JSON.stringify(data.error)));
    else p.resolve(data.result);
  }
});
await new Promise(function (res, rej) {
  ws.addEventListener("open", res);
  ws.addEventListener("error", rej);
});

await send("Page.enable");
console.log("navigating to " + url);
await send("Page.navigate", { url: url });
console.log("waiting " + wait + "ms for render...");
await new Promise(function (r) { setTimeout(r, wait); });

const selectorJson = JSON.stringify(selector);
const expression =
  "(() => {" +
  "  const el = document.querySelector(" + selectorJson + ");" +
  "  if (!el) return JSON.stringify({ error: 'selector not found' });" +
  "  return JSON.stringify({ html: el.outerHTML, childCount: el.children.length, scrollHeight: el.scrollHeight, title: document.title });" +
  "})()";
const doc = await send("Runtime.evaluate", { expression: expression, returnByValue: true });
const payload = JSON.parse(doc.result.value);
if (payload.error) { console.error("dump failed:", payload); process.exit(1); }
console.log("title: " + payload.title);
console.log("children: " + payload.childCount + ", scrollHeight: " + payload.scrollHeight + ", html bytes: " + payload.html.length);
if (out) { writeFileSync(out, payload.html); console.log("wrote " + out); }
else { process.stdout.write(payload.html); }
ws.close();
