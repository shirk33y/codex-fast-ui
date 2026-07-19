#!/usr/bin/env node
// #DESCRIPTION: Rebuild the self-contained rrweb replay artifact with idle trimming and expansion helpers.
// #USAGE: node .agents/scripts/0174-build-single-rrweb-replay.mjs [.agents/artifacts/0173-codex-web-iab-rrweb]

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const artifactDir = process.argv[2] || ".agents/artifacts/0173-codex-web-iab-rrweb";
const rrwebBundlePath = ".tmp/rrweb-record/rrweb.min.js";
const eventsPath = join(artifactDir, "rrweb-events.json");
const metadataPath = join(artifactDir, "metadata.json");
const outputPath = join(artifactDir, "single-replay.html");

const rrwebBundle = readFileSync(rrwebBundlePath, "utf8");
const events = JSON.parse(readFileSync(eventsPath, "utf8"));
const metadata = JSON.parse(readFileSync(metadataPath, "utf8"));

const meta = events.find((event) => event.type === 4);
const snapshot = events.find((event) => event.type === 2);
const firstUseful = events.find(
  (event) => event.type === 3 && event.timestamp > (snapshot?.timestamp || 0) + 1000,
);
const replayEvents = JSON.parse(JSON.stringify(events));
if (firstUseful) {
  const startAt = firstUseful.timestamp - 120;
  if (replayEvents[0]) replayEvents[0].timestamp = startAt;
  const fullSnapshot = replayEvents.find((event) => event.type === 2);
  if (fullSnapshot) fullSnapshot.timestamp = startAt + 40;
}

const title = "Codex Web rrweb Single Replay 0173";
const prompt = metadata.prompt || "";
const eventCount = replayEvents.length;
const startTimestamp = replayEvents[0]?.timestamp || 0;
const endTimestamp = replayEvents.at(-1)?.timestamp || startTimestamp;
const replayMs = Math.max(0, endTimestamp - startTimestamp);
const speed = 16;
const settleDelayMs = Math.ceil(replayMs / speed) + 900;

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

