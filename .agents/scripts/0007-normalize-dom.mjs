#!/usr/bin/env node
//DESCRIPTION: Normalize a rendered conversation HTML into a canonical block list + per-kind fingerprint.
//USAGE: node .agents/scripts/0007-normalize-dom.mjs <input.html> [--out PATH]
//   Works on Codex desktop dump OR our Dioxus output. Emits JSON for side-by-side diffing.
import { readFileSync, writeFileSync } from "node:fs";
import { parse } from "node-html-parser";

const input = process.argv[2];
if (!input) { console.error("usage: normalize-dom.mjs <input.html> [--out PATH]"); process.exit(1); }
let out = `${input}.normalized.json`;
const oi = process.argv.indexOf("--out");
if (oi > -1) out = process.argv[oi + 1];

const root = parse(readFileSync(input, "utf8"), { blockTextElements: { script: true, style: true } });
const norm = (s) => String(s || "").replace(/\s+/g, " ").trim();
const hashCls = (c) => String(c || "").replace(/_[a-z0-9]{4,}$/g, "").replace(/_[a-z0-9]{4,}_/g, "_"); // strip css-module hash

// Indent resolver: pick pl/ps/px from class list, prefer pl>ps>px.
function indentOf(el) {
  const cls = el.getAttribute("class") || "";
  const tokens = cls.split(/\s+/);
  const pl = tokens.find((t) => /^pl-/.test(t));
  const ps = tokens.find((t) => /^ps-/.test(t));
  const px = tokens.find((t) => /^px-/.test(t));
  const varPad = tokens.find((t) => /thread-resource-card-row-padding-x/.test(t));
  return pl || ps || px || (varPad ? "var(thread-resource-pad)" : "-");
}

// Kind detection — robust to both desktop (css-module classes) and our app (tailwind semantic).
function kindOf(el) {
  const cls = el.getAttribute("class") || "";
  const attrs = Object.keys(el.attributes || {}).join(" ");
  const txt = norm(el.textContent).slice(0, 60);
  if (/data-user-message-bubble/.test(attrs) || /justify-end/.test(cls) && /bg-panel-soft|rounded/.test(cls)) return "user";
  if (/_markdownContent|prose\b/.test(cls)) return "assistant";
  if (/_codeBlock/.test(cls) || el.tagName === "PRE") return "code";
  if (/thread-diff-virtualized/.test(cls) || /^Edited\s+\d+\s+files|^Created\s+\d+\s+files|^Edited a file|^Created a file/.test(txt)) return "fileChange";
  if (/Worked for/.test(txt) || /inline-flex.*aria-expanded/.test(cls + attrs)) return "toolSummary";
  if (/data-file-reference|inline-mention-brand-aware/.test(cls + attrs)) return "inlineMention";
  if (/group\/inline-mention/.test(cls)) return "inlineMention";
  // our app
  if (/Reasoning|Thinking|Plan/.test(txt) && el.tagName === "SUMMARY") return el.textContent.includes("Plan") ? "plan" : "reasoning";
  return null;
}

// Walk: collect meaningful block roots. We treat each user-bubble / assistant-markdown /
// codeBlock / fileChange / toolSummary as a block. Inline mentions counted separately.
const blockSelectors = [
  '[data-user-message-bubble]',
  '._markdownContent_lzkx4_60', '.prose',
  '._codeBlock_lzkx4_364', 'pre',
  '[class*="thread-diff-virtualized"]',
  '[data-file-reference]',
];
const seen = new Set();
const blocks = [];
function add(el, kind) {
  if (!el || seen.has(el)) return;
  seen.add(el);
  blocks.push({
    kind,
    indent: indentOf(el),
    collapsible: el.getAttribute("aria-expanded") != null || !!el.querySelector("[aria-expanded]") || el.tagName === "DETAILS" || !!el.closest("details"),
    copyBtn: !!el.querySelector('[aria-label*="Copy" i], button[aria-label="Copy message"], button[aria-label="Copy code"]'),
    textHead: norm(el.textContent).slice(0, 70),
  });
}
for (const sel of blockSelectors) for (const el of root.querySelectorAll(sel)) add(el, kindOf(el) || sel.startsWith("pre") ? "code" : "unknown");

const fingerprint = {};
for (const b of blocks) {
  fingerprint[b.kind] = fingerprint[b.kind] || { count: 0, indents: {}, collapsible: 0, copyBtn: 0 };
  const f = fingerprint[b.kind];
  f.count++;
  f.indents[b.indent] = (f.indents[b.indent] || 0) + 1;
  if (b.collapsible) f.collapsible++;
  if (b.copyBtn) f.copyBtn++;
}

const result = { input, totalBlocks: blocks.length, fingerprint, sampleBlocks: blocks.slice(0, 40) };
writeFileSync(out, JSON.stringify(result, null, 2));
console.log("wrote", out);
console.log("fingerprint:");
for (const [k, v] of Object.entries(fingerprint)) {
  console.log(`  ${k.padEnd(14)} n=${String(v.count).padStart(4)}  collapsible=${String(v.collapsible).padStart(4)}  copy=${String(v.copyBtn).padStart(4)}  indents=${JSON.stringify(v.indents)}`);
}
