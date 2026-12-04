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
        extract: () => ({ values: new Map(this.store) }),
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
  sharedWritesFrom(folder: Folder) {
    return [...folder.scope("s").values()].filter((e) => e.from === this.id && e.payload.includes('"share:')).length;
  }
}

// Seeded property: a sharing device that has a damaged file still to be read must not
// publish its share: data until that file is whole. Once it is read, the share goes out.
function seeded(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}

for (let seed = 1; seed <= 25; seed++) {
  test(`seed ${seed}: a sharing device waits out a damaged file before it publishes its share data`, async () => {
    const random = seeded(seed);
    const folder = new Folder();
    const a = new Device("a", folder);
    const keys = 1 + Math.floor(random() * 4);
    for (let i = 0; i < keys; i++) a.store.set(`share:k${i}`, `v${Math.floor(random() * 1000)}`);
    await a.sync();
    await a.sync();
    const damaged = [...folder.scope("s").keys()].at(-1)!;
    folder.scope("s").get(damaged)!.damagedFor.add("b");

    const b = new Device("b", folder);
    b.store.set("share:mine", `local${Math.floor(random() * 1000)}`);
    b.state.joined = true;
    await b.sync();
    assert.equal(b.sharedWritesFrom(folder), 0, `seed ${seed}: published share data while a file was damaged`);

    folder.scope("s").get(damaged)!.damagedFor.delete("b");
    await b.sync();
    await b.sync();
    assert.ok(b.sharedWritesFrom(folder) >= 1, `seed ${seed}: share data never went out once the file was whole`);
  });
}
