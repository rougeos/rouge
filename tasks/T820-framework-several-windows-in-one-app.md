---
id: T820
title: Framework: several windows in one app
status: in-progress
owner: t258-painter, after T808
area: kit
created: 2026-12-23
updated: 2026-12-24T09:47Z
blocked: Waits on the coordinator's next tree (kit/t820-own) and on an image with the seventh tree for the reading on the test PC. No work of mine is under way. The two checks of a window's spelling and drag run on Linux only; the macOS check has no line for either yet.
---

## Goal

An app shows more than one window at once, from one process.

Today a second <Window> is not drawn; the app's log says so. Files needs it for New Window, and the apps' design round for windows and pop-outs stands on it.

The renderer can already open several windows on one app's state. What has one window today is ours: the React root, the protocol, the core's tree, the backend, and what addresses a window from outside (the checks, the inspect interface, the focused window's commands). The study is section 3 of kit/docs/proposals/app-lifetime.md.

It shares its ground with T808 (several desktop surfaces from one program): several roots in one tree, each with its own layout and frames. So T808's protocol is written to serve both, and this comes right after it.

## Done when

- [x] An app renders any number of <Window>, each with its key, title, size and close; closing one leaves the others, and the last one ends the app as today
- [x] Every event, overlay, focus, spell check and drag belongs to its own window; a change in one does not redraw another (measured)
- [x] A command acts on the focused window; a window of the same app can be asked for by its key instead of being opened twice
- [x] What moving a view into a window of its own keeps and loses is written for app authors, with an example whose state lives above both windows
- [x] The memory and the time of a second and a third window are measured on Linux
- [x] Green on arm64, x86_64 and macOS; the apps coordinator has the interface before the design round closes

## Log

- 2026-12-23T19:36Z started
- 2026-12-23T19:36Z The page first: how an app shows several windows, what it writes, and what each layer changes. Nothing is built. It stands on tree D, which has the surfaces of T808.
- 2026-12-23T19:40Z A trial runs on a hosted runner (gh-51421397866): the renderer's two ways to open further windows, against a process for each.
  - It reads the memory, the time to the first frame, and whether a change in one window draws the others again.
  - Read in the renderer already: windows that share the app's state are all drawn again at each change, so the way named in app-lifetime.md, section 3, does not fit this task. Windows with a state of their own over our one tree do, as the surfaces are built.
- 2026-12-23T20:11Z The trial's first figures (gh-51421397866, arm64, drawn by the processor; windows of 600 × 440, the renderer alone).
  - Each window after the first adds 9 to 12 MB and is on screen 21 ms after it is asked for.
  - Ten changes in one window ran another's view ten times where windows share the app's state, and not once where each has its own: the design takes the second.
  - Not read: the first window's own time, and the graphics card's path. A faulty counter of the trial waited 20 s for the first; it is repaired and runs again as gh-51427645867.
- 2026-12-23T20:43Z The page is written and pushed: kit/docs/proposals/several-windows.md, bd55fcd4f on kit/t820-windows. Six points in it wait for the coordinator's ruling; no code before that.
  - The repaired trial (gh-51427645867, arm64, drawn by the processor, the renderer alone, windows of 600 × 440): one window 78 MB, two 88, three 99, five 119; a window more is on the screen after 22 ms; ten changes in one draw nothing in the others, and ten times each where the windows share a state.
  - Not leaking: 89.5 MB after 20 windows had come and gone, 89.7 after 60.
  - Not read: the graphics card's path. The program ended without a word there, as the machine has no card; it is for the test PC after step 2.
- 2026-12-23T20:43Z The design page (bd55fcd4f on kit/t820-windows) is accepted by the coordinator, all six points, with two additions:
  - A window that a commit adds counts as open from that commit on, so an app does not end between its last window and the next.
  - A launch waits for the app's answer at most half a second; then the window used last comes forward.
  - Step 1 starts: an app's one window on the ground that several surfaces share, with nothing to see.
- 2026-12-23T20:44Z The page is accepted (#8115); the rulings are in it, on kit/t820-ground from the joint tree. Sections 1 to 3 are sent to the apps coordinator.
  - Asked of the kit coordinator for step 3: under today's rule a window that is open already, named after the 500 ms, stays behind and asks for attention, while a new one comes in front (activation.rs, read).
  - Step 1 starts: an app's one window becomes a root with a state of its own.
- 2026-12-23T20:46Z The apps coordinator read sections 1 to 3 (#8119): the ids, each window's own size and the handover in one commit fit Files. Three additions came of it, in the page and sent to the kit coordinator: the close of any window waits for the app while work is under way; the old window stays until the new one is drawn also when others are open; a launch is answered by what its handler returns.
  - For T949 (#8121), room to leave in step 2: a window's first frame, its focus and its input name their window; focus says whether a press on that window caused it; a key or a press carries the time it began.
- 2026-12-23T21:02Z Step 1 is written on kit/t820-ground (not compiled yet: a hosted job of this branch is still going, and nothing compiles on the Mac).
  - The app's own window is a root of the tree, drawn by root as shell surfaces are; `<Window>` is an element at the top and takes `id` and `title`. The React package's tests pass (151), and the types.
  - A change to the page's section 5, with its reasons to come with the trial's figures: the app's own window keeps the app's own state, and only further windows get a state of their own.
  - Ruled today and written into the page: a window that is not the last asks only when the work under way is its own (kit coordinator); a window replaced before its first frame keeps the old one on the screen, within the same 500 ms (asked by Files, T1035).
- 2026-12-23T21:06Z The start trial is read (gh-51434920010, arm64, software drawing, the renderer alone, 15 starts each): first frame 32.9 ms and 81.0 MB with the window in the app's own state, 32.6 ms and 80.5 MB with the app's state drawing nothing. The cost does not decide between them.
  - The page's section 5 now says that the app's own window keeps the app's own state, with the reasons; told to the kit coordinator, who had accepted the other.
  - Step 1 is merged with kit/joint-e0 and pushed (b05a3f6d5). It compiles for the first time in gh-51438146370, with the checks that touch windows and surfaces, and first frame and memory before against after on arm64. x86_64 is next.
- 2026-12-23T21:07Z Ruled by the kit coordinator: the app's own window keeps the app's own state, on one condition. That window may close first while others stay, so nothing of the app may lean on it: menus and commands, launches, a sign-out, unfinished work, the app's end, a new window, a screen reader. A check for each comes with step 2; they are in the page's section 7.
- 2026-12-23T21:13Z First compile of step 1 (gh-51438146370, arm64): the core and its 355 tests pass, and the interface's list has the window's `id` and `title` (an optional prop, so the number stays). The backend had one type error, in shell.rs; it is repaired and pushed, and the same job runs again as gh-51439464478.
- 2026-12-23T21:42Z Step 1 on arm64 is green (gh-51439464478, head bcd2cdc83): the crates' tests, and 37 parts of the behaviour checks with 786 passes and no failure. 20 are unjudged there: 15 need our compositor, which that job does not build, and 5 what the machine refuses or has not.
  - Before (2307dd7cf) against after, 14 starts each by turns, an app of 300 rows in a `<Window>`:
  - first frame 129.6 ms before, 128.5 after; without a `<Window>` 130.4 and 128.4
  - memory 200.0 MB before, 199.9 after; private 90.1 and 90.0; 21 threads both
  - a change of one text: 1.57 ms before, 1.59 after
  - x86_64 runs now (gh-51444873839).
- 2026-12-23T21:42Z Correction to the line before: of the 20 unjudged, 16 need our compositor and 4 are what the machine refuses (user namespaces).
- 2026-12-23T21:47Z Step 2 comes before anything else (the file dialogs wait for it) and is cut in four, each landing alone:
  - 2a: any number of windows, each with its own frame, sizes, title, focus, keys, popups and close; the app's own may go first
  - 2b: the three signals T949 waits for
  - 2c: one window handing over to another with others open; unfinished work that names its window
  - 2d: launches by the app's answer, `bringForward`, commands by window
- 2026-12-23T22:00Z Step 2a (a second window and any number, each with its own frame, sizes, focus, keys, popups and close) is being written on kit/t820-several: step 1's head with today's joint tree merged in.
- 2026-12-23T22:04Z Step 1 is measured on both architectures and ready for the joint tree: dd234fd99 on kit/t820-ground, 0 FAIL (arm64 786 PASS in 37 parts, gh-51439464478; x86_64 568 PASS in 16 parts, gh-51444873839).
  - Before against after, medians of 14 starts, an app with a window: first frame 129.6 to 128.5 ms on arm64 and 102.2 to 101.7 on x86_64; memory 200.0 to 199.9 MB and 174.1 to 173.9.
  - Not judged yet: the checks that need our compositor (16 on arm64), which the joint tree's full run holds. No graphics card was in it.
  - The merge with today's joint tree is 314d84f08 on kit/t820-several; its Rust is not compiled yet.
- 2026-12-23T22:11Z Step 1 accepted: 786 checks pass on arm64 and 568 on x86_64, and the first frame and the memory are as before. It lands alone after the fifth tree, once a full run on the merged head is read.
- 2026-12-23T22:13Z Step 1 accepted by its figures. Merged the joint tree kit/joint-e2 (d04917fda) into kit/t820-ground, no conflict: 08470b275, pushed.
  - A hosted arm64 job (gh-51450565186) compiles that head and runs the core's and the backend's tests; once it is green I start the one full run (ci all).
  - Step 2a goes on meanwhile: the table of windows and what draws a root are written, not compiled yet.
- 2026-12-23T22:20Z Step 1, 08470b275: compiles, the core's 369 and the backend's 47 tests pass, the interface list is unchanged (gh-51450565186, arm64, 316 s). The full run of that head is started, x86_64 and macOS included.
- 2026-12-23T22:31Z Step 1's full run (08470b275, arm64, macOS, then x86_64) is going, read when it ends. Step 2a: the backend's state is now per window throughout (first content, sizes, shape, material, controls, popups, frames), each further window has a state of its own, and requests, events and the inspect interface name their window. First compile started (f0ad37ae6). Next: the interface side (<Window> any number of times).
- 2026-12-23T22:47Z Step 2a compiles on arm64 (gh-51455069250): the interface list, the core's tests and the native module are good; of the backend's 53 tests one failed, by a mistake in the test itself, corrected since.
  - Written meanwhile: the behaviour check several-windows with its test app, the page for authors, the protocol's words. A first run of it with 37 window parts beside it is going (gh-51456709561).
- 2026-12-23T22:55Z Step 1's full run (51451932846, 08470b275) has ended: every job is green but behaviour-3, with one failure. Under our compositor 1150 checks pass and none fails.
  - The failure is Tasks' check of its window's report, which now holds the window's id and title. Both are meant; the check takes them since 8ef37f63e.
  - That part runs once more on the same module (gh-51458052105). x86_64 did not run after the failure.
- 2026-12-23T22:58Z Step 1: Tasks' checks pass with the correction (gh-51458052105, 118 pass, none fails), on the module of the full run. Step 1 is ready to land at 8ef37f63e.
  - Not run: x86_64 on the merged head.
- 2026-12-23T22:58Z Step 1 is on main at d326d0cae: one way for what a batch asks of a window, and a window says what it is called (`<Window title>`, `id`).
  - Its full run, 51451932846, was green on arm64 and macOS but for one line of the Tasks app's own check, which compared the window's report word for word. The line is corrected and that part ran again (118 pass).
  - x86_64 was not run on the merged head. The sixth tree's full run has it.
- 2026-12-23T23:13Z Step 2a's first run of its behaviour checks (gh-51456709561, arm64, no compositor of ours in it): 754 pass, and the parts for one window are all green.
  - Two failures, both in the new part, with one cause: sway opens the second window wholly over the first.
  - A window that is covered whole is given no frame. A batch that changed both waited for both, so the app's first frame was never told. It is told now as the first of its windows shows it.
  - The checks put each window in a place of its own.
  - Also in 2a now: each window's commands are kept by themselves (asked for by T741). The second run is going: gh-51461068081, with our compositor.
  - Written on top, not compiled yet: 2b (what a window tells of itself), 2c (one that makes way for another), 2d (which window a launch brings forward, and bringForward).
- 2026-12-23T23:16Z While step 2a's second hosted run goes: 2a's repairs are in the branches of 2b, 2c and 2d, and all four are pushed (kit/t820-signals, kit/t820-closing, kit/t820-launches).
  - The compositor's rule for 2d is written on kit/t820-forward, on top of T455 as the coordinator asked: an app that has the keyboard may bring another of its open windows forward.
  - Its checks: two windows both ways, a client without the keyboard, a menu, a held button, another app's dialog over the target, a dialog of another app's window, an app's opening, a prompt.
  - None of 2b, 2c, 2d or that rule is compiled yet. One hosted job for the top of the chain is ready and starts when 2a's run ends.
- 2026-12-23T23:19Z The macOS step is written on kit/t820-macos (1b8c93a07, on top of 2d), not compiled yet.
  - Each window's close and minimize buttons are now its own, not those of the first window that AppKit lists.
  - Its check, os.mac.several, is a new step of the workflow's macOS job: two windows, one with its close button off, which is in front, and the app's first closed before the other.
  - main (60e66636a) merges into 2a and into the top of the chain with no conflict, tried without writing it. 2a takes it once, before its last run.
  - Waiting on 2a's hosted run gh-51461068081, started about 23:13Z; the one before took 23 minutes.
- 2026-12-23T23:34Z 2a's second hosted run (gh-51461068081, arm64, with our compositor, at 0329b33e5): 544 checks pass, 6 fail; the backend's own tests 53 of 53.
  - Every second and further window opens, closes, and keeps its own size, title, keys, menus, frames and commands, on sway and under our compositor.
  - The six, each explained:
  - os.window.opens, .escape and .longer: 2a lost the overlay trace of a window with no popup host, which these time by. Only the trace; menus opened. Repaired in the code.
  - several.sway.own-first.reader: the check had not said that a reader is there before the app started.
  - several.ours.field: the windows lay one over the other, and the click for the one behind went to the one in front.
  - several.ours.resized: the drag was one request, press to release, so the app never heard that its edge was held. Now in steps.
  - The repairs are pushed on kit/t820-several and not run yet.
  - A further window has its first frame in 25 ms and takes 1 to 11 MB, by the kind of app (kit/docs/ci.md).
  - Now going: gh-51464015636, the first compile of 2b, 2c, 2d and the compositor's rule, on kit/t820-macos at 1b8c93a07.
- 2026-12-23T23:36Z The first compile of 2b, 2c and 2d (gh-51464015636) stopped on 12 type errors with three causes, all in 2c. Repaired and carried up; not compiled again yet.
  - 2a has main now (5b0a95ede; merge 683adecbc). Against main it changes the same 71 files as before, and the local checks pass (165 and 41 tests, types, the interface's list).
  - Going: gh-51464962198, 2a at that head: the backend's tests, and the parts several-windows, overlay-surfaces, shell-menus, launches and closing, with our compositor. When it is green, 2a is ready for the coordinator's full run.
- 2026-12-23T23:41Z 2a's run gh-51464962198 did not compile: one line of my repair of the overlay trace. Fixed (kit/t820-several, pushed); the same parts go again in gh-51465698745.
- 2026-12-23T23:53Z 2a is green on arm64 with our compositor, on main 5b0a95ede: gh-51465698745, kit/t820-several at 53ffd6b78.
  - The backend's tests 53 of 53; 354 checks pass, none fails, 4 of launches are unjudged on that runner (it allows no namespace or chroot). 53 of the checks are the new part's, on sway and under our compositor; it takes 21 s.
  - Given to the coordinator for the full run, which it has not had: x86_64, macOS and debug-check are open. The agents of T1070 and T741 have the head to merge.
  - Going: gh-51467639013, 2b, 2c, 2d and the compositor's rule (kit/t820-macos at 1d96b06b8).
- 2026-12-23T23:53Z checked: What moving a view into a window of its own keeps and loses is written for app authors, with an example whose state lives above both windows
- 2026-12-23T23:53Z checked: The memory and the time of a second and a third window are measured on Linux
- 2026-12-24T00:15Z 2b to 2d on arm64 under both compositors: 512 checks pass, 3 fail, 4 the runner cannot judge; the crate's tests 57 of 57.
  - The handover between windows and the work that names its window pass on both sides.
  - The three were faults of the checks, repaired: a parameter's name, and two apps on one inspect socket, so 2d's launch checks have not run yet.
  - The compositor's rule for an app's own windows: five of its eight checks pass and are seen to fail without it, two had a wrong set-up (repaired), and one failure was T455's, which its newer commits (now taken in) are about. A second run is started.
- 2026-12-24T00:40Z 2b, 2c and 2d pass on arm64 but for one check's own set-up (gh-51471194954): 533 checks pass, 1 fails, 4 the runner cannot judge; the crate's tests 57 of 57.
  - A launch goes to the window the app names, also one that opens later; with no answer in time the window used last comes after 507 ms. An app brings one of its own forward while it has the keyboard, and only then.
  - The compositor's rule for that: 320 checks pass, 0 fail; each of its ten lines was seen to fail with one part of the rule taken out.
  - The one failure: a press meant for the first window landed in the second, which stood over it. Repaired.
  - All of it is taken onto the tree with T1070 (kit/t820-later), with two things found there: a launch passes over a dialog of another app's window in all three places, and such a dialog closes at once.
  - Found by reading: two windows that show the same screen have elements of the same id, and four places looked such an id up in the whole app (a menu of the system on macOS, where the focus is, a dialog's field, a password field's name). Each looks in its own window now. The run on that tree is going.
- 2026-12-24T01:10Z Steps 2b, 2c, 2d and macOS on the tree that has T1070 (kit/t820-later, arm64, hosted job gh-51475100241): it compiles; 569 checks pass, 2 fail, 4 are not judged (the runner's kernel).
  - The backend's tests 57 of 57. The compositor's rule 321 of 321, and each of its lines seen to fail in one of four broken builds.
  - The three failures were the checks' own: a press on a window that another covered, a test app that declared no folder, and a unit test of the core that expected a closed window to be gone at once.
  - All three are repaired, the seventh tree (kit/joint-g0) is merged in, and a run of that head is going (gh-51479907442).
- 2026-12-24T01:11Z The run of the merged head was ended: the seventh tree did not compile at that commit. Its repair (2b8fae0a8) is merged in, and a new run is going on f603429fc (gh-51480080273).
- 2026-12-24T01:34Z Steps 2b, 2c, 2d on the seventh tree (gh-51480080273, arm64, f603429fc): 601 checks pass, none fails, 4 are not judged (the runner's kernel). The compositor's rule passes 321 of 321.
  - Not green yet as a whole: the backend's own tests did not compile there (a test of the tree's, repaired on it since), and one test of the core still expected a removed window to be gone at once. Both are taken in or repaired on ce6900ee6.
  - A short run of the tests, the parts with several windows, and a first reading of the new bench is going (gh-51483608352). The macOS run follows it.
- 2026-12-24T01:51Z Steps 2b, 2c, 2d on the seventh tree are green on arm64: ce6900ee6.
  - The parts: 601 checks pass and none fails (gh-51480080273), and 123 of 123 again on this head with the backend's tests, 61 of 61, the core's, and the compositor's rule, 321 of 321 (gh-51483608352).
  - The first reading of the bench, on a machine without a graphics card: a second and a third window take nothing from the first one's frames, 62 a second with 16.2 ms at worst.
  - The macOS run is started.
- 2026-12-24T02:08Z The first macOS run (51486110958, ce6900ee6): the macOS code compiles, and its new checks find one fault of the framework's and one of the check's own.
  - The framework's: on a display that gives no times of its frames, as the runner's, a window at rest drew a frame every second or two, because step 2b asked for its first frame again and again. Found by os.mac.present.shipped.still. Repaired on kit/t820-after, not run on a Mac yet.
  - The check's: it started its app with a size on the command line, which goes over the size the app gives its first window. Repaired there too. The checks of a press on the close button were not judged because of it.
  - What windows leave behind was measured as well (gh-51487179841): 300 windows that came and went leave 1 kB each in the allocator, no thread and no open file. It is no leak.
  - The bench, on a machine without a graphics card: the first window keeps 62 frames a second with a second and a third one moving beside it, 16.1 ms at worst; the program's processor use goes from 5 to 10 and 15 percent.
- 2026-12-24T02:31Z The second macOS run (51489070698, 0f7928d33): a window at rest stays at rest, and os.mac.several.open, .buttons, .front and .own-first pass. os.mac.several.again fails, and .last is not judged because of it.
  - The cause: in an app that ends with its last window, a Mac keeps the app's own closed window hidden and shows the same one when the app opens a window again. It has the default smallest size, 420x400, in place of its first size, and is not held for its content. Linux destroys the window, so it does not happen there.
  - The repair is one line, committed and not compiled yet: such an app lets go of that window as it closes.
  - The bench again, started as an installed app is, with two memory pools (gh-51489597998, no graphics card): the first window keeps 62 frames a second, 16.3 ms at worst; memory 116 MB with one window, 121 with a second at rest, 127 with a third.
  - What windows leave behind is settled: 1 kB each, no leak.
- 2026-12-24T02:55Z The third macOS run (51493123670, 11418348d): it compiles, 129 PASS, 1 FAIL, 2 UNJUDGED (display-scale, as the runner's display has one scale).
  - Both repairs hold: a window at rest draws no frame, and the app's own window opened again has its own size.
  - The FAIL is the check's own: os.mac.several.last wanted onClose for the last window, and app-structure.md and protocol.md say that only onClosing comes. The app did as they say. Corrected in c933e5e13; that version has not run yet.
  - The first run (51486110958, ce6900ee6): all arm64 suites are green; of x86_64 conformance, behaviour-1 and behaviour-4 are, and the rest is still going.
- 2026-12-24T03:14Z The first run (51486110958, ce6900ee6) has ended: every arm64 and x86_64 suite is green, several-windows with 114 PASS and no FAIL on each. Its two macOS jobs are red, for faults repaired since.
  - The third run (51493123670, 11418348d) has a FAIL on arm64: several.sway.come-and-go, rewritten on this branch and run there for the first time, reads 84 kB left by each window, and its limit is 25.
  - So 'no leak' is open again. The 1 kB logged before was read after a forced collection of JavaScript's garbage, and the check forces none. Whether that is the whole difference is being measured.
  - On macOS 27 the check of several windows ended with an exception: the app's answer waits for the display to confirm a frame, and this runner's may never do that (T843; fits, not proven). The check now looks at the window's text and frames, not run yet.
- 2026-12-24T03:31Z Settled: windows that come and go leave about 1 kB each, and it is no leak.
  - The FAIL of several.sway.come-and-go (84 to 118 kB a window) came from the check's first reading, at window 10. Some 3 to 5 MB fill once, nearly all between window 10 and 50, and that was counted as what windows leave.
  - The check now reads at window 70 and 190, with a limit of 10 kB in place of 25 (3ff37e0bc). On x86_64 (gh-51499891744) twelve runs read 1.0 to 1.3 kB. With an app that keeps 16 kB of each window on purpose, four runs read 16.2 to 16.5 kB and fail.
  - A first form, windows 70 to 110, was too tight: it failed once in six runs with nothing wrong (gh-51498891324).
  - What fills is not known. It is not JavaScript's garbage, as was guessed here before: collected at each reading, it fills just the same.
- 2026-12-24T03:36Z checked: An app renders any number of <Window>, each with its key, title, size and close; closing one leaves the others, and the last one ends the app as today
- 2026-12-24T03:36Z checked: A command acts on the focused window; a window of the same app can be asked for by its key instead of being opened twice
- 2026-12-24T03:36Z The macOS check's new helpers were tried on Linux with the same app (gh-51501162713, 3a7e0b203): a window opened without waiting for the display's word, and a change of text that is drawn, are seen; with nothing asked it says so. The check itself has not run on a Mac in this form: the joint tree's run does that.
  - Done when, as it stands:
  - 1 and 3 are ticked: checked on sway and on our compositor, green on arm64 and x86_64 (run 51486110958).
  - 2 stays open. Events, menus, focus and frames of each window are checked. That spell check and a drag inside an app stay with their own window has no check with two windows yet.
  - 6 stays open: macOS has had no green run yet.
  - Still to come besides: the reading on the test PC.
- 2026-12-24T03:42Z The check of what windows leave behind was tried on arm64 too (gh-51501876462): twelve runs of the app as it is read -6.0 to 3.0 kB a window, and four with 16 kB of each window kept on purpose read 15.5 to 20.2. The limit of 10 kB stays, on both architectures.
  - It does not see a leak of less than about 10 kB a window.
  - That a window leaves 1 kB is shown on x86_64 only; on arm64 one reading is not that exact.
  - Next: a check with two windows that spell check and a drag inside an app stay with their own window, which 'Done when' 2 asks for. Agreed with the coordinator.
  - The test PC is read once the seventh tree is in an image.
- 2026-12-24T03:57Z Two checks with two windows are written, on kit/t820-own (ce4261f2d), and run for the first time now.
  - Spelling: a word is marked, and one is corrected, in the window it was typed in, and the other draws nothing for it; both go on when one window closes.
  - A drag: it moves the knob of its own window and tells that one alone; it goes on when the other window closes; when its own goes in the middle of it, the other's knob is dragged as before.
  - Each is tried with a fault of its kind as well.
  - Found on the way, in the inspect interface only: asked how a dragged element stands, it looked by the element's name in all windows, and could answer for the wrong one. Repaired on the same branch.
- 2026-12-24T04:06Z A window that belongs to another (`<Window parent>`) is no longer what a launch is answered with when the handler names none (kit/t820-own).
  - The handler's own windows are looked through without those; one named by its `id` still comes forward.
  - A plain test holds it, seen to fail before the repair; the package's 171 tests pass.
- 2026-12-24T04:15Z The first run of the two new checks, spelling and a drag that stay with their own window (gh-51504861601, arm64): it compiles, and all but one line pass.
  - On our compositor the first slip is not corrected, in every run. I take it for the check typing eight letters before the lists of corrections are loaded, which the framework says it leaves alone; not proven yet, so the next run measures the loading.
  - Of the three faults put in, two are seen. The third showed that a window closed by the person kept a few bytes for each text field; repaired (59b505fa9), and the next run puts the fault in again.
- 2026-12-24T04:32Z The two new checks pass on arm64 (gh-51507521081): each of their lines seven or eight times under sway and seven or eight times under our compositor.
  - The slip that was not corrected was the check's doing. The lists load within 30 ms of the first click; typed at once after that, it is corrected in every run. The check now types as a person does.
  - Every one of the seven lines has failed with a fault put in. The one that was not seen before is seen now that a closed window forgets its text fields.
  - The backend crate's 61 tests pass. The same two checks run on x86_64 next.
- 2026-12-24T04:43Z The two new checks pass on x86_64 too (gh-51509884044): each line seven times under sway and seven times under our compositor, and the whole part several-windows is green there.
  - With that, every event, menu, focus, marked word, correction and drag is seen to stay with its own window on Linux. macOS is left to the joint tree's run.
- 2026-12-24T04:43Z checked: Every event, overlay, focus, spell check and drag belongs to its own window; a change in one does not redraw another (measured)
- 2026-12-24T04:43Z The last own checks (spelling and a drag stay with their own window, on both processors), the repair of what a closed window left, and a launch never answered unasked with a window that belongs to another: read by the coordinator and in the next tree. Left: that tree's macOS run and the test PC's reading.
- 2026-12-24T05:05Z checked: Green on arm64, x86_64 and macOS; the apps coordinator has the interface before the design round closes
- 2026-12-24T05:05Z On main in 2c4119415, b17703059, 2608f5a04 and db58d87fb; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS). Left: the two checks of a window's own parts, on macOS as well, come with the next tree; the bench on the test PC.
- 2026-12-24T06:45Z blocked: Waits on the coordinator's next tree (kit/t820-own) and on an image with the seventh tree for the reading on the test PC. No work of mine is under way. The two checks of a window's spelling and drag run on Linux only; the macOS check has no line for either yet.
- 2026-12-24T07:44Z The checks of a window's own parts are on main in d2b499819; kit run 51534947132 and desktop run 51534951840, read job by job. Left: the bench on the test PC.
- 2026-12-24T09:47Z The bench of a second and a third window is packed for the test PC, at the commit of the image that is on it (3687a4105, the seventh tree); the base system's coordinator runs it.
  - It reads the first window's frames beside a second and a third, the time to a window's first frame, and the memory of the program and of the card. Three runs, under two minutes.
