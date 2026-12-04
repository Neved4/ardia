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

## packages/core calculator

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| evaluate returns only finite numbers or null | packages/core/src/calculator.ts `evaluate` | seeded property (2000 expressions) + mutation-checked (removing the finiteness guard fails 2 tests) | packages/core/src/calculator.invariants.test.ts "evaluate returns only finite numbers or null" |
| calculate's display never shows NaN or Infinity | src/calculator.ts `calculate` | seeded property (2000 expressions) | "calculate's display never shows a non-finite number" |
| calculate refuses an empty or over-200-character expression | src/calculator.ts `calculate` | unit | "calculate refuses an empty or over-long expression" |
| calculate refuses a date and a dotted version number | src/calculator.ts `calculate` | unit | "calculate refuses a date and a dotted version number" |
| A plain sum evaluates to its exact value | src/calculator.ts `calculate`, `evaluate` | unit | "a plain sum evaluates to its exact value" |

## packages/hostapi (schema invariants)

Existing suite: `node --test generate.test.mjs hosts.test.mjs` in packages/hostapi, 55 tests, all passing after `pnpm install` (a missing `typescript` module had made `hosts.test.mjs` fail to load before the install). These are the repo's own tests, reused as evidence rather than rewritten.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Every generated file matches the schema byte for byte | packages/hostapi/generate.mjs | existing test (repo) | generate.test.mjs "every generated file matches the schema byte for byte" |
| The manifest lists every schema call with its service and each host's binding | packages/hostapi/generate.mjs | existing test (repo) | generate.test.mjs "the manifest lists every schema call with its service and each host's binding" |
| A call the desktop host does not route is refused, never routed by default | packages/hostapi | existing test (repo) | generate.test.mjs "a call that doesn't say whether the desktop host routes it is refused, never routed by default" |
| An event forwarded by no host is never routed by default; each engine topic maps to one event | packages/hostapi | existing test (repo) | generate.test.mjs "a host forwards each engine topic as one event, so two events never claim the same topic" |
| Hand-written module files are never overwritten by --write | packages/hostapi | existing test (repo) | generate.test.mjs "--write deletes or overwrites a module domain's file only when it still holds what the generator wrote" |
| The real bootstrap keeps every deadline it had before the schema owned them | packages/hostapi | existing test (repo) | generate.test.mjs "the real bootstrap keeps every deadline it had before the schema owned them" |

These rows are existing repo tests, not new proofs. I have not run mutation checks on them.

## packages/sync (HLC clock)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Successive ticks are strictly increasing, including when the wall clock stands still or goes back | packages/sync/src/hlc.ts `Clock.tick` | seeded property (200 runs x 200 ticks) | packages/sync/src/hlc.invariants.test.ts "successive ticks are strictly increasing..." |
| A tick after observing a remote stamp is strictly after that stamp | src/hlc.ts `Clock.observe`, `tick` | seeded property (200 runs) + mutation-checked (disabling `observe` fails 1 test) | "a tick after observing a remote stamp is strictly after that stamp" |
| Observing an older stamp never moves the clock back | src/hlc.ts `Clock.observe` | unit | "observing an older stamp never moves the clock back" |

## packages/sync (compaction)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A retired log is always covered by the version vector | packages/sync/src/compaction.ts `retiredBy` | seeded property (300 runs) + mutation-checked (ignoring the vector fails 1 test) | packages/sync/src/compaction.invariants.test.ts "a retired log is always covered by the version vector" |
| Nothing inside the prune grace window is retired | src/compaction.ts `retiredBy` | seeded property (300 runs) | "nothing inside the prune grace window is retired" |
| The snapshot being kept is never retired | src/compaction.ts `retiredBy` | unit | "the snapshot being kept is never retired" |
| An older snapshot is retired only when dominated by the vector, and never under "logs" | src/compaction.ts `retiredBy` | unit | "an older snapshot is retired only when it is dominated by the vector" |

## packages/sync (applied state)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Every marked sequence stays applied whatever order it was marked in, and the vector reaches the top | packages/sync/src/applied.ts `markApplied`, `isApplied` | seeded property (300 shuffles) + mutation-checked (dropping out-of-order marks fails 2 tests) | packages/sync/src/applied.invariants.test.ts "every marked sequence reads as applied, whatever the order it was marked in" |
| A sequence reads as applied only if it was marked or is under the vector | src/applied.ts `isApplied` | seeded property (300 runs) | "a sequence that was never marked does not read as applied" |
| Raising a lower sequence never moves the vector back | src/applied.ts `raiseApplied` | unit | "the version vector never moves back when a lower sequence is raised" |

