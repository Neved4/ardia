import { test } from "node:test";
import assert from "node:assert/strict";
import { setConsentPeriod, consentToken, countFor } from "./consentPeriod.ts";

const rng = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff);

test("countFor counts only under the live consent period", () => {
  const next = rng(20260401);
  for (let i = 0; i < 300; i++) {
    const sharing = next() < 0.6;
    const epoch = next() < 0.8 ? `epoch-${Math.floor(next() * 5)}` : null;
    setConsentPeriod(sharing, epoch);
    const live = consentToken();
    const candidates = [undefined, null, `stale-${i}`, live];
    for (const token of candidates) {
      let calls = 0;
      countFor(token, () => calls++);
      const shouldCount = live !== null && token === live;
      assert.equal(calls, shouldCount ? 1 : 0, `sharing=${sharing} epoch=${epoch} token=${String(token)}`);
    }
  }
});

test("countFor with undefined consent and sharing off counts nothing", () => {
  setConsentPeriod(false, null);
  let calls = 0;
  countFor(undefined, () => calls++);
  assert.equal(calls, 0);
});
