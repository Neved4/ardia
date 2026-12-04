// Runs node:test files that import the store graph. The graph reaches native and
// React Native modules that Node's type stripping cannot load, so each entry is
// bundled with esbuild and those modules are stubbed. Missing named exports are
// discovered from the bundler's errors and added to the stubs until it builds.
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, readdirSync, readFileSync } from "node:fs";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// The test-native expo module maps native module names to the test implementations, so the
// bundle uses it for expo-modules-core and routes @ardia/shell through it.
const TEST_EXPO = fileURLToPath(new URL("../src/test-native/expo.ts", import.meta.url));
const TEST_HISTORY = fileURLToPath(new URL("../src/test-native/history.ts", import.meta.url));
const STUB = /^@ardia\/(shell|ardiacore)(\/.*)?$|^(expo|expo-.*|react-native|react-native-macos)(\/.*)?$/;
const MISSING = /No matching export in "stub:([^"]+)" for import "([^"]+)"/;
const dir = mkdtempSync(join(tmpdir(), "ardia-bundled-"));

// Tests may read fixture files relative to their own URL; copy each entry's sibling fixtures/ next to the bundle.
function copyFixtures(entry) {
  const src = join(resolve(entry), "..", "fixtures");
  if (existsSync(src)) cpSync(src, join(dir, "fixtures"), { recursive: true });
}

// Named imports from the native packages are read from source up front. The bundler reports only
// some of them as missing, and an unreported name is left undeclared in the bundle (ReferenceError).
const SRC = fileURLToPath(new URL("../src", import.meta.url));
const NATIVE_IMPORT = /(?:import|export)\s*(?:type\s+)?\{([^}]*)\}\s*from\s*["'](@ardia\/(?:shell|ardiacore))["']/g;
function nativeNamesFromSource() {
  const found = new Map();
  const walk = (dir) => {
    for (const ent of readdirSync(dir, { withFileTypes: true })) {
      const at = join(dir, ent.name);
      if (ent.isDirectory()) { if (ent.name !== "node_modules") walk(at); continue; }
      if (!/\.(ts|tsx|mjs|js)$/.test(ent.name)) continue;
      const text = readFileSync(at, "utf8");
      for (const hit of text.matchAll(NATIVE_IMPORT)) {
        const set = found.get(hit[2]) ?? new Set();
        for (const spec of hit[1].split(",")) {
          const name = spec.replace(/^\s*type\s+/, "").split(/\s+as\s+/)[0].trim();
          if (name && name !== "default" && !name.startsWith("type ")) set.add(name);
        }
        found.set(hit[2], set);
      }
    }
  };
  walk(SRC);
  return found;
}

async function bundle(entry) {
  const { build } = await import("esbuild");
  const names = nativeNamesFromSource();
  for (let round = 0; round < 500; round++) {
    const plugin = {
      name: "native-stubs",
      setup(b) {
        b.onResolve({ filter: /.*/ }, (a) => (a.path === TEST_EXPO ? { path: TEST_EXPO } : undefined));
        b.onResolve({ filter: /(^|\/)platform\/history(\.ts)?$/ }, (a) => (a.path.includes("test-native") ? undefined : { path: TEST_HISTORY }));
      b.onResolve({ filter: /^expo-modules-core$/ }, () => ({ path: TEST_EXPO }));
      b.onResolve({ filter: STUB }, (a) => ({ path: a.path, namespace: "stub" }));
        b.onLoad({ filter: /.*/, namespace: "stub" }, (a) => {
          const exports = [...(names.get(a.path) ?? [])].map((n) => `export const ${n} = P;`).join("\n");
          if (a.path === "@ardia/shell") {
            const extra = [...(names.get(a.path) ?? [])].filter((n) => n !== "nativeModule").map((n) => `export const ${n} = () => undefined;`).join("\n");
            return { contents: `import { requireNativeModule } from ${JSON.stringify(TEST_EXPO)};\nexport const nativeModule = (name) => requireNativeModule(name);\nexport default {};\n${extra}`, loader: "js" };
          }
          const contents = `const P = new Proxy(function () {}, { get: () => P, apply: () => P, construct: () => P });\nexport default P;\n${exports}`;
          return { contents, loader: "js" };
        });
      },
    };
    try {
      const result = await build({
        entryPoints: [entry],
        bundle: true,
        platform: "node",
        format: "esm",
        write: false,
        jsx: "automatic",
        logLevel: "silent",
        banner: { js: "globalThis.__DEV__ = false;" },
        plugins: [plugin],
      });
      const out = join(dir, basename(entry).replace(/\.mjs$/, ".bundle.mjs"));
      writeFileSync(out, result.outputFiles[0].text);
      return out;
    } catch (error) {
      let added = 0;
      for (const message of error.errors ?? []) {
        const hit = MISSING.exec(message.text);
        if (!hit) continue;
        const set = names.get(hit[1]) ?? new Set();
        if (!set.has(hit[2])) {
          set.add(hit[2]);
          names.set(hit[1], set);
          added++;
        }
      }
      if (!added) throw new Error(error.errors?.map((e) => e.text).join("\n") ?? String(error));
    }
  }
  throw new Error(`stub discovery did not converge for ${entry}`);
}

const entries = process.argv.slice(2).map((f) => resolve(f));
let failed = false;
for (const entry of entries) {
  copyFixtures(entry);
  const out = await bundle(entry);
  const run = spawnSync(process.execPath, ["--no-warnings", "--test", "--test-timeout=1800000", out], { stdio: "inherit" });
  if (run.status !== 0) failed = true;
}
process.exit(failed ? 1 : 0);
