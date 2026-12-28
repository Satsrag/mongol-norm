import { test, expect } from "@playwright/test";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
// Use the native CLI as an independent reference for the browser binding.
execFileSync("cargo", ["build", "-p", "mongol-norm", "--bin", "mongol-norm", "--locked"], { cwd: root });
function cli(command, text) {
  return execFileSync("cargo", ["run", "--quiet", "--locked", "-p", "mongol-norm", "--bin", "mongol-norm", "--", command, text], { cwd: root, encoding: "utf8" }).replace(/\n$/, "");
}

async function ready(page) {
  await page.goto("/");
  await expect(page.locator("#input")).toBeEnabled({ timeout: 15000 });
  await expect(page.locator("#engine-status")).toContainText("本地计算");
}

test("loads the bundled font and matches the CLI for real words and controls", async ({ page }) => {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await ready(page);
  expect(await page.evaluate(() => document.fonts.check('32px "Hudum"', "ᠮᠣᠩᠭᠣᠯ"))).toBe(true);
  await expect(page.locator("#engine-status")).not.toContainText("失败");
  for (const word of ["ᠮᠣᠩᠭᠣᠯ", "ᠰᠡᠢᠨ", "ᠪᠠ\u180b", "ᠯᠠᠯᠠ\u200dᠫᠦᠳ", "ᠠ\u180eᠠ", "\u202fᠤᠨ", "\u200dᠠ"]) {
    await page.locator("#input").fill(word);
    await expect(page.locator("#shape-output")).toHaveText(cli("shape", word));
    await expect(page.locator("#norm-output")).toHaveText(cli("normalize", word));
    await expect(page.locator("#shape-match")).toHaveText("✓ Shapes match / shape 序列一致");
    await expect(page.locator("#original-preview")).toHaveText(word);
    await expect(page.locator("#normalized-preview")).toHaveText(cli("normalize", word));
  }
  expect(errors).toEqual([]);
});

test("drops redundant ZWJ like the CLI and keeps the ones that change the ink", async ({ page }) => {
  await ready(page);
  const plain = "ᠯᠢᠡ᠋";
  for (const [word, without] of [
    ["ᠯᠢ‍ᠡ᠋", plain],
    ["ᠯᠢ‍‍ᠡ᠋", plain],
    ["‍ᠪᠠ", "ᠪᠠ"],
    ["ᠪ‍", "ᠪ"],
    ["ᠠᠣ‍᠎ᠠ", "ᠠᠣ᠋᠎ᠠ"],
    ["ᠠ᠎‍ᠶᠢᠨ", "ᠠ᠎ᠶ᠌ᠢᠨ"],
    ["ᠠ᠎‍᠎ᠠ", "ᠠ᠎᠎ᠠ"],
  ]) {
    await page.locator("#input").fill(word);
    await expect(page.locator("#shape-output")).toHaveText(cli("shape", without));
    await expect(page.locator("#shape-output")).not.toContainText("Zwj");
    await expect(page.locator("#norm-output")).toHaveText(cli("normalize", without));
    await expect(page.locator("#shape-match")).toHaveText("✓ Shapes match / shape 序列一致");
  }
  for (const word of ["‍ᠨᠠ", "ᠠ‍", "ᠠᠯ‍᠎ᠠ", "ᠲᠠᠯ᠎‍ᠠ"]) {
    await page.locator("#input").fill(word);
    await expect(page.locator("#shape-output")).toHaveText(cli("shape", word));
    await expect(page.locator("#shape-output")).toContainText("Zwj");
    await expect(page.locator("#norm-output")).toHaveText(cli("normalize", word));
  }
});

test("invalid input clears stale results and keeps the engine error", async ({ page }) => {
  await ready(page);
  for (const text of ["hello", "ᠠ ᠠ", "ᠠ\nᠠ"]) {
    await page.locator("#input").fill(text);
    await expect(page.locator("#shape-error")).toBeVisible();
    await expect(page.locator("#norm-error")).toBeVisible();
    await expect(page.locator("#shape-error")).toContainText("non-Mongolian character");
    await expect(page.locator("#norm-output")).toBeEmpty();
    await expect(page.locator("#normalized-preview")).toBeEmpty();
    await expect(page.locator("#copy-norm")).toBeDisabled();
    await expect(page.locator("#shape-match")).toHaveText("Cannot compare / 无法比较");
  }
  await page.locator("[data-sample=sain]").click();
  await expect(page.locator("#shape-error")).toBeHidden();
  await expect(page.locator("#shape-output")).toHaveText("S+A+I+I+A");
});

