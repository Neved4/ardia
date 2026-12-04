import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const script = readFileSync(new URL("../../../../packages/ardiacore/ios/page_script.js", import.meta.url), "utf8");
const start = script.indexOf("    const NavigatorType = window.Navigator;");
const end = script.indexOf("  } catch (e) {}\n", start);
assert.ok(start > 0 && end > start, "page_script.js has the DRM block");
const source = script.slice(start, end);

const SEEDS = 300;
const KEY_SYSTEMS = ["com.widevine.alpha", "com.microsoft.playready", "com.apple.fps.1_0"];

function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

class HTMLMediaElement {
  constructor(state = {}) {
    Object.assign(this, { paused: true, ended: false, readyState: 0, currentTime: 0, mediaKeys: null, error: null }, state);
    this.listeners = {};
  }
  addEventListener(type, fn) {
    (this.listeners[type] ??= []).push(fn);
  }
}

function page(supported = []) {
  const sent = [];
  const timers = [];
  let now = 0;
  const inDocument = [];
  const playingMedia = [];
  const detachedMediaWatchers = [];
  class Navigator {
    requestMediaKeySystemAccess(keySystem) {
      return supported.includes(keySystem) ? Promise.resolve({ keySystem }) : Promise.reject(new Error("NotSupportedError"));
    }
  }
  const navigator = new Navigator();
  navigator.userActivation = { isActive: false, hasBeenActive: false };
  const document = {
    querySelectorAll: () => inDocument,
    addEventListener() {},
  };
  const setTimeout = (fn, ms) => timers.push({ at: now + ms, fn });
  const guard = (fn) =>
    function () {
      try {
        return Reflect.apply(fn, this, arguments);
      } catch (e) {}
    };
  const run = new Function(
    "window",
    "document",
    "navigator",
    "HTMLMediaElement",
    "setTimeout",
    "guard",
    "apply",
    "send",
    "playingMedia",
    "detachedMediaWatchers",
    "asNative",
    source,
  );
  run(
    { Navigator },
    document,
    navigator,
    HTMLMediaElement,
    setTimeout,
    guard,
    Reflect.apply,
    (kind, data) => sent.push({ kind, data }),
    playingMedia,
    detachedMediaWatchers,
    (native, call) => new Proxy(native, { apply: (target, self, args) => call(target, self, args) }),
  );
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  return {
    sent,
    async refuse(keySystem) {
      await assert.rejects(navigator.requestMediaKeySystemAccess(keySystem, []));
      await settle();
    },
    addPausedClearVideo(readyState) {
      const m = new HTMLMediaElement({ paused: true, readyState, currentTime: 0 });
      inDocument.push(m);
      return m;
    },
    advance(ms) {
      now += ms;
      for (let due; (due = timers.filter((t) => t.at <= now).sort((a, b) => a.at - b.at)[0]); ) {
        timers.splice(timers.indexOf(due), 1);
        due.fn();
      }
    },
  };
}

test("pinned: a paused clear video at 0 s after a refused Widevine probe does not prompt", async () => {
  const p = page([]);
  p.addPausedClearVideo(4);
  await p.refuse("com.widevine.alpha");
  p.advance(10000);
  assert.deepEqual(p.sent, []);
});

test("seeded: a refused protected-system probe never prompts when every page video is paused and has not tried to play", async () => {
  for (let seed = 1; seed <= SEEDS; seed++) {
    const rnd = mulberry32(seed);
    const key = KEY_SYSTEMS[Math.floor(rnd() * KEY_SYSTEMS.length)];
    const p = page([]);
    const videos = 1 + Math.floor(rnd() * 3);
    for (let i = 0; i < videos; i++) p.addPausedClearVideo(Math.floor(rnd() * 5));
    await p.refuse(key);
    p.advance(10000);
    assert.deepEqual(p.sent, [], `seed ${seed} key ${key} videos ${videos}`);
  }
});
