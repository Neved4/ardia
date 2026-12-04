// Invariant: every ImportKind the TypeScript package declares is also a string the Rust importer
// knows. A kind missing on one side would make an import silently skip that kind.
// Reads the sources rather than generating them, so it fails when either side drifts.
import assert from "node:assert/strict";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "..", "..", "..");

function tsKinds() {
  const src = readFileSync(join(here, "index.ts"), "utf8");
  const m = /export type ImportKind =([^;]*);/s.exec(src);
  assert.ok(m, "ImportKind not found");
  return [...m[1].matchAll(/"([A-Za-z]+)"/g)].map((x) => x[1]);
}

function rustText(dir) {
  let out = "";
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) out += rustText(p);
    else if (name.endsWith(".rs")) out += readFileSync(p, "utf8");
  }
  return out;
}

test("every TypeScript ImportKind is a string the Rust importer knows", () => {
  const kinds = tsKinds();
  assert.ok(kinds.length >= 10, `only ${kinds.length} kinds parsed`);
  const rust = rustText(join(repo, "crates", "ardia-app", "src"));
  const missing = kinds.filter((k) => !rust.includes(`"${k}"`));
  assert.deepEqual(missing, [], `kinds the Rust importer does not know`);
});
