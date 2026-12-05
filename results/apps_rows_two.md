# apps/* rows two: results (worker /root/apps_rows_two)

Status: PARTIAL. Dashboard, protected-video and the DRM rows are decided. The remaining apps/browser and apps/phone TS/JS rows are NOT yet decided (listed at the end).
Branch: test/property-tests on Neved4/ardia (fork). Worktree: w-apps_rows_two (branch work/apps_rows_two). Pre-fix worktree: p-apps_rows_two (detached, moved per check).
Toolchain: Node 24.23.0 (asdf). pnpm install --frozen-lockfile --ignore-scripts run in the worktree (needed for @ardia/core resolution).
Note: the user's global git ignore has `lib/`; test files under apps/browser/src/lib are added with `git add -f`.

## Commits pushed
| Commit | Area | Invariant | Test file | Parent result |
|---|---|---|---|---|
| a5c6ef21a (was efa71bb48 before rebase) | browser DRM prompt (page_script.js, fix 8ee2c4add) | a refused DRM capability probe sends drm only after protected playback is attempted and fails; never over a paused clear video at 0 s | apps/browser/src/lib/pageScriptDrmPlayback.test.mjs (wired into apps/browser test script) | fails at c847e3d1a: pinned paused video at readyState 4, currentTime 0 sends drm; seed 1 (PlayReady, 1 video) sends drm |

