/// <reference types="node" />
// Invariants for normalizeState: defaults apply only where native omits a field, the private flag
// comes from native when native sets it, document is kept only when numeric, and normalizing is
// idempotent. Seeded property tests, not proofs.
import assert from "node:assert/strict";
import { test } from "node:test";
import { normalizeState } from "./normalize.ts";

type Native = Parameters<typeof normalizeState>[0];

function rng(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const int = (n: number) => Math.floor(next() * n);
  const pick = <T,>(xs: readonly T[]): T => xs[int(xs.length)]!;
  return { next, int, pick };
}

const REQUIRED = { title: "t", progress: 0.5, isLoading: false, canGoBack: true, canGoForward: false } as const;

function nativeOf(r: ReturnType<typeof rng>): Native {
  const state: Record<string, unknown> = { ...REQUIRED, url: r.pick([undefined, null, "https://a.test/"]) };
  const optional: [string, unknown[]][] = [
    ["faviconUrl", [undefined, null, "https://a.test/f.ico"]],
    ["themeColor", [undefined, null, "#fff"]],
    ["backgroundColor", [undefined, null, "#000"]],
    ["security", [undefined, "none", "secure"]],
    ["failure", [undefined, null, { code: 1 }]],
    ["pageZoom", [undefined, 1, 1.5]],
    ["isDesktopSite", [undefined, true, false]],
    ["scrollDirection", [undefined, "up", "down"]],
    ["isScrolledToTop", [undefined, true, false]],
    ["blockedRequests", [undefined, 0, 7]],
    ["isLive", [undefined, true, false]],
    ["isPrivate", [undefined, true, false]],
    ["document", [undefined, 3, "not a number"]],
  ];
  for (const [key, values] of optional) if (r.next() < 0.6) state[key] = r.pick(values);
  return state as Native;
}

test("a field native omits takes its default, and a field native sets is kept", () => {
  const out = normalizeState({ ...REQUIRED, pageZoom: 1.5 } as Native, false);
  assert.equal(out.pageZoom, 1.5);
  assert.equal(out.url, null);
  assert.equal(out.security, "none");
  assert.equal(out.scrollDirection, "up");
  assert.equal(out.isScrolledToTop, true);
  assert.equal(out.isLive, true);
  assert.equal(out.blockedRequests, 0);
  assert.equal(out.pageZoom, 1.5);
});

test("the defaulted fields are never undefined, whatever native sends", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const out = normalizeState(nativeOf(rng(seed)), seed % 2 === 0);
    for (const key of ["url", "faviconUrl", "themeColor", "backgroundColor", "security", "failure", "pageZoom", "isDesktopSite", "scrollDirection", "isScrolledToTop", "blockedRequests", "isLive", "isPrivate"] as const) {
      assert.notEqual(out[key], undefined, `seed ${seed}: ${key}`);
    }
  }
});

test("the private flag comes from native when native sets it, and from the argument only when it does not", () => {
  const omitted = { ...REQUIRED } as Native;
  assert.equal(normalizeState(omitted, true).isPrivate, true);
  assert.equal(normalizeState(omitted, false).isPrivate, false);
  assert.equal(normalizeState({ ...REQUIRED, isPrivate: false } as Native, true).isPrivate, false);
  assert.equal(normalizeState({ ...REQUIRED, isPrivate: true } as Native, false).isPrivate, true);
});

test("document is kept only when it is a number", () => {
  assert.equal("document" in normalizeState({ ...REQUIRED } as Native, false), false);
  assert.equal("document" in normalizeState({ ...REQUIRED, document: "x" } as unknown as Native, false), false);
  assert.equal(normalizeState({ ...REQUIRED, document: 0 } as Native, false).document, 0);
});

test("the required fields pass through unchanged", () => {
  const out = normalizeState({ ...REQUIRED, url: "https://b.test/" } as Native, false);
  assert.equal(out.title, "t");
  assert.equal(out.progress, 0.5);
  assert.equal(out.isLoading, false);
  assert.equal(out.canGoBack, true);
  assert.equal(out.canGoForward, false);
  assert.equal(out.url, "https://b.test/");
});

test("normalizing an already normalized state changes nothing", () => {
  for (let seed = 1; seed <= 300; seed++) {
    const isPrivate = seed % 3 === 0;
    const once = normalizeState(nativeOf(rng(seed)), isPrivate);
    assert.deepEqual(normalizeState(once as unknown as Native, isPrivate), once, `seed ${seed}`);
  }
});
