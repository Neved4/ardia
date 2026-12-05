# apps/browser and apps/phone logic rows, rest (worker /root/apps_logic_rest)

Status: IN PROGRESS. Committed: 6 tests. Probed and skipped: 3 rows with parent evidence. Not yet probed: 14 diff-shape skips (listed below). Top Apps, tab-strip and command-bar batches: NOT STARTED.
Branch: test/property-tests on Neved4/ardia (fork). Worktree: w-apps_logic_rest (work/apps_logic_rest). Parent worktrees: p-apps_logic_rest-<short sha>, detached at <commit>^.
Harness: scripts/test-bundled.mjs. Fixes: test-native/history.ts stub for platform/history (commit 281cfd93b); named @ardia/shell and @ardia/ardiacore imports are now read from source so the bundler cannot leave a name undeclared (commit 7766f3cf3, fixes watchMenus2).
Excluded per brief: f3919fc83, ab4822916 (apps_rows_two).

## Committed
| Commit | Area | Invariant | Test | Pre-fix result (parent) | Head |
|---|---|---|---|---|---|
| 5315fefb8 | settings search (156f85726) | opening Settings at a place drops any earlier query; no place keeps it | src/state/settings/settingsSearchTargetedOpen.test.mjs | 156f85726^ (e8a282362): pinned, seed 1 fail; control passes | 3/3 |
| ac0a9dd79 | import bookmarks (682293d37) | empty-name import keeps an empty title; named keeps its name | src/state/import/untitledBookmarkTitle.test.mjs | 682293d37^ (52af8ccff): pinned, seed 1 fail; control passes | 3/3 |
| b8dcf229b | Peek close with Find (33448e5c2) | closeTab in a Peek with Find dismisses the Peek and Find bar | src/state/peek/peekCloseWithFindSeeded.test.mjs | 33448e5c2^ (f2bd2e3c2): pinned, seed 1 fail; control passes | 3/3 |
| 281cfd93b | sync history title (f1f07177c) | a synced visit keeps a non-empty local title; empty local takes synced | src/state/sync/historySyncedTitleSeeded.test.mjs | f1f07177c^ (fdb4775ea): pinned, seed 1 fail; control passes | 3/3 |
| 168bf46a3 | blocked-page open behind (710566ce9, twin cddb35beb) | foreground open onto blocked page leaves the opener in front | src/state/tabs/openBehindBlockedSeeded.test.mjs | 710566ce9^ (117eb658c) and cddb35beb^ (ccfbea2fd): pinned, seed 1 fail; control passes | 3/3 |
| 7766f3cf3 | harness (not a test) | bundled runner reads native named imports from source | apps/browser/scripts/test-bundled.mjs | n/a | existing tests still 4/4 |

## Probed and skipped (parent evidence)
| Commit | Area | Decision | Evidence |
|---|---|---|---|
| 9b8415f35 | history apply batch | skip | Property passes on parent too. Non-discriminating (per process fix 2). |
| 1a69d6865 | group name internals | skip | Rewrite keeps output; reference module and equivalence test ship in the same commit. Parent-side behaviour is the same, so no discriminating invariant. Probe not run for the output-equivalence claim; reason is diff-based and recorded as such. |
| 0510ab4b2 | split view Esc | skip | Parent removeTabs probe passes for an empty split pane; the fix is an Escape key handler (UI), not a store invariant. Probe does not discriminate. |

## Blocked
- 4c0671d3b (sidebar hover covered rows). Harness blocker is now fixed. The change lives in CommandPanel.tsx (React) with a new predicate panelCoversRows in hover.ts. Parent exports exist for setRowsCovered and rowsCovered, but the commit's decision is the React effect, not a store function. Probe not yet written.

## Probed in this batch
| Commit | Decision | Evidence |
|---|---|---|
| 1a69d6865 | skip (non-discriminating) | Output-equivalence probe (siteName, autoGroupName, seeded) passes on parent 15f082bb4 and on head. Commit is a list-performance change. |
| 6719d8d20 | skip (code removed on head) | Parent 07740bd6c fails the pinned RTL-override and whitespace-only title cases (assertion), control passes. pluginSchema.ts was deleted on head by c28afdf1f, so no head pass is possible. Recorded as: discriminating on parent, no head code. |
| 3d8426e24 | BLOCKED (harness) | Invariant: a refused strip command clears its inflight entry so the strip is not blocked. Needs a test-native hook that refuses stripCommand. Not yet written. |

## Not yet probed (diff-shape skips; parent probe required before any skip)
- 310b88e84 (Little Ardia new-tab links setting): parent sends constant true; key added in the commit.
- d84231585 (copy full URL): adds fullUrl parameter to showFieldMenu.
- 1785d13d5 (Little Ardia handoff): telemetry plus native sync.
- 5769572b3 (Windows switcher commit): telemetry plus native modifier.
- e8adc8399 (live folder warning placement): UI.
- 651f4b5e1 (⌘T typing / focus): native focus handoff, NATIVE_API_VERSION change.
- 78dce03bc (inline completion): new exports keepInlineWhileTyping and takeKeptInline.
- 9bb407ef3 (GitHub blocked count): consent bookkeeping.

## Next
- Finish the probes above, then Top Apps, tab-strip and command-bar rows in batches of ten.
