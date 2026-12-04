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
const { SETTING_SPECS, parseSettings, DEFAULT_SETTINGS } = await import("./settings.ts");

const seeded = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);

test("page scroll bars default to following the system, and only the two named choices are valid", () => {
  assert.equal(SETTING_SPECS.pageScrollBars.default, "system");
  assert.equal(DEFAULT_SETTINGS.pageScrollBars, "system");
  const next = seeded(20260406);
  const junk = ["", "thick", "hidden", "Thin", "auto", "0", "null"];
  for (let round = 0; round < 50; round++) {
    const value = junk[Math.floor(next() * junk.length)];
    assert.equal(SETTING_SPECS.pageScrollBars.valid(value), false, `round ${round}: ${value} accepted`);
  }
  assert.equal(parseSettings({ pageScrollBars: "thin" }).pageScrollBars, "thin");
  assert.equal(parseSettings({}).pageScrollBars, "system");
});
