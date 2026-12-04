# rust_state_theme results

Branch: work/rust_state_theme (pushed to fork test/property-tests).
Pre-fix checks ran on `<commit>^` in p-rust_state_theme; head checks ran in w-rust_state_theme.

## Decided (covered by a new test)

| Ref | Area | Invariant | Status | Pre-fix result |
|---|---|---|---|---|
| abbeb309c | ardia-state, closing | Previously Active close never hands focus to a frozen or asleep tab while an awake tab exists | covered: test(ardia-state) previously-active closing (4ac34101e) | fails on abbeb309c^ (2/2); passes on head (2/2) |
| a21749561 | ardia-state, window_ops | A profile switch leaves no selection, anchor, popover or old-profile peek | covered: test(ardia-state) profile switch clears chrome (943514f5d) | fails on a21749561^ (2/2); passes on head (2/2) |
| bc4e084e0 | ardia-state, tab_ops | Activating another profile's tab clears the old profile's chrome | covered: test(ardia-state) activating another profile's tab (d3b10f0af) | fails on bc4e084e0^ (2/2); passes on head (2/2) |
| a813d72ec | ardia-state, window_ops | A profile switch never focuses a parked pin when the profile has only parked pins | covered: test(ardia-state) profile switch skips parked pins (fd87f4e08) | fails on a813d72ec^ (2/2); passes on head (2/2) |
| 19eb4d0b6 | ardia-state, order | Tab and folder order preserved on restore | already covered by fbaf473cb | n/a |
| ae2e69505 | ardia-theme | Grain visible on dark themes | skipped: pre-fix parent has no composite_channel; test would not compile on old code | n/a |

Note: a first version of the abbeb309c test asserted the wrong thing (post-close kind, which activation changes), and a first version of a813d72ec's
test (sleep-based) passed on the pre-fix parent. Both were replaced before the pushed commits. The pushed tests were checked again on their pre-fix parent.

## Batch 2 (ardia-state queue)

| Ref | Area | Invariant | Status | Pre-fix result |
|---|---|---|---|---|
| 45c6137a0 | omnibox url | A pasted view-source: chain around javascript: never becomes a Go action | covered: test(ardia-state) nested view-source paste (d01896535) | fails on parent (2/2); passes on head (2/2) |
| efc0d711b | closing | Closing a split pane / pinned tab focuses an awake survivor | covered by the commit's own tests in cmd_w_termination.rs (11 tests) | fails on efc0d711b^ (11/11); passes on head (11/11) |
| 711f519c4 | omnibox typed_redirects | leaves_the_site is false for file: visits or targets | covered: test(ardia-state) file: visit (e14d4a375). The commit's own assertions live in ardia-app and call starts_a_typed_watch, which the parent does not export | proptest fails on parent (file://host/x counted as a site visit); passes on head |

## Batch 3 skips and decisions

| Ref | Status | Reason |
|---|---|---|
| 843df450a | undecided: parent-compatible property written and dropped | Its own tests/top_app_mirror.rs uses DropPinnedRows and ArrangeTabs.moved, absent on the parent. A parent-side property (other window keeps its tiles after a group edit) passes on the parent too, so it does not discriminate. |
| 939fe9ce9 | skipped | Air Traffic link_destination (Google/Outlook/etc. wrapper unwrapping) is new in this commit; the parent has no such export. |
| 4a08b7c31 | skipped | PageUpdate.discarded is new in this commit; the parent cannot express the invariant. |

## Probe log (completion standard, per row)

| Ref | Probe | Result |
|---|---|---|
| 7624af095 | head: cargo test -p ardia-state --test sync_apply_retries | 23 passed, 0 failed (rc=0), log probes/7624_head.log |
| 7624af095 | parent 7624af095^: the commit's own sync_apply_retries.rs | does not compile on parent (missing apply_waits, compact_earlier_applying, applies_waited, before_apply): missing-symbol, not used |
| 7624af095 | final: new property_applying_batches_release.rs (fa59f6a13) | parent fails 2/2 (3 finished old batches kept, expected 0); head passes 2/2. COVERED |
| ddaf94b5e | final: commit c5c397eb3 (property + pinned prefixed-profile example) | parent fails the pinned example from the commit's own downloads.rs (5 pass, 1 fail: prefixed_profile_data_id_still_shows_its_downloads) and the new proptest 2/2; head passes 6/6 and 2/2. COVERED |

## Triaged by path, not individually tested (undecided)

These commits touch Rust source in my crates. None has a test written in this run yet.

- crates/ardia-ui only (GPUI rendering, input, hover, capture, sidebar drag, motion, onboarding, downloads page, tab switcher, peek, toolbar): about 70 rows. The brief skips UI pixels, visuals and input-only behaviour, so these are expected to be skipped. Not individually reviewed.
- crates/ardia-state logic that could be property-tested next: 45c6137a0 (omnibox view-source URL, pure function), efc0d711b (pinned close loop), 843df450a (shared Top Apps on group change), 939fe9ce9 (auto clean-up duplicates), 711f519c4 (typed-redirect watch), 4a08b7c31 (hidden New Tab cards on close), 726f1096a / 60e21f53c (Move to Trash scope), 7624af095 / b2686f835 (sync batch growth; an invariant suite already exists), ddaf94b5e (shared-data spaces bound to engine profiles).
- Settings JSON-only commits: skipped (config).

Status: NOT all rows are decided. The four pushed fixes plus one existing-coverage row and one skipped row are decided. The ardia-state logic rows above need individual review.