## packages/sync (file health)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| An unreadable file is set aside only after longer than the give-up window | packages/sync/src/fileHealth.ts `noteFileHealth` | seeded property (200 runs) + mutation-checked (setting aside immediately fails 2 tests) | packages/sync/src/fileHealth.invariants.test.ts "an unreadable file is set aside only after longer than the give-up window" |
| A file that reads again is never set aside, and its damage record is cleared | src/fileHealth.ts `noteFileHealth` | unit | "a file that reads again is never set aside, and its damage record is cleared" |
| A set-aside file keeps the pull from settling | src/fileHealth.ts `pullSettled` | unit | "a set-aside file keeps the pull from settling" |

## packages/sync (write-ahead apply journal)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A failed journal write leaves no batch behind to be applied later | packages/sync/src/applyBatches.ts `writeAhead` | seeded property (50 runs) + mutation-checked (keeping the batch after a failed write fails 1 test) | packages/sync/src/applyBatches.invariants.test.ts "a failed journal write leaves no batch behind to be applied later" |
| A successful journal write records exactly one batch and returns it | src/applyBatches.ts `writeAhead` | unit | "a successful journal write records one batch and returns it" |
| Batch ids strictly increase across successive journal writes | src/applyBatches.ts `noteBatch` | unit | "batch ids strictly increase across successive journal writes" |
| The validator refuses non-finite ids, non-string prefixes and non-object key maps | src/applyBatches.ts `isApplyBatch` | unit | "the validator refuses a batch with a non-finite id or a non-string prefix" |

## packages/import (cross-language contract)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Every TypeScript ImportKind is a string the Rust importer knows (crates/ardia-app/src) | packages/import/src/index.ts `ImportKind` | source-reading check (all 11 kinds found) + mutation-checked (adding an unknown kind fails the test) | packages/import/src/importKinds.invariants.test.mjs "every TypeScript ImportKind is a string the Rust importer knows" |

Note: this checks the kind names exist on the Rust side as string literals. It does not check that each kind is handled correctly, and it does not cover the Swift side.

## packages/plugin-broker (host line buffer)

The broker's host crate builds on macOS; its `jail` crate is Linux-only (`#![cfg(target_os = "linux")]`, x86-64 only) and was not run here.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A complete line comes back intact | packages/plugin-broker/crates/host/src/channel.rs `LineBuffer::next_line` | unit | packages/plugin-broker/crates/host/tests/invariants_line_buffer.rs `a_complete_line_comes_back_intact` |
| A line split across pushes reassembles | src/channel.rs `LineBuffer::push_and_take` | unit | `a_line_split_across_pushes_reassembles` |
| A line over MAX_INCOMING_LINE is refused as LineTooLong | src/channel.rs `LineBuffer::next_line` | unit + mutation-checked (removing the cap fails 2 tests) | `a_line_over_the_cap_is_refused_as_line_too_long` |
| Buffered bytes stay within the cap while waiting for a newline | src/channel.rs `LineBuffer::next_line` | unit + mutation-checked (same mutation) | `buffered_bytes_stay_near_the_cap_while_waiting_for_a_newline` |

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| atob inverts btoa for every byte value and every length 0..=40 (seeded contents) | packages/plugin-broker/crates/host/src/base64.rs `btoa`, `atob` | exhaustive over 256 byte values + seeded over lengths 0..=40 + mutation-checked (an off-by-one in the encoder fails 1 test) | packages/plugin-broker/crates/host/tests/invariants_base64_roundtrip.rs `atob_inverts_btoa_for_every_byte_value_and_short_length` |
| btoa refuses a UTF-16 unit above one byte | src/base64.rs `btoa` | unit | `btoa_refuses_a_unit_above_one_byte` |

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Every exit code round-trips through from_code, and no other integer in -5..=255 parses | packages/plugin-broker/crates/host/src/exit.rs `Exit::from_code`, `code` | exhaustive over -5..=255 | packages/plugin-broker/crates/host/tests/invariants_exit.rs `every_exit_code_round_trips_and_no_other_small_integer_parses` |
| Exit codes and reason strings are each distinct | src/exit.rs `code`, `reason` | exhaustive over the 11 variants | `exit_codes_and_reasons_are_each_distinct` |
| Each exit keeps its documented number (a supervisor reads these) | src/exit.rs `code` | pinned + mutation-checked (changing Stack from 73 to 79 fails 1 test; a round-trip-only check did not catch it) | `each_exit_keeps_its_documented_number` |

