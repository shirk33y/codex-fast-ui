#!/usr/bin/env node
//DESCRIPTION: Plan and compare approval-gated file-change diff DOM captures without starting a browser.
//USAGE: node .agents/scripts/0150-file-change-diff-capture-compare.mjs --plan | --desktop-html PATH --fast-ui-html PATH [--json PATH] [--md PATH]
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

const args = parseArgs(process.argv.slice(2));

if (args.plan || (!args["desktop-html"] && !args["fast-ui-html"])) {
  const plan = renderPlan();
  console.log(plan);
  if (args.md) {
    writeFileSync(path.resolve(args.md), plan);
  }
  process.exit(0);
}

if (!args["desktop-html"] || !args["fast-ui-html"]) {
  throw new Error("provide both --desktop-html and --fast-ui-html, or use --plan");
}

const desktopPath = path.resolve(args["desktop-html"]);
const fastUiPath = path.resolve(args["fast-ui-html"]);
const report = compareCaptures({
  desktopPath,
  fastUiPath,
  desktopHtml: readFileSync(desktopPath, "utf8"),
  fastUiHtml: readFileSync(fastUiPath, "utf8"),
});
const markdown = renderMarkdown(report);

if (args.json) {
  writeFileSync(path.resolve(args.json), `${JSON.stringify(report, null, 2)}\n`);
}
if (args.md) {
  writeFileSync(path.resolve(args.md), markdown);
}
console.log(markdown);

function compareCaptures({ desktopPath, fastUiPath, desktopHtml, fastUiHtml }) {
  const desktop = summarize("desktop", desktopHtml);
  const fastUi = summarize("fast-ui", fastUiHtml);
  const mismatches = [];

  for (const metric of [
    "undoLabels",
    "reviewLabels",
    "detailsLabels",
    "diffStats",
    "diffHunks",
    "documentCards",
    "fileChangeLabels",
  ]) {
    if (desktop[metric] !== fastUi[metric]) {
      mismatches.push({
        metric,
        desktop: desktop[metric],
        fast_ui: fastUi[metric],
      });
    }
  }

  const spacingDelta = Math.abs(desktop.diffContainerClassCount - fastUi.diffContainerClassCount);
  if (spacingDelta > 6) {
    mismatches.push({
      metric: "diffContainerClassCount",
      desktop: desktop.diffContainerClassCount,
      fast_ui: fastUi.diffContainerClassCount,
    });
  }

  return {
    inputs: {
      desktop_html: desktopPath,
      fast_ui_html: fastUiPath,
    },
    approval_gate: {
      rule_id: "file_change_diff",
      required_evidence: "Desktop/browser capture",
      note: "This script compares existing dumps only; it does not start dev server, E2E, or agent-browser.",
    },
    summaries: {
      desktop,
      fast_ui: fastUi,
    },
    status: mismatches.length === 0 ? "matched" : "review",
    mismatches,
  };
}

function summarize(label, html) {
  const normalized = html.replace(/\s+/g, " ").trim();
  const diffishFragments = [
    ...normalized.matchAll(/.{0,120}(?:Undo|Review|Details|diff|patch|Created|Edited|Document).{0,120}/gi),
  ].map((match) => match[0]);
  const classNames = [
    ...normalized.matchAll(/class=["']([^"']*(?:diff|patch|file|resource|border|gap|px-|py-|rounded)[^"']*)["']/gi),
  ].map((match) => match[1]);

  return {
    label,
    bytes: Buffer.byteLength(html),
    undoLabels: count(normalized, /\bUndo\b/g),
    reviewLabels: count(normalized, /\bReview\b/g),
    detailsLabels: count(normalized, /\bDetails\b/g),
    diffStats: count(normalized, /[+]\d+\s+[-]\d+|[-]\d+\s+[+]\d+/g),
    diffHunks: count(normalized, /@@|---\s+a\/|\+\+\+\s+b\/|&commat;&commat;/g),
    documentCards: count(normalized, /Document\s*(?:\u00b7|\u2022)|resource-card|thread-resource/gi),
    fileChangeLabels: count(normalized, /\b(?:Created|Edited)\s+\d+\s+file|File changes/gi),
    diffContainerClassCount: classNames.length,
    sample: diffishFragments.slice(0, 6),
  };
}

function renderPlan() {
  return `# File Change Diff Capture Plan

This script is safe to run now: it does not start a dev server, browser, E2E, or agent-browser.

Approval gate:
- rule: file_change_diff
- required evidence: Desktop/browser capture
- reason: project rules require explicit approval before browser E2E, app-browser capture, or dev server work

After approval, collect two DOM dumps:
- Desktop/codex-web dump for a thread containing a file-change diff.
- fast-ui dump for the same semantic fixture or equivalent rendered thread.

Then compare existing dumps:

\`\`\`sh
node .agents/scripts/0150-file-change-diff-capture-compare.mjs \\
  --desktop-html .agents/artifacts/<id>/desktop-file-change.html \\
  --fast-ui-html .agents/artifacts/<id>/fast-ui-file-change.html \\
  --json .agents/artifacts/<id>/file-change-diff-compare.json \\
  --md .agents/artifacts/<id>/file-change-diff-compare.md
\`\`\`

Measured signals:
- Undo / Review / Details labels
- diff stats and hunk markers
- document/resource card labels
- file-change summary labels
- coarse diff container class/spacing signal
`;
}

function renderMarkdown(report) {
  const lines = [];
  lines.push("# File Change Diff Capture Compare");
  lines.push("");
  lines.push("## Inputs");
  lines.push(`- desktop: ${report.inputs.desktop_html}`);
  lines.push(`- fast-ui: ${report.inputs.fast_ui_html}`);
  lines.push("");
  lines.push("## Status");
  lines.push(`- ${report.status}`);
  lines.push("");
  lines.push("## Summaries");
  for (const summary of [report.summaries.desktop, report.summaries.fast_ui]) {
    lines.push(`- ${summary.label}: bytes=${summary.bytes}, Undo=${summary.undoLabels}, Review=${summary.reviewLabels}, Details=${summary.detailsLabels}, diffStats=${summary.diffStats}, diffHunks=${summary.diffHunks}, documentCards=${summary.documentCards}, fileChangeLabels=${summary.fileChangeLabels}`);
  }
  lines.push("");
  lines.push("## Mismatches");
  if (report.mismatches.length === 0) {
    lines.push("- none");
  } else {
    for (const mismatch of report.mismatches) {
      lines.push(`- ${mismatch.metric}: desktop=${mismatch.desktop}, fast-ui=${mismatch.fast_ui}`);
    }
  }
  lines.push("");
  lines.push("## Samples");
  for (const summary of [report.summaries.desktop, report.summaries.fast_ui]) {
    lines.push(`- ${summary.label}:`);
    for (const sample of summary.sample) {
      lines.push(`  - ${sample.slice(0, 240)}`);
    }
  }
  lines.push("");
  return `${lines.join("\n")}\n`;
}

function count(value, pattern) {
  return (value.match(pattern) || []).length;
}

function parseArgs(argv) {
  const parsed = {};
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    if (!arg.startsWith("--")) {
      throw new Error(`unexpected argument: ${arg}`);
    }
    const key = arg.slice(2);
    if (key === "plan") {
      parsed[key] = true;
      continue;
    }
    const value = argv[index + 1];
    if (!value || value.startsWith("--")) {
      throw new Error(`missing value for ${arg}`);
    }
    parsed[key] = value;
    index += 1;
  }
  return parsed;
}
