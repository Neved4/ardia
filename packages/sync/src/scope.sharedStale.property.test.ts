import assert from "node:assert/strict";
import { test } from "node:test";
import { Clock } from "./hlc.ts";
import { syncScope } from "./scope.ts";
import type { Adapter, Listing, ScopeState, Transport } from "./scopeState.ts";

// Older layouts keep emptyScope in scope.ts; newer ones in scopeState.ts.
async function loadEmptyScope(): Promise<() => ScopeState> {
  try {
    return (await import("./scopeState.ts")).emptyScope;
  } catch {
    return (await import("./scope.ts")).emptyScope;
  }
}
const emptyScope = await loadEmptyScope();

type Entry = { payload: string; from: string; hiddenFrom: Set<string>; damagedFor: Set<string> };
class Folder {
  scopes = new Map<string, Map<string, Entry>>();
  counter = 0;
  now = 0;
  scope(name: string) {
    let s = this.scopes.get(name);
    if (!s) this.scopes.set(name, (s = new Map()));
    return s;
  }
  transport(device: string): Transport {
    return {
      write: async (scope, payload) => {
        const id = `f${++this.counter}`;
        this.scope(scope).set(id, { payload, from: device, hiddenFrom: new Set(), damagedFor: new Set() });
        return id;
      },
      read: async (scope, known): Promise<Listing> => {
        const listing: Listing = { files: [], pending: [], damaged: [], present: [] };
        for (const [id, e] of this.scope(scope)) {
          listing.present.push(id);
          if (known.includes(id)) continue;
          if (e.hiddenFrom.has(device)) listing.pending.push(id);
          else if (e.damagedFor.has(device)) listing.damaged.push({ id, age: 0 });
          else listing.files.push({ id, payload: e.payload });
        }
        return listing;
      },
      remove: async (scope, ids) => {
        for (const id of ids) this.scope(scope).delete(id);
      },
    };
  }
}

class Device {
  store = new Map<string, unknown>();
  state: ScopeState = emptyScope();
  clock: Clock;
  readonly id: string;
  readonly folder: Folder;
  constructor(id: string, folder: Folder) {
    this.id = id;
    this.folder = folder;
    this.clock = new Clock(id, null, () => folder.now);
  }
  adapters(): Adapter[] {
    return [
      {
        prefix: "share:",
        publishAfterPull: true,
        extract: (_base: unknown, _queued: unknown, _now: unknown, known?: (key: string) => boolean) => ({
          values: new Map([...this.store].filter(([k]) => !(known && known(k)))),
        }),
        apply: (visible, changed) => {
          for (const k of changed) visible.has(k) ? this.store.set(k, visible.get(k)) : this.store.delete(k);
        },
      },
    ];
  }
  async sync() {
    return syncScope({
      scope: "s",
      state: this.state,
      transport: this.folder.transport(this.id),
      adapters: this.adapters(),
      clock: this.clock,
      device: this.id,
      now: () => this.folder.now,
      options: { pruneGrace: 0 },
    });
  }
}

// Seeded property: a device that joins with an older local copy of a share: key must not
// publish that copy over the record the scope already holds. It waits for its first pull,
// then takes the scope's value, and the other device keeps it.
function seeded(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}

for (let seed = 1; seed <= 25; seed++) {
  test(`seed ${seed}: a joiner with a stale share: copy does not overwrite the scope's record`, async () => {
    const random = seeded(seed);
    const folder = new Folder();
    const a = new Device("a", folder);
    const key = `share:k${Math.floor(random() * 100)}`;
    const remote = `remote${Math.floor(random() * 1000)}`;
    a.store.set(key, remote);
    folder.now = 1000;
    await a.sync();

    const b = new Device("b", folder);
    b.store.set(key, `stale${Math.floor(random() * 1000)}`);
    folder.now = 2000;
    await b.sync();
    await a.sync();
    await b.sync();
    assert.equal(a.store.get(key), remote, `seed ${seed}: the scope's share value was overwritten by a stale copy`);
    assert.equal(b.store.get(key), remote, `seed ${seed}: the joiner did not take the scope's share value`);
  });
}