Note: a round-trip check alone cannot detect a renumbering that stays self-consistent. The pinned-number test is what catches that. A first mutation (duplicate discriminant) did not compile and was not a valid test.

## packages/plugin-broker (host governor, timing-free)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A fresh governor reports no reason | packages/plugin-broker/crates/host/src/governor.rs `reason` | unit (serialized: TERMINATE is process-wide) | packages/plugin-broker/crates/host/tests/invariants_governor.rs `a_fresh_governor_reports_no_reason` |
| An exhausted heap reports OutOfMemory | src/governor.rs `reason` | unit | `an_exhausted_heap_reports_out_of_memory` |
| A stop request reports Normal | src/governor.rs `reason` | unit | `a_stop_request_reports_normal` |
| Arming the stop deadline twice does not extend the grace | src/governor.rs `arm_stop_deadline`, `stop_deadline_in` | unit | `arming_the_stop_deadline_twice_does_not_extend_the_grace` |
| The first reason sticks even if a later one applies | src/governor.rs `reason` | unit. NOT mutation-checked: removing the first-reason guard still passes, because the test never triggers a later stop on the same governor in a way that changes the outcome | `the_first_reason_sticks_even_if_a_later_one_applies` |

Gap: the sticky-reason row is the weakest. Its test does not distinguish the guarded and unguarded code, so it should not be read as proving the first reason wins. The CPU-budget behaviour in governor.rs is covered by the module's own timing tests, which were not rerun or mutation-checked here.

## packages/plugin-broker (host outgoing line queue, Outbox)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A line containing a newline or carriage return is refused (no framing injection) | packages/plugin-broker/crates/host/src/channel.rs `Outbox::queue` | unit over 5 lines + mutation-checked (removing the newline refusal fails 1 test) | packages/plugin-broker/crates/host/tests/invariants_outbox.rs `a_line_with_a_newline_or_carriage_return_is_refused` |
| A line at MAX_OUTGOING_LINE is accepted and one byte over is refused as TooLong | src/channel.rs `Outbox::queue` | unit at the boundary | `a_line_at_the_limit_is_accepted_and_one_over_is_refused` |
| Accepted lines are queued in order, each with one trailing newline | src/channel.rs `Outbox::queue` | unit | `accepted_lines_are_queued_in_order_each_with_one_newline` |
| Pending output never passes MAX_PENDING_OUTPUT (the cap is reached exactly, never passed) | src/channel.rs `Outbox::queue` | seeded fill to the cap | `pending_output_never_reaches_the_cap` |

Note: the pending-output check uses `>=` in the refusal, so the queue can sit exactly at the cap. An earlier version of this test asserted strictly below the cap and was wrong; it was corrected to `<=` to match the code and the module's own test.

## packages/plugin-broker/crates/integration (not run on macOS)

The integration crate is Linux-only. Its `main.rs` is the sandbox entry point and depends on `ardia-plugin-jail`, which is `#![cfg(target_os = "linux")]` and x86-64 only. `tests/real_host.rs` is `#![cfg(target_os = "linux")]` and runs the real host under the jail, probing sockets and file access. It has no portable logic of its own to check on this Mac.

Status: unverified on this machine (platform). Needs a Linux x86-64 run of `cargo test -p ardia-plugin-integration` and the jail's `escape` test.

## packages/sync (canonical JSON, folder parent links)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| canonical ignores object key order and undefined fields, so equal records serialise the same | packages/sync/src/canon.ts `canonical`, `sortKeys` | seeded (200 records) | packages/sync/src/canon-folders.invariants.test.ts "canonical ignores key order and undefined fields, so equal records match" |
| canonical keeps array order and ignores object key order | src/canon.ts `canonical` | unit | "canonical keeps array order (it is meaningful), unlike object key order" |
| folderChildren never leaves a parent cycle: every folder reaches a root | src/folders.ts `folderChildren` | seeded (200 random parent maps) + mutation-checked (removing the re-root fails 2 tests) | "folderChildren never leaves a folder whose parent chain loops" |
| A folder that points at itself is re-rooted to the fallback | src/folders.ts `folderChildren` | unit | "a folder that points at itself is re-rooted to the fallback" |

