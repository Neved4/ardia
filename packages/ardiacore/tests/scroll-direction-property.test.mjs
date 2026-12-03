import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const script = readFileSync(new URL("../ios/page_script.js", import.meta.url), "utf8");
const source = script.match(/const scrollDirection = (\(\) => \{[\s\S]*?\n {2}\});\n/)?.[1];
assert.ok(source, "page_script.js defines scrollDirection");
const scrollDirection = new Function(`return ${source}`)();

function rng(seed) {
  let s = seed >>> 0;
  const next = () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
  return { int: (n) => Math.floor(next() * n) };
}

test("a user scroll against the last wheel direction never asks for the bar to hide (random walks)", () => {
  for (let run = 0; run < 300; run++) {
    const r = rng(31 + run);
    const d = scrollDirection();
    const viewport = 800;
    const range = 20000;
    let y = 5000;
    let now = 1000;
    d.rebase(y);
    for (let step = 0; step < 60; step++) {
      const wheelUp = r.int(2) === 0;
      d.wheeled(0, wheelUp ? -40 : 40, false);
      const pushes = 1 + r.int(6);
      for (let i = 0; i < pushes; i++) {
        now += 16;
        const magnitude = 1 + r.int(60);
        const against = wheelUp ? magnitude : -magnitude;
        const next = Math.min(range, Math.max(0, y + against));
        const moved = next - y;
        y = next;
        const state = d.scrolled(y, range, viewport, now, true);
        if (moved * (wheelUp ? -1 : 1) < 0) assert.notEqual(state, "down", `run ${run} step ${step}`);
      }
      now += 400;
    }
  }
});
