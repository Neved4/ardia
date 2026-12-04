import assert from "node:assert/strict";
import { test } from "node:test";
import { remoteRequestAllowed } from "./providerNetwork.ts";

// Invariant restored by 60b7fe129: a provider request leaves for the network only
// when the URL is plain https to a public DNS name. Any host spelling that a resolver
// could turn into a private or loopback address is refused: IPv4 shorthand (127.1),
// octal or hex forms, IPv4 and IPv6 literals, percent-encoded hosts, and ports spelled
// as their defaults (0443). Failing closed here stops a provider from reaching the
// user's own machine or LAN.

function seeded(seed: number) {
  let s = seed >>> 0;
  const next = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 2 ** 32);
  return {
    pick: <T,>(items: readonly T[]) => items[Math.floor(next() * items.length)]!,
    int: (n: number) => Math.floor(next() * n),
  };
}

const REFUSED_HOSTS = [
  "127.1", "0177.0.0.1", "0x7f000001", "2130706433", "%31%32%37.0.0.1",
  "127.0.0.1", "10.0.0.1", "192.168.1.2", "172.20.0.1", "169.254.169.254", "100.64.0.1", "8.8.8.8",
  "[::1]", "[fd00::1]", "[fe80::1]", "[2606:4700::1111]",
  "localhost", "printer.local", "intranet",
];
const REFUSED_PORTS = ["443", "0443", "0080", "00443"];
const LABELS = ["example", "news", "shop-1", "a", "xn--bnk-sna"];
const TLDS = ["com", "io", "example", "co-uk"];

function dnsName(r: ReturnType<typeof seeded>) {
  const depth = 1 + r.int(3);
  const labels = Array.from({ length: depth }, () => r.pick(LABELS));
  return `${labels.join(".")}.${r.pick(TLDS)}`;
}

for (let seed = 1; seed <= 20; seed++) {
  test(`seed ${seed}: a host that could reach a private address is never a remote request`, () => {
    const r = seeded(seed);
    for (let i = 0; i < 30; i++) {
      const host = r.pick(REFUSED_HOSTS);
      assert.equal(remoteRequestAllowed(`https://${host}/search?q=x`), false, `host ${host}`);
      // The test-only loopback allowance is 127.0.0.1 itself, so only the other hosts stay refused.
      if (host !== "127.0.0.1") assert.equal(remoteRequestAllowed(`https://${host}/search?q=x`, { allowLoopback: true }), false, `host ${host} with loopback`);
      const port = r.pick(REFUSED_PORTS);
      assert.equal(remoteRequestAllowed(`https://${dnsName(r)}:${port}/search?q=x`), false, `port ${port}`);
    }
  });

  test(`seed ${seed}: a plain https DNS name is a remote request`, () => {
    const r = seeded(seed + 1000);
    for (let i = 0; i < 30; i++) {
      const name = dnsName(r);
      assert.equal(remoteRequestAllowed(`https://${name}/search?q=x`), true, name);
    }
  });
}

test("pinned example: the shorthand for 127.0.0.1 is refused, and a non-default port on a DNS name is allowed", () => {
  assert.equal(remoteRequestAllowed("https://127.1/s?q=x"), false);
  assert.equal(remoteRequestAllowed("https://a.com:0443/s?q=x"), false);
  assert.equal(remoteRequestAllowed("https://a.com:8443/s?q=x"), true);
});
