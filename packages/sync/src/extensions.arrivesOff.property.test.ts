import assert from "node:assert/strict";
import { test } from "node:test";
import { extensionsAdapter, type ExtensionChange, type LocalExtension } from "./extensions.ts";
import { Clock } from "./hlc.ts";
import { syncScope } from "./scope.ts";
import type { Listing, ScopeState, Transport } from "./scopeState.ts";

// Older layouts keep emptyScope in scope.ts; newer ones in scopeState.ts.
async function loadEmptyScope(): Promise<() => ScopeState> {
  try {
    return (await import("./scopeState.ts")).emptyScope;
  } catch {
    return (await import("./scope.ts")).emptyScope;
  }
}
const emptyScope = await loadEmptyScope();

const IDS = ["a", "b", "c", "d", "e", "f"].map((c) => c.repeat(32));

class Folder {
  files = new Map<string, string>();
  counter = 0;
  transport(): Transport {
    return {
      write: async (_scope, payload) => {
        const id = `f${++this.counter}`;
        this.files.set(id, payload);
        return id;
      },
      read: async (_scope, known): Promise<Listing> => ({
        files: [...this.files].filter(([id]) => !known.includes(id)).map(([id, payload]) => ({ id, payload })),
        pending: [],
        damaged: [],
        present: [...this.files.keys()],
      }),
      remove: async (_scope, ids) => {
        for (const id of ids) this.files.delete(id);
      },
    };
  }
}

class Browser {
  installed = new Map<string, LocalExtension>();
  changes: ExtensionChange[] = [];
  state: ScopeState = emptyScope();
  clock: Clock;
  readonly id: string;
  readonly folder: Folder;
  constructor(id: string, folder: Folder) {
    this.id = id;
    this.folder = folder;
    this.clock = new Clock(id, null, () => 1_000_000);
  }
  host() {
    return {
      read: async () => ({ ready: true, extensions: [...this.installed.values()].map((e) => ({ ...e })), pending: [], settling: [], queued: [] }),
      change: async (change: ExtensionChange) => {
        this.changes.push(change);
        if (change.kind === "install") {
          this.installed.set(change.id, { id: change.id, syncable: true, version: "1.0", fingerprint: "fp", approved: false, userDisabled: !change.record.on, incognito: change.record.inc, pinned: change.record.pin });
        }
        return true;
      },
      intents: () => ({}),
      settleIntents: () => {},
      keepInstalled: () => {},
      hold: async () => true,
      release: async () => true,
    };
  }
  async sync() {
    const adapter = extensionsAdapter(this.host() as never);
    return syncScope({ scope: "s", state: this.state, transport: this.folder.transport(), adapters: [adapter], clock: this.clock, device: this.id, now: () => 1_000_000, options: { pruneGrace: 0 } });
  }
}

function seeded(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}

// Seeded property: an extension installed on one device arrives on another turned off
// and not in incognito, whatever its enabled, incognito and pinned state was there. Its
// pin state still comes across.
for (let seed = 1; seed <= 25; seed++) {
  test(`seed ${seed}: an extension that arrives from another device starts off and not incognito`, async () => {
    const random = seeded(seed);
    const folder = new Folder();
    const a = new Browser("a", folder);
    const id = IDS[Math.floor(random() * IDS.length)]!;
    // Enabled on the first device, so arriving on would be the bug. Incognito and pin vary.
    const flags = { userDisabled: false, incognito: random() < 0.5, pinned: random() < 0.5 };
    a.installed.set(id, { id, syncable: true, version: "1.0", fingerprint: "fp", approved: true, ...flags });
    await a.sync();
    await a.sync();

    const b = new Browser("b", folder);
    await b.sync();
    await b.sync();
    const install = b.changes.find((c): c is Extract<ExtensionChange, { kind: "install" }> => c.kind === "install" && c.id === id);
    assert.ok(install, `seed ${seed}: the extension never arrived on the other device`);
    assert.equal(install.record.on, false, `seed ${seed}: arrived enabled`);
    assert.equal(install.record.inc, false, `seed ${seed}: arrived in incognito`);
    assert.equal(install.record.pin, !!flags.pinned, `seed ${seed}: the pin did not come across`);
  });
}
