# TypeScript invariants

This file lists the implicit invariants found in the TypeScript under `packages/`, `apps/` and `tools/`, and what
was checked for each. Locations are the lines where the invariant is enforced or assumed, at the commit this file
was written on.

"Proved" means a property check passes over a bounded or randomized input space, as described in the method column.
These are not machine-checked proofs. The seeded generators are deterministic, so a failure reproduces on every run.
"Counterexample" means a test marked `todo` fails on the input given in its name and its reason string, so the gap is
recorded without failing the suite. Nothing here has been fixed.

## Invariants

| invariant | location (file:line) | status | method |
| --- | --- | --- | --- |
| A provider keyword is 1 to 32 characters, with no whitespace and none of `/ ? # : @ . !` | `packages/core/src/providerConfig.ts:27`, `:32` | proved | Every string of up to 3 symbols from a 20-symbol alphabet, plus 20,000 random strings, compared with an independent spec |
| Accepted provider keywords are unique without regard to case | `packages/core/src/providerConfig.ts:102-104` | proved | 300 seeded lists of 40 random entries, keyword collisions checked after `toLowerCase` |
| An accepted provider with `global: true` has no keyword, and a `suggest` endpoint with no keyword is global | `packages/core/src/providerConfig.ts:77`, `:82` | proved | Same 300 seeded lists, both rules checked on every accepted entry |
| An entry has rows, a url or a suggest endpoint | `packages/core/src/providerConfig.ts:86-87` | proved | Same seeded lists |
| At most 32 providers are accepted, and at most 200 rows are kept per provider | `packages/core/src/providerConfig.ts:49`, `:98` | proved | 100 seeded lists of 60 entries, plus a 40-entry list checked against the cap |
| Provider ids are distinct, and `global` is true exactly when there is no keyword | `packages/core/src/providerConfig.ts:119-126` | proved | 300 seeded lists, ids checked for duplicates in `providerConfigs` output |
| A `suggest` endpoint is `https`, or loopback `http`, and carries a `{query}` slot | `packages/core/src/providerConfig.ts:34-38` | proved | Grid of 10 schemes, 7 hosts and 7 tails, with the rule restated as a regex |
| A provider title of 1 to 60 characters is accepted | `packages/core/src/providerConfig.ts:74` | counterexample | The length check counts UTF-16 units, so a 31-emoji title is rejected. Test: `providerConfig.property.test.ts`, todo |
| `providerText` returns at most `max` characters, trimmed, with single spaces | `packages/core/src/providerRows.ts:29-34` | proved | 200 seeds of 60 random texts with mixed whitespace, format characters and emoji, for maxes 1 to 120 |
| `providerText` removes every format character (Unicode `Cf`) | `packages/core/src/providerRows.ts:22`, `:29` | counterexample | `HIDDEN` lists a subset of `Cf`. U+E0041 (tag character) and U+180E survive. Test: `providerRows.property.test.ts`, todo |
| `safeProviderRows` returns at most the limit, only `http`/`https` URLs, and no repeated page | `packages/core/src/providerRows.ts:50-78` | proved | 200 seeds of rows mixing valid, `javascript:`, `ftp:`, empty and non-string URLs, with limits 1, 3 and 20 |
| The fallback row title is well-formed UTF-16 | `packages/core/src/providerRows.ts:64` | counterexample | `url.slice(0, 120)` splits a surrogate pair. Test: `providerRows.property.test.ts`, todo |
| `fillProviderTemplate` returns an `http`/`https` URL with the encoded query in each slot | `packages/core/src/providerRows.ts:79-82` | proved | 100 seeds with 6 templates and random queries, checked against `encodeURIComponent` |
| `matchProviderRows` returns only input rows, each containing every query token | `packages/core/src/providerRows.ts:104` | proved | 100 seeded queries over a 5-row pool, token containment checked on each returned row |
| Rows from a remote reply have `http`/`https` URLs | `packages/core/src/providerRows.ts:85-101` | counterexample | `parseProviderReply` takes `urls[i]` and object `url` fields without `providerUrl`. Traced path: `apps/browser/src/state/omnibox/configProviders.ts:49` returns the rows, and `apps/browser/src/state/omnibox/providerQueries.ts:42-50` passes them to `onSection` with no URL check. The app path was traced, not run. Tests: `providerRows.property.test.ts`, two todos |
| A validated engine is named, has a one-word lowercase keyword, an `http`/`https` URL and a `%s` slot, and validation is deterministic | `packages/core/src/engines.ts:176-187`, `:189-191` | proved | 200 seeds of 40 random inputs, each accepted input rechecked against the stated rules |
| A keyword already used by another engine is rejected, ignoring case, except for the engine being edited | `packages/core/src/engines.ts:185` | proved | Fixed cases for the edited engine and for another engine's keyword |
| An engine URL has no whitespace or control characters | `packages/core/src/engines.ts:183`, `:184` | counterexample | Only the authority is checked for whitespace. `https://x.example/a b?q=%s` and a URL with a newline in the path are accepted. Test: `engines.property.test.ts`, todo |
| `isHandlerRef` holds exactly for a plain object whose only own key is a string `__handler` | `packages/plugin-sdk/src/protocol.ts:296-304` | proved | Fixed sample set of 22 values covering arrays, primitives, prototype keys and extra keys |
| `isSurfaceMessage` accepts only the three kinds, with a string `surfaceId` | `packages/plugin-sdk/src/protocol.ts:306-309` | proved | Fixed sample set, plus the three rejection cases |
| An accepted surface message has the fields its kind requires (`viewId` and `kind` for mount, `handlerId` and `args` for event) | `packages/plugin-sdk/src/protocol.ts:73-85`, `:306-309` | counterexample | The guard checks only `surface` and `surfaceId`, so `{ surface: "event", surfaceId: "s" }` passes. Test: `protocol.property.test.mjs`, todo |
| Host method names in `HOST_METHODS` are distinct | `packages/plugin-sdk/src/protocol.ts:256-292` | proved | All 35 values checked for duplicates |
| An attention label is 1 to 50 characters with no line break | `apps/dashboard/src/lib/attention-api.ts:11` | unproven | Static reading only. The check is `/\n/`, which does not match `\r`, so `"a\rb"` would pass. The validator is inline in a `createServerFn` chain that imports `@tanstack/react-start`, so it could not be reached from a node test without changing the source or adding a mock. No dependency was added |

## Not covered

The scope is large, so this pass looked at the modules with the densest boundary code. Not examined:

- Most of the other 51 files in `packages/core/src`, including `suggest.ts`, `omnibox.ts`, `pageMatch.ts`, `theme.ts`,
  `secret.ts`, `candidatePool.ts` and `providerNetwork.ts`.
- `packages/hostapi` (the generator and its schema). Its generator already asserts "never implied" rules at run time.
- `packages/plugin-sdk` beyond `protocol.ts` (reconciler, runtime and surfaces).
- `apps/bot`, `apps/dashboard` server code and the other `apps/` packages.
- `tools/`: `tools/lint-rules` holds YAML rules only, with no TypeScript.

## Reproducing

```sh
cd packages/core && node --no-warnings --test src/*.property.test.ts
cd packages/plugin-sdk && node --no-warnings --import ../../scripts/ci/tsx-test-loader.mjs --test src/protocol.property.test.mjs
```

The counterexamples run as `todo` tests, so they show as todo and do not fail the suite. Remove the `todo` option to see
each one fail. The `todo` reasons carry the owner and the expiry date that the conventions check requires.
