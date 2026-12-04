# Issues taken (batch 9)

Target: ardia-browser/ardia (upstream main). Fork: Neved4/ardia. Goal: 20 PRs, one issue each, with a regression test where feasible.

Pool: /tmp/ardia-triage/slice-9.txt (50 open issues). Clone: /tmp/ardia-work/batch9/repo/ardia (depth 1).

Status values: planned, taken, PR open, skipped (reason).

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |

No picks. The slice does not reach 20 qualifying issues. See the shortfall below.

## Shortfall

None of the 50 issues qualifies as a low-effort, reproducible-by-reading code bug outside the excluded areas. Every issue in the slice is accounted for below with its skip reason.

### Skipped: open PR already references the issue

- #2799 (PR #2945), #2914 (PR #2916), #2858 (PR #2859), #2570 (PR #2540)

### Skipped: Windows only

- #2280, #2335, #2383, #2419, #2505, #2569, #2574, #2638, #2897, #2919, #3364, #3666, #4608, #4628, #4629, #4739, #2506 (Windows engine C++ host), #3860 (Windows engine seam)

### Skipped: Android, iOS, iPad, or Mac UI

- Android: #2472, #2474, #2514, #2692, #4390
- iOS: #2486, #3235, #3799, #3931, #4321, #4755
- iPad: #4625
- Mac UI or visual: #3919, #4462, #4309 (icon picker feature, also needs the macOS catalog)

### Skipped: needs an engine C++ build

- #2384 (Mac engine action patch), #3797 (engine copy and drag paths), #3809 (engine suggest cookies, Mac and Linux), #3790 (engine test predicates and telemetry)

### Skipped: feature request or umbrella

- #2495 (plugins on Linux and Windows), #3365 (per-window live copies), #3606 (Windows UI options), #3678 (cross-platform consolidation umbrella)

### Skipped: needs design or investigation, not a small bug fix

- #2485: the Windows inputs check cannot see `prebuilt.json`. The issue asks for a new hash or pin mechanism, which is a design change to CI.
- #2874: the Linux close outcome path is not in this tree under the names the issue uses (`closeCoordinator`). The JS side (`apps/browser/src/state/windows/closeAnimated.ts`) awaits `animateWindowClose`, and the Linux native close that reports the outcome sits in a large Rust coordinator (`crates/ardia-app/src/coordinator.rs`, about 7000 lines) that I did not trace to a small fix.
- #4488: sidebar shortcuts keyed by physical position on Windows and Linux. The shared TypeScript shortcut code does not read `event.code`, so the matching happens in the native key path, which needs a Windows or Linux layout to reproduce.
- #2600 (notification diagnostics data, Mac) and #4477 (black page content, no code defect identified) need investigation or are feature work.

## Notes

- Overlap check against /tmp/issues-taken1.md and /tmp/issues-taken2.md: none of the 50 slice issues appear in either ledger.

## Log

- 2026-12-03: batch 9 triage. Read all 50 slice titles, pulled bodies for the non-platform candidates, and checked open PRs (4 slice issues already referenced). No issue passed the filter, so no branches, commits, or PRs were made. The shortfall is recorded above rather than padded.

## Refill pool (candidates, not yet picked)

Unassigned, no open PR closes or names the issue, and no other ledger table lists it. Platform and effort criteria are not yet applied.

