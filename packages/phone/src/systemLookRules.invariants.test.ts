/// <reference types="node" />
// Invariants for the system look store: what it reports, when listeners hear about a change,
// when it watches the system, and how refresh applies later reads. Deterministic tests with a
// fake source. Counterexamples are gated behind ARDIA_COUNTEREXAMPLES=1, as --ignored is in Rust.
import assert from "node:assert/strict";
import { test } from "node:test";
import { createSystemLookStore, type SystemLookNow } from "./systemLookRules.ts";

const counterexample = process.env.ARDIA_COUNTEREXAMPLES ? test : test.skip;

const OFF: SystemLookNow = { reduceMotion: false, reduceTransparency: false };
const MOTION: SystemLookNow = { reduceMotion: true, reduceTransparency: false };
const BLUR: SystemLookNow = { reduceMotion: false, reduceTransparency: true };
const BOTH: SystemLookNow = { reduceMotion: true, reduceTransparency: true };
const VALUES = [OFF, MOTION, BLUR, BOTH];

function fakeSource(initial: SystemLookNow | null) {
  let current = initial;
  const watchers = new Set<(now: SystemLookNow) => void>();
  const resumers = new Set<() => void>();
  const pendingLater: { resolve: (now: SystemLookNow) => void; reject: (e: unknown) => void }[] = [];
  const counts = { watch: 0, unwatch: 0 };
  const source = {
    read: () => current,
    readLater: () => new Promise<SystemLookNow>((resolve, reject) => pendingLater.push({ resolve, reject })),
    watch: (changed: (now: SystemLookNow) => void) => {
      counts.watch++;
      watchers.add(changed);
      return () => {
        counts.unwatch++;
        watchers.delete(changed);
      };
    },
    onResume: (resumed: () => void) => {
      resumers.add(resumed);
      return () => {
        resumers.delete(resumed);
      };
    },
  };
  return {
    source,
    pendingLater,
    counts,
    setCurrent: (now: SystemLookNow | null) => {
      current = now;
    },
    emit: (now: SystemLookNow) => {
      current = now;
      for (const w of [...watchers]) w(now);
    },
    resume: () => {
      for (const r of [...resumers]) r();
    },
  };
}

test("get reports the value read at creation, or the all-off default when nothing is known", () => {
  assert.deepEqual(createSystemLookStore(fakeSource(MOTION).source).get(), MOTION);
  assert.deepEqual(createSystemLookStore(fakeSource(null).source).get(), OFF);
});

test("a listener is told once per distinct change, and never for an unchanged value", () => {
  const f = fakeSource(OFF);
  const store = createSystemLookStore(f.source);
  let calls = 0;
  store.subscribe(() => calls++);
  assert.equal(calls, 0, "subscribing alone is not a change");
  f.emit(OFF);
  assert.equal(calls, 0);
  f.emit(MOTION);
  f.emit(MOTION);
  assert.equal(calls, 1);
  f.emit(BOTH);
  assert.equal(calls, 2);
});

test("watching starts with the first subscriber and stops when the last one leaves; a new subscriber watches again", () => {
  const f = fakeSource(OFF);
  const store = createSystemLookStore(f.source);
  const a = store.subscribe(() => {});
  const b = store.subscribe(() => {});
  assert.equal(f.counts.watch, 1);
  a();
  assert.equal(f.counts.unwatch, 0, "one subscriber still listening");
  b();
  assert.equal(f.counts.unwatch, 1);
  store.subscribe(() => {});
  assert.equal(f.counts.watch, 2);
});

test("calling an unsubscribe handle twice is harmless", () => {
  const f = fakeSource(OFF);
  const store = createSystemLookStore(f.source);
  const off = store.subscribe(() => {});
  off();
  off();
  assert.equal(f.counts.unwatch, 1);
});

test("refresh applies a value read later; a failed later read leaves the value unchanged", async () => {
  const f = fakeSource(null);
  const store = createSystemLookStore(f.source);
  store.refresh();
  f.pendingLater[0]!.resolve(MOTION);
  await new Promise((r) => setImmediate(r));
  assert.deepEqual(store.get(), MOTION);

  const g = fakeSource(null);
  const other = createSystemLookStore(g.source);
  other.refresh();
  g.pendingLater[0]!.reject(new Error("unavailable"));
  await new Promise((r) => setImmediate(r));
  assert.deepEqual(other.get(), OFF);
});

test("after any sequence of watch events and resumes, get equals the most recent value the system reported", () => {
  for (let seed = 1; seed <= 200; seed++) {
    let s = seed >>> 0;
    const next = (n: number) => {
      s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
      return Math.floor((s / 4294967296) * n);
    };
    const f = fakeSource(OFF);
    const store = createSystemLookStore(f.source);
    store.subscribe(() => {});
    let latest = OFF;
    for (let step = 0; step < 40; step++) {
      const value = VALUES[next(VALUES.length)]!;
      if (next(2) === 0) {
        f.emit(value);
        latest = value;
      } else {
        f.setCurrent(value);
        f.resume();
        latest = value;
      }
      assert.deepEqual(store.get(), latest, `seed ${seed} step ${step}`);
    }
  }
});

counterexample("COUNTEREXAMPLE: an unsubscribe handle removes only its own listener, even when the same function was subscribed twice", () => {
  const f = fakeSource(OFF);
  const store = createSystemLookStore(f.source);
  const listener = () => {};
  let calls = 0;
  const counted = () => {
    calls++;
    listener();
  };
  const first = store.subscribe(counted);
  store.subscribe(counted);
  first();
  f.emit(MOTION);
  assert.equal(calls, 1, "the second subscription still holds the listener and must still hear the change");
});

counterexample("COUNTEREXAMPLE: a later read issued before a newer synchronous read must not overwrite the newer value", async () => {
  const f = fakeSource(null);
  const store = createSystemLookStore(f.source);
  store.refresh(); // read is null: a later read is requested and held
  f.setCurrent(BLUR);
  store.refresh(); // read now knows the value: applied at once
  assert.deepEqual(store.get(), BLUR);
  f.pendingLater[0]!.resolve(MOTION); // the older request answers last
  await new Promise((r) => setImmediate(r));
  assert.deepEqual(store.get(), BLUR, "the newer observation must win");
});
