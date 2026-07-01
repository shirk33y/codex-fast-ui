#!/usr/bin/env node
// Compare 3 local files: session JSON, real Codex dump HTML, and our CCH HTML.
// No browser needed — works from static files only.
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";

const defaults = {
  json: ".agents/artifacts/0010-codex-dioxus-ui-session.json",
  dump: ".agents/artifacts/0014-codex-conversation-scroll-dump.tailwind.exact.html",
  cch: "docs/codex-conversation.html",
  out: ".agents/artifacts/0026-codex-render-compare.report.json",
};
const args = {};
for (let i = 0; i < process.argv.length; i++) {
  const a = process.argv[i];
  if (a.startsWith("--") && i + 1 < process.argv.length && !process.argv[i + 1].startsWith("--")) {
    args[a.slice(2)] = process.argv[++i];
  } else if (a.startsWith("--")) {
    args[a.slice(2)] = "true";
  }
}
for (const [k, v] of Object.entries(defaults)) { if (!args[k]) args[k] = v; }
const limit = parseInt(args.limit || "24", 10);

const N = (val) => String(val ?? "").replace(/\s+/g, " ").replace(/<[^>]+>/g, "").replace(/[^a-z0-9_./~:-]+/gi, " ").trim().toLowerCase();
const S = (val, max = 140) => { const t = String(val ?? "").replace(/\s+/g, " ").trim(); return t.length > max ? t.slice(0, max - 1) + "…" : t; };
const H = (val) => { let h = 2166136261; for (const c of String(val)) { h ^= c.charCodeAt(0); h = Math.imul(h, 16777619); } return (h >>> 0).toString(16).slice(0, 8); };
const V = (val) => String(val ?? "").replace(/<permissions instructions>[\s\S]*?<\/permissions instructions>/gi, "").replace(/<app-context>[\s\S]*?<\/app-context>/gi, "").replace(/<skills_instructions>[\s\S]*?<\/skills_instructions>/gi, "").replace(/<plugins_instructions>[\s\S]*?<\/plugins_instructions>/gi, "").replace(/<collaboration_mode>[\s\S]*?<\/collaboration_mode>/gi, "").replace(/<personality_spec>[\s\S]*?<\/personality_spec>/gi, "").replace(/<environment_context>[\s\S]*?<\/environment_context>/gi, "").replace(/<INSTRUCTIONS>[\s\S]*?<\/INSTRUCTIONS>/gi, "").replace(/<\/?[a-z][a-z0-9_-]*(?:\s[^>]*)?>/gi, "").trim();

function sni(text) {
  const n = N(text); if (!n) return [];
  return [...new Set([n.slice(0, 80), n.slice(Math.max(0, Math.floor(n.length / 2) - 40), Math.floor(n.length / 2) + 40), n.slice(-80)].map(x => x.trim()).filter(x => x.length >= 12))];
}

function loadRecs(path) {
  const r = JSON.parse(readFileSync(path, "utf8"));
  return Array.isArray(r) ? r : r.records || [];
}

