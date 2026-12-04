import assert from "node:assert/strict";
import { test } from "node:test";
import { register } from "node:module";

const resolver = `
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
export async function resolve(specifier, context, next) {
  if (/^\\.\\.?\\//.test(specifier) && context.parentURL && !/\\.[cm]?[jt]s$/.test(specifier)) {
    const candidate = new URL(specifier + ".ts", context.parentURL);
    if (existsSync(fileURLToPath(candidate))) return next(candidate.href, context);
  }
  return next(specifier, context);
}`;
register("data:text/javascript," + encodeURIComponent(resolver));

globalThis.__DEV__ = false;
const { resolveTyped, DEFAULT_SETTINGS } = await import("./settings.ts");

const seeded = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);
const settings = DEFAULT_SETTINGS;

const SETTINGS_FORMS = ["chrome://settings", "chrome://settings/", "chrome://settings/privacy", "CHROME://SETTINGS?x=1", "chrome://settings#top", "view-source:chrome://settings"];

test("a typed chrome://settings address comes back exactly, whatever the padding and case", () => {
  const next = seeded(20260405);
  for (let round = 0; round < 200; round++) {
    const base = SETTINGS_FORMS[Math.floor(next() * SETTINGS_FORMS.length)];
    const pad = " ".repeat(Math.floor(next() * 3));
    const typed = `${pad}${base}${pad}`;
    assert.equal(resolveTyped(settings, typed), base, `round ${round}: "${typed}"`);
  }
});

test("a pinned chrome://settings address comes back as itself", () => {
  assert.equal(resolveTyped(settings, "chrome://settings"), "chrome://settings");
});

test("a plain word still becomes a search", () => {
  assert.match(resolveTyped(settings, "chromesettingsx"), /^https?:\/\//);
});
