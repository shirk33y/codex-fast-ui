#!/usr/bin/env node
// DESCRIPTION: Headless browser assertions for composer model search and image preview.
// USAGE: node .agents/scripts/0114-composer-upload-search-e2e.mjs <ui-url> <artifact-dir>

import { chromium } from "playwright";
import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import path from "node:path";

const uiUrl = process.argv[2] ?? "http://127.0.0.1:10110/";
const artifactDir = process.argv[3] ?? ".agents/artifacts/0114-composer-upload-search-e2e";
const pngBase64 =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/p9sAAAAASUVORK5CYII=";

await mkdir(artifactDir, { recursive: true });
const imagePath = path.join(artifactDir, "one-pixel.png");
await writeFile(imagePath, Buffer.from(pngBase64, "base64"));

let browser;
let page;

async function writeArtifacts(prefix) {
  if (!page) {
    return;
  }
  const state = await page.evaluate(() => ({
    url: location.href,
    bodyText: document.body?.innerText ?? "",
    attachmentCount: document.querySelectorAll('[data-testid="composer-attachment-preview"]').length,
    noResults: document.querySelector('[data-testid="composer-select-no-results"]')?.textContent ?? null,
    sendDisabled: document
      .querySelector('[data-testid="composer-send-button"]')
      ?.hasAttribute("disabled") ?? null,
    triggers: [...document.querySelectorAll('[data-testid="composer-select-trigger"]')].map(
      (element) => ({
        text: element.textContent,
        ariaLabel: element.getAttribute("aria-label"),
        visible: Boolean(element.offsetParent),
      }),
    ),
  }));
  await writeFile(
    path.join(artifactDir, `${prefix}-state.json`),
    `${JSON.stringify(state, null, 2)}\n`,
  );
  await page.screenshot({ path: path.join(artifactDir, `${prefix}.png`), fullPage: true });
}

async function fail(message) {
  await writeArtifacts("failure");
  console.error(message);
  process.exit(1);
}

async function waitFor(label, predicate, timeoutMs = 30_000, arg = undefined) {
  try {
    await page.waitForFunction(predicate, arg, { timeout: timeoutMs, polling: 100 });
  } catch {
    await fail(`timed out waiting for ${label}`);
  }
}

try {
  const chromiumCandidates = [
    `${process.env.HOME}/.cache/ms-playwright/chromium-1208/chrome-linux64/chrome`,
    `${process.env.HOME}/.cache/puppeteer/chrome/linux-148.0.7778.167/chrome-linux64/chrome`,
    `${process.env.HOME}/.cache/puppeteer/chrome-headless-shell/linux-148.0.7778.167/chrome-headless-shell-linux64/chrome-headless-shell`,
  ];
  const executablePath = chromiumCandidates.find((candidate) => existsSync(candidate));
  browser = await chromium.launch({ headless: true, executablePath });
  page = await browser.newPage();
  page.on("console", (message) => {
    if (/error|warn|panic|upload|file|model/i.test(message.text())) {
      console.error(`browser console ${message.type()}: ${message.text()}`);
    }
  });

  await page.goto(uiUrl, { waitUntil: "domcontentloaded" });
  await waitFor("composer prompt", () =>
    Boolean(document.querySelector('[data-testid="composer-prompt"]')),
  );
  await waitFor("hydrated composer model trigger", () =>
    [...document.querySelectorAll('[data-testid="composer-select-trigger"]')].some(
      (element) =>
        element.getAttribute("aria-label") === "Model" &&
        element.textContent?.includes("E2E Model") &&
        element.hasAttribute("data-dioxus-id"),
    ),
  );

  const attachButtonShape = await page.evaluate(() => {
    const button = document.querySelector('[data-testid="composer-attach-button"]');
    return {
      tag: button?.tagName,
      htmlFor: button?.getAttribute("for"),
      inputType: document.querySelector("#composer-file-input")?.getAttribute("type"),
    };
  });
  if (
    attachButtonShape.tag !== "LABEL" ||
    attachButtonShape.htmlFor !== "composer-file-input" ||
    attachButtonShape.inputType !== "file"
  ) {
    await fail(`attach control is not a label-backed file input: ${JSON.stringify(attachButtonShape)}`);
  }

  await page.locator('[data-testid="composer-select-trigger"][aria-label="Model"]').click();
  await page.locator('[data-testid="composer-select-search"]').fill("definitely-not-a-model");
  await waitFor("model no-results label", () =>
    (document.querySelector('[data-testid="composer-select-no-results"]')?.textContent ?? "").trim() ===
    "No results",
  );
  await page.keyboard.press("Escape");

  await page.locator("#composer-file-input").setInputFiles(imagePath);
  await waitFor("attachment preview", () => {
    const preview = document.querySelector('[data-testid="composer-attachment-preview"] img');
    return preview?.getAttribute("src")?.startsWith("data:image/png;base64,");
  });
  await waitFor("attachment icon shape", () => {
    const card = document.querySelector('[data-testid="composer-attachment-preview"]');
    const remove = document.querySelector('[data-testid="composer-attachment-remove"]');
    if (!card || !remove) {
      return false;
    }
    const cardRect = card.getBoundingClientRect();
    const removeRect = remove.getBoundingClientRect();
    return (
      cardRect.width >= 72 &&
      cardRect.height >= 72 &&
      removeRect.width >= 18 &&
      removeRect.height >= 18 &&
      removeRect.right <= cardRect.right + 1 &&
      removeRect.top >= cardRect.top - 1
    );
  });
  await waitFor("attachment-only send enabled", () =>
    document.querySelector('[data-testid="composer-send-button"]')?.hasAttribute("disabled") === false,
  );

  await page.locator('[data-testid="composer-attachment-remove"]').click();
  await waitFor("attachment removed", () =>
    document.querySelectorAll('[data-testid="composer-attachment-preview"]').length === 0,
  );
  await waitFor("empty composer send disabled", () =>
    document.querySelector('[data-testid="composer-send-button"]')?.hasAttribute("disabled") === true,
  );

  await page.locator("#composer-file-input").setInputFiles(imagePath);
  await waitFor("same file can be attached again", () =>
    document.querySelectorAll('[data-testid="composer-attachment-preview"]').length === 1,
  );

  await writeArtifacts("final");
  console.log("composer upload/search e2e passed");
} catch (error) {
  await writeArtifacts("failure");
  console.error(error instanceof Error ? error.stack : error);
  process.exit(1);
} finally {
  await browser?.close();
}