test("canonicalizes redundant controls and copies the remaining breaks", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await ready(page);
  for (const [word, breaks, mvs, nirugu] of [
    ["ᠨᠦ\u200cᠬ᠊", 1, 0, 1],
    ["\u200cᠪ\u200c\u200c", 0, 0, 0],
    ["\u200c\u200c", 1, 0, 0],
    ["ᠯᠠᠯᠠ\u200d\u200cᠫᠦᠳ", 0, 0, 0],
    ["\u180e\u200c\u180e", 0, 1, 0],
    ["\u180a\u200c\u180a", 0, 0, 2],
    ["ᠠ\u180bᠵ\u180e\u180eᠠ\u180c", 0, 1, 0],
    ["ᠪ\u200cᠠ\u180c", 0, 1, 0],
    ["ᠲᠠᠯ\u200cᠠ\u180c", 0, 1, 0],
  ]) {
    await page.locator("#input").fill(word);
    const normalized = cli("normalize", word);
    await expect(page.locator("#norm-output")).toHaveText(normalized);
    await expect(page.locator("#shape-output")).toHaveText(cli("shape", word));
    await expect(page.locator("#shape-match")).toHaveText("✓ Shapes match / shape 序列一致");
    await expect(page.locator("#norm-error")).toBeHidden();
    if (breaks) await expect(page.locator("#norm-codepoints")).toContainText("U+200C ZWNJ");
    else await expect(page.locator("#norm-codepoints")).not.toContainText("U+200C ZWNJ");
    await expect(page.locator(".unsupported")).toHaveCount(0);
    await page.locator("#copy-norm").click();
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(normalized);
    expect(normalized.split("\u200c").length - 1).toBe(breaks);
    expect(normalized.split("\u180e").length - 1).toBe(mvs);
    expect(normalized.split("\u180a").length - 1).toBe(nirugu);
  }
  await page.locator("#input").fill("ᠪ");
  await page.locator("#input").evaluate((node) => node.setSelectionRange(1, 1));
  await page.locator("[data-insert='200C']").click();
  await expect(page.locator("#input")).toHaveValue("ᠪ\u200c");
  await expect(page.locator("#norm-output")).toHaveText(cli("normalize", "ᠪ\u200c"));
});

test("inserts invisible controls at the caret and replaces a selection", async ({ page }) => {
  await ready(page);
  await page.locator("#input").fill("ᠪᠠ");
  await page.locator("#input").evaluate((node) => node.setSelectionRange(2, 2));
  await page.locator("[data-insert='180B']").click();
  await expect(page.locator("#input")).toHaveValue("ᠪᠠ\u180b");
  await expect(page.locator("#input-codepoints")).toContainText("U+180B FVS1");
  await page.locator("#input").evaluate((node) => node.setSelectionRange(2, 3));
  await page.locator("[data-insert='200D']").click();
  await expect(page.locator("#input")).toHaveValue("ᠪᠠ\u200d");
  await expect(page.locator("#input-codepoints")).toContainText("U+200D ZWJ");
});

test("copy preserves the exact normalized text and shape separators", async ({ page, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await ready(page);
  await page.locator("#copy-norm").click();
  await expect(page.locator("#copy-norm")).toHaveText("Copied / 已复制");
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(cli("normalize", "ᠮᠣᠩᠭᠣᠯ"));
  await page.locator("#copy-shape").click();
  await expect(page.locator("#copy-shape")).toHaveText("Copied / 已复制");
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(cli("shape", "ᠮᠣᠩᠭᠣᠯ"));
});

test("clearing and rapid edits never retain an earlier result", async ({ page }) => {
  await ready(page);
  await page.locator("#input").fill("hello");
  await page.locator("#clear").click();
  await expect(page.locator("#input")).toHaveValue("");
  await expect(page.locator("#shape-output")).toContainText("输入蒙古文后");
  await expect(page.locator("#input-codepoints")).toBeEmpty();
  await expect(page.locator("#copy-shape")).toBeDisabled();
  await page.locator("#input").fill("ᠠ");
  await page.locator("#input").fill("ᠰᠡᠢᠨ");
  await expect(page.locator("#shape-output")).toHaveText("S+A+I+I+A");
  await expect(page.locator("#shape-error")).toBeHidden();
});

test("waits for input-method composition to finish", async ({ page }) => {
  await ready(page);
  await page.locator("#input").evaluate((node) => {
    node.dispatchEvent(new CompositionEvent("compositionstart"));
    node.value = "ᠰᠡᠢᠨ";
    node.dispatchEvent(new InputEvent("input", { isComposing: true }));
  });
  await expect(page.locator("#shape-output")).toHaveText("Computing… / 计算中…");
  await page.locator("#input").dispatchEvent("compositionend");
  await expect(page.locator("#shape-output")).toHaveText("S+A+I+I+A");
});

test("mobile layout keeps all content within the viewport", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await ready(page);
  await expect(page.locator("#shape-output")).not.toBeEmpty();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.locator("#input").fill("ᠠ".repeat(120));
  await expect(page.locator("#copy-norm")).toBeEnabled();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

test("a failed WASM load shows an actionable state", async ({ page }) => {
  await page.route("**/pkg/*.wasm", (route) => route.abort());
  await page.goto("/");
  await expect(page.locator("#engine-status")).toHaveText("Engine failed to load / 引擎加载失败");
  await expect(page.locator("#shape-output")).toContainText("请刷新页面重试");
  await expect(page.locator("#input")).toBeDisabled();
  await expect(page.locator("#copy-shape")).toBeDisabled();
});
