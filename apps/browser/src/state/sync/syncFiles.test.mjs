import assert from "node:assert/strict";
import { test } from "node:test";

globalThis.__DEV__ = false;
globalThis.acTestNativeModules = {
  ArdiaSync: {
    sealLocal: async (text) => `sealed:${text}`,
    openLocal: async (sealed) => (sealed.startsWith("sealed:") ? sealed.slice(7) : null),
  },
};

const shell = await import("../../test-native/index.ts");
const { syncFiles } = await import("./syncFiles.ts");
const { emptyDoc } = await import("./syncDoc.ts");
const { emptyScope } = await import("@ardia/sync");

test("an oversized checkpoint compacts repeated failed applies and saves", async () => {
  shell.docs.clear();
  const doc = { ...emptyDoc(), enabled: true, deviceId: "devA", folder: "/sync", seqs: {} };
  const files = syncFiles(() => doc);
  await files.loadState();
  const applying = [
    { id: 1, p: "b:", l: "old-launch", at: 1, f: 1, k: { "b:key": ['"before"', '"after"'] } },
    { id: 2, p: "b:", l: "new-launch", at: 2, f: 1, k: { "b:key": ['"before"', '"after"'] } },
  ];
  const transitions = [
    { id: 3, p: "b:", l: "first", at: 3, f: 1, k: { "b:key": ['"before"', '"after"'] } },
    { id: 4, p: "b:", l: "middle", at: 4, f: 1, k: { "b:key": ['"after"', '"middle"'] } },
    { id: 5, p: "b:", l: "last", at: 5, f: 1, k: { "b:key": ['"before"', '"after"'] } },
  ];
  const scope = { ...emptyScope(), applying };
  Object.defineProperty(scope, "toJSON", {
    value() {
      if (this.applying.length > 1) throw new RangeError("String length exceeds limit");
      return { ...this };
    },
  });
  doc.scopes.app = scope;
  doc.scopes.profile = { ...emptyScope(), applying: transitions };
  await files.checkpoint();
  const saved = JSON.parse(shell.docs.get("sync-state.nns").slice(7));
  assert.deepEqual(saved.scopes.app.applying, [applying[1]]);
  assert.deepEqual(saved.scopes.profile.applying, transitions);
});