## packages/sync (scope keys, cached prefix index)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| The cached prefix index (baseKeysWith) always equals a fresh scan of the base store after any sequence of putBase and dropBase | packages/sync/src/scopeKeys.ts `baseKeysWith`, `putBase`, `dropBase` | seeded (300 sequences x 40 steps) + mutation-checked (skipping the cache update on insert fails 1 test) | packages/sync/src/scopeKeys.invariants.test.ts "the cached prefix index always matches a fresh scan of the base store" |
| visible() hides a record whose value is null and shows the rest under the prefix | packages/sync/src/scopeKeys.ts `visible` | unit | "visible() hides a record whose value is null and shows the others under the prefix" |

## packages/sync (fractional list positions)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| assignPositions returns keys strictly increasing in list order, for seeded inputs with missing, blank and duplicate keys | packages/sync/src/order.ts `assignPositions`, `positionBetween` | seeded (300 inputs of up to 12 items) + mutation-checked (collapsing unordered positions fails 2 tests) | packages/sync/src/order.invariants.test.ts "assigned positions are strictly increasing in list order" |
| An already-ordered list keeps its keys unchanged | src/order.ts `assignPositions` | unit | "a list of already-ordered keys keeps them unchanged" |
| Two equal keys still get strictly increasing positions | src/order.ts `assignPositions` | unit | "two equal keys are still given strictly increasing positions" |

Note: the test does not cover positionBetween's inverted-range throw directly, and key length is bounded to 3 characters in the seeded generator.

## packages/sync (records, type-level)

`records.ts` holds only type declarations (DeviceTabs, SendRecord, BookmarkValue, HistoryValue). It has no runtime logic, so there is no runtime invariant to test. Its shape is covered by the typechecker. `tsc --noEmit -p packages/sync` exits 0 after this work.

A typecheck run found one error in this work's own `compaction.invariants.test.ts` (reading `s` on a union). The runtime test had passed, because `node --test` strips types without checking them. The test was corrected to read a typed view of the entry. This is recorded so the typecheck result is not overstated: the runtime tests and the typecheck are separate checks.

## packages/sync (extensions: ids and keys)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A 32-letter id in a-p is a valid extension id (seeded) | packages/sync/src/extensions.ts `isValidExtensionId` | seeded (200 ids) | packages/sync/src/extensions.invariants.test.ts "a 32-letter id in a-p is valid, across many seeded ids" |
| Ids outside the 32-letter a-p form are refused (wrong length, uppercase, digit, prefix) | src/extensions.ts `isValidExtensionId` | unit over 7 bad forms + mutation-checked (loosening the pattern to any 32 characters fails 1 test) | "ids outside the 32-letter a-p form are refused" |
| The state key and the approval key for one id never collide | src/extensions.ts `extensionKey`, `extensionApprovalKey` | seeded (100 ids) | "the state key and the approval key for one id never collide" |
| The keys start with their prefixes and carry the id | src/extensions.ts `extensionKey`, `extensionApprovalKey` | unit | "the keys start with their prefixes and contain the id" |

Note: the reconcile logic in extensions.ts (the adapter that changes live extension state) is not covered; it depends on a host and is only partly testable here.

## packages/sync (syncFile parser, the trust boundary for files from other devices)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A well-formed log and a well-formed snapshot are accepted | packages/sync/src/syncFile.ts `parseSyncFile` | unit | packages/sync/src/syncFile.invariants.test.ts "a well-formed log and a well-formed snapshot are accepted" |
| Malformed JSON and a wrong or non-numeric version are refused | src/syncFile.ts `parseSyncFile` | unit | "malformed JSON and a wrong version are refused" |
| A file with no device name or a non-finite time is refused | src/syncFile.ts `parseSyncFile` | unit | "a file with no device name or a non-finite time is refused" |
| A log with a negative or fractional sequence is refused | src/syncFile.ts `parseSyncFile` | unit | "a log with a negative or fractional sequence is refused" |
| An op without a value is refused (a deletion cannot hide as a missing field) | src/syncFile.ts `isOp`, `isValue` | unit + mutation-checked (accepting an op with no value fails 1 test) | "an op without a value is refused, so a deletion cannot hide as a missing field" |
| A snapshot record with a malformed origin is refused | src/syncFile.ts `isRecord`, `isOrigin` | unit | "a snapshot record with a malformed origin is refused" |
| An unknown kind is refused | src/syncFile.ts `parseSyncFile` | unit | "an unknown kind is refused" |

