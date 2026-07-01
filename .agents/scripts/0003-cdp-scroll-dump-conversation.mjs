#!/usr/bin/env node
// Scroll a Codex CDP page through the conversation pane and dump unique visible chunks as HTML.
// Usage:
//   node .agents/scripts/0003-cdp-scroll-dump-conversation.mjs --inspect
//   node .agents/scripts/0003-cdp-scroll-dump-conversation.mjs --out .agents/artifacts/0012-codex-conversation-scroll-dump.html

import { writeFile } from "node:fs/promises";

const args = process.argv.slice(2);
const getArg = (name, fallback = "") => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] || fallback : fallback;
};
const hasArg = (name) => args.includes(name);

const cdpUrl = getArg("--cdp", process.env.CODEX_CDP_URL || "http://127.0.0.1:9222");
const outPath = getArg("--out", ".agents/artifacts/0012-codex-conversation-scroll-dump.html");
const inspect = hasArg("--inspect");
const maxSteps = Number(getArg("--max-steps", "260"));
const settleMs = Number(getArg("--settle-ms", "180"));
const startNeedle = getArg("--start", "check ~/stuff/codex");
const endNeedle = getArg("--end", "Updated the conversation sidebar");

async function collectCss(page) {
  return await page.evaluate(async () => {
    const css = [];
    for (const sheet of Array.from(document.styleSheets)) {
      try {
        const text = Array.from(sheet.cssRules || []).map((rule) => rule.cssText).join("\n");
        if (text) css.push(`/* ${sheet.href || "inline stylesheet"} */\n${text}`);
      } catch {
        if (sheet.href) {
          try {
            const response = await fetch(sheet.href);
            if (response.ok) css.push(`/* ${sheet.href} */\n${await response.text()}`);
          } catch {}
        }
      }
    }
    for (const style of Array.from(document.querySelectorAll("style"))) {
      if (style.textContent?.trim()) css.push(`/* inline style element */\n${style.textContent}`);
    }
    return Array.from(new Set(css));
  });
}

async function getScrollableCandidates(page) {
  return await page.evaluate(() => {
    const visible = (el) => {
      const rect = el.getBoundingClientRect();
      const style = getComputedStyle(el);
      return rect.width > 120 && rect.height > 120 && style.display !== "none" && style.visibility !== "hidden";
    };
    return Array.from(document.querySelectorAll("body, body *"))
      .map((el, index) => {
        const rect = el.getBoundingClientRect();
        const style = getComputedStyle(el);
        return {
          index,
          tag: el.tagName.toLowerCase(),
          role: el.getAttribute("role") || "",
          aria: el.getAttribute("aria-label") || "",
          className: String(el.getAttribute("class") || "").slice(0, 160),
          scrollTop: Math.round(el.scrollTop),
          scrollHeight: Math.round(el.scrollHeight),
          clientHeight: Math.round(el.clientHeight),
          rect: { x: Math.round(rect.x), y: Math.round(rect.y), w: Math.round(rect.width), h: Math.round(rect.height) },
          overflowY: style.overflowY,
          text: String(el.textContent || "").replace(/\s+/g, " ").slice(0, 220),
        };
      })
      .filter((item) => item.scrollHeight > item.clientHeight + 80 && item.clientHeight > 100)
      .sort((a, b) => (b.scrollHeight - b.clientHeight) - (a.scrollHeight - a.clientHeight))
      .slice(0, 30);
  });
}

async function selectScroller(page, candidates) {
  if (!candidates.length) return -1;
  const best = candidates.find((item) =>
    item.text.includes("Codex Dioxus UI") ||
    item.text.includes("Updated the conversation sidebar") ||
    item.className.includes("overflow") ||
    item.overflowY === "auto" ||
    item.overflowY === "scroll"
  ) || candidates[0];
  return best.index;
}

async function getChunk(page, scrollerIndex) {
  return await page.evaluate(({ scrollerIndex }) => {
    const all = Array.from(document.querySelectorAll("body, body *"));
    const scroller = all[scrollerIndex] || document.scrollingElement || document.documentElement;
    const rootRect = scroller.getBoundingClientRect();
    const viewportText = String(scroller.textContent || "").replace(/\s+/g, " ").trim();

    const visibleChildren = Array.from(scroller.querySelectorAll("*"))
      .filter((el) => {
        const rect = el.getBoundingClientRect();
        if (rect.width < 40 || rect.height < 10) return false;
        if (rect.bottom < rootRect.top || rect.top > rootRect.bottom) return false;
        const text = String(el.textContent || "").trim();
        if (!text) return false;
        const style = getComputedStyle(el);
        return style.visibility !== "hidden" && style.display !== "none";
      });

    let conversation = null;
    for (const el of visibleChildren) {
      const text = String(el.textContent || "").replace(/\s+/g, " ").trim();
      if (
        text.length > 200 &&
        !text.includes("Projects") &&
        !text.includes("Environment") &&
        !text.includes("Sources") &&
        !text.includes("New chat") &&
        !text.includes("Scheduled")
      ) {
        const rect = el.getBoundingClientRect();
        if (!conversation || (rect.width > conversation.rect.w && rect.height > 80)) {
          conversation = { el, rect: { w: rect.width, h: rect.height } };
        }
      }
    }

    const target = conversation?.el || scroller;
    const clone = target.cloneNode(true);
    clone.querySelectorAll("script, style, link, textarea, input").forEach((node) => node.remove());
    clone.querySelectorAll("[contenteditable='true']").forEach((node) => node.removeAttribute("contenteditable"));
    const text = String(clone.textContent || "").replace(/\s+/g, " ").trim();
    return {
      html: clone.outerHTML,
      text,
      key: text.slice(0, 180) + "::" + text.slice(-180),
      scrollTop: Math.round(scroller.scrollTop),
      scrollHeight: Math.round(scroller.scrollHeight),
      clientHeight: Math.round(scroller.clientHeight),
      foundStart: text.includes("check ~/stuff/codex"),
      foundEnd: text.includes("Updated the conversation sidebar"),
    };
  }, { scrollerIndex });
}

