# Invariants: TypeScript (packages/, apps/, tools/)

Status: partial. Only `packages/core` cleanUrl is covered so far. The rest of packages/ (ardiacore, hostapi, sync, import, phone), apps/ and tools/ are not yet mined.

Verification: fixed-seed property tests run with `node --test` (not proofs). Mutation check reported per row.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| cleanUrl keeps scheme, host, path and fragment | packages/core/src/cleanUrl.ts `cleanUrlReport` | property test (300 seeded urls) | packages/core/src/cleanUrl.invariants.test.ts "keeps scheme, host and path, and keeps the fragment" |
| cleanUrl never keeps a known global tracking parameter (utm_*, gclid, fbclid) | src/cleanUrl.ts `cleanUrlReport` | property test (300 seeded urls) + mutation-checked (keeping every parameter fails 2 tests) | "never keeps a known global tracking parameter" |
| A url with no tracking parameters is returned unchanged | src/cleanUrl.ts `cleanUrlReport` | unit | "leaves a url with no tracking parameters unchanged" |
| removedTracker is true exactly when a tracker is removed | src/cleanUrl.ts `cleanUrlReport` | unit | "reports a removed tracker exactly when it removes one" |
| Non-http(s) urls are returned unchanged | src/cleanUrl.ts `cleanUrlReport` | unit | "leaves non-http urls unchanged" |