Note: hand-picked malformed cases, one per rule. Not an exhaustive fuzz of the file format.

## packages/sync (crash recovery, applyRecovery.ts)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| Recovery with no journalled batches returns the extraction unchanged and leaves the base store alone | packages/sync/src/applyRecovery.ts `recoverBatches` | seeded (100 base stores) + mutation-checked (rewriting the base store on the empty-journal path fails 1 test) | packages/sync/src/applyRecovery.invariants.test.ts "recovery with no journalled batches returns the extraction and changes nothing" |

Not covered: the cut-point search (`tryHypothesis`, `valueAt`, `chainsOf`) and the journal-driven restore. Those need a crafted journal and a live extraction to test meaningfully, and this check does not exercise them. Crash recovery is therefore only partly verified here.

## packages/sync (crash recovery, cut-point search)

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| For a two-batch journal where only the first step landed, recovery restores the value that matches it ("b"), not the first or last | packages/sync/src/applyRecovery.ts `recoverBatches` | end-to-end outcome on one crafted journal (passes). NOT mutation-checked: restricting the search to hypothesis 0 still passes, because the native value is written directly on that path too. So this does not prove the search runs. | packages/sync/src/applyRecovery.cutpoint.invariants.test.ts "the cut-point search restores the value that matches the landed step, not the first or last" |

Gap, stated plainly: a test that only checks the final value cannot tell a real cut-point search from a path that writes the native value directly. A discriminating case is needed, where the first hypothesis and the correct one give different restores, and the test must fail when the search is disabled. That case is not yet built, so the cut-point search is not verified.

Update to the cut-point search (applyRecovery.ts `recoverBatches`):

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A discriminating case where the correct cut restores "b" and the first cut would restore "a" | packages/sync/src/applyRecovery.ts | UNVERIFIED. Two designs were tried and neither discriminates: disabling the search (restricting it to hypothesis 0) still restores "b", because the native value is written directly on that path. The search's effect is not observable from the final value with these inputs. | packages/sync/src/applyRecovery.discriminating.invariants.test.ts (passes; does not prove the search) |

Findings from the attempt, for the record:
- The search scores each hypothesis by how many native values match its prediction, keeps the first best (a strict `>`), and falls back to hypothesis 0 on a tie.
- A first extractor design echoed each hypothesis's own prediction, which made every hypothesis tie. That was a flaw in the test, corrected to report the fixed native value.
- Probe output showed hypotheses 0 and 1 scoring 1 and hypothesis 2 scoring 0 with the corrected extractor in the earlier probe; the final restore still matched the native value.

Conclusion: the cut-point search is not verified by source-level tests in this session. Verifying it needs a case whose outcome depends on the chosen cut and not on the native write, which is not yet built.

## packages/phone (look budget rules, lookBudgetRules.ts)

