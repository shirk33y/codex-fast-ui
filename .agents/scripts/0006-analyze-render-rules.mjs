#!/usr/bin/env node
//DESCRIPTION: Extract rendering rules from the Codex desktop scroll dump.
//USAGE: node .agents/scripts/0006-analyze-render-rules.mjs [--dump PATH] [--json PATH] [--out PATH]
//   Ground truth = rendered HTML. Reports block kinds: hidden / collapsible / indent / display text.
import { readFileSync, writeFileSync } from "node:fs";
import { parse } from "node-html-parser";

const defaults = {
  dump: ".agents/artifacts/0014-codex-conversation-scroll-dump.tailwind.exact.html",
  json: ".agents/artifacts/0010-codex-dioxus-ui-session.json",
  out: ".agents/artifacts/0025-render-rules.report.json",
};
const args = {};
for (let i = 2; i < process.argv.length; i++) {
  const a = process.argv[i];
  if (a.startsWith("--") && i + 1 < process.argv.length && !process.argv[i + 1].startsWith("--")) {
    args[a.slice(2)] = process.argv[++i];
  }
}
for (const [k, v] of Object.entries(defaults)) if (!args[k]) args[k] = v;

const html = readFileSync(args.dump, "utf8");
const root = parse(html, { blockTextElements: { script: true, style: true } });

const uniq = (arr) => [...new Set(arr)];
const norm = (s) => String(s || "").replace(/\s+/g, " ").trim();
const padOf = (cls) => {
  const c = String(cls || "").split(/\s+/);
  const m = c.filter((x) => /^(p[lsxy]?|ms|me|m[lsxy]?)-(\[?.+\]?)$/.test(x));
  const varPad = c.find((x) => x.includes("thread-resource-card-row-padding-x"));
  return uniq([...m, varPad ? "var(thread-resource-pad)" : null].filter(Boolean));
};
const textOf = (el) => norm(el.textContent).slice(0, 120);

const detectors = {
  userBubble: '[data-user-message-bubble]',
  assistantMarkdown: '._markdownContent_lzkx4_60',
  codeBlock: '._codeBlock_lzkx4_364',
  resourceCard: '[class*="thread-resource-card-row-padding-x"], [class*="token-dropdown-background"]',
  diffRow: '[class*="thread-diff-virtualized"]',
  inlineMention: '[data-file-reference], [class*="inline-mention-brand-aware"]',
};

const report = { inputs: args, blockKinds: {}, collapsible: {}, displayTexts: {}, indent: {} };

for (const [kind, sel] of Object.entries(detectors)) {
  const nodes = root.querySelectorAll(sel);
  const sample = nodes.slice(0, 12).map((n) => ({
    cls: uniq((n.getAttribute("class") || "").split(/\s+/)).filter(Boolean).slice(0, 18),
    pad: padOf(n.getAttribute("class")),
    text: textOf(n),
  }));
  report.blockKinds[kind] = {
    count: nodes.length,
    sampleClasses: uniq(sample.flatMap((s) => s.cls)).slice(0, 30),
    padding: uniq(sample.flatMap((s) => s.pad)),
    sampleText: uniq(sample.map((s) => s.text).filter(Boolean)).slice(0, 5),
  };
}

const expanded = root.querySelectorAll("[aria-expanded]");
report.collapsible = {
  count: expanded.length,
  sample: expanded.slice(0, 8).map((n) => {
    const btn = n.tagName === "BUTTON" ? n : n.querySelector("button") || n;
    return {
      expanded: n.getAttribute("aria-expanded"),
      text: textOf(n),
      cls: uniq((btn.getAttribute("class") || "").split(/\s+/)).filter(Boolean).slice(0, 12),
    };
  }),
};

const allText = norm(root.textContent);
const workedFor = uniq((allText.match(/Worked for [0-9hms ]+/g) || [])).slice(0, 6);
const workingFor = uniq((allText.match(/Working( for [0-9hms ]+)?/g) || [])).slice(0, 4);
const actionLabels = uniq(
  root.querySelectorAll("span, div, button")
    .map((n) => textOf(n))
    .filter((t) => /^(Ran|Edited|Searched|Read|Wrote|Created|Applied)\b/i.test(t))
).slice(0, 16);
report.displayTexts = { workedFor, workingFor, actionLabels };

const contentNodes = root.querySelectorAll(
  '[data-user-message-bubble], ._markdownContent_lzkx4_60, [class*="thread-resource-card"], [class*="thread-diff-virtualized"]'
);
const indentClasses = {};
for (const n of contentNodes) {
  for (const c of (n.getAttribute("class") || "").split(/\s+/)) {
    if (/^(pl|ps|px)-/.test(c)) indentClasses[c] = (indentClasses[c] || 0) + 1;
  }
}
report.indent = Object.entries(indentClasses).sort((a, b) => b[1] - a[1]).slice(0, 20);

const recs = JSON.parse(readFileSync(args.json, "utf8"));
const records = Array.isArray(recs) ? recs : recs.records || [];
const jsonTypeCounts = {};
for (const r of records) {
  const t = r.type === "response_item" ? "ri:" + (r.payload && r.payload.type || "?") : r.type === "event_msg" ? "ev:" + (r.payload && r.payload.type || "?") : r.type;
  jsonTypeCounts[t] = (jsonTypeCounts[t] || 0) + 1;
}
report.jsonCrossRef = { recordTypeCounts: jsonTypeCounts, totalRecords: records.length };

writeFileSync(args.out, JSON.stringify(report, null, 2));
console.log("wrote", args.out);
console.log("blockKinds:", Object.fromEntries(Object.entries(report.blockKinds).map(([k, v]) => [k, v.count])));
console.log("collapsible(aria-expanded):", report.collapsible.count);
console.log("indent:", report.indent.map((x) => x.join("=")).join(", "));
console.log("displayTexts:", JSON.stringify(report.displayTexts));
