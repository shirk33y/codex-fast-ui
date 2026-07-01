#!/usr/bin/env node
// Export only the visible Codex conversation pane from a CDP page.
// Usage:
//   node .agents/scripts/0002-cdp-export-conversation-only.mjs --out docs/codex-conversation-only.html

import { writeFile } from "node:fs/promises";

const args = process.argv.slice(2);
const getArg = (name, fallback = "") => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] || fallback : fallback;
};

const outPath = getArg("--out", "docs/codex-conversation-only.html");
const cdpUrl = getArg("--cdp", process.env.CODEX_CDP_URL || "http://127.0.0.1:9222");
const startText = getArg("--start", "check ~/stuff/codex, use ~/bin/-cmm");
const endText = getArg("--end", "Updated the conversation sidebar");

async function collectPageCss(page) {
  return await page.evaluate(async () => {
    const css = [];
    for (const sheet of Array.from(document.styleSheets)) {
      try {
        const rules = Array.from(sheet.cssRules || []).map((rule) => rule.cssText).join("\n");
        if (rules) css.push(`/* ${sheet.href || "inline stylesheet"} */\n${rules}`);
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

function standaloneHtml(bodyHtml, styles, meta) {
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Codex Conversation Only</title>
  <style>
    html, body { margin: 0; min-height: 100%; background: #212121; }
    body { overflow: auto; }
    .conversation-export-root { min-height: 100vh; box-sizing: border-box; }
${styles.join("\n\n")}
  </style>
</head>
<body>
  <!-- source: ${meta.url} -->
  <!-- title: ${meta.title} -->
  <main class="conversation-export-root">
${bodyHtml}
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

const result = await page.evaluate(({ startText, endText }) => {
  const visible = (el) => {
    const style = getComputedStyle(el);
    const rect = el.getBoundingClientRect();
    return style.display !== "none" && style.visibility !== "hidden" && rect.width > 0 && rect.height > 0;
  };
  const textNodes = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode;
    const text = node.textContent || "";
    if (text.trim()) textNodes.push(node);
  }
  const findNode = (needle) => textNodes.find((node) => (node.textContent || "").includes(needle));
  const startNode = findNode(startText);
  const endNode = findNode(endText);
  if (!startNode) throw new Error(`Start text not found: ${startText}`);
  if (!endNode) throw new Error(`End text not found: ${endText}`);

  const ancestorChain = (node) => {
    const chain = [];
    let current = node.parentElement;
    while (current && current !== document.body) {
      chain.push(current);
      current = current.parentElement;
    }
    return chain;
  };
  const startAncestors = ancestorChain(startNode);
  const endAncestors = new Set(ancestorChain(endNode));
  const common = startAncestors.find((el) => endAncestors.has(el));
  if (!common) throw new Error("No common conversation ancestor found.");

  let candidate = common;
  const badChrome = ["Projects", "Plugins", "Scheduled", "Sources", "Environment"];
  while (candidate && badChrome.some((word) => candidate.textContent?.includes(word))) {
    const children = Array.from(candidate.children).filter(visible);
    const next = children.find((child) =>
      child.textContent?.includes(startText) &&
      child.textContent?.includes(endText) &&
      !badChrome.some((word) => child.textContent?.includes(word))
    );
    if (!next) break;
    candidate = next;
  }

  const clone = candidate.cloneNode(true);
  clone.querySelectorAll("script, style, link[rel='stylesheet']").forEach((node) => node.remove());
  clone.querySelectorAll("[contenteditable='true'], textarea, input").forEach((node) => node.remove());

  return {
    html: clone.outerHTML,
    textStart: clone.textContent.trim().slice(0, 160),
    textEnd: clone.textContent.trim().slice(-220),
    tag: candidate.tagName,
    className: candidate.getAttribute("class"),
  };
}, { startText, endText });

const styles = await collectPageCss(page);
const html = standaloneHtml(result.html, styles, { title: await page.title().catch(() => ""), url: page.url() });
await writeFile(outPath, html, "utf8");

console.log(JSON.stringify({
  outPath,
  cdpUrl,
  url: page.url(),
  title: await page.title().catch(() => ""),
  styleBlocks: styles.length,
  bytes: Buffer.byteLength(html),
  selectedTag: result.tag,
  selectedClass: result.className,
  textStart: result.textStart,
  textEnd: result.textEnd,
}, null, 2));

await browser.close();