`lookBudgetRules.ts` holds the pure rules behind the phone's look budget: judging a frame sample, degrading the look after two over-budget measurements, retrying a probe, and reading stored state. It has no imports, so it runs under `node --test` with no native module. The wrapper `lookBudget.ts` (native module, React hook, lab logging) is not covered. Tests: `packages/phone/src/lookBudgetRules.invariants.test.ts` (23 tests, `npm test` in packages/phone).

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| A conclusive sample has at least 20 frames, or at least 3 frames and is over budget | src/lookBudgetRules.ts `judge` | seeded (500 samples) | "a conclusive over-budget judgement is never counted without the conclusive frame count it needs" |
| A sample is over budget exactly when it is conclusive and busy above 1/3, or cannot keep up | `judge` | seeded (500 samples) | "a judgement is over budget exactly when it is conclusive and busy above the limit or cannot keep up" |
| Over budget implies conclusive; conclusive implies no foreign frames and no dropped reports | `judge` | seeded (500) + mutation-checked (dropping the foreign-frame check fails 2 tests) | "over-budget implies conclusive, and conclusive implies no foreign frames and no dropped reports" |
| Adding work to every frame never turns an over-budget sample into an in-budget one | `judge` | seeded (500) | "adding work to every frame never turns an over-budget judgement into an in-budget one" |
| Missed share is in [0, 1]; stretched frames never exceed frames judged | `judge` | seeded (500) | "the missed share stays in [0, 1]..." |
| An inconclusive judgement returns the state unchanged | `record` | unit over 5 start states x 3 inconclusive judgements | "an inconclusive judgement leaves the state exactly as it was" |
| A conclusive in-budget judgement records a pass from any state, with apply full | `record` | unit over 5 start states | "a conclusive within-budget judgement records a pass from any state, with apply full" |
| One over-budget measurement from a fresh state only arms the second check | `record` | unit + mutation-checked (degrading on the first over sample fails 2 tests) | "one over-budget measurement from a fresh state only arms the second check" |
| Two over-budget measurements in a row degrade the look; an in-budget one between them prevents it | `record` | unit | "two over-budget measurements in a row degrade..." and "an in-budget measurement between two over-budget ones prevents degrading" |
| Along any sequence of records and refreshes: degraded implies fail; pass implies full; state tracks the version | `record`, `refresh` | seeded (300 trajectories x 60 steps); not mutation-checked on its own | "along any sequence of measurements and refreshes..." |
| A version change re-arms a pass and restores a degraded look to full | `refresh` | unit | "a version change re-arms a passing look..." |
| For an unchanged version, refresh changes nothing until a degraded look has waited out retryAfterMs | `refresh` | unit + mutation-checked (ignoring the interval fails 1 test) | "for an unchanged version, refresh changes nothing until..." |
| Refresh of no stored state gives the initial state for the version | `refresh` | unit | "refresh of no stored state starts from the initial state" |
| Mode is "neither" whenever the look is degraded; otherwise blur and motion follow the system flags exactly | `mode` | exhaustive (2 x 2 flags x 2 build states) + mutation-checked (ignoring the degraded motion case fails 1 test) | "mode is degraded whatever the system asks for..." |
| Stored state reads back to the state it was written from | `parseState` | seeded (100 trajectories x 20 steps) | "stored state reads back to the same state it was written from" |
| Stored state with a bad apply, verdict or version type, or invalid JSON, is refused without throwing | `parseState` | unit (11 inputs) | "stored state with an unknown apply, verdict or version type..." |
| Unknown stored fields are dropped | `parseState` | unit | "stored state drops fields it does not know..." |
| The probe arms a measurement only while idle and wanted; re-arming cancels the earlier timer | `createBudgetProbe` `update` | deterministic harness + mutation-checked (not cancelling the timer fails 1 test) | "a measurement is armed only while idle and wanted..." |
| At most one sample is in flight; re-arming cancels it and its late result is discarded | `createBudgetProbe` | deterministic harness | "at most one sample is in flight..." |
| A clean sample is recorded once and no later measurement is armed | `createBudgetProbe` | deterministic harness | "a clean sample is recorded once..." |
| A sample with foreign frames is retried after 1 s of quiet, at most triesPerShow (4) times | `createBudgetProbe` | deterministic harness + mutation-checked (one extra try fails 1 test) | "a sample with foreign frames is retried after a quiet second..." |
| A null sample records nothing and arms no retry | `createBudgetProbe` | deterministic harness | "a null sample records nothing and arms no retry" |

Not covered: `lookBudget.ts` (the native `ArdiaPhoneLook` module, the stored-state write path, the React hook and the lab log text). The frame samples come from the native sampler, which cannot run on this Linux host, so the rules are tested with synthetic samples only.

Observed, not tested: `refresh` measures the 30-day retry with `Date.now()`. Setting the wall clock back delays the retry by the same amount. The effect is that a degraded look stays degraded longer; it does not make the look wrong.

Observed, not tested: from a passing state, one over-budget sample sets `pendingOver`, so a second over-budget sample then degrades. The probe never runs while the verdict is pass, so the app does not reach this through its own flow; only direct calls to `record` do.

