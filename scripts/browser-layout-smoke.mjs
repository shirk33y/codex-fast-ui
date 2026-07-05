#!/usr/bin/env node
import { chromium } from "playwright";
import { access, readFile } from "node:fs/promises";

const defaultAddr = process.env.CODEX_FAST_UI_ADDR ?? "127.0.0.1";
const defaultPort = process.env.CODEX_FAST_UI_TEST_PORT ?? "10110";
const url =
  process.env.CODEX_FAST_UI_URL ?? `http://${defaultAddr}:${defaultPort}/`;
const referencePath = process.env.CODEX_FAST_UI_LAYOUT_REFERENCE;
const errors = [];

const browserCandidates = [
  process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE,
  "/usr/bin/chromium-browser",
  "/usr/bin/chromium",
  "/usr/bin/google-chrome",
  "/usr/bin/chrome",
  "/var/lib/flatpak/exports/bin/com.google.Chrome",
  "/var/lib/flatpak/exports/bin/org.chromium.Chromium",
].filter(Boolean);

async function firstExisting(paths) {
  for (const path of paths) {
    try {
      await access(path);
      return path;
    } catch {
      // Try the next browser candidate.
    }
  }
  return undefined;
}

function normalizeMarkup(markup) {
  return String(markup)
    .replace(/<!doctype html>/gi, "")
    .replace(/id="[^"]*"/gi, 'id=""')
    .replace(/\sdata-[a-z0-9:-]+="[^"]*"/gi, "")
    .replace(/\saria-labelledby="[^"]*"/gi, "")
    .replace(/\saria-describedby="[^"]*"/gi, "")
    .replace(/\s+/g, " ")
    .trim();
}

async function snapshot(page) {
  return await page.evaluate(() => {
    const normalize = (value) =>
      String(value ?? "")
        .replace(/\s+/g, " ")
        .trim();
    const visible = (el) => {
      if (!el) return false;
      const rect = el.getBoundingClientRect();
      const style = getComputedStyle(el);
      return (
        rect.width > 0 &&
        rect.height > 0 &&
        style.display !== "none" &&
        style.visibility !== "hidden"
      );
    };
    const rect = (el) => {
      if (!el) return null;
      const box = el.getBoundingClientRect();
      return {
        x: Math.round(box.x),
        y: Math.round(box.y),
        width: Math.round(box.width),
        height: Math.round(box.height),
      };
    };
    const styles = (el) => {
      if (!el) return null;
      const computed = getComputedStyle(el);
      return {
        display: computed.display,
        position: computed.position,
        overflowY: computed.overflowY,
        backgroundColor: computed.backgroundColor,
        color: computed.color,
      };
    };
    const shell = {
      aside: styles(document.querySelector("aside")),
      header: styles(document.querySelector("header")),
      content: styles(document.querySelector("main")?.parentElement),
      composer: styles(
        document.querySelector("[data-testid='composer']") ||
          document.querySelector("main > div:last-child"),
      ),
      asideRect: rect(document.querySelector("aside")),
      mainRect: rect(document.querySelector("main")),
    };
    const transcriptRoot =
      document.querySelector("main > div") ||
      document.querySelector("main") ||
      document.body;
    const blockSelectors = [
      "article",
      "details",
      "pre",
      "[data-user-message-bubble]",
      "[data-content-search-unit-key]",
      "[class*='thread-diff-virtualized']",
      "[class*='markdown']",
      "[class*='prose']",
    ];
    const blocks = [];
    const classify = (el) => {
      const cls = el.className ? String(el.className) : "";
      const text = normalize(el.textContent);
      if (el.matches("[data-user-message-bubble]")) return "user";
      if (el.matches("details")) return "details";
      if (el.matches("pre")) return "code";
      if (el.matches("[class*='thread-diff-virtualized']")) return "diff";
      if (el.matches("article")) {
        if (el.querySelector("[class*='markdown'], [class*='prose']")) {
          return "assistant";
        }
        if (/justify-end|items-end/.test(cls) || /bg-panel-soft/.test(cls)) {
          return "user";
        }
        return text.length > 0 ? "article" : "empty-article";
      }
      if (el.matches("[class*='markdown'], [class*='prose']")) return "markdown";
      return el.tagName.toLowerCase();
    };
    const walk = (el, depth = 0) => {
      if (!el || depth > 12) return;
      const tag = el.tagName?.toLowerCase?.();
      if (
        tag &&
        visible(el) &&
        blockSelectors.some((selector) => el.matches(selector))
      ) {
        blocks.push({
          kind: classify(el),
          tag,
          depth,
          text: normalize(el.textContent).slice(0, 80),
          collapsible:
            tag === "details" ||
            !!el.querySelector("[aria-expanded]") ||
            !!el.closest("details"),
          copyButton:
            !!el.querySelector('[aria-label*="Copy" i], button[aria-label="Copy"]'),
        });
      }
      for (const child of Array.from(el.children || [])) {
        walk(child, depth + 1);
      }
    };
    walk(transcriptRoot);

    return {
      styles: {
        styleTagCount: document.querySelectorAll("style").length,
        styleSheetCount: document.styleSheets.length,
        bodyBackground: getComputedStyle(document.body).backgroundColor,
      },
      shell,
      transcriptMarkup: normalize(
        document.querySelector("main")?.outerHTML ?? document.body.outerHTML,
      ),
      counts: {
        article: document.querySelectorAll("article").length,
        details: document.querySelectorAll("details").length,
        pre: document.querySelectorAll("pre").length,
        code: document.querySelectorAll("code").length,
      },
      blocks,
    };
  });
}

