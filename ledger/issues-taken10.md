# Issues taken (batch 10)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Pool: /tmp/ardia-triage/slice-10.txt (50 open issues).

Selection rules: high-value, low-effort, code-level bugs reproducible by reading the code. Skipped: Windows, Android, iOS, macOS and GPUI UI, visual checks, C++ engine builds, feature requests, tracking issues. Target was 20 picks.

Shortfall: 0 picks. The only slice issue that qualified as a cross-platform code defect (#6381) is already listed in the batch 1 ledger, so it was withdrawn. #5259 is already fixed on main. All 50 slice issues are recorded below with skip reasons. No padding.

Status values: planned, taken, PR open, skipped (reason).

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #6381 | GPUI Tab Switcher: a tab moved to another profile keeps its old profile's page picture | skipped (listed in /tmp/issues-taken1.md skip notes; pick withdrawn after draft PR #6466 was closed) | fix/tab-picture-profile-move (local only, remote deleted) | #6466 (closed, unmerged) | rustfmt ok; cargo test blocked: no Xcode `metal` for gpui_apple | main agent |
| #4777 | Windows: Tab opening on 0.2.49 is messed up | skipped (Windows) | | | | |
| #4931 | Windows: Dragging window by sidebar makes it drag the first tab hovered over | skipped (Windows) | | | | |
| #5077 | GPUI on Linux and Windows: port, then delete the shared web UI (tracking) | skipped (tracking, Windows/Linux port) | | | | |
| #5081 | CI engines: cached, resumable engine builds for macOS, Linux and Windows (design and tracking) | skipped (design/tracking, C++ engine CI) | | | | |
| #5103 | Ardia browser on Windows: links, password manager, import, appearance settings and GitHub connection do not work | skipped (Windows) | | | | |
| #5116 | Windows WebUI: Downloads history/list stays empty for both active and completed downloads | skipped (Windows) | | | | |
| #5181 | Parity rows whose only check was a React Native test need GPUI tests | skipped (needs new GPUI tests and doc rows, not a code defect) | | | | |
| #5188 | Port the tools that drove the React Native Mac app to the GPUI app | skipped (feature request, GPUI) | | | | |
| #5203 | UI polish from a first run as an Arc user (0.2.49, macOS) | skipped (macOS UI polish, visual) | | | | |
| #5215 | GPUI: per-window auto-PiP hold during page full screen; Find focus test gap | skipped (GPUI UI) | | | | |
| #5259 | Flaky GPUI test: auto clean-up timer tests read their tally before the timer writes it | skipped (already fixed on main: `counted_until` merges every `take`) | | | | |
| #5482 | GPUI text: caret positions, selection and arrows are wrong in right-to-left runs | skipped (GPUI text rendering) | | | | |
| #5491 | GPUI Windows: a window can be destroyed while a native dialog it owns is still running | skipped (Windows) | | | | |
| #5632 | GPUI Windows: a page child that paints with GDI or software output is invisible | skipped (Windows) | | | | |
| #5668 | GPUI X11 attached mode: per-monitor bounds, overlay clicks over pages, reserved keys before the page | skipped (Linux X11 GPUI, needs a display) | | | | |
| #5694 | GPUI Linux/Windows secrets: typed key-store results for sync cleanup, and keyring calls off the UI thread | skipped (Linux/Windows platform keyring) | | | | |
| #5710 | Android: offer sync with the Mac in release builds | skipped (Android) | | | | |
| #5737 | Mac full screen: the page-focus repair is refused because AppKit's title-bar window counts as an open menu | skipped (macOS AppKit) | | | | |
| #5752 | GPUI: an x.com video can't go full screen (nightly.1) | skipped (GPUI UI, needs visual check) | | | | |
| #5834 | Push guard: require a recorded Linux run when a push touches cfg(not(macos)) code | skipped (process proposal, not a defect) | | | | |
| #5855 | iPhone: offer synced passwords as keyboard-bar suggestions, once iOS's site matching is measured on a device | skipped (iOS, feature) | | | | |
| #5916 | GPUI: the collapsed toolbar is clipped when revealed on hover | skipped (GPUI visual) | | | | |
| #5991 | Prebuilt engine rows for linux-x64 38afafaa8488 windows 4c7f2abcaf65 | skipped (CI-generated engine table data) | | | | |
| #5993 | Prebuilt engine rows for linux-x64 38afafaa8488 windows 4c7f2abcaf65 | skipped (CI-generated engine table data) | | | | |
| #6040 | Prebuilt engine rows for linux-x64 a7d550844dd8 mac-arm64 60b9280f3c0e windows 745d0cd9771f | skipped (CI-generated engine table data) | | | | |
| #6101 | GPUI app icon: should a pick that hasn't landed survive a quit? | skipped (macOS app icon, design question) | | | | |
| #6170 | Prebuilt engine rows for linux-x64 eb39c33e8be3 mac-arm64 3745e112235d | skipped (CI-generated engine table data) | | | | |
| #6254 | Windows: ardia-app library tests intermittently exit with STATUS_ACCESS_VIOLATION near toast tests | skipped (Windows) | | | | |
| #6294 | GPUI Windows CI: ardia-app lib tests sometimes crash with STATUS_ACCESS_VIOLATION | skipped (Windows CI) | | | | |
| #6336 | Android page media: identify a document by the reply proxy its messages arrive on | skipped (Android) | | | | |
| #6339 | iPhone: with Keep playing off, does a video WebKit paused for being hidden play again on return? | skipped (iOS) | | | | |
| #6352 | Android, Material You: long-press menus on gesture-handler buttons have no accessibility action | skipped (Android) | | | | |
| #6355 | GPUI: device choosers can't be answered from the keyboard | skipped (GPUI UI) | | | | |
| #6356 | GPUI: Escape doesn't close Clear Browsing Data, the plugin command sheet or plugin consent | skipped (GPUI UI) | | | | |
| #6357 | Android page media: two nits from the #6230 review of the Keep-playing-off claim | skipped (Android) | | | | |
| #6358 | iPhone: Open Source Licenses doesn't list the Rust crates in ArdiaCoreRS | skipped (iOS) | | | | |
| #6361 | Android search sheet: render-phase keyboard latch and bounded recent-search window | skipped (Android) | | | | |
| #6367 | Android: show local-network pages' icons from the WebView's own icon | skipped (Android) | | | | |
| #6376 | Android: a media tab that was released loses its playback position when you come back to it | skipped (Android) | | | | |
| #6377 | iPhone page media: embedded frames can push the page's own player out of the mini player | skipped (iOS) | | | | |
| #6380 | Android media card: two leftovers in what it shows during the 30 s grace | skipped (Android) | | | | |
| #6383 | GPUI sidebar: no drop landing ghost when the New Tab row is hidden | skipped (GPUI UI) | | | | |
| #6387 | Android: returning to a tab through the mini player leaves a stale page cover over it | skipped (Android) | | | | |
| #6388 | Android passwords: a fill on Android 10 and 11 with a screen lock, and an emulator with a current WebView | skipped (Android) | | | | |
| #6396 | [Windows] "Close Group" action does not work | skipped (Windows) | | | | |
| #6400 | Android: the exit-full-screen button did not respond once after returning to a held full-screen video | skipped (Android) | | | | |
| #6413 | Add automatic dark mode for websites on macOS | skipped (feature request) | | | | |
| #6434 | GPUI Mac: the page resizes on every frame while the auto-hide toolbar glides | skipped (macOS GPUI visual) | | | | |
| #6446 | Mac: FedCM sign-in (Google One Tap) never shows a prompt and never settles | skipped (macOS, needs device check) | | | | |