async function scrollTo(page, scrollerIndex, top) {
  await page.evaluate(({ scrollerIndex, top }) => {
    const all = Array.from(document.querySelectorAll("body, body *"));
    const scroller = all[scrollerIndex] || document.scrollingElement || document.documentElement;
    scroller.scrollTop = top;
  }, { scrollerIndex, top });
  await page.waitForTimeout(settleMs);
}

async function wheelAtScroller(page, scrollerIndex, deltaY, repeats = 1) {
  const point = await page.evaluate(({ scrollerIndex }) => {
    const all = Array.from(document.querySelectorAll("body, body *"));
    const scroller = all[scrollerIndex] || document.scrollingElement || document.documentElement;
    const rect = scroller.getBoundingClientRect();
    return { x: Math.round(rect.left + Math.min(rect.width - 20, Math.max(20, rect.width / 2))), y: Math.round(rect.top + Math.min(rect.height - 20, Math.max(20, rect.height / 2))) };
  }, { scrollerIndex });
  await page.mouse.move(point.x, point.y);
  for (let i = 0; i < repeats; i += 1) {
    await page.mouse.wheel(0, deltaY);
    await page.waitForTimeout(settleMs);
  }
}

async function seekBoundary(page, scrollerIndex, direction, limit = 180) {
  const delta = direction === "up" ? -900 : 900;
  let previousKey = "";
  let stable = 0;
  for (let i = 0; i < limit; i += 1) {
    const chunk = await getChunk(page, scrollerIndex);
    const key = `${chunk.scrollTop}:${chunk.key}`;
    if (key === previousKey) stable += 1;
    else stable = 0;
    if (stable >= 6) return chunk;
    previousKey = key;
    await wheelAtScroller(page, scrollerIndex, delta, 1);
  }
  return await getChunk(page, scrollerIndex);
}

function pageHtml(chunks, styles, meta) {
  const body = chunks.map((chunk, index) => `
    <section class="codex-dump-chunk" data-scroll-top="${chunk.scrollTop}" data-index="${index}">
      ${chunk.html}
    </section>`).join("\n");
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Codex Conversation Scroll Dump</title>
  <style>
    html, body { margin: 0; min-height: 100%; background: #212121; color: #ececec; }
    body { overflow: auto; }
    .codex-dump-root { max-width: 920px; margin: 0 auto; padding: 32px 24px; }
    .codex-dump-chunk { display: contents; }
${styles.join("\n\n")}
  </style>
</head>
<body>
  <!-- source: ${meta.url} -->
  <!-- title: ${meta.title} -->
  <!-- chunks: ${chunks.length} -->
  <main class="codex-dump-root">
${body}
  </main>
</body>
</html>
`;
}

const { chromium } = await import("playwright");
const browser = await chromium.connectOverCDP(cdpUrl);
const pages = browser.contexts().flatMap((context) => context.pages());
const page = pages.find((candidate) => candidate.url().includes("5175") || candidate.url().includes("codex")) || pages[0];
if (!page) throw new Error("No CDP page found.");
await page.waitForLoadState("domcontentloaded").catch(() => {});

const candidates = await getScrollableCandidates(page);
if (inspect) {
  console.log(JSON.stringify({ cdpUrl, url: page.url(), title: await page.title().catch(() => ""), candidates }, null, 2));
  await browser.close();
  process.exit(0);
}

const scrollerIndex = await selectScroller(page, candidates);
if (scrollerIndex < 0) throw new Error("No scrollable candidate found.");

await seekBoundary(page, scrollerIndex, "up");
const chunks = [];
const seen = new Set();
let foundStart = false;
let foundEnd = false;

for (let step = 0; step < maxSteps; step += 1) {
  const chunk = await getChunk(page, scrollerIndex);
  foundStart ||= chunk.text.includes(startNeedle);
  foundEnd ||= chunk.text.includes(endNeedle);
  if (!seen.has(chunk.key) && chunk.text.length > 80) {
    seen.add(chunk.key);
    chunks.push(chunk);
  }
  const previousKey = chunk.key;
  await wheelAtScroller(page, scrollerIndex, Math.max(500, Math.round(chunk.clientHeight * 0.72)), 1);
  const next = await getChunk(page, scrollerIndex);
  if (next.key === previousKey && Math.abs(next.scrollTop - chunk.scrollTop) < 8) break;
}

const styles = await collectCss(page);
const html = pageHtml(chunks, styles, { url: page.url(), title: await page.title().catch(() => "") });
await writeFile(outPath, html, "utf8");

console.log(JSON.stringify({
  outPath,
  cdpUrl,
  url: page.url(),
  title: await page.title().catch(() => ""),
  scrollerIndex,
  candidates: candidates.slice(0, 5),
  chunks: chunks.length,
  foundStart,
  foundEnd,
  styleBlocks: styles.length,
  bytes: Buffer.byteLength(html),
  firstText: chunks[0]?.text.slice(0, 220) || "",
  lastText: chunks.at(-1)?.text.slice(-260) || "",
}, null, 2));

await browser.close();