Typecheck: `packages/phone` `tsc --noEmit -p .` reports no errors in these files. Two errors remain in `completingField.tsx` and `materialSearchBar.tsx` (react-native's `TextInputInstance` type), which this work does not touch. The test file needs `/// <reference types="node" />` because the base tsconfig sets `"types": []`.

## packages/phone (system look store and normalizeState)

`systemLookRules.ts` (the store that reports reduce-motion and reduce-transparency and tells listeners about changes) and `normalize.ts` (native page state to `PageState`) are pure and run under `node --test`. Tests: `src/systemLookRules.invariants.test.ts` and `src/normalize.invariants.test.ts`.

| Invariant | Location | Status | Evidence |
| --- | --- | --- | --- |
| The store reports the value read at creation, or all-off when nothing is known | src/systemLookRules.ts `createSystemLookStore` | unit | "get reports the value read at creation, or the all-off default..." |
| A listener is told once per distinct change, never for an unchanged value | `set` | unit + mutation-checked (removing the dedupe fails 1 test) | "a listener is told once per distinct change..." |
| Watching starts with the first subscriber and stops with the last; a new subscriber watches again | `subscribe` | unit + mutation-checked (stopping on any unsubscribe fails 1 test) | "watching starts with the first subscriber..." |
| Calling an unsubscribe handle twice is harmless | `subscribe` return | unit | "calling an unsubscribe handle twice is harmless" |
| A value read later is applied; a failed later read leaves the value unchanged | `refresh` | unit | "refresh applies a value read later..." |
| After any sequence of watch events and resumes, `get` equals the latest reported value | store as a whole | seeded (200 seeds x 40 steps) | "after any sequence of watch events and resumes..." |
| COUNTEREXAMPLE: a shared listener function subscribed twice loses its notifications after one unsubscribe | `subscribe` (listeners is a Set keyed by function) | **counterexample**, gated behind `ARDIA_COUNTEREXAMPLES=1`. Repro: subscribe `f` twice, call the first handle, emit a change: `f` is not called. Minimal cause: the Set holds one entry per function, and the first unsubscribe deletes it. | "COUNTEREXAMPLE: an unsubscribe handle removes only its own listener..." |
| COUNTEREXAMPLE: an older later-read resolving after a newer synchronous read overwrites the newer value | `refresh` | **counterexample**, gated behind `ARDIA_COUNTEREXAMPLES=1`. Repro: refresh while the read is null (later read pending), set the value, refresh again (applied), then resolve the older request with a different value: the store takes the older value. The `.then(set)` has no sequence check. | "COUNTEREXAMPLE: a later read issued before a newer synchronous read..." |
| Defaults apply only where native omits a field; no defaulted field is ever undefined | `normalizeState` | seeded (300) + unit | "a field native omits takes its default..." and "the defaulted fields are never undefined..." |
| The private flag comes from native when set, else from the argument | `normalizeState` | unit + mutation-checked (ignoring native's value fails 1 test) | "the private flag comes from native when native sets it..." |
| `document` is kept only when it is a number | `normalizeState` | unit | "document is kept only when it is a number" |
| Required fields pass through unchanged | `normalizeState` | unit | "the required fields pass through unchanged" |
| Normalizing a normalized state changes nothing (idempotent) | `normalizeState` | seeded (300) | "normalizing an already normalized state changes nothing" |
| A default changed (security) is caught | `normalizeState` | mutation-checked (changing the security default fails 1 test) | (the security default test above) |

Run: `npm test` in packages/phone runs 37 tests, 35 pass, 2 skipped (the gated counterexamples). With `ARDIA_COUNTEREXAMPLES=1` both counterexamples fail as shown above.

Note: the counterexample names describe the behaviour the test expects. A reviewer who wants a fix must decide the intended semantics first; this work reports the failures only.

## packages/sync (sharedFolders.ts)

`sharedFolders.ts` holds type declarations, the `SHARED_FOLDER_REFUSED` string constant, and an `requireOptionalNativeModule` handle. It has no runtime logic, so no runtime invariant is tested here. The refusal and write rules live in the native module (`ArdiaSharedFolders`), which runs only on Apple platforms. Status: not verified from TypeScript; native rules not covered.

## packages/phone (pages.ts)

`pages.ts` is mostly a pass-through bridge to the native `ArdiaPhonePageView` module, which cannot load on this Linux host. Its only logic outside the bridge is two fallbacks, read from source: `capabilities()` returns a not-ready value (`ready: false`, no zoom levels, no private pages) when the native call throws, and `captureOffscreen()` returns null when the native call throws or returns nothing. Status: both fallbacks are read from source only, not tested. Testing them needs the native module mocked at the `requireNativeModule` boundary, which this work has not done. The remaining functions forward calls and are not verified here.
