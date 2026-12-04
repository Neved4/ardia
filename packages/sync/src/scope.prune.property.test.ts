import assert from "node:assert/strict";
import { test } from "node:test";
import { Clock } from "./hlc.ts";
import { compact, restoreJournal, syncScope } from "./scope.ts";

import { emptyScope, type Adapter, type Listing, type LogFile, type ScopeOptions, type ScopeState, type Transport } from "./scopeState.ts";

type Entry = { payload: string; hiddenFrom: Set<string>; partialFor: Set<string>; at: number };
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
        this.scope(scope).set(id, { payload, hiddenFrom: new Set(), partialFor: new Set(), at: this.now });
        return id;
      },
      read: async (scope, known): Promise<Listing> => {
        const listing: Listing = { files: [], pending: [], damaged: [], present: [] };
        for (const [id, e] of this.scope(scope)) {
          listing.present.push(id);
          if (known.includes(id)) continue;
          if (e.hiddenFrom.has(device)) listing.pending.push(id);
          else if (e.partialFor.has(device)) listing.damaged.push({ id, age: 0 });
          else listing.files.push({ id, payload: e.payload });
        }
        return listing;
      },
      remove: async (scope, ids) => {
        for (const id of ids) this.scope(scope).delete(id);
      },
    };
  }
  fileCount(scope = "s") {
    return this.scope(scope).size;
  }
}

class Device {
  store = new Map<string, unknown>();
  settings = new Map<string, unknown>();
  state: ScopeState = emptyScope();
  clock: Clock;
  offset = 0;
  onRead?: () => void;
  afterRead?: () => Promise<void>;
  failWrite?: "before" | "after";
  readonly id: string;
  readonly folder: Folder;
  readonly options: ScopeOptions;
  constructor(id: string, folder: Folder, options: ScopeOptions = {}) {
    this.id = id;
    this.folder = folder;
    this.options = options;
    this.clock = new Clock(id, null, () => this.time());
  }
  time() {
    return this.folder.now + this.offset;
  }
  adapters(): Adapter[] {
    return [
      {
        prefix: "x:",
        extract: () => ({ values: new Map(this.store) }),
        apply: (visible, changed) => {
          for (const k of changed) visible.has(k) ? this.store.set(k, visible.get(k)) : this.store.delete(k);
        },
      },
      {
        prefix: "set:",
        adoptRemoteOnJoin: true,
        extract: () => ({ values: new Map(this.settings) }),
        apply: (visible, changed) => {
          for (const k of changed) if (visible.has(k)) this.settings.set(k, visible.get(k));
        },
      },
    ];
  }
  async sync() {
    const base = this.folder.transport(this.id);
    const transport: Transport = {
      ...base,
      write: async (scope, payload) => {
        const fail = this.failWrite;
        delete this.failWrite;
        if (fail === "before") throw new Error("offline");
        const id = await base.write(scope, payload);
        if (fail === "after") throw new Error("timed out");
        return id;
      },
      read: async (scope, known) => {
        const listing = await base.read(scope, known);
        this.onRead?.();
        await this.afterRead?.();
        return listing;
      },
    };
    return syncScope({
      scope: "s",
      state: this.state,
      transport,
      adapters: this.adapters(),
      clock: this.clock,
      device: this.id,
      now: () => this.time(),
      options: { pruneGrace: 0, persist: async (batches) => this.persist(batches), ...this.options },
    });
  }
  relaunch() {
    this.state = JSON.parse(JSON.stringify(this.state)) as ScopeState;
    this.clock = new Clock(this.id, this.clock.last, () => this.time());
  }
  saved = JSON.stringify(emptyScope());
  savedClock: string | null = null;
  journal = new Map<number, LogFile>();
  persist(batches: LogFile[]) {
    for (const f of batches) this.journal.set(f.seq, JSON.parse(JSON.stringify(f)) as LogFile);
  }
  save() {
    this.saved = JSON.stringify(this.state);
    this.savedClock = this.clock.last;
    for (const seq of this.journal.keys()) if (seq <= this.state.seq) this.journal.delete(seq);
  }
  crash() {
    this.state = JSON.parse(this.saved) as ScopeState;
    this.clock = new Clock(this.id, this.savedClock, () => this.time());
    restoreJournal(this.state, [...this.journal.values()], this.clock);
  }
}

