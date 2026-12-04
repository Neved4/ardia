import assert from "node:assert/strict";
import { test } from "node:test";
import { Clock } from "./hlc.ts";
import { syncScope } from "./scope.ts";
import { emptyScope, type Adapter, type Listing, type ScopeState, type Transport } from "./scopeState.ts";

const DAY = 86_400_000;

type Status = "whole" | "pending" | "damaged";
class Folder {
  files = new Map<string, { payload: string; status: Map<string, Status> }>();
  counter = 0;
  now = 1_000_000_000_000;
  transport(device: string): Transport {
    return {
      write: async (_scope, payload) => {
        const id = `f${++this.counter}`;
        this.files.set(id, { payload, status: new Map() });
        return id;
      },
      read: async (_scope, known): Promise<Listing> => {
        const listing: Listing = { files: [], pending: [], damaged: [], present: [] };
        for (const [id, file] of this.files) {
          listing.present.push(id);
          if (known.includes(id)) continue;
          const status = file.status.get(device) ?? "whole";
          if (status === "pending") listing.pending.push(id);
          else if (status === "damaged") listing.damaged.push({ id, age: 0 });
          else listing.files.push({ id, payload: file.payload });
        }
        return listing;
      },
      remove: async (_scope, ids) => ids.forEach((id) => this.files.delete(id)),
    };
  }
}

class Mac {
  store = new Map<string, unknown>();
  state: ScopeState = emptyScope();
  offset = 0;
  clock: Clock;
  readonly id: string;
  readonly folder: Folder;
  readonly adapter: (mac: Mac) => Adapter;
  constructor(id: string, folder: Folder, adapter: (mac: Mac) => Adapter) {
    this.id = id;
    this.folder = folder;
    this.adapter = adapter;
    this.clock = new Clock(id, null, () => this.time());
  }
  time() {
    return this.folder.now + this.offset;
  }
  sync() {
    return syncScope({ scope: "s", state: this.state, transport: this.folder.transport(this.id), adapters: [this.adapter(this)], clock: this.clock, device: this.id, now: () => this.time() });
  }
  relaunch() {
    this.state = JSON.parse(JSON.stringify(this.state)) as ScopeState;
    this.clock = new Clock(this.id, this.clock.last, () => this.time());
  }
}

const homes = (mac: Mac): Adapter => ({
  prefix: "ph:",
  publishAfterPull: true,
  extract: () => ({ values: new Map(mac.store) }),
  apply: (visible, changed) => {
    for (const k of changed) visible.has(k) ? mac.store.set(k, visible.get(k)) : mac.store.delete(k);
  },
});

const shares = (mac: Mac): Adapter => ({
  prefix: "sh:",
  publishAfterPull: true,
  extract: (_base, _queued, _now, known) => {
    const values = new Map([...mac.store].filter(([k]) => !known(k)));
    return { values, ignore: (k) => !values.has(k) };
  },
  apply: () => true,
});

async function oneFileFrom(other: Mac, mac: Mac) {
  other.store.set("ph:a", "theirs");
  await other.sync();
  const id = [...other.folder.files.keys()].at(-1)!;
  return { id, status: (s: Status) => other.folder.files.get(id)!.status.set(mac.id, s) };
}

// Seeded property for cc2969931. A file given up on (set aside as "bad") must not hold
// the pending count while it is still failing, and it must be read once it is whole,
// whatever sequence of pending, damaged and whole states and wait times came before.
function seeded(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}

const STATUSES: Status[] = ["pending", "damaged", "whole"];

for (let seed = 1; seed <= 20; seed++) {
  test(`seed ${seed}: a file set aside never holds the pending count and is read once whole`, async () => {
    const random = seeded(seed);
    const folder = new Folder();
    const [a, b] = [new Mac("a", folder, homes), new Mac("b", folder, homes)];
    const file = await oneFileFrom(a, b);
    for (let step = 0; step < 8; step++) {
      file.status(STATUSES[Math.floor(random() * 3)]!);
      folder.now += Math.floor(random() * 2 * DAY);
      await b.sync();
      const setAside = b.state.files[file.id]?.k === "bad";
      if (setAside && folder.files.get(file.id)!.status.get(b.id) !== "whole") {
        assert.equal(b.state.pending, 0, `seed ${seed} step ${step}: a set-aside file holds the pending count`);
      }
    }
    file.status("whole");
    await b.sync();
    assert.equal(b.store.get("ph:a"), "theirs", `seed ${seed}: a file that is whole was not read`);
  });
}
