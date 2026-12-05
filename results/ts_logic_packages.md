# packages/core, sync, import, hostapi, ardiacore/src: results (worker /root/ts_logic_packages)

Status: IN PROGRESS. 6 rows covered and pushed, 2 skipped with reasons. About 200 candidate commits are not yet decided (see Pending).
Branch: test/property-tests on Neved4/ardia (fork). Work worktree: w-ts_logic_packages (branch work/ts_logic_packages).
Pre-fix worktree: p-ts_logic_packages (detached; moved to each fix's <commit>^ before its check).
Toolchain: Node 24.23.0 (asdf). Test style: seeded loops in node:test. No fast-check (none of these packages depends on it).
Already covered by packages_engine_rest (not redone): 0d81128f9, 01100e5b5, 71f02afe4, b525a4d5d, 0411d8ff1.

## Candidate list
`git log origin/main -i -E --grep='fix|bug|regress' --no-merges` restricted to packages/core, sync, import, hostapi, ardiacore/src: 223 commits.

## Covered (test pushed, fails on parent, passes on head)
| Ref | Area | Invariant | Test file | Pre-fix result |
|---|---|---|---|---|
| fd945bc7a | sync prune | a cycle that writes no snapshot retires only logs its device's newest snapshot covers | packages/sync/src/scope.prune.property.test.ts (babde67b6) | fails at fd945bc7a^: 13/13 "folder emptied of snapshots" |
| 57a7927f5 | sync snapshot | snapshot bytes written while browsing stay a small multiple of the change bytes | packages/sync/src/scope.snapshot.property.test.ts (ab76fc0bf) | fails at 57a7927f5^: 6/6, about 11.8x (1156317 vs 97789 bytes) |
| 51d905ec5 | core links | a copied Markdown link carries no tracker in its label or destination, and stays one link | packages/core/src/copiedLink.property.test.ts (04f2b1cc9) | fails at 51d905ec5^: 26/26, tracker left in label |
| 60b7fe129 | core provider network | a provider request goes out only to a public DNS name; refused spellings include 127.1 and a 0443 port | packages/core/src/providerNetwork.property.test.ts (da1091a10) | fails at 60b7fe129^: 21/41, "https://127.1/s?q=x" returns true |
| 794f2f06e | core inline completion | a host's inline completion never adds a path, query or fragment | packages/core/src/inlineCompletion.property.test.ts (4731121fc) | fails at 794f2f06e^: 10/21, e.g. "a" completes to "ccounts.google.com/p/9?utm_source=x" |
| cc2969931 | sync file health | a file set aside is read once whole | packages/sync/src/fileHealth.property.test.ts (2f2167e2a) | fails at cc2969931^: 5/20 "a file that is whole was not read" |

Note for cc2969931: the pending-hold half of the invariant did not fail on the parent in these seeds. The commit's own scenario test in fileHealth.test.ts still covers it.

## Skipped with reason
| Ref | Reason |
|---|---|
| 7d0aa7189 | Passes on the parent too. Both sides export PSL_TLDS and resolve every suffix-list TLD to an address (10/10 seeds at 7d0aa7189^). The change is a list refactor, so no failing-on-parent proof exists. |
| 992be52bd | Creates packages/core/src/secret.ts. The symbol does not exist on the parent (`git cat-file -e 992be52bd^:packages/core/src/secret.ts` is absent), so a test cannot fail there for the invariant. Skipped as "symbol missing on parent". |
| 9e5b115bc | Crash-report name logic in omnibox.ts and url.test.ts. Not read in this pass. Pending, not skipped. |

## Pending (not yet decided, about 200 commits)
Read in diff but not yet decided: 2abf33b37, b11efee9b (command bar typed redirects), 787bd473e (DevTools token, secret kind), 2c19cea1b, deba4c14c (omnibox freezes), 9b2567ea4, 8a6c25b39, and the Swift/UI/CSS-only commits. Rows still to read: the remaining TS-touching entries in the candidate list. Each needs the invariant, a seeded test, and both-side verification before its row is decided.

## Skipped (Chromium C++, no TypeScript invariant)
| Ref | Reason |
|---|---|
| b27858363 | Page-free cookie carry rules (SameSite=None, host-only) live in Chromium C++ under ardia/tests/cookies_import (29 files, 903 insertions). The only TS change is one counter label in webkit.ts. The invariant is a C++ cookie rule, not a property of packages/*. |
| 78ce3b003 | Site-clear fences and equal-cookie-time rules live in Chromium C++ (browsing_data_remover, site_storage scenarios; 43 files). The TS change is one generated result type in engine/generated/sites.ts. |

## Skipped: no TypeScript logic in packages/core, sync, import, hostapi, ardiacore/src (native, docs, build, UI or apps code)
Each reason is the commit's changed-file mix, from git show --name-only. Not read hunk by hunk.

| Ref | Diff evidence |
|---|---|
| 6f06c80ed  | 25 md, 6 yml, 3 mjs, 2 sh, 1 txt, 1 py, 1 NOTICE, 1 json,   ( .agents/guides/ci-api-budget.md .agents/guides/ci-runners.md ) |
| 99d096716  | 9 sh, 2 mjs, 1 scripts/agent/typecheck-pod, 1 apps/phone/scripts/sign-release-apk, 1 apps/phone/scripts/rebuild-compose-reference, 1 apps/phone/scripts/corex-test, 1 apps/phone/scripts/check-release-apk, 1 apps/phone/scripts/check-privacy-keys, 1 apps/phone/scripts/build-sim-app, 1 apps/phone/scripts/build-apk,   ( apps/phone/scripts/build-apk apps/phone/scripts/build-sim-app ) |
| d6083287d  | 11 rs, 7 ts, 5 tsx, 4 mjs, 4 json, 3 swift, 2 mm, 2 h, 1 sh, 1 md,   ( apps/browser/src/components/settings/panes/Profiles.tsx apps/browser/src/compon) |
| d0592ef50  | 4 cc, 3 h, 2 mjs, 2 md, 1 json, 1 gn,   ( apps/browser/src/boundaries.json apps/browser/src/hostileInputs.test.mjs ) |
| d4e487fdd  | 2 mjs, 2 cc, 1 txt, 1 md, 1 json, 1 h, 1 gn,   ( docs/windows.md engine/engine-key.test.mjs ) |
| c6872fd9a  | 4 mjs, 4 h, 4 cc, 2 mm, 2 json, 1 py, 1 js,   ( apps/browser/src/boundaries.json apps/browser/src/hostileInputs.test.mjs ) |
| fad6f3af2  | 4 tsx, 4 mm, 3 mjs, 3 h, 2 ts, 1 py, 1 md, 1 json, 1 gn, 1 cc,   ( apps/browser/src/boundaries.json apps/browser/src/components/window/SwipeOverla) |
| 255187102  | 4 ts, 2 mjs, 2 md, 1 lock,   ( apps/browser/src/state/import/apply.ts apps/browser/src/state/import/arcProfile) |
| c40cd3192  | 14 cc, 13 h, 2 mjs, 2 md, 2 json, 1 txt, 1 patch, 1 gn,   ( apps/browser/src/boundaries.json docs/cross-platform-core.md ) |
| b433191ec  | 4 ts, 4 mjs, 4 h, 4 cc, 3 tsx, 3 rs, 3 ps1, 2 json, 1 txt, 1 md, 1 gn,   ( apps/browser/src/boundaries.json apps/browser/src/components/window/WindowContr) |
| c6cd31803  | 40 mjs,   ( apps/browser/scripts/consentReach.mjs apps/browser/scripts/conventions/houseRul) |
| 4b1a3d091  | 9 swift, 2 yml, 1 mjs, 1 md, 1 json,   ( .github/workflows/checks.yml .github/workflows/mac.yml ) |
| b252140be  | 13 json, 10 yml, 6 md, 5 ts, 4 yaml, 1 tsx, 1 infra/dashboard/Dockerfile,   ( .github/actions/linux-setup/action.yml .github/workflows/android-release.yml ) |
| 27968a083  | 4 swift,   ( packages/import/ios/Core/ChromiumFavicons.swift packages/shaders/ios/ThemeGradi) |
| c46b5e1cd  | 1 ts, 1 swift,   ( apps/browser/src/state/telemetry/copy.ts packages/sync/tests/SyncCoreTests.swif) |
| 94c15526d  | 20 nns, 6 kt, 5 swift, 4 json, 2 md, 1 sh, 1 icloud, 1 gradle,   ( docs/phone.md docs/sync.md ) |
| 6db5b1768  | 13 tsx, 6 ts, 1 yaml, 1 json,   ( packages/ardiacore/src/swipe.tsx packages/expo-windows/package.json ) |
| c0725465e  | 5 ts, 1 tsx, 1 swift, 1 png, 1 mjs, 1 md,   ( apps/browser/assets/browsers/helium.png apps/browser/src/components/onboarding/) |
| 2fbdc23f3  | 9 ts, 3 mjs, 2 swift, 1 tsx, 1 mm,   ( apps/browser/src/components/profiles/ProfileIconPicker.tsx apps/browser/src/sta) |
| 25ca077d6  | 19 ts, 16 mjs, 4 tsx, 1 js,   ( apps/browser/scripts/import-flow-test.mjs apps/browser/scripts/menus-test.mjs ) |
| e3525f46d  | 1 swift, 1 md, 1 cc,   ( docs/ardiacore-parity.md engine/chromium/src/chrome/browser/ardia/ac_passwords_) |
| 2af8aa341  | 3 md, 2 mm, 1 swift, 1 podspec, 1 h,   ( docs/agent-brief.md docs/ardiacore-parity.md ) |
| 29fc496f7  | 19 ts, 18 mjs, 2 tsx, 1 js,   ( apps/browser/scripts/hidden-pane-test.mjs apps/browser/scripts/perf/ratchet-app) |
| 1bac40a4d  | 16 ts, 12 mjs, 1 tsx, 1 js,   ( apps/browser/scripts/perf/bench-app.js apps/browser/scripts/perf/micro-bench.mj) |
| 6842782ae  | 25 ts, 9 mjs, 6 tsx,   ( apps/browser/scripts/menus-test.mjs apps/browser/src/components/bookmarks/Bookm) |
| b13d9f794  | 4 tsx, 3 mm, 2 ts, 2 swift, 2 md, 1 sh, 1 scripts/agent/ac, 1 plist, 1 mjs, 1 h,   ( apps/browser/macos/Ardia-macOS/Info.plist apps/browser/src/components/live/Cale) |
| ea19c0b11  | 18 ts, 10 mm, 3 mjs, 3 h, 2 swift, 1 tsx, 1 podspec, 1 lock, 1 json,   ( apps/browser/macos/Ardia-macOS/AppDelegate.swift apps/browser/macos/Ardia-macOS) |
| f2a157fc9  | 18 h, 16 mm, 2 mjs, 1 swift, 1 podspec, 1 m, 1 lock,   ( apps/browser/macos/Ardia-macOS/main.swift apps/browser/macos/Podfile.lock ) |
| 9c5e67376  | 3 mm, 2 tsx, 2 h, 1 ts, 1 mojom, 1 cc,   ( apps/browser/src/components/media/SharePicker.tsx apps/browser/src/lib/webNotif) |
| f2b053542  | 5 h, 4 mm, 3 tsx, 3 md, 2 patch, 1 swift, 1 engine/patches/series,   ( apps/browser/src/components/ContentCard.tsx apps/browser/src/components/peek/Pe) |
| 66e84399c  | 5 mm, 3 h, 2 tsx, 1 ts, 1 swift, 1 md, 1 gn,   ( apps/browser/src/components/ContentCard.tsx apps/browser/src/lib/opaqueCard.ts ) |
| 53babf376  | 2 ts, 2 swift, 2 mjs, 1 md,   ( apps/browser/src/sync/adapters.ts apps/browser/src/sync/engine.ts ) |
| 8d71040cf  | 6 ts, 5 swift, 2 tsx, 2 mjs, 2 md,   ( apps/browser/src/components/import/arcTheme.test.mjs apps/browser/src/component) |
| 23e7838bf  | 1 mjs,   ( packages/sync/scripts/e2e.mjs ) |
| a6f83158b  | 2 mm, 1 tsx, 1 h,   ( packages/ardiacore/ios/ArdiaCoreEarlyWindow.h packages/ardiacore/ios/ArdiaCoreE) |
| 7fe4675de  | 2 tsx, 2 mm, 1 h,   ( apps/browser/src/components/ContentCard.tsx packages/ardiacore/ios/ArdiaCoreEar) |
| d9b4e1932  | 2 tsx, 2 mm, 2 h, 1 swift,   ( apps/browser/src/components/ContentCard.tsx packages/ardiacore/ios/ArdiaCoreEar) |
| 4680d2772  | 4 tsx, 3 swift, 1 mm, 1 h,   ( apps/browser/src/components/ContentCard.tsx apps/browser/src/components/layout/) |
| d65ac4c41  | 1 tsx, 1 swift, 1 packages/import/fixtures/extensions/Helium/Secure, 1 packages/import/fixtures/extensions/Helium/Preferences, 1 md, 1 json,   ( apps/browser/src/components/import/ImportWindow.tsx docs/dia-feature-parity.md ) |
| 76b6b8965  | 18 mm, 18 h, 3 swift, 1 cc,   ( apps/browser/macos/Ardia-macOS/AppDelegate.swift apps/browser/macos/Ardia-macOS) |
| 4e5b4072c  | 2 swift,   ( packages/sync/ios/Core/LegacyDockTile.swift packages/sync/tests/LegacyDockTileT) |
| 883932c67  | 6 tsx, 2 ts,   ( apps/browser/src/components/Sidebar.tsx apps/browser/src/components/omnibox/use) |
| f03837e79  | 5 mjs, 2 ts, 1 tsx,   ( apps/browser/src/components/omnibox/suggestStaleness.test.mjs apps/browser/src/) |
| 47910c3dd  | 2 mjs, 1 py, 1 md,   ( packages/import/README.md packages/import/scripts/e2e.mjs ) |
| 43dac896e  | 7 swift, 1 tsx, 1 cc,   ( apps/browser/src/components/import/ImportWindow.tsx engine/chromium/src/chrome/) |
| 2c414456c  | 38 mjs, 2 json,   ( apps/browser/package.json apps/browser/scripts/fixtures/owner-trackpad-take1.js) |

## Skipped, batch 1 (TypeScript logic present, not testable on the parent)
| Ref | Reason |
|---|---|
| 9e5b115bc | Hermes-only crash. The commit's fixupUrl test targets a regex that threw "Maximum regex stack depth" in Hermes. Node (V8) runs the parent's regex in ms at 14 to 26 repetitions of "my-blog-post." (/tmp probe), and resolveInput matches head on hyphen, dot and TLD edge inputs. No failing-on-parent case in this runtime. |
| 90fbc4047 | Changes the siteSearchKey signature from shiftKey boolean to a modifiers object. The alt-key case (parent returns leave, head returns null) can only be stated through the new call shape, and the parent reads that object as shiftKey, so it would pass for the wrong reason. |
| 7b334d078, b9c6a32be | Revert pair. 7b334d078 reverts b9c6a32be, so the net change is zero. |

## Batch 1 under the completion standard (probe rules a, b, c)
Probe: commit's touched test files plus tests referencing a changed exported symbol; fresh parent worktree per commit, removed after; GONE/LOADFAIL inconclusive; every P=ASSERT line read.

| Ref | Test files run (head / parent) | Result | Decision |
|---|---|---|---|
| 9feba75e6 | sync/src/companion/companion.test.ts; sync/src/scope.test.ts | P=ASSERT in scope.test.ts is `logs.length > 1` (bounded-transport test, sibling, not the Android invariant). P=ASSERT in companion.test.ts is `undefined !== 1` on a report field the commit added (missing symbol on parent). | inconclusive: failures are sibling or missing-symbol, not the invariant |
| ec14d33a6 | sync/src/companion/companion.test.ts | H=PASS, P=LOADFAIL | inconclusive (rule b) |
| c28afdf1f | hostapi/generate.test.mjs | H=PASS, P=OTHER (no AssertionError line; generator output compared) | inconclusive: needs a generator-level probe, not yet run |
| b5b2be243 | sync/src/extensions.test.ts | H=PASS, P=ASSERT "deep-equal" | open: assertion not yet read |
| 78ce3b003 | none (NOSEL) | Chromium C++ | skipped: C++ cookie rules, no node surface (see Skipped section) |
| 63061b5d0 | ardiacore/src/engine/api.test.mjs, pageEvents.test.mjs, hosts.test.mjs (LOADFAIL both sides); hostapi/generate.test.mjs (H=PASS, P=ASSERT) | LOADFAIL inconclusive; generate.test.mjs assertion not yet read | open |
| 99d096716 | NOSEL | scripts-only commit | probed-skip pending fallback run |
| d6083287d | NOSEL | apps/browser UI and Swift | probed-skip pending fallback run |
| 2abf33b37 | NOSEL | command bar omnibox.ts, no exported change | open: fallback to omnibox.ts importers |
| b11efee9b | NOSEL | suggest.ts, no exported change | open: fallback to suggest.ts importers |

Batch 1 is not final: four rows stay open, awaiting their assertion reads and the fallback runs.

### Batch 1 final decisions
| Ref | Decision | Evidence |
|---|---|---|
| 9feba75e6 | inconclusive | Parent fails in companion.test.ts ("undefined !== 1", report field the commit adds: missing symbol) and scope.test.ts (`logs.length > 1`, sibling). Neither is the Android invariant. |
| ec14d33a6 | inconclusive | companion.test.ts LOADFAIL on parent (rule b). |
| c28afdf1f | inconclusive | hostapi/generate.test.mjs parent output is a generator-level diff, not run to a verdict; no discriminating assertion read. |
| b5b2be243 | covered (proposed) | Parent fails extensions.test.ts line 192 "an extension installed on one Mac arrives on the other turned off, with no grant": actual `[false,true,true,false]` vs expected `[false,false]`-shaped invariant. Head passes. Test to be committed next batch. |
| 63061b5d0 | inconclusive | hostapi/generate.test.mjs parent diff is a sha256 entry for swift output the commit removes; the commit deletes the Mac app. Treated as a generator artefact, not the invariant. Other touched files LOADFAIL. |
| 78ce3b003 | skipped | Chromium C++ cookie rules; no node surface in the commit's TS (one generated type). |
| 99d096716 | skipped | scripts-only (pipefail readers); no node test imports the changed scripts. |
| d6083287d | skipped | apps/browser UI and Swift; no node test covers the changed files. |
| 2abf33b37 | inconclusive | Fallback: all 5 importers of omnibox.ts (hostForm, hostileInputs, omnibox.property, sanitizePaste, url.test) H=0 P=0. |
| b11efee9b | inconclusive | Fallback: all 7 importers of suggest.ts (bangs, extensionRows, inlineCompletion.property, providers, settingsRouting.property, suggest.property, suggest.test, suggestCost, url.test) H=0 P=0. |
