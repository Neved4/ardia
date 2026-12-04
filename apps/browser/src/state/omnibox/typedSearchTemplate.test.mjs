import assert from "node:assert/strict";
import { test } from "node:test";

await import("../../test-native/index.ts");
const { useBrowser } = await import("../browser/store.ts");
const { setConsentPeriod } = await import("../telemetry/consentPeriod.ts");
const { noteTypedLoad, typedRedirectWatchSize, resetTypedRedirectsForTests } = await import("./typedRedirects.ts");

const S = () => useBrowser.getState();
const TEMPLATE = "https://search.example/%s";

function loadedTab(url) {
  S().hydrate({});
  const w = S().createWindow({ url });
  return S().windows[w].tabIds[0];
}

test.beforeEach(() => {
  resetTypedRedirectsForTests();
  setConsentPeriod(true, "typed-search-test");
});

test("pinned: a typed address under the search template, with no query, does not arm a typed redirect", () => {
  const tab = loadedTab("https://search.example/cats");
  S().updateSettings({ customSearchUrl: TEMPLATE, searchEngine: "custom" });
  noteTypedLoad(tab, "https://search.example/cats");
  assert.equal(typedRedirectWatchSize(), 0);
});

test("control: a typed address on an ordinary site still arms a typed redirect", () => {
  const tab = loadedTab("https://plain.example/page");
  noteTypedLoad(tab, "https://plain.example/page");
  assert.equal(typedRedirectWatchSize(), 1);
});