const snapshot = (d: Device) => Object.fromEntries([...d.store].sort(([a], [b]) => a.localeCompare(b)));
async function syncAll(devices: Device[], rounds = 2) {
  for (let i = 0; i < rounds; i++) for (const d of devices) await d.sync();
}
function barrier(count: number) {
  let arrived = 0;
  let release!: () => void;
  const all = new Promise<void>((resolve) => (release = resolve));
  return async () => {
    if (++arrived === count) release();
    await all;
  };
}

async function concurrently(devices: Device[]) {
  const gate = barrier(devices.length);
  for (const d of devices) d.afterRead = gate;
  const results = await Promise.all(devices.map((d) => d.sync()));
  for (const d of devices) delete d.afterRead;
  return results;
}


// Seeded property: the pruning invariant the fix restores. A cycle that writes no
// snapshot may only retire logs covered by its own device's newest snapshot. Two
// devices that compact at the same moment hold snapshots with equal vectors, and an
// idle prune an hour later must leave at least one of them, so a joining device
// still receives every record.
function seeded(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}

async function concurrentlyTest(seed: number, rounds: number) {
  const random = seeded(seed);
  const folder = new Folder();
  const hour = 60 * 60_000;
  const opts: ScopeOptions = { pruneGrace: hour };
  const [a, b] = ["devA", "devB"].map((id) => new Device(id, folder, opts)) as [Device, Device];
  let n = 0;
  for (let round = 0; round < rounds; round++) {
    opts.compactAfterFiles = 1000;
    const logs = 20 + Math.floor(random() * 30);
    for (let i = 0; i < logs; i++) {
      folder.now += 1000;
      for (const d of [a, b]) {
        d.store.set(`x:${d.id}-${Math.floor(random() * 8)}-${n++}`, n);
        await d.sync();
      }
    }
    delete opts.compactAfterFiles;
    folder.now += 11 * 60_000;
    await concurrently([a, b]);
    folder.now += hour + 60_000;
    for (let i = 0; i < 3; i++) await concurrently([a, b]);
    const snapshots = [...folder.scope("s").values()].filter((e) => e.payload.includes('"kind":"snapshot"'));
    assert.ok(snapshots.length >= 1, `seed ${seed} round ${round}: folder emptied of snapshots`);
    const c = new Device(`devC${round}`, folder, opts);
    await c.sync();
    assert.equal(c.store.size, a.store.size, `seed ${seed} round ${round}: joiner lost records`);
    assert.deepEqual(snapshot(c), snapshot(a));
  }
}

for (let seed = 1; seed <= 12; seed++) {
  test(`seed ${seed}: idle pruning after equal-vector compaction keeps a snapshot and every record`, async () => {
    await concurrentlyTest(seed, 2);
  });
}

test("pinned example: two Macs with 41 logs each compact together, then prune together", async () => {
  const folder = new Folder();
  const hour = 60 * 60_000;
  const opts: ScopeOptions = { pruneGrace: hour, compactAfterFiles: 1000 };
  const [a, b] = ["devA", "devB"].map((id) => new Device(id, folder, opts)) as [Device, Device];
  for (let i = 0; i < 41; i++) {
    folder.now += 1000;
    for (const d of [a, b]) {
      d.store.set(`x:${d.id}-${i}`, i);
      await d.sync();
    }
  }
  delete opts.compactAfterFiles;
  folder.now += 11 * 60_000;
  await concurrently([a, b]);
  folder.now += hour + 60_000;
  for (let i = 0; i < 3; i++) await concurrently([a, b]);
  const snapshots = [...folder.scope("s").values()].filter((e) => e.payload.includes('"kind":"snapshot"'));
  assert.ok(snapshots.length >= 1, "folder emptied of snapshots");
  const c = new Device("devC", folder, opts);
  await c.sync();
  assert.equal(c.store.size, 82);
});
