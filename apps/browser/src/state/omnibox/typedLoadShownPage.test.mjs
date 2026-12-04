import assert from "node:assert/strict";
import { test } from "node:test";

await import("../../test-native/index.ts");
const { useBrowser } = await import("../browser/store.ts");
const { setConsentPeriod } = await import("../telemetry/consentPeriod.ts");
const { openFromBar } = await import("./openFromBar.ts");
const { startTypedRedirects, typedRedirectsOf, resetTypedRedirectsForTests } = await import("./typedRedirects.ts");

const S = () => useBrowser.getState();
const SEEDS = 40;
const LETTERS = "abcdefghijklmnopqrstuvwxyz";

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

const host = (rnd) => Array.from({ length: 4 + Math.floor(rnd() * 5) }, () => LETTERS[Math.floor(rnd() * LETTERS.length)]).join("") + ".example";

// Types an address on one site while the tab shows another, and nothing else happens: no
// navigation to a different site lands. Nothing may be saved as a redirect.
function typeWithoutLanding(shown, typed) {
  resetTypedRedirectsForTests();
  setConsentPeriod(true, "typed-shown-page");
  S().hydrate({});
  const w = S().createWindow({ url: `https://${shown}/` });
  const id = S().windows[w].tabIds[0];
  startTypedRedirects();
  openFromBar(`https://${typed}/home`, id, "current");
  return typedRedirectsOf(S(), "default");
}

test("pinned: typing an address on another site, with no landing, saves no redirect", () => {
  assert.deepEqual(typeWithoutLanding("start.example", "typed.example"), []);
});

test("seeded: a typed load never saves the page that was shown before it", () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rnd = mulberry32(seed);
    const shown = host(rnd);
    const typed = host(rnd);
    if (shown === typed) continue;
    const saved = typeWithoutLanding(shown, typed);
    assert.deepEqual(saved.map((r) => r.targetUrl), [], `seed ${seed} shown ${shown} typed ${typed}`);
  }
});
