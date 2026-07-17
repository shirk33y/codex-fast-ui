#!/usr/bin/env node
// #DESCRIPTION: Assert Firefox chooser, emulated image paste, and drop attachments against an E2E server.
// #USAGE: node scripts/e2e/firefox-composer-attachments.mjs http://127.0.0.1:10210/

import { firefox } from "playwright";

const appUrl = process.argv[2];
if (!appUrl) throw new Error("expected E2E app URL");

const browser = await firefox.launch({ headless: true });
const context = await browser.newContext({ viewport: { width: 1280, height: 900 } });
const page = await context.newPage();
const errors = [];
const checks = {};

page.on("pageerror", (error) => errors.push(`pageerror: ${error.message}`));
page.on("console", (message) => {
  const text = message.text();
  if (message.type() === "error") {
    errors.push(`console: ${text}`);
  }
});

async function waitForAttachment(name) {
  await page
    .getByTestId("attachment-thumb")
    .filter({ hasText: name })
    .waitFor({ timeout: 10_000 });
}

async function attachFromMenu() {
  const attachButton = page.getByTestId("composer-attach-button");
  const attachMenu = page.getByTestId("composer-attach-menu");
  const deadline = Date.now() + 10_000;
  while (Date.now() < deadline) {
    await attachButton.click();
    if (await attachMenu.isVisible()) break;
    await page.waitForTimeout(100);
  }
  if (!(await attachMenu.isVisible())) throw new Error("composer did not hydrate attach menu");
  const picker = page
    .waitForEvent("filechooser", { timeout: 5_000 })
    .catch((error) => error);
  await page.getByTestId("composer-attach-files").click();
  const chooser = await picker;
  if (chooser instanceof Error) throw chooser;
  await chooser.setFiles({
    name: "firefox-picked.png",
    mimeType: "image/png",
    buffer: Buffer.from("firefox-picker"),
  });
  await waitForAttachment("firefox-picked.png");
}

async function pasteImage() {
  const result = await page.getByTestId("composer-prompt").evaluate((target) => {
    const transfer = new DataTransfer();
    transfer.items.add(
      new File([new Uint8Array([137, 80, 78, 71])], "firefox-pasted.png", {
        type: "image/png",
      }),
    );
    const event = new ClipboardEvent("paste", { bubbles: true, cancelable: true });
    Object.defineProperty(event, "clipboardData", { value: transfer });
    target.dispatchEvent(event);
    return { defaultPrevented: event.defaultPrevented, fileCount: event.clipboardData?.files.length ?? 0 };
  });
  if (!result.defaultPrevented || result.fileCount !== 1) {
    throw new Error(`image paste was not claimed by composer: ${JSON.stringify(result)}`);
  }
  await waitForAttachment("firefox-pasted.png");
}

async function dropImage() {
  await page.getByTestId("composer-drop-zone").evaluate((target) => {
    const transfer = new DataTransfer();
    transfer.items.add(
      new File([new Uint8Array([137, 80, 78, 71])], "firefox-dropped.png", {
        type: "image/png",
      }),
    );
    target.dispatchEvent(new DragEvent("dragover", { bubbles: true, cancelable: true, dataTransfer: transfer }));
    target.dispatchEvent(new DragEvent("drop", { bubbles: true, cancelable: true, dataTransfer: transfer }));
  });
  await waitForAttachment("firefox-dropped.png");
}

try {
  await page.goto(appUrl, { waitUntil: "commit", timeout: 30_000 });
  await page.getByTestId("composer").waitFor({ timeout: 30_000 });
  checks.bootstrap = true;

  await attachFromMenu();
  checks.fileChooser = true;
  await pasteImage();
  checks.imagePaste = true;
  await dropImage();
  checks.fileDrop = true;
} catch (error) {
  errors.push(`test: ${error.message}`);
} finally {
  const reported = await page.evaluate(() => window.__cfuJsErrors ?? []);
  errors.push(...reported.map(({ kind, message }) => `${kind}: ${message}`));
  checks.noBrowserErrors = errors.length === 0;
  console.log(JSON.stringify({ appUrl, checks, errors }, null, 2));
  await browser.close();
}

if (Object.values(checks).some((passed) => !passed)) process.exitCode = 1;