| Issue | Title | Status | Branch | PR | Test | Subagent |
| --- | --- | --- | --- | --- | --- | --- |
| #1067 | I want to give your 100 users a Pro version of Tortma to organize their messy YouTube libraries.  Let's talk! | planned (refill) | | | | |
| #1085 | Allow Tab-to-search when a recently visited page is the top suggestion | planned (refill) | | | | |
| #1092 | Auto Picture-in-Picture doesn't activate when switching macOS Spaces | planned (refill) | | | | |
| #1102 | add peek view functionality | planned (refill) | | | | |
| #1113 | Google Meet notifications, like Dia's | planned (refill) | | | | |
| #1124 | Sync passwords with Google Password Manager | planned (refill) | | | | |
| #1133 | Global Pinned tabs UX/UI | planned (refill) | | | | |
| #1161 | Command bar: ⌃J/⌃K and ⌃N/⌃P move through results, as in Arc | planned (refill) | | | | |
| #1173 | Address bar: option for a pill-shaped field | planned (refill) | | | | |
| #1191 | Live folders: filter the pull request folder by organization | planned (refill) | | | | |
| #1212 | Windows: moving a group with a split publishes the split taken apart before putting it back | planned (refill) | | | | |
| #1259 | ⌘-click on a Top App doesn't open it in a new tab | planned (refill) | | | | |
| #1297 | Usability: Refine auto-hiding sidebar hover/buffer zones — overly twitchy trigger and immediate re-expansion after collapse (follow-up to #1192) | planned (refill) | | | | |
| #1337 | Extension-created blank tabs are replaced by a new tab with a different ID, outside the extension's tab group | planned (refill) | | | | |
| #1362 | Option to extend the website colour into the sidebar, like the toolbar | planned (refill) | | | | |
| #1412 | Address bar buttons: let users choose, order and hide them in Settings | planned (refill) | | | | |
| #1498 | Netflix: playback starts to lag after watching for a while | planned (refill) | | | | |
| #1566 | Ardia keeps crashing with many profiles | planned (refill) | | | | |
| #1582 | Bug: Translate button completely stops appearing on a single affected tab (rare occurrence)  | planned (refill) | | | | |
| #1636 | CLI control: limit the ardia command to chosen profiles | planned (refill) | | | | |
| #1733 | Bug: Audio waveform in Dynamic Island does not accurately reflect media playing | planned (refill) | | | | |
| #1870 | ardia CLI: a read can pair the old page's text with the new URL after a redirect | planned (refill) | | | | |
| #1944 | Air Traffic Control: patterns like *git* should work as globs | planned (refill) | | | | |
| #2012 | Air Traffic Control: route links clicked and addresses typed in Ardia | planned (refill) | | | | |
| #2104 | Linux package installation lacks an uninstall method to remove installed files | planned (refill) | | | | |
| #2201 | Something went wrong. Please refresh this page. (Error code: 202) | planned (refill) | | | | |
| #2222 | Tab groups: a starting colour for new groups, like Dia (with a setting to turn it off) | planned (refill) | | | | |
| #2280 | Windows CI: on arm64 runners Windows' setup screen covers the app, so every arm64 picture is blind | planned (refill) | | | | |
| #2336 | ardia browse open/read: the tab is lost with tab_detached right after navigating | planned (refill) | | | | |
| #2384 | Mac: a click on a disabled extension action still runs it and grants activeTab | planned (refill) | | | | |
| #2409 | Windows: CRLF checkouts break multiline source assertions | planned (refill) | | | | |
| #2461 | CLI: a Rust `ardia` binary that ships inside the app | planned (refill) | | | | |
| #2475 | Phone app: delete the classic design and its tests | planned (refill) | | | | |
| #2505 | Windows: Spotify and other sites that need Widevine don't play | planned (refill) | | | | |
| #2517 | Sidebar: Running and Snoozed sections from the pinned section's divider and collapse control, as a plugin contribution | planned (refill) | | | | |
| #2569 | Windows: a launch during an update install loses its link, and a launch after the old window is gone waits in the launch guard holding the installer's files | planned (refill) | | | | |
| #2610 | Sidebar: count slides that stop short of their place, to find the cause of #1201 | planned (refill) | | | | |
| #2634 | Engine build: a gn regeneration inside engine-build rebuilds almost all of Chromium (--read-workers differs between scripts) | planned (refill) | | | | |
| #2665 | Plugins: a plugin page tab keeps its page while another tab shows | planned (refill) | | | | |
| #2728 | Sidebar: closing tabs quickly jumps focus to the bottom of the list | planned (refill) | | | | |
| #2786 | [Bug] Neutral tab groups still display purple folder icons (0.2.47-nightly.7) | planned (refill) | | | | |
| #2849 | Picture in Picture: a button on videos to open it in one click | planned (refill) | | | | |
| #2874 | Linux: windows.close over the control socket answers ok before the user can cancel | planned (refill) | | | | |
| #2908 | Settings: give Extensions its own item in the sidebar again | planned (refill) | | | | |
| #2922 | Restore the trackpad gesture toggle for Little Ardia and Peek | planned (refill) | | | | |
| #2949 | Official plugins: pin Developer Mode 1.0.0 | planned (refill) | | | | |
| #3204 | Headphone and keyboard play/pause keys don't pause a video playing in Ardia | planned (refill) | | | | |
| #3313 | Live folders: GitHub Live Folder hides organization pull requests when using a classic PAT | planned (refill) | | | | |
| #3417 | Linux GNOME: the Import window is narrower than its content, so text runs off and the window buttons go off-window | planned (refill) | | | | |
| #3586 | Sidebar: ⌘S shows the sidebar twice as slowly as it hides it | planned (refill) | | | | |
| #3678 | Cross-platform consolidation: one shared core, two hosts (macOS + desktop WebUI) | planned (refill) | | | | |
| #3799 | iPhone: drop the gradient over the page edges and keep them transparent | planned (refill) | | | | |
| #3893 | Perf ratchet: close.tasks counts machine-paced timer batches and fails on the Mac mini | planned (refill) | | | | |
| #3931 | iPhone: refreshing a page after the app sat in the background crashes the app | planned (refill) | | | | |
| #4390 | Android: Some buttons not working. | planned (refill) | | | | |
| #4542 | Pinned apps and Top Apps don't load their saved page after Ardia sits idle for hours | planned (refill) | | | | |
| #4628 | Windows: Ctrl+Alt shortcuts can't be recorded or used on layouts with AltGr (Colemak, German, French…) | planned (refill) | | | | |