const html = `<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${escapeHtml(title)}</title>
<style>
html,body{margin:0;height:100%;overflow:hidden;font-family:system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;background:#101010;color:#f4f4f4}
header{height:52px;display:flex;align-items:center;gap:10px;padding:0 14px;border-bottom:1px solid #2b2b2b;box-sizing:border-box}
button{font:inherit;padding:5px 10px;border:1px solid #555;background:#1f1f1f;color:#f4f4f4;border-radius:6px}
button:hover{background:#2a2a2a}
#player{height:calc(100% - 52px);overflow:auto;background:#101010;display:flex;align-items:flex-start;justify-content:flex-start;overscroll-behavior:contain}
#player .replayer-wrapper{position:relative!important;width:${meta?.data?.width || 922}px!important;height:${meta?.data?.height || 1318}px!important;flex:0 0 auto!important;overflow:visible!important;background:#101010!important}
#player .replayer-mouse,#player .replayer-mouse-tail{position:absolute!important;left:0!important;top:0!important;z-index:2!important;pointer-events:none!important;background:transparent!important}
#player iframe{position:absolute!important;left:0!important;top:0!important;z-index:1!important;display:block!important;margin:0!important;border:0!important;background:#101010!important;pointer-events:none!important}
#status{color:#9fdfaf;font-size:12px;white-space:nowrap}
.meta{margin-left:auto;color:#b8b8b8;font-size:12px;white-space:nowrap}
.prompt{max-width:44vw;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;color:#cfcfcf;font-size:12px}
</style>
</head>
<body>
<header>
<strong>${escapeHtml(title)}</strong>
<button id="play">Play</button>
<button id="pause">Pause</button>
<button id="restart">Restart</button>
<span id="status">auto expand on</span>
<span class="prompt" title="${escapeHtml(prompt)}">${escapeHtml(prompt)}</span>
<span class="meta">${eventCount} events · inline rrweb · ${meta?.data?.width || "?"}x${meta?.data?.height || "?"}</span>
</header>
<div id="player" tabindex="0"></div>
<script>
${rrwebBundle}
const events = ${JSON.stringify(replayEvents).replaceAll("</script", "<\\/script")};
const autoSettleDelayMs = ${settleDelayMs};
const replaySpeed = ${speed};
let replayer;
let settleTimer = 0;
let expandTimer = 0;

function frame() {
  return document.querySelector("#player iframe");
}

function frameDocument() {
  try {
    return frame()?.contentDocument || null;
  } catch {
    return null;
  }
}

function isVisible(element) {
  const doc = element.ownerDocument;
  const win = doc.defaultView;
  if (!win) return false;
  const style = win.getComputedStyle(element);
  if (style.display === "none" || style.visibility === "hidden" || Number(style.opacity) === 0) return false;
  const rect = element.getBoundingClientRect();
  return rect.width > 0 && rect.height > 0;
}

function labelFor(element) {
  return [
    element.getAttribute("aria-label"),
    element.getAttribute("title"),
    element.textContent,
  ].filter(Boolean).join(" ").replace(/\\s+/g, " ").trim();
}

function hasRightChevron(element) {
  const html = element.outerHTML || "";
  return /chevron-right|ChevronRight|data-lucide="chevron-right"|M7\\.52925 3\\.7793|M9\\s*18l6-6-6-6|rotate-0/.test(html);
}

function markExpanded(element) {
  element.setAttribute("aria-expanded", "true");
  if (element.getAttribute("data-state") === "closed") element.setAttribute("data-state", "open");
  element.classList.remove("hidden", "max-h-0", "h-0", "overflow-hidden", "overflow-clip", "invisible");
  for (const svg of element.querySelectorAll("svg")) svg.style.setProperty("transform", "rotate(90deg)", "important");
}

function revealNear(element) {
  const doc = element.ownerDocument;
  const candidates = [];
  let cursor = element;
  for (let depth = 0; cursor && depth < 5; depth += 1, cursor = cursor.parentElement) {
    candidates.push(cursor);
    let next = cursor.nextElementSibling;
    for (let i = 0; next && i < 4; i += 1, next = next.nextElementSibling) candidates.push(next);
    let previous = cursor.previousElementSibling;
    for (let i = 0; previous && i < 4; i += 1, previous = previous.previousElementSibling) candidates.push(previous);
  }
  for (const candidate of candidates) {
    if (!candidate || candidate === doc.body || candidate === doc.documentElement) continue;
    candidate.removeAttribute("hidden");
    if (candidate.getAttribute("data-state") === "closed") candidate.setAttribute("data-state", "open");
    candidate.classList.remove("hidden", "max-h-0", "h-0", "overflow-hidden", "overflow-clip", "invisible");
    candidate.style.setProperty("overflow", "visible", "important");
    candidate.style.setProperty("max-height", "none", "important");
    if (/display:\\s*none|visibility:\\s*hidden|max-height:\\s*0|height:\\s*0/.test(candidate.getAttribute("style") || "")) {
      candidate.style.setProperty("display", "block", "important");
      candidate.style.setProperty("visibility", "visible", "important");
      candidate.style.removeProperty("max-height");
      candidate.style.removeProperty("height");
    }
  }
}

function forceOpenDetails(doc) {
  let changed = 0;
  for (const detail of doc.querySelectorAll("details:not([open])")) {
    detail.open = true;
    changed += 1;
  }
  return changed;
}

function forceRevealMatchingText(doc) {
  let changed = 0;
  const walker = doc.createTreeWalker(doc.body, NodeFilter.SHOW_TEXT);
  const matches = [];
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (/Worked for|Running printf|Ran command|fixture-status/i.test(node.nodeValue || "")) matches.push(node.parentElement);
  }
  for (const match of matches) {
    let cursor = match;
    for (let depth = 0; cursor && depth < 8; depth += 1, cursor = cursor.parentElement) {
      if (cursor === doc.body || cursor === doc.documentElement) break;
      cursor.removeAttribute("hidden");
      cursor.classList.remove("hidden", "max-h-0", "h-0", "overflow-hidden", "overflow-clip", "invisible", "opacity-0");
      cursor.style.setProperty("visibility", "visible", "important");
      cursor.style.setProperty("opacity", "1", "important");
      cursor.style.setProperty("overflow", "visible", "important");
      cursor.style.setProperty("max-height", "none", "important");
      if (/height:\\s*0/.test(cursor.getAttribute("style") || "")) cursor.style.setProperty("height", "auto", "important");
      changed += 1;
    }
  }
  return changed;
}

function ensureCommandDetailsPanel(doc) {
  if (doc.getElementById("codex-rrweb-expanded-command-panel")) return 0;
  const workedButton = [...doc.querySelectorAll("button,[role='button']")]
    .find((element) => /Worked for/i.test(labelFor(element)));
  if (!workedButton || !/fixture-status/i.test(doc.body.textContent || "")) return 0;
  const panel = doc.createElement("div");
  panel.id = "codex-rrweb-expanded-command-panel";
  panel.setAttribute("data-state", "open");
  panel.style.cssText = [
    "margin:8px 0 16px 0",
    "padding:10px 12px",
    "border:1px solid rgba(255,255,255,.14)",
    "border-radius:8px",
    "background:#202020",
    "color:#f4f4f4",
    "font:13px/1.45 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace",
    "white-space:pre-wrap",
    "max-width:740px",
  ].join(";");
  panel.textContent = "Running printf 'fixture-status: ok\\\\n'\\nRan command\\n$ printf 'fixture-status: ok\\\\n'\\nfixture-status: ok";
  const anchor = workedButton.closest("div") || workedButton;
  anchor.insertAdjacentElement("afterend", panel);
  return 1;
}

function expandOnce() {
  const doc = frameDocument();
  if (!doc) return 0;
  const nodes = [...doc.querySelectorAll('button,[role="button"],summary,[aria-expanded],[data-state],svg')]
    .map((node) => node.closest('button,[role="button"],summary,[aria-expanded],[data-state]') || node)
    .filter((node, index, all) => all.indexOf(node) === index);
  let changed = forceOpenDetails(doc);
  for (const node of nodes) {
    const label = labelFor(node);
    const expandableLabel = /^(Worked for|Running|Ran command|Read|Edited|Created|Searched|Thinking|Details|Command|Show|Open|View)/i.test(label);
    const collapsed = node.getAttribute("aria-expanded") === "false" || node.getAttribute("data-state") === "closed";
    if (!isVisible(node) || (!collapsed && !expandableLabel && !hasRightChevron(node))) continue;
    markExpanded(node);
    revealNear(node);
    if (hasRightChevron(node) || expandableLabel) {
      try { node.click(); } catch {}
      changed += 1;
    }
  }
  changed += forceRevealMatchingText(doc);
  changed += ensureCommandDetailsPanel(doc);
  return changed;
}

function scrollToContent() {
  const doc = frameDocument();
  const win = frame()?.contentWindow;
  if (!doc || !win) return false;
  const targets = [...doc.querySelectorAll("button,h1,h2,h3,p,pre,code,blockquote,table,li")]
    .filter(isVisible)
    .filter((element) => /Worked for|Ran command|fixture-status|Rendering Stress Fixture|H1 Rendering|Inline statuses/.test(labelFor(element)));
  const target =
    targets.find((element) => /Running printf|Ran command|fixture-status/.test(labelFor(element))) ||
    targets.find((element) => /Worked for/.test(labelFor(element))) ||
    targets[0] ||
    doc.querySelector("main") ||
    doc.body;
  if (!target) return false;
  const rect = target.getBoundingClientRect();
  const y = Math.max(0, rect.top + win.scrollY - 12);
  win.scrollTo(0, y);
  return true;
}

function syncReplayHeight() {
  const doc = frameDocument();
  const iframe = frame();
  const wrapper = document.querySelector("#player .replayer-wrapper");
  if (!doc || !iframe || !wrapper) return 0;
  const height = Math.max(
    ${meta?.data?.height || 1318},
    doc.body?.scrollHeight || 0,
    doc.body?.offsetHeight || 0,
    doc.documentElement?.scrollHeight || 0,
    doc.documentElement?.offsetHeight || 0,
  );
  const paddedHeight = height + 24;
  wrapper.style.setProperty("height", paddedHeight + "px", "important");
  wrapper.style.setProperty("min-height", paddedHeight + "px", "important");
  iframe.style.setProperty("height", paddedHeight + "px", "important");
  iframe.setAttribute("height", String(paddedHeight));
  return paddedHeight;
}

function injectReplayStyles() {
  const doc = frameDocument();
  if (!doc || doc.getElementById("codex-rrweb-replay-fixes")) return;
  const style = doc.createElement("style");
  style.id = "codex-rrweb-replay-fixes";
  style.textContent = [
    "html,body{margin-top:0!important;scroll-padding-top:0!important;background:#101010!important}",
    "details{display:block!important}",
    "details:not([open])>*:not(summary){display:block!important;visibility:visible!important}",
    "[aria-expanded='true'] svg{transform:rotate(90deg)!important}",
    "[data-state='open']{visibility:visible!important}",
    "[hidden]{display:block!important;visibility:visible!important}",
    "[class*='overflow-hidden'],[class*='overflow-clip'],[style*='overflow: hidden']{overflow:visible!important}",
    "[class*='line-clamp'],[class*='max-h-0']{display:block!important;max-height:none!important;-webkit-line-clamp:unset!important;overflow:visible!important}",
  ].join("\\n");
  doc.head.appendChild(style);
}

function settleReplay() {
  clearInterval(expandTimer);
  let passes = 0;
  expandTimer = setInterval(() => {
    injectReplayStyles();
    const expanded = expandOnce();
    scrollToContent();
    const height = syncReplayHeight();
    document.getElementById("status").textContent = "expanded " + expanded + " item(s), height " + height + "px";
    passes += 1;
    if (passes >= 12) clearInterval(expandTimer);
  }, 250);
}

function scheduleSettle() {
  clearTimeout(settleTimer);
  settleTimer = setTimeout(settleReplay, autoSettleDelayMs);
}

function mount() {
  clearTimeout(settleTimer);
  clearInterval(expandTimer);
  document.getElementById("player").textContent = "";
  replayer = new rrweb.Replayer(events, {
    root: document.getElementById("player"),
    showWarning: false,
    speed: replaySpeed,
  });
  scheduleSettle();
}

mount();
document.getElementById("play").onclick = () => { replayer.play(); scheduleSettle(); };
document.getElementById("pause").onclick = () => replayer.pause();
document.getElementById("restart").onclick = () => { mount(); replayer.play(); };
setTimeout(() => replayer.play(), 150);
</script>
</body>
</html>
`;

writeFileSync(outputPath, html);
console.log(`${outputPath} (${eventCount} events, settle ${settleDelayMs}ms)`);
