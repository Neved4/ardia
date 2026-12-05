# apps/* property tests: results (worker /root/apps_all)

Branch: test/property-tests on Neved4/ardia. Base: origin/main 347530c18. Node 24.23.0 (asdf).
Fork head: 8bdba3675 → 165084d2a → f80908904 (plus the earlier ccbc16f17, 4fc0b3e33).
The "3164 series" note is removed: that number was a PR number on the telemetry commit d83f625cc, not a separate series.

## Scope and method
- Source: `git log origin/main -i --grep='fix\|bug\|regress' -- apps` (600-commit cap). Result: 98 commits that touch a TS/JS file which already exists on the parent; the rest touch only Swift, Kotlin, CSS, docs or new files.
- Merge commits (2+ parents, checked with `git show -s --format=%P`): 57, all marked skipped below.
- Non-merge commits with a TS/JS file on the parent: 41 rows, each decided below.
- Commits touching only Swift/Kotlin/CSS/docs/assets are outside the TS/JS test scope and are skipped by category (Swift/Kotlin/UI/visual).
- Tests: seeded loops in node:test (no fast-check dependency in any apps/* package).
- Verified on <commit>^ (pre-fix worktree p-apps_all) and on branch head (w-apps_all).
- Wiring: apps/browser/package.json "test" runs all four browser property tests.

## Covered (test pushed, fails on parent, passes on head)
| Commit | Area | Invariant | Test file | Parent result |
|---|---|---|---|---|
| d83f625cc | browser telemetry countFor | a count runs only under the live consent token | apps/browser/src/state/telemetry/countFor.test.mjs (ccbc16f17) | fails: actual 1, expected 0 (sharing on, undefined token; pinned sharing-off case counts) |
| 890d1c37e | browser history index | empty batch builds no url index; visit batches keep urls unique, newest-first | apps/browser/src/state/history/historyChanges.test.mjs (8bdba3675) | fails: indexBuilds 0→1 on random lists, pinned 3-page case actual 2 expected 1 |
| df2338086 | browser settings routing | typed chrome://settings comes back exactly, any case/padding | apps/browser/src/state/settings/settingsRouting.test.mjs (165084d2a) | fails: pinned actual ardia://settings expected chrome://settings |
| a8b0396d5 | browser settings default | pageScrollBars defaults to "system"; only system/thin valid | apps/browser/src/state/settings/scrollBarDefault.test.mjs (f80908904) | fails: actual thin, expected system |

Live bugs found: none confirmed.

## Skipped with reason
| Ref | Reason |
|---|---|
| 51d905ec5 | Invariant is a compile-time brand (CleanedUrl/LinkText, packages/core cleanUrl.ts); its regression test linkSinks.test.mjs is not on head, so there is no runtime invariant to property-test. |
| ac515045e | BLOCKED BY TOOLING: test file must load the browser store via apps/browser/src/test-native/index.ts; under Node 24 strip-types that graph hits JSON import attributes (official-plugins.json) and a node_modules .ts file. A test-only loader attempt did not clear it. Fix's own regression test was deleted by c28afdf1f. Needs a proper loader; not faked. |
| 0f8053d91 | Allowlist (STANDARD_TYPES, typeName) is module-private; only reachable through watchPasteRefused → capture (telemetry client). Testing it needs a production export. |
| e32dc4d1f | Code removed: apps/linux was retired (544e56803); hostSmallWindows.ts is not on head. |
| 25bd8cc25 | Code removed: apps/desktop is not on origin/main (retired with the desktop build paths, c28afdf1f). |
| 70a54b0d5 | apps/desktop retired (not on head); bench/UI shim. |
| 8fe065463 | apps/desktop acceptance harness (not on head); test infrastructure timing. |
| c3c195305 | apps/linux retired (not on head). |
| 7cb082929 | Adds historyIndexesPending export and a 2 s quiet-time timer: the symbol does not exist on the parent, so only a missing-symbol failure is possible. |
| 3c8b3967d | Creates error-frames.ts in the same commit (new file); the parent has no such symbol. |
| 277bf39f2 | Adds launchCohort.ts and cold_nth/version_age fields in the same commit; the parent has no such symbol. |
| 002d487df | Core logic in new modules openedPages.ts and siteMoves.ts; dashboard rows only add telemetry names. Parent has no such symbol. Engine-routing row. |
| 53df2dd82 | Engine-routing/WebKit parity feature; new modules EngineModeRow, engineSwap, webKit* telemetry counts in the same commit; parent lacks them. |
| 716920ad4 | Phone (React Native) render test in the same commit (pinnedTile.render.test.tsx) needs the RN render harness, not runnable under node here; pinnedKey is a new schema field. |
| 3ffa7b8ac | React Native Animated press motion (components/ui/motion.ts); UI animation timing. |
| 7b884a334 | Change lives in scripts/lib/pid.mjs (outside apps/*). |
| 29eab9289 | Perf memo in liveTabs.ts; rootGroupsByTab is module-private (cache identity only). |
| 97025f646 | Native API module registration (nativeApi.ts): wiring, no invariant. |
| 365d36ca9, 50fe3df12, 53202e37a | Dev harness, Debug-build gating: build/config. |
| 262ae2749 | App Store submission script (asc.mjs): release/build. |
| 683d4fecb | Android build guard (bundle-guard.ts): build config. |
| f57a7d732 | Meadow poster/engine-key CI: build/CI. |
| ae5965979, e5332e0cd | Plugin version pin / built-in plugin list: config. |
| dae9288c3 | CI flake fix in bench-sweep teardown: CI/test infra. |
| 4504fcb90, e39898cf0, 6be519b47, c9aed73dd, aa70e46ec, 3e0e2d380, cbde08e94, 9e95cf89d | Browser/videos test or perf scripts (PiP, peek, process-tree): UI/visual or harness timing. |
| b591b4919 | Frosted backdrop / focus ring CSS in the site: visual. |
| 91d16ceb2, fea46b532, c7bc25eea, e3cc51892, b5f09ddc1, 4a2a2ff3d, f966e53b8 | Sidebar, peek, onboarding, field, plugin sheet, phone HostPill: UI/visual. |
| c46b5e1cd | Telemetry copy wording and test assertions: copy text. |
| a7bcf767f | Android (Kotlin) media service; TS part is copy text. |

## Merge commits (skipped, reason "merge commit")
| Commit | Reason |
|---|---|
| f7f6f091c | merge commit |
| e4a9b8d76 | merge commit |
| f04071d2f | merge commit |
| 3a4be3d03 | merge commit |
| f6c402122 | merge commit |
| cc6e7521e | merge commit |
| e81bb76d2 | merge commit |
| a1780e32d | merge commit |
| fa483061b | merge commit |
| be966e0a3 | merge commit |
| eaa90573a | merge commit |
| d0747cd50 | merge commit |
| 35b2b6a84 | merge commit |
| 2ea13b577 | merge commit |
| a7233176a | merge commit |
| 3b059f9bb | merge commit |
| 00473f70b | merge commit |
| c311afd26 | merge commit |
| 11263d162 | merge commit |
| 41cbbd1e7 | merge commit |
| 40229febb | merge commit |
| c02830af3 | merge commit |
| 6e66f3000 | merge commit |
| 6ca1d6f3a | merge commit |
| 6552b4ad2 | merge commit |
| ff565eb84 | merge commit |
| 49d52bf55 | merge commit |
| a9add29a7 | merge commit |
| 2a5d09de4 | merge commit |
| 27b9051fa | merge commit |
| e20bb4525 | merge commit |
| 980f6a4a0 | merge commit |
| 6a727d560 | merge commit |
| 9678f449d | merge commit |
| 3b22ba991 | merge commit |
| ca3dc90c0 | merge commit |
| 00625644f | merge commit |
| 6c5ab4dec | merge commit |
| 8702d8674 | merge commit |
| c2fdf982e | merge commit |
| 4aa7e4453 | merge commit |
| 03a01cabc | merge commit |
| d9de65818 | merge commit |
| c9ae0c5c5 | merge commit |
| 7d9082934 | merge commit |
| e494c4681 | merge commit |
| bd1d90060 | merge commit |
| 6df8fb89f | merge commit |
| 4cb118bae | merge commit |
| 9675ddf0a | merge commit |
| 8652942a1 | merge commit |
| 7b7873c89 | merge commit |
| 837b189ba | merge commit |
| 5cbf86220 | merge commit |
| 779a3cb94 | merge commit |
| 011d9e20a | merge commit |
| 329f3d2d7 | merge commit |

## Notes
- Earlier results claimed 51d905ec5 as already covered; corrected above (its linkSinks.test.mjs is not on head).
- Remaining rows not listed: Swift/Kotlin-only commits, outside the TS/JS scope.
