import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const guard = join(dirname(fileURLToPath(import.meta.url)), "guard-kill");

function verdict(command) {
  const run = spawnSync(guard, [], { input: JSON.stringify({ tool_input: { command } }), encoding: "utf8" });
  assert.ok(run.status === 0 || run.status === 2, `guard exited ${run.status}: ${run.stderr}`);
  return run.status === 2 ? "blocked" : "allowed";
}

function seeded(seed) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}
const pick = (random, items) => items[Math.floor(random() * items.length)];

// Seeded property: a kill whose target comes from a pid search (pgrep, lsof, or a ps |
// grep pipe) is refused, however the search and the kill are wrapped, quoted or joined.
// The same kill of a literal pid is allowed.
const searches = ["pgrep -f {p}", "lsof -t -i :{n}", "ps -Ao pid,command | grep {p} | awk '{print $1}'"];
const kills = ["kill $({s})", "{s} | xargs kill", "pids=$({s}); kill $pids", "for p in $({s}); do kill $p; done"];
const words = ["cargo", "gpui-checks", "bb-push", "ardia"];
const wrappers = ["", "sudo -n ", "timeout 5 ", "command ", "env "];

for (let seed = 1; seed <= 40; seed++) {
  test(`seed ${seed}: a kill of a pid search is refused`, () => {
    const random = seeded(seed);
    const search = pick(random, searches).replace("{p}", pick(random, words)).replace("{n}", String(9000 + Math.floor(random() * 999)));
    const kill = pick(random, kills).replaceAll("{s}", search);
    const command = `${pick(random, wrappers)}${kill}`;
    assert.equal(verdict(command), "blocked", `seed ${seed}: allowed ${JSON.stringify(command)}`);
  });
  test(`seed ${seed}: a kill of a literal pid is allowed`, () => {
    const random = seeded(seed * 7919);
    const pid = 1000 + Math.floor(random() * 90000);
    assert.equal(verdict(`kill ${pid}`), "allowed", `seed ${seed}: literal pid refused`);
  });
}
