import assert from "node:assert/strict";
import { test } from "node:test";

import { register } from "node:module";

const resolver = `
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
export async function resolve(specifier, context, next) {
  if (specifier === "@ardia/shell") return { url: "data:text/javascript," + encodeURIComponent("export const nativeModule = () => new Proxy({}, { get: () => () => undefined }); export const bangListReply = {};"), shortCircuit: true };
  if (/^\\.\\.?\\//.test(specifier) && context.parentURL && !/\\.[cm]?[jt]s$/.test(specifier)) {
    const candidate = new URL(specifier + ".ts", context.parentURL);
    if (existsSync(fileURLToPath(candidate))) return next(candidate.href, context);
  }
  return next(specifier, context);
}`;
register("data:text/javascript," + encodeURIComponent(resolver));

globalThis.__DEV__ = false;
const { MAX_REDIRECTS_DOCUMENT_BYTES, readTypedRedirects } = await import("./typedRedirectsStore.ts");

const LIMIT = MAX_REDIRECTS_DOCUMENT_BYTES;
const SEEDS = 12;

function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

test("pinned: an ASCII document one character over the read limit is never writable", () => {
  assert.equal(readTypedRedirects("a".repeat(LIMIT + 1)).writable, false);
});

test("seeded: a document over the read limit, in characters or in UTF-8 bytes, is never writable", () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rnd = mulberry32(seed);
    const multibyte = rnd() < 0.5;
    const over = multibyte
      ? Math.floor(LIMIT / 2) + 1 + Math.floor(rnd() * (LIMIT / 2 - 1))
      : LIMIT + 1 + Math.floor(rnd() * 1000);
    const text = (multibyte ? "é" : "a").repeat(over);
    assert.equal(readTypedRedirects(text).writable, false, `seed ${seed} multibyte ${multibyte} length ${over}`);
  }
});

test("a small document that is not valid JSON stays writable, so a damaged file is replaced", () => {
  assert.equal(readTypedRedirects("{").writable, true);
});
