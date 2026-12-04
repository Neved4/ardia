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

// Seeded property: the snapshot-write invariant restored by 57a7927f5. A full snapshot
// is due only once the logs it would newly retire reach a quarter of its size, so the
// snapshot bytes written during steady browsing stay a small multiple of the change
// bytes they retire. A timer that rewrites the replica regardless breaks that bound.
function seededWalk(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}

async function steadyBrowsing(seed: number, keys: number) {
  const random = seededWalk(seed);
  const folder = new Folder();
  const a = new Device("devA", folder, { pruneGrace: 60 * 60_000 });
  for (let i = 0; i < keys; i++) a.store.set(`x:h${i}`, { t: `https://example.com/page/${i}`, n: 3, vt: Array.from({ length: 20 }, (_, j) => 1_790_000_000_000 + i * 1000 + j) });
  await a.sync();
  let snapshots = 0;
  let snapshotBytes = 0;
  let logBytes = 0;
  const seen = new Set(folder.scope("s").keys());
  for (let step = 0; step < 2 * 240; step++) {
    folder.now += 15_000;
    const edits = random() < 0.7 ? 1 : 1 + Math.floor(random() * 3);
    for (let e = 0; e < edits; e++) {
      const i = Math.floor(random() * keys);
      a.store.set(`x:h${i}`, { t: `https://example.com/page/${i}`, n: 4 + step, vt: [folder.now] });
    }
    await a.sync();
    for (const [id, e] of folder.scope("s")) {
      if (seen.has(id)) continue;
      seen.add(id);
      if (e.payload.includes('"kind":"snapshot"')) {
        snapshots++;
        snapshotBytes += e.payload.length;
      } else logBytes += e.payload.length;
    }
  }
  assert.ok(snapshotBytes <= Math.max(logBytes, 1) * 8, `seed ${seed} keys ${keys}: snapshots ${snapshotBytes} bytes against ${logBytes} bytes of changes`);
}

for (const keys of [400, 800]) {
  for (let seed = 1; seed <= 3; seed++) {
    test(`seed ${seed}, ${keys} records: steady small edits write few snapshots`, async () => {
      await steadyBrowsing(seed, keys);
    });
  }
}