## Decided, not committed (skip with content reason)
| Ref | Area | Reason |
|---|---|---|
| 3c344091c | dashboard safe-next | The fix adds lib/safe-next.ts in the same commit. The parent has no such symbol, so only a missing-symbol failure is possible. The old redirect was inline in a TanStack route. Skip. |
| 93fa7607e (PR #3687) | dashboard freeze frames | The fix adds native-frames.ts in the same commit (new module). The parent's topOwnFrames returns strings, so the new tests fail only on a missing symbol and shape. Skip. |
| 94fb568f7, 0e150f7a8, f4b6ac646, dda56f79a, fe87c0c5d, 3c344091c (rest) | dashboard | New features or new pages (quantiles, thresholds, versions, Agent feedback panel, Settings page, People pages, recheck queue). Not bug fixes with a pre-existing invariant. Skip. |
| e4b84872a | dashboard | Removes a dead ratio helper, a TYPED_COLUMNS_LIVE flag and a comment. No invariant changed. Skip. |
| ba36c8e42 | protected video (page_script.js) | Cover rule is computed inline from live layout (elementFromPoint, getComputedStyle, getBoundingClientRect) inside a closure. No pure function; a fake layout would test the harness. Skip. |
| 19f2f55f8 | protected video | Fix bodies are Objective-C/Swift (NSActivity display-sleep hold, SourceBuffer ops). The JS part is a stylesheet dirty flag inside a DOM observer. Skip. |
| fc01b59f6 | protected video (fairPlayCounts.ts) | The only TS change adds a new choppy counter (feature). Its bug fixes (frame timing, PiP deadline, next-episode bridge) are native or in page_script.js. Skip. |
| 1ef4dc636 | popup protected-media telemetry | Adds popupProtectedMedia.ts and its test in the same commit (new module). Parent has no such symbol. Skip. |

## Remaining: undecided (not triaged in this run)
The list below is every non-merge commit in `git log origin/main -i --grep='fix\|bug\|regress' -- apps` that touches a TS/JS file which exists on its parent and is not in results/apps_all.md, minus the rows decided above. It has      324 entries. Most are apps/browser and apps/phone telemetry, sync and UI commits. This run did not triage them. Their status is undecided. They are NOT skipped.

6f06c80ed Retire top-level docs/ into colocated subsystem docs, spec/, assets/brand/, and apps/site (#6625)
9feba75e6 Sync Android with the Mac through Google Drive (#6534)
3b3a0b6e0 iPhone: a second page swipe during the last one's settle no longer leaves a strip over the page (#6518)
f98b3b56d Android: fill the desktop's synced passwords in Ardia's own tabs (#5771)
ec14d33a6 iPhone: fill synced passwords inside Ardia (#5743)
14c535fe6 iPhone: ship the licences of the Rust crates in Talk to Me's PhononCore (#6399)
2d82da16c iPhone: download Live Activity with progress and Cancel, and notifications that open a finished file or retry a failed one (#6317)
bd7fdb9fd Android: Picture in Picture for a full-screen web video (#6284)
2ada0ce04 Android: keep video and music playing after leaving Ardia, with its setting (#6230)
e1e3e884c Android: Talk to Me, with its voice download, setting, listen bar and hold to your ear (#6223)
89fdf3820 Android: hold system splash screen until first React UI frame (#6044)
68785d636 Android: the bar answers after Material You is turned off (#6018) (#6026)
5be16b229 Android: the mini player for media playing in another tab, and video that keeps playing there (#5966)
9fd128025 Phones: choose the app icon, the Mac's fourteen as Paint and Minimal (#5725)
efc0d711b Fix Cmd+W pinned tab close loop and audible pinned tab unload (#6028)
843df450a Keep shared Top Apps when a pinned sidebar group changes (#6015)
2b1e2a977 Git, CI and tooling bundle: Linux/Windows GPUI CI, pattern lints, agent guards, nightly perf gate, pipefail release scripts and prebuilt engine row (#5865)
98a36ac06 Android: run scriptlet filter rules, so sites that put blocked ads back stay blocked (#5788)
b5b2be243 Sync: hold newly arrived extensions off and drop permission approvals (#5952)
2581b2166 Fix macOS test regressions left behind after #5214 (#5907)
daa18fbe6 feat(bot): search Discord, current source, and GitHub (#5857)
63061b5d0 Delete the React Native Mac app now that GPUI is the Mac app (#5214)
d3ac3a43b Linux glass: closed menus and the command bar no longer leave a ghost in the address field and tiles (#5751)
4b0212114 Android deck: a deck parked off screen is INVISIBLE, so HWUI skips its tree every frame (#5542)
df65365f4 Phone: nested corners are concentric on iPhone and Android (#5423)
32ca95f66 Linux content blocker: the bridge and the C++ guard refuse what the Mac's hiding-rule check refuses (#5558)
6264df4a7 Phone: the animated-style guard reads the TypeScript AST instead of scanning text (#5563)
092bb1b9a Phone sync relay test: the stand-in adb lands a late write after a set number of the relay's checks, not after a real sleep (#5555) (#5556)
bdaa44dce iPhone: Expo SwiftUI views no longer scan conformances on the main thread when they're created (#5524)
68f891700 iPhone glass rests on a still page (#5310)
d6083287d Sidebar: the mouse's back and forward buttons switch profiles (#5009)
89fa0a1c3 Android: + reveals the search sheet whole, laid out for the keyboard, with its waiting field parked (#5309)
399cfe76c guard-git: refuse a push that leaves a generated copy stale or breaks the house conventions (#5305)
f132a102c perf-hillclimb: proven iPhone timelines, usable-page timing, release times, and windows checked against the app (#5047)
fe083f6f9 native-bench: gate the GPUI app against a React Native release (#5156)
2abf33b37 Command bar: close the remaining ways a typed redirect could be misread
d3afd5fad Command bar: tie typed redirects to the navigation the bar started
b11efee9b Command bar: settle typed redirects on the typed load's first page
2b37fc68a GPUI boundaries: read Rust adapter impls by tokens, not one-line regexes
44820d825 iPhone: Spaces is the deck's bottom-left button with sync on, and the Incognito switch moves to the header (#4607)
b87e619bc GPUI boundaries: the Rust detector reads indented, generic and qualified forms
64ef9baac Boundaries: the socket inventory reads the control_ops method table too
db38a1aef GPUI boundaries: the inventory finds the port's Rust entry points, with rows and sink tests
71f02afe4 fix: route typed settings suggestions to Chromium
18f7bf95b Tab strip modes: review round from the bots
3ac830c4f Tab strip: Simple and Genius behaviour modes for tabs across the top
5d844455b iPhone: keep videos playing when you leave, with Picture in Picture, a mini player and their settings (#4818)
e386e552d Phone downloads: only the address bar (a ring while running, a check when done, a warning that stays), failed files with Retry in Downloads, and one bar-width card for every other popup (#4723)
b27858363 Page-free carry: keep SameSite=None and host-only cookies, count it
9c4bc0166 Sync: each start-over belongs to its setup, Turn On fails and rolls back when its settings can't save, and new setups take only named checkpoints
ab4822916 Sync: a reset that couldn't save stays owed, Stop Syncing keeps the key until sync.json records it, and checkpoints name their device
1ce122696 Sync: the session takes a new mark only after sync.json saves it, and starting over saves sync.json before clearing anything
55146e451 Sync tests: each test Mac stamps its pin choices with its own sync clock, so a same-millisecond choice still wins a rebase (#4767)
32d7a3fcf Phone: text on glass and frosted surfaces stays readable over any page, in every look (#4667)
e5109f0aa Android: page-made downloads save, and the failure toast is readable and says why (#4536)
9bc291f32 Phone: capture a whole page through the system screenshot (Full Page on iPhone, Capture more on Android) (#4734)
b329a1bd8 Phone: the first search after launch opens without waiting for the keyboard (#4711)
f411fecc9 iPhone: Settings panes slide in whole, theme picking works like the Mac, only long lists bounce (#4514)
957cee0d8 Phone: a page whose engine process ended reloads cleanly when it's shown again (#4510)
596a3371c Windows WebUI: F11 and other exits release every page's full screen, private default windows use Ardia's profile, telemetry counts each event once
21dd66ef5 iPhone: the saved launch look follows the current space, not the last background drawn (#4505)
b42ea3a5e Mac tab strip: record which native step sends a late report
916f56ec9 Windows WebUI: default-profile links open, page full screen works and exits in every profile
d0592ef50 Windows WebUI: bound evaluate's page reply and scope find to the claim
cf2eaaf6b Phone: search suggestions show while you type, the search panel stops redrawing its rows as it opens, and search timing telemetry (#4498)
e98df628a Phone: web pages keep your Light, Dark or System choice, not the colour theme's, and their loading card matches (#3482) (#4506)
8a6c25b39 Zoom: every ⌘ + mouse-wheel click zooms one step, slow or quick (#4610)
a24962308 Sync: a second Mac waits for its downloads, and an older session never deletes pins or forgets profiles (#4527)
87df0a52c Extensions survive a move to a new Mac; a missing report uploader is no longer "offline" (#4524)
c6872fd9a Peek and autoplay: Gmail-style links peek from pinned tabs; embedded players ignore the parent's navigating click (#4521)
d5172ea0f Unpinning a shared folder keeps its tabs in every window (#4411)
69c660c45 Ungrouping a shared pinned folder keeps its tabs in every window (#3935)
f3919fc83 Sidebar, tiling menu, Playing now card and pinned tabs: four fixes from the 4b batch (#4520)
664bb0029 WebKit: keep video in full screen when the player enters full screen (#4138)
ca22611c2 Page full screen: the page's picture keeps its shape while the window grows (#4528)
4a7d5884f Command bar: one ↓ moves past held rows; New Tab follows an extension's page (#4519)
5c6aa4c25 Linux: a tab closed by tab.close is released and left without error (#4479)
f47cee370 Hidden sidebar: the edge peeks while the screen is shared in Slack (#4103)
6d1b30697 History, sidebar stalls and extension toolbars: stop the work that piles up while batches keep coming (#4516)
8b507ef6c Onboarding: the Command Line consent sheet shows when its download finishes, instead of sitting on "Installing…" (#4473)
a48e10111 Engines and telemetry: back under the 400-line cap
ceae550b7 Phone: + opens search with the space's pinned sites above the field (#4254)
35f6d8754 Android: check GitHub for a newer APK and offer it in Settings › About (#4389)
c2361b1b0 Profiles: the + in Settings › Profiles opens Create a Profile again (#4415)
dcfda60bb Mac WebUI: Settings closes, Finder launch, native Liquid Glass with native backdrop, Live documents, grain and swipe polish (#4380)
e00f50b61 Web Liquid Glass: real WebGL2 glass for the demo, Linux, Windows and pre-Tahoe Macs (#4363) (#4371)
deba4c14c Fix omnibox fast-typing freezes and search suggestion 429 storms (#4369)
fad6f3af2 Mac WebUI: native trackpad phases for profile swipes and page back/forward (#4367)
d48dbf9f6 Mac WebUI: single-border window, smooth profile tints, Show Onboarding, dictation and Retina assets (#4362)
f4d53bb25 macOS WebUI Wave F: nightly folder icon, native Share and shared folders (#4365)
ed76c14a2 Mac WebUI Wave D: full native menu bar, Liquid Glass NSPanel popovers and glass surfaces (#4339) (#4357)
0c11c722e Mac WebUI: Settings and new windows, ⌘ shortcuts, native traffic lights, glass under the shell, merged sessions (#4336) (#4355)
533e4a206 Mac WebUI: native dialogs, quit and window-close lifecycle, real window state (Wave B) (#4348)
804035e9c Fix Retina @2x/@3x assets, choice-card border clip, and theme slider drag (#4345) (#4347)
35cead28e Fix demo theme rendering and web/Windows WebGL shader and reduced-motion bugs (#4327)
e7994bf2b Command bar: a replacement range reaching into the suggestion commits it first, so Undo never strands it
c115ecd8a Command bar: explicit replacement ranges keep their meaning; a failed shortcut recording can be retried
69e9c6208 Command bar suggestion stays out of Undo; Auto-hide tabs row records safely, shows conflicts and mouse buttons
2d5e824f6 Keyboard Shortcuts finds Auto-Hide Tabs by "sidebar", and its row shows the shortcut you can change
412c64c62 Crash fields and the symbols gate: review fixes for #2371
033771b1a Mac crashes: name how the process ended, fix the RendererStartupHelper CHECK, gate releases on engine symbols (#2371, #4299)
787f2b070 Tab switcher: stepping inferred at launch yields to a mode another Mac already synced
31d9a358a Tab switcher: single mode records converge, one-direction switcher keys keep stepping, collapsed groups stop at their newest open tab
296b699e7 Tab switcher: one stop per collapsed group, each ⌃Tab direction kept, sync order no longer matters
b1bbce89b Tab switcher: keep both ⌃Tab directions through the upgrade, and fix ⌃W and collapsed groups
243dec017 Profile switcher: drop the roomier icon cells
c7ae871c4 WebUI: compositor PeekStage motion and shared PopoverBubble host contract (#4303)
0eaeff3e8 Desktop WebUI: share one renderer process across regular chrome://ardia/ shell windows (#4296)
bbeff8c24 Imports: merge bookmarks only once the profile's tree is read from Chrome, and claim a pre-fix folder only when adding to it
45c3a8e13 Imports: record every folder an import makes, let pre-fix folders match on evidence, and budget all shared pages
1ea49378f macOS: dev-only WebUI shell flag (ARDIA_SHELL=webui) and apps/desktop --mode mac target (#4307)
902511d69 Imports: repeat bookmark imports reuse only folders their own source made, pair same-named folders as a whole, and read padded ports
80d8b9d6b Liveness review fixes: a lock, a relay and the train pid are trusted only when they're really ours
255187102 Imports: a repeat import adds only the bookmarks the profile lacks, and Arc profiles keep their pins
b423fb9fe WebUI: a New Tab never lingers over the incoming page on a tab or profile switch (#4286)
c9e6e183c Light mode: a readable caret and inline completion in every field, and stronger quiet bar glyphs (#4192)
1522856c9 Pages keep hover and clicks under faded-out views; hover loss lasting until quit is reported (#4191)
929ff8403 Peek: the card's top-bar buttons take a press while the card is pinched (#4190)
cf00130b6 Minimalism mode: letters stay the default; site logos and custom letters are choices (#4197)
473eeff7a Android: iPhone-parity tab switching, floating page menu and Material You Settings (#4244)
2c19cea1b Telemetry: close the non-Windows gaps from the problem report (#4203)
de696f1e7 Settings: Back and Forward return to where each page was scrolled (#2713)
96e1861c7 Onboarding: eliminate web/desktop compositor flicker and scroll snap-back judder (#4231)
691fc334b Clear: a second click closes the tab it kept, as in Arc (#4194)
0510ab4b2 Split View: Esc on a new empty pane closes it (#4188)
d9971c20c ardia command: count the engine stopping control itself and re-approvals that restore it (#4212)
dc31f6b60 Tabs: always-on console and network diagnostics, and trusted input without a debugger (#4204)
9ed6e359d Downloads button: its own right-click menu with Clear Downloads (#4196)
e8adc8399 Live folders: the warning sign sits at the header's far right (#4198)
611122cf4 Main-thread freezes from 0.2.48: engine reply scans, file opens, WebKit cookie scans, intro music; name system freeze frames (#4189)
100c63fab Plugins: official copies move into place before they're sealed; symlinked ~/.local/bin works (#4170)
33448e5c2 Peek: ⌘W closes the Peek even while its Find bar is open
46140feef Windows WebUI: signed in-app updater (windows-update.json + ardia-update-verify) (#4151)
8aea687a4 Site: Sponsors under Contributors, with monthly donors listed automatically (#4131)
8b88317ae win: package, install, upgrade and tour the WebUI shell beside the React Native default (#4116)
479e79f0c Onboarding: one scrolling column of questions beside a live preview, opened by a full-screen intro (#3567)
cb9ac11da Windows WebUI (5B-3a): take the platform-neutral Linux patches, UTF-16-safe paths, Windows crash dumps and report drafts (#4115)
b433191ec Windows WebUI host: desktop documents, generated routes, startup migration, asset containment, and HTMAXBUTTON state (#4088)
6548c5cd6 Engine CLI: control-socket DevTools sessions, native snapshot, settle barrier, pre-click hit test and offscreen screenshots (#4063)
0c303ebf7 Android: real Liquid Glass on every glass surface, the page bar over the live page included (#4053)
bdf59bd17 Control socket: spaces, tab groups, bookmark folders and silent file upload/download arms (#4062)
322eb6975 Verify Windows update manifests with Ed25519 via ardia-update-core (#4065)
108c6c3e7 iPhone: our Liquid Glass instead of Apple's, live over the page on every surface (#4054)
58f5b0cc8 iPhone: owner-reported regressions: search margins, no bounce, menu icons, bar fold, round buttons, instant Settings titles (#4072)
65406d12d Plugins v2: redacted state event subscriptions and validated state intents (#4060)
77f36e577 Windows: restartable RNW-to-WebUI data migration with rollback proof (#4052)
d65d8070c Windows desktop host: Win delegate behind ac_desktop_platform.h, Mica and snap, Windows wording for --mode win (#4039)
81e924fd0 Command bar: each route of a hash-routed site (Roam #/app/…) is its own page (#2618)
1e9adc44f Host API schema: module domains for shell, sync and import (#4035)
548b7471b Control socket: devtools.* for performance insights, Issues, source-mapped stacks, the CSS cascade and logpoints (#3994)
2628b51ab Engine: extract engine/ardiacore-desktop with the ac_desktop_platform.h delegate (#4027)
512779e92 Host API schema: module domains for positional Expo functions, piloted with shaders (#4002)
85a4b4f80 Picture in Picture: pinch and ⌘-scroll reach an unfocused PiP window without a click (#3979)
d8f45d2a6 Linux sync: vault crypto, keys and the recovery phrase run on the Rust core (#3983)
9bdf45951 Desktop UI: apps/linux becomes apps/desktop with --mode linux and --mode win (#3972)
5115e8b5e Favicons: a private window reads other profiles' icon stores read-only (#3886)
d7d798d7b Host API schema: generate the custom-only engine domains (#3981)
312fdcb73 Host API schema: generate the remaining service-backed engine domains (#3966)
23f146437 Android tab view: the Archive card comes back after a switch to Incognito and back (#3774)
84f6d1b0a Fix Android Material You Settings, tabs, and search inconsistencies (#3615)
7f58741c1 Android phone app: Material 3 Expressive dropdowns and AlertDialogs in Material mode (#3426)
239fcaaef Android: real Liquid Glass, a lens and rim light ported from liquid-dom, with native Glass as the default (#3759)
c6cd31803 Cleanup: dead native Mac methods and dead script code, shared PNG and median helpers (#3925)
7064a2257 Cleanup: remove dead exports, components and helpers across the shared UI, packages and Linux (#3921)
787bd473e Control socket: control.devtoolsEndpoint hands the DevTools token only to programs the socket let in (#3908)
3441cea0c Tabs: choose which tab comes forward after closing one (previously active, or the tab above) (#3884)
2b7ca9638 Conventions: no comments, no bare sleeps and dated skips, checked across the repo (#3819)
caeaaa77b Control socket: trust a site in the built-in ad blocker (sites.allowAds, sites.blockAds, sites.adBlocker) (#3852)
ebf5eaa04 Session: a damaged session.json is kept aside and restored from a daily backup, never written over (#3821)
992be52bd Secrets stay branded in JS, and telemetry, logs, sync and the socket refuse them (#3833)
b3ab782f9 Privacy: audited list of every host Ardia contacts, test-enforced, and notification icons that never fetch from the web (#3811)
e6419d598 Plugins: a plugin that can reach the ardia command's full control says so first, on its consent sheet and in Settings › Plugins (#3847)
cd5125751 Mac app: stamp which engine it was built against and fail fast on a mismatched public interface (#3800)
7e35288be Perf gate: the same verdict in about 45 minutes instead of 90-100 (#3770)
fa92aaf4e Sync: a cycle with nothing new no longer walks each profile's whole history (#3760)
c64345805 Linux acceptance: wait 15 s for the DevTools socket and retry startup connects (#3772)
17c57c4a1 Sync: the Mac and iPhone apps use the Rust core for vault crypto and the recovery phrase (#3733)
1bd0e874e Hover: the highlight follows a moving pointer while a list scrolls, and never lands on a part the list hides (#3510)
d2fc2748f Command bar: late search suggestions add rows below instead of replacing them (#3700)
1a9c1373e Host API schema: generate the bookmarks and favicons domains (#3708)
764dedd64 Window drag: macOS moves the window again on 27.2+, so tiling, snapping and Spaces work (#3695)
78dce03bc Command bar: the inline completion no longer blinks off and on with every keystroke (#3699)
1a69d6865 Groups: one tab's title update no longer re-splits every title and re-parses every host (#3711)
61a3e48db Mac: a press that brings Ardia forward reaches AppKit, so hover and the caret don't die (halfActive) (#2839)
fe5ba6cba The ardia command fully controls the browser, and the engine stops deleting tabs under live CLI sessions (#3674)
653edcaf6 Mac: a hidden WebKit tab no longer blanks every tab opened before it (#3646)
65234fa4b Command bar: ⌘Z after the bar closed no longer crashes (0.2.47) (#3673)
c54eb6cb8 Windows: helper-process crashes are reported, from Crashpad's minidumps (#2442)
80384b50c Windows: report where an unhandled rejection comes from, and fix the one it found (#2522) (#2524)
d3b8f8ff9 Report a Problem: Windows reports send, and Try Again starts over when the files changed (#3670)
fccf1eb67 Linux: clip overflowing page viewports to the card instead of resizing per frame (#3640)
cf35eb80c Sidebar peek: slide in without overshooting or pulling back (#3636)
b7687c252 Linux: Turn On asks where the Sync folder goes, and Settings can move it while Sync is on (#2932)
b252140be Toolchain: typecheck with tsrs, move to pnpm 12.21.0 and turbo 2.11.13 (#3619)
98ea17b16 Phones: the tab switcher answers on the next frame and takes taps as it lands (#3481)
7c641562c Tests: boundary table and hostile inputs checked at every privileged sink (#3571)
a630c15f2 iPhone UI consistency: shared pieces, states, wording and accessibility across every screen (#3526)
32909de64 Android: Incognito says to update the WebView instead of leaving blank, dead pages (#3497)
4c3e12527 Android: presses in the page menu, Settings and the deck bar work after they slide (#3498)
f38cef3b0 Plugin toolbar badges round long counts instead of cutting them (#3320)
90a6b6e5d Linux: page corners follow their pane, so no colour shows behind them (#3479)
05d38bad1 Linux: window buttons follow the desktop's button layout (#3430)
e0351f2a9 Linux: windows follow the native window shape, and Ardia's interface is clipped to it (#3470)
9db6bb18d Picture in Picture: flicks, the tuck, and a pinch after the video changes shape
80d8e911b Android: finger presses on the search panel's Incognito eyes and rows work again
e604bfb81 Android Night Shade: shade a known light site before its first paint
141790aba feat(engines): carry a site's sign-in between Chromium and WebKit (#2942)
75495483d Engines: YouTube TV opens in WebKit from the first visit (#2553)
9838bf87a Official plugins: fetched on Install, trusted by the pin; 0.2.47 installs keep working (#3373)
f45cdd89f Engine 0.2.48: iCloud Passwords reaches Apple's helper in an entitled build, Secure Input released on window blur, WebKit replica calls (#3368)
babb32aa8 Canal+: open canalplus.com and mycanal.fr in WebKit and record their DRM faults (data only) (#2681)
557b2f1b9 iPhone: Ardia signs with the default browser entitlement
baa0f23ba Little Ardia: links a page opens with a scripted click stay in the little window (#3233)
0444ebd87 Perf runs read a calendar fixture; the menu skips re-syncs for changes it can't show (#3334)
89c839bac iPhone: SF Symbols, smooth rounded shapes, and Arc-style menu, search, switcher, start page and archive (#3118)
1efe8e7c7 Settings: pick what ⌃Tab does, the address bar, ⌘L and toolbar-on-scroll with picture cards (#3303)
58c4cead7 Passwords: Apple Passwords and the system password manager come back as 0.2.47 shipped them (#3308)
85f6a3b24 Bookmarks: the legacy bookmarks.json migration waits for Chrome's bookmark model before it applies (#3294)
a067e3ba4 Tabs on top: a group opens and closes in one move, decided once (#3258)
707e7f34e Perf: plugin chrome and the password migration cost nothing without plugin UI (#3270)
387a06b37 Pin backup: the session write that drops pins waits for the backup on disk; a reopened pin copy keeps its history (#3197)
9b2567ea4 Windows: the page view is typed against the shared WebView's native contract
4b353929b Telemetry: count the favicons pages announce and how many came back empty
45964a6e1 Toolbar: the address field's loading glow is one native view (#3169)
a781baa72 Tabs on top: match the auto-hide toolbar to the selected tab (#2092)
156f85726 Settings: opening it at a place drops a search left from before (#2855)
f1f07177c Sync: another Mac's visits keep the title this Mac's history list has (#2944)
f273400b9 Perf bench: every journey's measured window opens settled, and the harness's own sleeps are left out of timer counts (#3126)
ea0e561a3 Hidden sidebar: the pointer crosses a shared screen edge freely, and coming straight back peeks (#2833)
e66c788a9 Perf bench: only a proven own browser is stopped, and a template needs installed components and both uBO stores (#3072)
25abf14ef Perf bench: every native-bench run starts from a warm uBlock Origin cache (#3022)
8af161ce9 Android phone app: a Material You switch in Settings (#2901)
a31d3fa0f Import: the default search engine comes over from Arc and other Chromium browsers (#1795)
7aab1829a iPhone Duo: the page fills the screen again, with + and Tabs in the sensor strip (#2842)
0614df279 Auto-hide sidebar: shown while no page is open, as in Arc (#1791)
710e61402 Command bar: Show Tabs Across the Top / Show Tabs in Sidebar (#1864)
682293d37 Import: a bookmark with an empty name keeps it empty (#2558)
a5270eb15 Control socket: answer prompts and native menus the way a person does (#2827)
64a435a6d Sidebar: New Tab docks from one laid-out height, and hover lets go when the window moves (#2894)
6e77413a1 Control socket: sync writes, extension install and settings, engine and URL settings, library events, window geometry (#2816)
cbe89b8e5 config.json: folderStyle's default is "profile", now that folders take the profile's colour
6deb8a463 Press bounce: a tab being renamed keeps its draft, and Reduce Motion stills the card lift and check mark
785d069e3 Control socket: tile folders, page icons, live folders, setup codes, Air Traffic rules, and a read-only shared-folder list (#2815)
b9f964127 Control socket: full control of the profile, self-describing methods (#2811)
c19f97ac1 Sidebar: folders without a group color take the profile's color
3218131e8 Android moves like the iPhone across the app
b2a689d0b Plugins: a password-manager contribution, and Apple Passwords on both engines (#2841)
6052665e7 Phones: Paste and Go on iPhone, and Voice Search and Incognito Tab tiles on Android (#2824)
310b88e84 Little Ardia: the switch for keeping new-tab links inside it is back, on by default (#2834)
9bb407ef3 GitHub live folders: a blocked listing is counted only under the consent it started with, and the Linux contract fixture answers the three searches
3d8426e24 Tab strip: a refused strip command no longer blocks that strip, and is counted (#2825)
2abe68bff Android: pinch in to summarize the open page
0b86eb661 Tabs: the Peek mark drops its plate, and letter tiles sit on their center
b1714db9f GitHub live folders: an org's token policy no longer breaks the folder, and the listing is three light searches side by side
aaef76f8a iPhone: pinch in to summarize the open page
d2d07f95d Android: iPhone redesign, drawn menus, and Browse for Me (#2744)
2eee3eb52 Sidebar: drag a tab to another profile (#2780)
1628f4ec2 Picture in Picture: the pointer shows the resize arrows wherever a press resizes the window (#2793)
df0413ef5 Peek: Genie open and close on a native stage, seamless Open as Tab (#2168)
4a0caaf8a Sidebar: a split by drop joins pinned rows and list tabs; review fixes
5b876cd20 Before/after film for 0.2.47-nightly.7
75289e0ff Sidebar: Arc's drag and drop: a drop line, split by dropping on a row, a see-through ghost
2a18a96ce Official plugins: fixes from the second review
a1e1762d9 The ardia command leaves this repo: Ardia pins, bundles and offers it as the official Command Line plugin
95001b275 iPhone tabs handover: an overtaken card open leaves no opening behind, and a painted replacement is not counted late
f31677fe8 Plugin requires: prerelease versions compare identifier by identifier
6719d8d20 ardia plugins check and install refuse what the app refuses
513b0ad1f Plugin host fixes from the diff review
608fca79e iPhone: the handover after a pull keeps its own pull, its current picture and the live page
64cb6cba3 Tab switch: a sidebar press shows the page natively, JS catches up
9bbed6b3e Tab switch: the New Tab field no longer comes back over the page when Ardia is busy (#2502)
24a83e979 Linux: stop New Tab lingering over the selected page
a0f06cd35 Picture in Picture: Cmd+Tab returns to the browser window instead of the floating video
d0533c6c8 native-bench writes the whole ARDIA_SWITCHES value; freeze tests start the watch in setup
1785d13d5 Little Ardia: a link from another app no longer flashes the main window first
e5fd37401 Store retention tests: the group memo and strip cleanup tests catch their regressions
a8834f8e6 Telemetry consent: fixes from the gpt-6.2-sol review of 07c126209
6600d1777 Freeze capture: arming can't lose a waking loop's watchdog, and the daily limit holds across the ring
3ae1cac98 Telemetry consent: fixes from the final Codex review of the core
44f35313c Sidebar: a tab close or insert animates only the rows you can see
fef36e28e Telemetry consent: freeze the known sites the per-file tripwire can't see
76e0c50cb Tabs: page live state lives beside the store, not in it
a6e497457 Freeze monitoring: sample the stuck thread to say what caused a freeze, and keep a local record
7b6954647 Freeze monitoring: count main-thread and JS-thread stalls, GC time and page hangs
9b8415f35 History: one list copy per visit batch, and sync's 15 s pass stops at 90 days
c6a8a5863 iPhone: Browse for Me on the Expo app
fd70c2864 Linux: count a page that stops drawing while its toolbar peeks
03448ca64 Freezes: favicon writes keep no chain, and a slow forced collection stops every later one
0f660c4ca Dia import keeps the sidebar: folders, nesting, favourites and spaces come from Dia's own tabs.db
32494fe90 Telemetry: one consent generation, and nothing from while sharing was off is sent later
66b9a66b6 Sync: a removal saved as a list is fixed to its records before the cycle that deletes them
d4a8f4082 Press and hover feedback: the rest of the rows, tiles and buttons
669d3362a Press and hover feedback: rows, tiles and buttons squish and bounce back, highlights fade out
1a1cc7def Tabs: a tab that hasn't painted yet keeps the New Tab background
a923ee383 Settings › Passwords: unlocking thousands of logins no longer freezes Ardia
82820ac48 Top Apps telemetry: a copy that a synced sharing setting starts is from sync
5769572b3 Windows menus: commit the switcher after a missed modifier release
ed4616613 Pinned section header: sidebar menu on right-click, row spacing, its own counts module
d84231585 feat(omnibox): copy a suggested page's full URL from the command bar
4a6e99d2a Extensions: Add installs in a profile shown inside another profile's window (#2345)
34b974851 Linux sidebar: tabs reorder in every space, not only the one the window opened in (#2343)
55251d46c Top Apps telemetry: a cleared 0.2.44 merge marker isn't a merge this launch
1f92ff8ba Preload pages: Mac only until Linux and Windows answer it, and counted
24b013c0a WebKit tabs: count the 英数 and かな keys handed to the input source
dbc6f4b20 Paste telemetry: count edit keys a page hands back, accepted or refused, and the first one after a handback
9989f8420 Web notification telemetry: counts wait for consent, native API 75, its own type files
73d034acf Sync: the touched-key tracking and the cycle timing live in their own files
710566ce9 Content blocking: a tab a page opens onto a page uBlock Origin blocked opens behind it
cddb35beb Content blocking: a tab a page opens onto a page uBlock Origin blocked opens behind it
651f4b5e1 ⌘T: letters typed right after it reach the New Tab box even when the app is busy
b8f259919 Crash reports send the kind of JS fatal, not its text, and give Hermes's message to the abort it belongs to
8bffdcb89 Pages keep their hover and keyboard focus: the hover probe repairs what it finds
de5bf6f5c Crash reports name the JS error that stopped Ardia, from Hermes or React Native
34786e517 Sync: a cycle after opening or closing a tab costs a fraction of what it did with a large history
d64cdfe62 Full screen pages: the window's edge slides the sidebar out over the page
563de6fb0 Full screen pages: the window's edge slides the sidebar out over the page
4c0671d3b Sidebar: rows keep their hover unless the command panel is really drawn over them
677345b1c Linux: build with All Open Tabs sync and forward its profile switch
28ed0f1f5 Sidebar: closing a tab no longer leaves a blank row in the list (#2187)
f986f41d6 Phones: a keystroke in the search tray draws each suggestion row once, not twice
ac481852f Tabs on top: the edge fade is one mask over the strip, not a fade per tab
3a5fd89e2 Phones: Android's page is obscured only as far as the bar reaches: the pill's height when it collapses, and nothing under full-screen video, Find or the search tray
103f290ce Phones: Android's store build says nothing of a Mac, Back leaves from the deck as Compose's does, and its page menu prints
6de2a532c Air Traffic Control: send links from other apps into a tab group (#381)

## Batch 1 decisions (pure-function rows first)
| Commit | Area | Decision | Diff evidence |
|---|---|---|---|
| 8b147fddb | browser password import telemetry | skip | Adds `passwordFailure` as a new export of lib/fallback.ts and a new passwordSaves.ts module in the same commit. Parent lacks both symbols, so the only possible failure is a missing symbol. Its own commit message says it "changes no behaviour" (counts only). |
| 6464df8ee | browser stuck-drag telemetry | skip | stuckDrags.ts is a new file (`new file mode`), with its test. The fix is a new counter, not a changed rule on existing code. |
| 4b353929b | browser favicon telemetry | skip | pageFaviconCounts.ts is a new file. favicons.ts only wraps the existing download promise with a counter; the returned URI/null behaviour is unchanged (commit message: counts only). |

## Triage of the remaining undecided rows (not yet decided one by one)
A mechanical pass over the 323 remaining commits (`/tmp/cand.txt`, reproduced by the command in the session log) found:
- 261 commits modify at least one non-test TS/TSX/JS file in apps/browser or apps/phone that exists on the parent.
- Of those, the large majority touch telemetry copy/counts (`state/telemetry/*`, `lib/telemetryCopy.ts`, `telemetrySchema.ts`), UI or components, native bridges (`platform/*`, `test-native`), perf/CI scripts, or sync/plugin/import plumbing with no pure exported function under test.
- A smaller set (for example `state/omnibox/typedRedirects.ts` in 2abf33b37, d3afd5fad, b11efee9b; `state/tabs/closing` in efc0d711b; `state/pins/*` in 843df450a; `lib/url.ts` in f3919fc83; `state/sync/sessionMarks.ts` in ab4822916) touch existing logic modules. These are the real remaining candidates and are NOT yet decided.

Status: 3 rows decided in this batch (all skipped with diff evidence). The rest of the 323 are still undecided. The next batch should start with the omnibox/typed-redirect and pin/sync logic commits listed above.

## Batch 2: logic modules
| Commit | Area | Decision | Evidence |
|---|---|---|---|
| 2abf33b37 | typedRedirectsStore readTypedRedirects | COMMITTED be2d9cfa9 (test/property-tests) | Oversized document is now writable:false (length or UTF-8 bytes over MAX_REDIRECTS_DOCUMENT_BYTES). Test apps/browser/src/state/omnibox/typedRedirectsDocumentLimit.test.mjs. Parent 2abf33b37^ fails 2 of 3 (pinned ASCII over limit; seed 1 2-byte case). Head passes 3 of 3. Rest of 2abf33b37 (Back/Forward ends watch, dropTypedLoad, asciiHostOf) skipped: dropTypedLoad and asciiHostOf are new symbols in the same commit (asciiHostOf added to packages/core/src/omnibox.ts). |
| d3afd5fad | typedRedirects noteTypedLoad | skip | Changes the noteTypedLoad signature (now takes a TypedLoadStart) and adds typedLoadStart as a new export in the same commit. The parent can only be exercised through the old 2-argument form, which is a different invariant. Store tests also need the tab/navigation harness, blocked (see ac515045e class). |
| b11efee9b | typedRedirects settle on first page | skip | Adds showPageFavicon and changes noteTypedRedirectCommit/noteTypedRedirectFavicon signatures in the same commit; 503 insertions across 12 files. The new invariant names new symbols. |
| efc0d711b | tabs closing / Cmd+W loop | COMMITTED 8a1b9b6c6 (superseded the skip below) | Adds exported ignoredOnClose and a private emptiesWindow in newTabBarPolicy.ts; lastTabOfWindow and leavesEmptyWindow are rewired to them. The invariant depends on new exports. Also adds a Rust test (crates/ardia-state) outside apps/*. |
| 843df450a | pins Top Apps with sidebar groups | skip | Adds sidebarOrderEdits.ts and tileMirror.ts (new modules) and changes mirrorPins' signature, plus topApps.test.mjs as a new 262-line file. The invariant is carried by new symbols. |
| f3919fc83 | lib/url.ts sameAddress | skip | The url.ts change is an additive new export (sameAddress) in the same commit. The other changes in the commit are new UI modules (playerMotion.ts) and new tests. |
| ab4822916 | sync reset / session marks | skip | Moves checkpoint/journal read logic into a new file (state/sync/syncFileFormats.ts, new in this commit) and changes engine.ts and sessionMarks.ts together. The invariant depends on the new module's exports. |

Batch 2 status: 1 committed, 6 skipped with diff evidence. Not yet reached: the rest of the logic rows (the next candidates are topApps.ts in 843df450a's earlier history if re-split, typedRedirects in 2abf33b37's other half, and the sync/pins rows listed in results/apps_rows_two.md).

## efc0d711b store-harness probe
- Parent (efc0d711b^ = 843df450a): the real closing store test (apps/browser/src/state/tabs/closing.test.mjs) runs after an esbuild bundle with native stubs (@ardia/shell, @ardia/ardiacore, expo*, react-native*). The bundler discovers missing named exports and adds them to the stubs. 21 of 22 subtests pass, then the run exceeds 300 s. Bundled probe ran in p-apps_rows_two only.
- Head: closing.test.mjs was deleted by c28afdf1f (retire legacy desktop paths), so there is no head-side version of that harness.
- Decision: the efc0d711b invariant (Cmd+W on a pinned tab with the Top Apps kept does not loop, and an audible pinned tab unloads) is not provable with a small seeded property test here without the store graph. Skip efc0d711b. Reason: the only viable harness is a 5-minute bundled store run that does not finish on the parent, and the new export ignoredOnClose is not on the parent. Blocker recorded; not a fix to fake.
- The bundled-harness approach itself is reusable for other store-level rows, but the run time makes it unsuitable as a per-commit test.

## efc0d711b revised decision (committed)
- Parent-side invariant found: lastTabOfWindow is true for an unpinned tab exactly when every other tab in its window is asleep or a hidden empty card (commandBar on). Expected value uses parent exports only (hiddenEmptyCard, page kinds).
- Test: apps/browser/src/state/omnibox/lastTabOfWindow.test.mjs, run through scripts/test-bundled.mjs (esbuild bundle with native stubs; esbuild resolved from the workspace root, not a declared dependency of apps/browser).
- Parent 843df450a: pinned case and seeded loop fail; pinned-closing control passes. Head: all pass. Commit 8a1b9b6c6, pushed.
- The earlier 300 s closing-harness run is superseded; its log is in results/closing_parent_harness.log.

## Batch 3 (this turn)
- 00dfb4b20 build(browser): esbuild 0.28.2 declared as apps/browser devDependency. Lockfile diff limited to the esbuild importer entry. Pushed.
- b63e33370 test(browser): leavesTheSite treats a host and its punycode form as the same site (2abf33b37). Parent 2abf33b37^ fails 2 of 3 (pinned + seeded 200); control passes; head passes 3 of 3. Pushed.
- Closing harness (parent efc0d711b^, bundled, results/closing_parent_harness.log): INCOMPLETE. Three relaunches (nohup, nohup with exit marker, setsid nohup) each print 21 passing subtests of 33 top-level tests, then stop during the next test with no summary and no HARNESS_EXIT line. A foreground run earlier timed out (exit 124) at the same point. The hung test is not identified; the cause is unknown. Not recorded as pass or fail. It is not needed for the efc0d711b decision, which is covered by lastTabOfWindow.test.mjs (8a1b9b6c6).

## Batch 4 (this turn)
- c1cc8243b test(browser): a typed address under the search template never arms a typed redirect (d3afd5fad). Parent d3afd5fad^ (656b33e8f) fails the pinned case, control passes; head passes both. Store-level, via scripts/test-bundled.mjs. Pushed.
- Harness note: scripts/test-bundled.mjs now resolves @ardia/shell nativeModule through globalThis.acTestNativeModules (needed for store document reads).
- Closing harness: INCOMPLETE (see batch 3 note). Not re-run.
- Parent-mapping correction: each row's pre-fix worktree must be <commit>^ for that row, not a shared earlier parent.
- Still undecided: b11efee9b, 843df450a, f3919fc83, ab4822916, and the rest of the logic list.

## Batch 5 (this turn)
- dd3c3fdcb test(browser): a typed load with no landing saves no redirect (b11efee9b). Per-commit parent b11efee9b^ (5f5f8f15b): both tests fail, the parent saves the page shown before the typed load (targetUrl https://start.example/). Head passes both. Store-level via openFromBar + typedRedirectsOf, scripts/test-bundled.mjs. Pushed.
- Parent-mapping: each row uses its own <commit>^ (b11efee9b^ now, not reused).
- scripts/test-bundled.mjs: @ardia/shell stub now also exports discovered named exports (showMenu etc.).
- Closing harness: INCOMPLETE, unchanged.
- Still undecided: 843df450a, f3919fc83, ab4822916, and the rest of the logic list.

## Batch 6: 843df450a (per-commit parent 843df450a^ = b59b63c8e)
Source spec: 843df450a:apps/browser/src/state/pins/topApps.test.mjs (57 tests), run bundled on head and on the parent.
| Invariant | Decision | Evidence |
|---|---|---|
| pinned group edits keep shared Top Apps (missing 9/1/2 windows) | COMMITTED 57d9d4ff8 | head 3/3 pass, parent 0/3 (assertion) |
| one Sync commit edits different tiles in separate windows | COMMITTED af0c705fb | head pass, parent TypeError inside the store (reads customTitle of an undefined tab) |
| sidebar edit keeps combined order of three compatible tile copies | COMMITTED 7ea1985e9 | head pass, parent assertion |
| unrelated group / unrelated reorder across a stale row keeps its Top App | COMMITTED 1610d8a37 | head 2/2, parent 0/2 (assertion) |
| repairing one profile's replica does not restore a Sync-unpinned tile | SKIP (head fails) | fails on head too in the bundled harness (ReferenceError: syncRemoves is not defined inside the spec's path), so it cannot be a fail-on-parent/pass-on-head test |
- Commits 57d9d4ff8..1610d8a37 were pushed in one push, each a separate commit.
- Still open from 843df450a: the other spec cases (about 45 more), some of which head itself fails in this harness (9 of 57 head failures). Those need the harness investigated before use.
- Closing harness: INCOMPLETE (unchanged).

## Harness investigation: topApps.spec head failures (9 of 57)
Verdict: HARNESS, not a live bug. Head passes 57/57 after the harness fix.
- The 9 failures were all in the 0.2.44 fixture cases. The four fixture files (topapps-*-0244.json) were deleted with the legacy-build retirement (c28afdf1f), so readFileSync threw ENOENT. Restored them from 843df450a into apps/browser/src/state/pins/fixtures/ (test data).
- Then the fixtures loaded but loadSession returned null. Cause: test-bundled.mjs stubbed @ardia/shell and expo-modules-core with dummy proxies, so ArdiaDocuments never reached the test-native document store (readDocument gave unknown). Fixed: expo-modules-core and @ardia/shell now route through apps/browser/src/test-native/expo.ts (the real test native layer). Fixture copy is also done per entry.
- The syncRemoves ReferenceError was MY extraction: the replica test was copied without its syncRemoves helper (spec line 631). It is not a live bug in head. Helper now included via brace-matched extraction.
- Result after harness fix: head 57/57 on the spec. Replica-sync test passes on both head and parent (1/1 each), so it does NOT discriminate and is not committed.
- Live bugs found: none.

## Corrections
- The four committed tests (57d9d4ff8, af0c705fb, 7ea1985e9, 1610d8a37) were re-verified after the harness fix: head passes all, parent 843df450a^ (b59b63c8e) fails all.
- Parent worktree confirmed at 843df450a^ (b59b63c8e) during re-verification.

## Still open from 843df450a
- The remaining spec cases (about 43 more, all passing on head) are not yet turned into per-invariant tests. Many are fixture or relaunch cases; next batch should split them by invariant and check parent discrimination.
- Closing harness: INCOMPLETE (unchanged).

## Batch 7: 843df450a spec sweep (parent discrimination on all 57 cases)
Sweep: spec run on head (57/57 pass) and on 843df450a^ (48 pass, 9 fail).
| Case | Decision | Commit |
|---|---|---|
| pinned group edits, missing 9/1/2 windows | committed earlier | 57d9d4ff8 |
| one Sync commit edits tiles in separate windows | committed earlier | af0c705fb |
| sidebar edit, three compatible tile copies | committed earlier | 7ea1985e9 |
| unrelated group / reorder across a stale row | committed earlier | 1610d8a37 |
| repairing a stale title does not rewrite another profile's Top App | COMMITTED (row variant kept as control) | 473be24dc |
| repairing a stale row (control) | passes on both: control only, in 473be24dc | - |
| repairing one profile's replica does not restore a Sync-unpinned tile | NOT COMMITTED: fails on parent only in the full-spec run; isolated extract passes on both. Isolation-dependent; cross-test state, not decided. | - |
| remaining ~44 cases | pass on the parent too: they do not discriminate this commit's behaviour, so no fail-on-parent test exists for them. Recorded as not-fix-specific, not as skipped-for-harness. | - |
- Harness commit a015d2848 (bundled runner routes native modules through test-native/expo.ts) pushed before this batch.
- Live bugs: none found.
- Closing harness: INCOMPLETE (unchanged).

## Remaining logic list (not started this batch)
- f3919fc83 (lib/url.ts sameAddress and sidebar/pins changes), ab4822916 (sync checkpoint/journal formats), and the rest of the logic rows (see the 323-row list). Each needs its own diff read and per-commit parent. Not yet decided.
