import assert from "node:assert/strict";
import { test } from "node:test";
import { Clock } from "./hlc.ts";
import { syncScope } from "./scope.ts";
import { emptyScope, type Adapter, type Listing, type ScopeState, type Transport } from "./scopeState.ts";

type Entry = { payload: string; hiddenFrom: Set<string>; damagedFor: Set<string> };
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
        this.scope(scope).set(id, { payload, hiddenFrom: new Set(), damagedFor: new Set() });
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
  settings = new Map<string, unknown>();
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

// Seeded property: a joining device must not finish joining while a file from another
// device is still held back, either still downloading or damaged inside the give-up
// window. It stays joining until that file lands, and then takes the remote setting.
function seeded(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
}

const THEMES = ["dark", "light", "sepia", "mono"];

for (const mode of ["pending", "damaged"] as const) {
  for (let seed = 1; seed <= 25; seed++) {
    test(`seed ${seed}, ${mode}: a joiner stays joining while a file from another device is held back, and takes the remote setting once it lands`, async () => {
      const random = seeded(seed);
      const folder = new Folder();
      const a = new Device("a", folder);
      const remote = THEMES[Math.floor(random() * THEMES.length)]!;
      const local = THEMES.filter((t) => t !== remote)[Math.floor(random() * (THEMES.length - 1))]!;
      a.settings.set("set:theme", remote);
      await a.sync();
      await a.sync();
      folder.now += 1000;
      a.settings.set("set:font", "serif");
      await a.sync();
      assert.ok(folder.scope("s").size >= 2, `seed ${seed}: fixture needs two files, has ${folder.scope("s").size}`);
      const held = [...folder.scope("s").keys()].at(-1)!;
      const entry = folder.scope("s").get(held)!;
      if (mode === "pending") entry.hiddenFrom.add("b");
      else entry.damagedFor.add("b");

      const b = new Device("b", folder);
      b.state.awaitRemote = true;
      b.settings.set("set:theme", local);
      await b.sync();
      assert.equal(b.state.joined, false, `seed ${seed} ${mode}: joined while a file was still held back`);

      entry.hiddenFrom.delete("b");
      entry.damagedFor.delete("b");
      await b.sync();
      assert.equal(b.state.joined, true, `seed ${seed} ${mode}: did not join once the file landed`);
      assert.equal(b.settings.get("set:theme"), remote, `seed ${seed} ${mode}: joiner kept its own setting over the remote one`);
    });
  }
}