const executablePath = await firstExisting(browserCandidates);
const browser = await chromium.launch({
  executablePath,
  args: ["--no-sandbox"],
});
const page = await browser.newPage({
  viewport: { width: 1280, height: 800 },
});
page.setDefaultTimeout(60_000);
const clientErrors = [];
const responseFailures = [];

await page.addInitScript(() => {
  const errors = [];
  const push = (kind, value) => {
    errors.push(`${kind}: ${value}`);
    globalThis.__codexClientErrors = errors;
  };

  globalThis.__codexClientErrors = errors;

  window.addEventListener("error", (event) => {
    push("window error", event.error?.stack ?? event.message ?? "unknown");
  });

  window.addEventListener("unhandledrejection", (event) => {
    const reason = event.reason;
    push(
      "unhandled rejection",
      reason?.stack ?? reason?.message ?? String(reason ?? "unknown"),
    );
  });

  const originalError = console.error.bind(console);
  console.error = (...args) => {
    push("console error", args.map((arg) => String(arg)).join(" "));
    originalError(...args);
  };
});

page.on("console", (message) => {
  if (message.type() === "error") {
    clientErrors.push(`console error: ${message.text()}`);
  }
});

page.on("pageerror", (error) => {
  clientErrors.push(`page error: ${error.stack ?? error.message}`);
});

page.on("requestfailed", (request) => {
  const failure = request.failure();
  responseFailures.push(
    `request failed: ${request.method()} ${request.url()}${failure ? ` (${failure.errorText})` : ""}`,
  );
});

page.on("response", async (response) => {
  if (response.status() >= 500) {
    let body = "";
    try {
      body = await response.text();
    } catch {
      // Ignore unreadable bodies; the status code is already enough signal.
    }
    responseFailures.push(
      `response ${response.status()}: ${response.url()}${body ? `\n${body.slice(0, 500)}` : ""}`,
    );
  }
});

try {
  await page.goto(url, { waitUntil: "commit", timeout: 180_000 });
  try {
    await page.waitForFunction(
      () =>
        document.querySelectorAll("article").length > 0 ||
        /build failed/i.test(document.body?.innerText ?? ""),
      { timeout: 180_000, polling: 1_000 },
    );
  } catch (error) {
    const bodyText = await page.evaluate(() => document.body?.innerText ?? "");
    errors.push(
      [
        `timed out waiting for transcript articles: ${error.message}`,
        `body text: ${bodyText.slice(0, 800) || "<empty>"}`,
      ].join("\n"),
    );
  }

  const current = await snapshot(page);
  const bodyText = await page.evaluate(() => document.body?.innerText ?? "");
  const mounted = await page.evaluate(() => document.querySelectorAll("article").length > 0);
  const runtimeErrors = await page.evaluate(() => globalThis.__codexClientErrors ?? []);
  if (!mounted) {
    errors.push(
      [
        "main never mounted",
        `body text: ${bodyText.slice(0, 500) || "<empty>"}`,
        `runtime errors: ${(runtimeErrors.length ? runtimeErrors : clientErrors).join(" | ") || "<none>"}`,
        `response failures: ${responseFailures.join(" | ") || "<none>"}`,
      ].join("\n"),
    );
  }
  if (current.styles.styleTagCount === 0 && current.styles.styleSheetCount === 0) {
    errors.push("no stylesheet tags or style sheets detected");
  }
  if (!current.shell.aside || current.shell.aside.display !== "flex") {
    errors.push(
      `aside layout is wrong: ${JSON.stringify(current.shell.aside ?? null)}`,
    );
  }
  if (!current.shell.content || current.shell.content.display !== "flex") {
    errors.push(
      `content shell layout is wrong: ${JSON.stringify(current.shell.content ?? null)}`,
    );
  }
  if (
    !current.shell.asideRect ||
    current.shell.asideRect.width < 280 ||
    current.shell.asideRect.width > 340
  ) {
    errors.push(`aside width is off: ${JSON.stringify(current.shell.asideRect)}`);
  }
  if (!current.transcriptMarkup.includes("<article")) {
    errors.push("main transcript did not render article blocks");
  }

  if (referencePath) {
    const referenceHtml = await readFile(referencePath, "utf8");
    const referencePage = await browser.newPage({
      viewport: { width: 1280, height: 800 },
    });
    await referencePage.setContent(referenceHtml, { waitUntil: "domcontentloaded" });
    const reference = await snapshot(referencePage);
    await referencePage.close();

    if (normalizeMarkup(current.transcriptMarkup) !== normalizeMarkup(reference.transcriptMarkup)) {
      errors.push(
        [
          `layout mismatch against ${referencePath}`,
          `current articles=${current.counts.article} details=${current.counts.details} pre=${current.counts.pre} code=${current.counts.code}`,
          `reference articles=${reference.counts.article} details=${reference.counts.details} pre=${reference.counts.pre} code=${reference.counts.code}`,
          `current blocks=${JSON.stringify(current.blocks.slice(0, 20))}`,
          `reference blocks=${JSON.stringify(reference.blocks.slice(0, 20))}`,
        ].join("\n"),
      );
    }
  }
} catch (error) {
  errors.push(`layout smoke failed: ${error.stack ?? error.message}`);
} finally {
  await browser.close().catch((error) => {
    errors.push(`browser shutdown failed: ${error.message}`);
  });
}

if (errors.length > 0) {
  console.error(errors.join("\n\n"));
  process.exit(1);
}

console.log(`layout smoke ok: ${url} vs ${referencePath}`);
