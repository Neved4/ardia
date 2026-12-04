# rust_app_core results

Branch: work/rust_app_core (worktree w-rust_app_core). Pre-fix worktree: p-rust_app_core.

| ref | area | invariant | status | pre-fix result |
|---|---|---|---|---|
| 7624af095 | ardia-app sync_engine store codec | an encoded file is sized to its bytes and reads back as its envelope, sealed or not | pending (build in progress; not yet run on head or parent) | pending |
| 3895f4f44, 6ddecb86e, ee80eb017 | packages/core-rs ardia-shell-migration | a migration plan is reset by a new RNW key and an empty plan is never trusted | skipped: the invariant depends on filesystem staging and a Sealer, so a property test needs fake Dir and Sealer I/O | n/a |
| 726f1096a | ardia-app/ardia-state downloads | Move to Trash moves only the downloaded file | skipped: spans GPUI tasks, race lab, and page events, not a pure function | n/a |
| 9d98aedaa, 6449435c2, 7193c4035, ed5975db4 | ardia-app capture | capture copies the frame or block that is on screen | skipped: depends on webview frame content and page DOM (assets/capture/target.js) | n/a |
| 17112c6a7 | ardia-app backdrop | selected tile ring does not flicker on sidebar resize | skipped: a visual ring state, not a property of data | n/a |
| a5ff1d9c0, 1f447e94d, da1a077e3, adc049378, 316073f6b | ardia-app GPUI lifecycle, shutdown, quit shortcut | shutdown, quit, and window behavior | skipped: UI and platform lifecycle, no pure function to test | n/a |
| 6dc168ebb, 9667ce6e2, 20f877b1f | ardia-app/ardia-ui settings, toolbar, shortcuts | settings and shortcut wording | skipped: UI rendering and copy | n/a |
| b66b74436, ad8073fa1 | ardia-telemetry port-fields.json | listed port-only counts | skipped: config JSON, no Rust logic changed | n/a |
| b2686f835, 7d4a69bf9, 2fb73ed7f, 5f5451d95, dae9288c3 | ardia-app tests, CI flakes | test-harness fixes | skipped: fixes test infrastructure, not product behavior | n/a |

Coverage: 1 in progress, 0 committed, 0 already covered, 13 rows skipped for content reasons. Inventory not yet reconciled against these rows.
