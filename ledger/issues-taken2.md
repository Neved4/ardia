# Ledger: ardia-browser/ardia fix PRs (campaign from /tmp/ardia-pr-plan.md)

Rule: a row is done when its issue has a closing PR that is OPEN or MERGED (ours, or another author's).
Link check: GitHub closedByPullRequestsReferences (what the -linked:pr search uses). Mentions do not count.
Max 20 rows in the table. Skipped or dropped rows sit below the table and are not counted in it.

| issue | title | status | branch | test added | subagent |
| --- | --- | --- | --- | --- | --- |
| 6350 | GPUI sidebar: tab dropped from another profile above nested group header lands at end of parent | PR #6619 OPEN (base main, head Neved4:fix/nested-group-profile-drop) | fix/nested-group-profile-drop | a_drop_above_a_header_nested_two_groups_deep_joins_every_ancestor (crates/ardia-state/tests/profile_moves.rs) | pr_6350b |
| 5484 | GPUI engine events lost on full queue with no reconcile | PR #6673 OPEN (base main, head Neved4:fix/engine-event-overflow-reconcile) | fix/engine-event-overflow-reconcile | a_dropped_notification_without_resync_rereads_history_bookmarks_and_extensions (crates/ardia-app/tests/coordinator.rs) | pr_5484 |
| 6341 | GPUI: WebKit's 50-ask cap drops pending app-link asks but leaves their prompts | skipped: needs a live WKWebView delegate and a visible tab, not unit-testable here. Assigned to Neved4, no PR | fix/webkit-external-ask-eviction (local only) | | pr_6341b |
| 6451 | First-start backup can never be made when old sync journal parts pass 4096 files | linked: PR #6647 OPEN (head fix/backup-skips-sync-journal, Neved4, opened 10:31Z). Not from our agents, so our agent is stopped before any push | fix/backup-skip-sync-journal (local only) | | pr_6451r |
| 5628 | GPUI sync: pinned tab address from another device is taken with any scheme | PR #6658 OPEN (base main, head Neved4:fix/pinned-tab-address-scheme) | fix/pinned-tab-address-scheme | | pr_5628 |
| 6353 | iPhone scriptlets: directive indented with no-break space opens no block | linked: PR #6614 OPEN (head Neved4, closes #6353). Not opened by this campaign's agents, so no new PR | | | - |
| 6319 | Mac page script: other reports still read values the page can replace | PR #6639 OPEN (base main, head Neved4:fix/page-script-saved-reads) | fix/page-script-saved-reads | | pr_6319 |
| 3843 | Release: nightly whose feed update failed can't be repaired by rerunning publish | PR #6654 OPEN (base main, head Neved4:fix/release-rerun-feed-update) | fix/release-rerun-feed-update | | pr_3843 |
| 6171 | Moving a pinned group while a Peek from it is open loops forever | linked: PR #6169 OPEN by dralan71 (closes #6171, base release/legacy-desktop). Not opened by us | fix/saved-tab-group-peek-loop (theirs) | | - |
| 5885 | GPUI CLI: ardia browse open starts with 0x0 viewport | skipped: viewport comes from native host page layout, not testable in Rust here. Claim released with /drop | | | pr_5885b |
| 5237 | Linux config and userscript watchers can miss a change made as they start | PR #6656 OPEN (base main, head Neved4:fix/linux-watcher-start-race) | fix/linux-watcher-start-race | | pr_5237 |
| 1933 | Mac: a saved login with an empty password blob silently drops out of Sync's login read | skipped: the filter is in Chromium engine code (ac_passwords_logins.cc Synced()), needs an engine build | | | pr_1933c |
| 2364 | when i paste a url and search enter it is changing the url and showing the old one | PR #6692 OPEN (base main, head Neved4:fix/omnibox-paste-enter-url) | fix/omnibox-paste-enter-url | a_pasted_address_opens_as_pasted_not_as_the_saved_page_it_matches (crates/ardia-state/src/omnibox/suggest.rs) | pr_2364c |
| 5617 | Engine: series.py apply misreads a patch as unapplied | linked: PR #6471 OPEN (head Neved4:fix/series-applied-state-mac, closes #5617). Not opened by this campaign's agents | fix/series-applied-state-mac | | - |
| 6576 | Sync: placing a position after a very long anchor recurses once per character | linked: PR #6653 OPEN (head fix/position-recursion, Neved4) | | | - |
| 6634 | Toasts: Tab can't reach an older two-button toast while a newer one shows | skipped for now: build blocked by machine overload, no failing test captured yet. Unassigned, no PR | fix/toast-focus-two-button-6634 (local, uncommitted test) | tab_reaches_the_buttons_of_every_two_button_toast_on_screen (not run) | pr_6634c |
| 6629 | GPUI Windows CI: sync_engine::drive backoff and token-renewal tests fail intermittently | linked: PR #6659 MERGED (mantrakp04, closes #6629) | | | - |
| 6403 | Command bar: open a new tab even when the address is already open | skipped: a feature request (new modifier or setting), not a bug fix, per CONTRIBUTING.md | | | pr_6403c |
| 6600 | shortcut not working | skipped: assigned to shivamhwp | | | - |

Skipped or dropped (not in table):
- 4597: the 8 MiB per-document cap (ac_desktop_policy.h) protects data, and splitting the journal batch changes the sync format. Owner decision. Skipped.
- 6581: Windows-only engine path (Engine: unavailable). Clear goes through the engine BrowsingDataRemover. Needs Windows engine work and a Windows visual build. Skipped.
- 4826: needs a Chromium engine change (ardiacore_window.mm duplicateTab, Chromium clone path). Not testable in ardia-state or ardia-app. Skipped.
- | 3480 | series.py apply fails on an already-patched tree | dropped: same root cause as open PR #6471, which does not close #3480. Opening a second fix would duplicate it | | | pr_3480 |
- | 5884 | GPUI plugins: tabs.readActivePage fails for activePage sidecar plugins | skipped: linked by other PR #6487 (shivamhwp, OPEN). Agent also found the root cause in the engine | | | - |
- | 6356 | GPUI: Escape doesn't close Clear Browsing Data, the plugin command sheet or plugin consent | skipped: linked by other PR #6583 (Arav-Arun, OPEN) | | | - |
- | 6340 | GPUI: an app-link ask survives a navigation in the same tab | skipped: assigned to shivamhwp | | | - |

Skipped or dropped outside the table:
- 5829: needs native host code (Linux/Windows/legacy Mac sync adapters), not testable here.
- 4638: needs Linux and Windows engines (new engine code), not testable here.
- 4508: fix would delete other devices' data unless turning a type off also deletes remotely, an owner decision.
- 4503: open PR #4526 (shivamhwp) already changes passwordConflicts.ts for this fix and cross-references #4503. Not a closing link, so the issue still shows as unlinked. Left out to avoid a duplicate.
- 5828: held by Neved4 /take 19:33Z with no PR. Agent found no safe small fix. Claim needs /drop.
- 6274: needs Windows WebUI host code, not testable here.
- 6321: iPhone Swift code, not testable here.
- 5884 root cause sits in the Chromium engine (ac_content_renderer_client.cc).
Dropped, not skipped: 3480 (same root cause as open PR #6471; no closing link; no duplicate opened).
Orphaned claims to release: 5828 (/take 19:33Z) and 6350 (/take 19:44Z) are Neved4 claims with no open PR and no running agent.

Engine note (2026-12-04): packages/ardiacore/scripts/fetch-engine.sh --describe on upstream main reports an exact prebuilt Mac engine match (key 95193fbdf9dc). Use it for runtime checks only. Fixes that change engine source (ac_*, ardiacore_*, Chromium patches) still need an engine build to verify, so those issues stay skipped.

Skipped (assigned to other people, removed from table): 6503 (ruxir-ig), 6184 (ruxir-ig), 6586 (shivamhwp), 6539 (assigned).
