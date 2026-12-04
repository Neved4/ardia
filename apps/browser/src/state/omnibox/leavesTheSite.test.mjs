import assert from "node:assert/strict";
import { register } from "node:module";
import { domainToASCII } from "node:url";
import { test } from "node:test";

const resolver = `
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
export async function resolve(specifier, context, next) {
  if (specifier === "@ardia/shell") return { url: "data:text/javascript," + encodeURIComponent("export const nativeModule = () => new Proxy({}, { get: () => () => undefined });"), shortCircuit: true };
  if (/^\\.\\.?\\//.test(specifier) && context.parentURL && !/\\.[cm]?[jt]s$/.test(specifier)) {
    const candidate = new URL(specifier + ".ts", context.parentURL);
    if (existsSync(fileURLToPath(candidate))) return next(candidate.href, context);
  }
  return next(specifier, context);
}`;
register("data:text/javascript," + encodeURIComponent(resolver));
globalThis.__DEV__ = false;
const { leavesTheSite } = await import("./typedRedirectsStore.ts");

const SEEDS = 200;
const LETTERS = ["ü", "é", "ö", "ñ", "ß", "ø", "ç", "å"];
const ASCII = "abcdefghijklmnopqrstuvwxyz";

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

// A unicode host label built from ASCII letters with one accented letter, and its punycode form.
function idnHost(rnd) {
  const pick = (s) => s[Math.floor(rnd() * s.length)];
  const stem = Array.from({ length: 3 + Math.floor(rnd() * 5) }, () => pick(ASCII)).join("");
  const at = Math.floor(rnd() * stem.length);
  const unicode = `${stem.slice(0, at)}${pick(LETTERS)}${stem.slice(at + 1)}.example`;
  return { unicode, ascii: domainToASCII(unicode) };
}

test("pinned: a unicode host and its punycode form are the same site", () => {
  assert.equal(leavesTheSite("https://bücher.example/x", "https://xn--bcher-kva.example/x"), false);
  assert.equal(leavesTheSite("https://xn--bcher-kva.example/", "https://bücher.example/"), false);
});

test("seeded: a host and its punycode form never count as leaving the site, in either direction", () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const { unicode, ascii } = idnHost(mulberry32(seed));
    assert.notEqual(unicode, ascii, `seed ${seed} gave no punycode form`);
    assert.equal(leavesTheSite(`https://${unicode}/a`, `https://${ascii}/b`), false, `seed ${seed} ${unicode}`);
    assert.equal(leavesTheSite(`https://${ascii}/a`, `https://${unicode}/b`), false, `seed ${seed} ${unicode}`);
  }
});

test("seeded: two different sites still count as leaving, so the check is not always false", () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const { unicode } = idnHost(mulberry32(seed));
    assert.equal(leavesTheSite(`https://${unicode}/a`, "https://other.example/b"), true, `seed ${seed} ${unicode}`);
  }
});
