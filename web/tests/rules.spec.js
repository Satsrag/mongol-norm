import { test, expect } from "@playwright/test";

async function checkLocalLinks(page) {
  const urls = await page.locator("a[href]").evaluateAll(links => [...new Set(links.map(link => link.href).filter(url => new URL(url).origin === location.origin))]);
  const documents = new Map();
  for (const url of urls) {
    const [path, hash] = url.split("#");
    if (!documents.has(path)) {
      const response = await page.request.get(path);
      expect(response.ok(), path).toBe(true);
      documents.set(path, await response.text());
    }
    if (hash) expect(documents.get(path), url).toContain(`id="${decodeURIComponent(hash)}"`);
  }
}

test("unified joiner reference translates text, tooltips and navigation without changing glyphs or nesting SVG paths", async ({ page }) => {
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto("/joiner-drop-rules/");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.locator("h1")).toHaveText("ZWJ & ZWNJ drop rules");
  // Every <path> inside every SVG must be self-closed (zero nested <path> elements).
  expect(await page.locator("svg path path").count()).toBe(0);
  expect(await page.locator("svg path").count()).toBeGreaterThan(100);
  // Prominent drop, cross-unit rewrite, and keep rows are all rendered.
  expect(await page.locator(".render-row.is-drop").count()).toBeGreaterThan(40);
  expect(await page.locator(".render-row.is-rewrite").count()).toBe(4);
  expect(await page.locator(".render-row.is-keep").count()).toBeGreaterThan(20);
  // Both ZWJ (02.1) and ZWNJ (02.2) decision rules render in matching rule tables with working links.
  await expect(page.locator("#zwj-rules table.rule-table tbody tr")).toHaveCount(6);
  await expect(page.locator("#zwnj-rules table.rule-table tbody tr")).toHaveCount(6);
  await expect(page.locator('#zwnj-rules a[href="#z-keep"]')).toHaveCount(1);
  await expect(page.locator("#zwnj-to-mvs")).toContainText("ZWNJ → MVS unification before chain-final Aa");
  await expect(page.locator("#examples-list")).toContainText("T+A+L+Mvs+Aa");
  // Section 03 probes use minimal Nirugu-only joining (no dummy Zwnj/Zwj in probe headers).
  const probeLabels = await page.locator("#tables .render-side > code").allTextContents();
  expect(probeLabels.length).toBeGreaterThan(100);
  expect(probeLabels.every(label => !label.includes("Zwnj") && !label.includes("Zwj"))).toBe(true);

  const snapshot = () => page.locator(".render-queue").evaluateAll(queues => queues.map(queue => ({
    glyphs: [...queue.querySelectorAll("path")].map(path => path.getAttribute("d")),
    norm: [...queue.querySelectorAll(".norm-text")].map(node => node.textContent),
  })));
  const before = await snapshot();
  expect(before.length).toBe(4);
  expect(before.every(queue => queue.glyphs.length > 0)).toBe(true);

  await page.locator(".term").filter({ hasText: /^isol$/ }).first().focus();
  await expect(page.locator("#term-tooltip")).toHaveText("Isolated form.");
  await page.getByRole("button", { name: "中文", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await expect(page.locator("h1")).toHaveText("ZWJ 与 ZWNJ 删除规则");
  await expect(page.locator("nav").first()).toHaveAttribute("aria-label", "连接符删除规则目录");
  await expect(page.locator("#zwnj-rules table.rule-table tbody tr")).toHaveCount(6);
  await expect(page.locator('#zwnj-rules a[href="#z-keep"]')).toHaveCount(1);
  await expect(page.locator("#zwnj-to-mvs")).toContainText("链尾 Aa 前的 ZWNJ → MVS 统一");
  await page.locator(".term").filter({ hasText: /^isol$/ }).first().focus();
  await expect(page.locator("#term-tooltip")).toHaveText("独立形。");
  expect(await snapshot()).toEqual(before);

  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await page.getByRole("button", { name: "English", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  expect(await page.locator("i18n-text").evaluateAll(nodes => nodes.every(node => !/[\u4e00-\u9fff]/.test(node.textContent)))).toBe(true);

  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.evaluate(() => document.fonts.ready);
  expect(await page.evaluate(() => document.fonts.check('27px "HudumReview"', "ᠮ"))).toBe(true);
  await checkLocalLinks(page);
  expect(errors).toEqual([]);
});

for (const legacy of ["zwj-drop-rules", "zwnj-drop-rules"]) {
  test(`legacy /${legacy}/ stub redirects cleanly to /joiner-drop-rules/`, async ({ page }) => {
    const response = await page.request.get(`/${legacy}/`);
    expect(response.ok()).toBe(true);
    const html = await response.text();
    expect(html).toContain('url=../joiner-drop-rules/');
    expect(html).toContain('href="../joiner-drop-rules/"');
    await page.goto(`/${legacy}/`);
    await page.waitForURL("**/joiner-drop-rules/**");
    await expect(page.locator("h1")).toHaveText("ZWJ & ZWNJ drop rules");
  });
}

test("concise overall policy translates and connects unified joiner reference", async ({ page }) => {
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto("/control-policy-review/");
  await expect(page.locator("h1")).toHaveText("Control-character removal policy");
  await expect(page.locator("ol a")).toHaveText([
    "ZWJ drop",
    "ZWNJ drop",
    "Promote surviving interior ZWNJ before chain-final Aa to MVS",
  ]);
  await expect(page.locator("#p05-4")).toContainText("Repeat the complete round until nothing changes.");
  const equivLink = page.locator('a[href="../joiner-drop-rules/#reference"]', { hasText: "equivalent_unit" });
  await expect(equivLink).toHaveCount(1);
  await page.getByRole("button", { name: "中文", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await expect(page.locator("h1")).toHaveText("控制符删除总方案");
  await expect(page.locator("#p05-4")).toContainText("整轮有变化就重跑，直到稳定。");
  await expect(equivLink).toHaveCount(1);
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await expect(equivLink).toHaveCount(1);
  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await checkLocalLinks(page);
  await page.getByRole("button", { name: "English", exact: true }).click();
  await expect(equivLink).toHaveCount(1);
  expect(await page.locator("i18n-text").evaluateAll(nodes => nodes.every(node => !/[\u4e00-\u9fff]/.test(node.textContent)))).toBe(true);
  expect(errors).toEqual([]);
});

test("duplicate unit reference translates text, tooltips and navigation without changing glyphs or nesting SVG paths", async ({ page }) => {
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.goto("/duplicate-unit-rules/");
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  await expect(page.locator("h1")).toHaveText("Duplicate unit unification rules");
  expect(await page.locator("svg path path").count()).toBe(0);
  const joinerLinks = page.locator('a[href^="../joiner-drop-rules/"]');
  expect(await joinerLinks.count()).toBeGreaterThanOrEqual(2);
  const snapshot = () => page.locator(".render-queue").evaluateAll(queues => queues.map(queue => ({
    glyphs: [...queue.querySelectorAll("path")].map(path => path.getAttribute("d")),
    norm: [...queue.querySelectorAll(".norm-text")].map(node => node.textContent),
  })));
  const before = await snapshot();
  expect(before.length).toBe(4);
  expect(before.every(queue => queue.glyphs.length > 0)).toBe(true);
  await page.locator(".term").filter({ hasText: /^isol$/ }).first().focus();
  await expect(page.locator("#term-tooltip")).toHaveText("Isolated form.");
  await page.getByRole("button", { name: "中文", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await expect(page.locator("h1")).toHaveText("同形单元归一规则");
  await expect(page.locator("nav").first()).toHaveAttribute("aria-label", "同形单元归一规则目录");
  await page.locator(".term").filter({ hasText: /^isol$/ }).first().focus();
  await expect(page.locator("#term-tooltip")).toHaveText("独立形。");
  expect(await snapshot()).toEqual(before);
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("lang", "zh-CN");
  await page.getByRole("button", { name: "English", exact: true }).click();
  await expect(page.locator("html")).toHaveAttribute("lang", "en");
  expect(await page.locator("i18n-text").evaluateAll(nodes => nodes.every(node => !/[\u4e00-\u9fff]/.test(node.textContent)))).toBe(true);
  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await page.evaluate(() => document.fonts.ready);
  expect(await page.evaluate(() => document.fonts.check('27px "HudumReview"', "ᠮ"))).toBe(true);
  await checkLocalLinks(page);
  expect(errors).toEqual([]);
});