function itemsFrom(recs) {
  const items = [];
  for (const [i, rec] of recs.entries()) {
    const p = rec.payload && typeof rec.payload === "object" ? rec.payload : {};
    const push = (kind, text, extra) => {
      const c = V(text); if (!c) return;
      const fences = [...c.matchAll(/```([^\n`]*)\n([\s\S]*?)```/g)].map(m => ({ lang: m[1].trim(), text: m[2].trim() }));
      items.push({ id: `${i}:${kind}:${H(c)}`, i, kind, text: c, head: S(c), fences: fences.map(f => ({ lang: f.lang, head: S(f.text), sni: sni(f.text) })), sni: sni(c), ...extra });
    };
    if (rec.type === "event_msg" && p.type === "user_message") push("user", p.message || p.text || "");
    else if (rec.type === "event_msg" && p.type === "agent_message") push("assistant", p.message || p.text || "");
    else if (rec.type === "response_item" && p.type === "reasoning") push("think", (p.summary || (Array.isArray(p.content) ? p.content.map(x => x.text||"").join("\n") : "")));
    else if (rec.type === "response_item" && p.type === "function_call") { try { const a = JSON.parse(p.arguments || "{}"); push("tool_call", a.cmd || JSON.stringify(a, null, 2), { name: p.name }); } catch { push("tool_call", p.arguments || "", { name: p.name }); } }
    else if (rec.type === "response_item" && p.type === "function_call_output") push("tool_out", typeof p.output === "string" ? (() => { try { return JSON.parse(p.output); } catch { return p.output; } })() : p.output, { id: p.call_id });
  }
  return items;
}

function analyze(html, items) {
  const body = N(html.replace(/<style[\s\S]*?<\/style>/gi, "").replace(/<script[\s\S]*?<\/script>/gi, "").replace(/<[^>]+>/g, " "));
  const codes = [...html.matchAll(/<(?:pre|code)[^>]*?>([\s\S]*?)<\/(?:pre|code)>/gi)].map(m => N(m[1])).filter(x => x.length >= 8);
  const cn = (cls) => (html.match(new RegExp(`class="[^"]*\\b${cls}\\b[^"]*"`, "g")) || []).length;
  const tg = (t) => (html.match(new RegExp(`<${t}[\\s>]`, "gi")) || []).length;
  const counts = { article: tg("article"), section: tg("section"), details: tg("details"), pre: tg("pre"), code: tg("code"), summary: tg("summary"), toolDetails: cn("tool-details"), markdown: cn("md"), assistantBlocks: cn("py-2"), userBubbles: cn("justify-end") };
  const matches = {};
  for (const item of items) {
    const s = item.sni.find(x => body.includes(x));
    const cf = item.fences.some(f => f.sni.some(x => codes.some(c => c.includes(x))));
    matches[item.id] = { found: !!s, codeFound: cf };
  }
  return { body, counts, matches };
}

function summarize(items, dump, cch) {
  const byKind = {}; const gaps = []; const cgaps = [];
  for (const item of items) {
    const d = dump.matches[item.id] || {}; const c = cch.matches[item.id] || {};
    const st = byKind[item.kind] || (byKind[item.kind] = { total: 0, dumpF: 0, cchF: 0, bothF: 0, miss: 0, codeItems: 0, dumpCodeF: 0, cchCodeF: 0 });
    st.total++; if (d.found) st.dumpF++; if (c.found) st.cchF++; if (d.found && c.found) st.bothF++;
    if (d.found && !c.found) { st.miss++; gaps.push({ i: item.i, kind: item.kind, head: item.head }); }
    if (item.fences.length) { st.codeItems++; if (d.codeFound) st.dumpCodeF++; if (c.codeFound) st.cchCodeF++; else if (d.codeFound) cgaps.push({ i: item.i, kind: item.kind, head: item.head }); }
  }
  return { byKind, gaps: gaps.slice(0, limit), codeGaps: cgaps.slice(0, limit) };
}

const records = loadRecs(resolve(args.json));
const items = itemsFrom(records);
const dump = analyze(readFileSync(resolve(args.dump), "utf8"), items);
const cch = analyze(readFileSync(resolve(args.cch), "utf8"), items);
const summary = summarize(items, dump, cch);
const report = { inputs: args, items: items.length, domCounts: { dump: dump.counts, cch: cch.counts }, summary };
writeFileSync(args.out, JSON.stringify(report, null, 2));

console.log("items:", items.length);
console.log("DOM counts | dump -> cch:");
Object.keys(dump.counts).forEach(k => console.log(`  ${k.padEnd(16)} ${String(dump.counts[k]).padStart(4)} -> ${String(cch.counts[k]).padStart(4)}`));
console.log("");
console.log("Detection by kind: (dumpF / cchF / both / miss)");
Object.entries(summary.byKind).forEach(([k, st]) => console.log(`  ${k.padEnd(10)} tot=${String(st.total).padStart(3)} d=${String(st.dumpF).padStart(3)} c=${String(st.cchF).padStart(3)} same=${String(st.bothF).padStart(3)} miss=${String(st.miss).padStart(3)} codeC=${String(st.cchCodeF).padStart(3)}/${String(st.codeItems).padStart(3)}`));
if (summary.gaps.length) { console.log("\nGaps (dump has, CCH missing):"); summary.gaps.forEach(g => console.log(`  [${g.i}] ${g.kind}: ${g.head.slice(0, 80)}`)); }
if (summary.codeGaps.length) { console.log("\nCode gaps (dump has code block, CCH missing it):"); summary.codeGaps.forEach(g => console.log(`  [${g.i}] ${g.kind}: ${g.head.slice(0, 80)}`)); }
if (!summary.gaps.length && !summary.codeGaps.length) console.log("\nNo gaps detected.");
