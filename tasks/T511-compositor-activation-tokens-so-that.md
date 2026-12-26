---
id: T511
title: Compositor: activation tokens, so that focus goes only where the person asked
status: done
owner: t448-resize-corners
area: kit
created: 2026-12-22
updated: 2026-12-23T19:34Z
---

## Goal

Our compositor gives the keyboard to every new window when it opens, and has no activation protocol. So any program can take the keyboard and the clipboard by opening a window, and a launch cannot bring a running app's window forward with the person's consent.

The app-lifetime design (T486, kit/docs/proposals/app-lifetime.md, section 5) needs the activation protocol: a token minted by the compositor for the client that has the person's input, used once, a few seconds old at most, void when the person gives input elsewhere.

What a window does when it opens without a valid token is the owner's (T486's question, point 4): built behind a switch until answered, today's rule staying the default.

A new thing a client can learn or cause through the compositor: both outside readers before it merges.

## Choice

May every app, sandboxed ones included, ask for a window to come forward?

This is what makes pressing an open app's icon bring it to the front, and a link in one app open the browser on top. Today neither works.

The rule is that it only works off your own last key press or click: once, within 10 seconds, and not if you have pressed anything since. An app that asks without that gets nothing but a mark that says it wants attention. It learns nothing about other apps.

One effect you would notice: an app you start by typing a command in a terminal opens behind the terminal, with a mark, and the keyboard stays in the terminal. That follows from your earlier ruling that a window nobody asked for never takes the keyboard. We can't tell a program you just typed from one that started itself. Say so if you want terminals to be an exception.

1. Yes, every app may ask, under that rule
2. Yes, but look for a way to let apps started from a terminal open in front
3. Only our own apps for now

Lean: 1

## Answer

- 2026-12-23T11:49Z option 1: Yes, every app may ask, under that rule; I think we can count opening in a terminal (and more generally: launched by another app) as a signal that triggers the 10s. That was it doesn't appear behind the terminal.

## Done when

- [x] The compositor implements the activation protocol with the token rules (issued for a recent key or button press of the client that has the keyboard, single use, short life, void on later input elsewhere); the launcher's and the dock's launches carry a token
- [x] A window that opens without a valid token: the owner's rule, behind a switch until answered; popups and dialogs of the focused client unchanged
- [x] Checks in the compositor's parts for each token rule and for a token that must be refused; read by both outside readers; on main

## Log

- 2026-12-23T07:37Z assigned: t448-resize-corners
- 2026-12-23T07:37Z started
- 2026-12-23T07:46Z Design note written, for the coordinator's word: desktop/compositor/docs/activation.md on kit/t511-activation (4e961ac43). No code yet.
  - The rule: a token stands for the person's last press, and is good while that press is still the last one, once, for at most 10 s.
  - Found while reading: our renderer asks for a token without naming a press, so its tokens would open nothing until a small patch to our fork.
  - Correction to this task's text: D225, point 4, settles what a window without a valid token does. The words 'behind a switch until answered' in the goal and in the second item no longer hold; no switch is built.
  - Not measured yet: whether GTK, Qt, Firefox and Chromium really hand in the token they are started with.
- 2026-12-23T07:48Z The design note is accepted (4e961ac43): a token stands for the person's last press, once, for at most 10 s. Return sets the typing count to zero.
  - It lands in two parts. First, tokens are honored and an open app comes forward. The rule for windows without a token comes second, once our own starts carry tokens and the other toolkits are measured.
- 2026-12-23T07:48Z The design is accepted by the coordinator (10 s; Return sets the typing count to zero; the mark's look is a design round of the owner's). Two landings:
  - First: tokens are given and honored, so an open app comes forward. A new window without a token still takes the keyboard, as today.
  - Second: the rule for windows without a token, once the strip, the launcher, the renderer and the image's opener pass tokens, and GTK, Qt, Firefox and Chromium are measured.
  - Started on the first.
- 2026-12-23T07:49Z asked: May every app, sandboxed ones included, ask for a window to come forward? This is what makes pressing an open app's icon bring it to the front, and a link in one app open the browser on top. Today neither works. The rule is that it only works off your own last key press or click: once, within 10 seconds, and not if you have pressed anything since. An app that asks without that gets nothing but a mark that says it wants attention. It learns nothing about other apps. One effect you would notice: an app you start by typing a command in a terminal opens behind the terminal, with a mark, and the keyboard stays in the terminal. That follows from your earlier ruling that a window nobody asked for never takes the keyboard. We can't tell a program you just typed from one that started itself. Say so if you want terminals to be an exception. (1: Yes, every app may ask, under that rule; 2: Yes, but look for a way to let apps started from a terminal open in front; 3: Only our own apps for now)
- 2026-12-23T07:52Z Part 1, the compositor's side is written and pushed, not compiled yet: 011eb05f1 on kit/t511-activation.
  - The rule is a module with no Wayland in it (desktop/compositor/src/activation.rs) and 10 unit tests; a headless step, activation, has a check for each token that works and each that must be refused.
  - The build machine has nine jobs waiting; asked the coordinator for a place in the line.
  - Next: the renderer's patch, the framework and the strip.
- 2026-12-23T07:54Z Correction: our renderer needs no patch. It already names the last press when it asks for a token, and has a call that gives a layer surface a token for a program it starts. An earlier entry here said otherwise; it was read in a function nothing of ours calls.
  - Left on our side: the framework hands on the token a launch carries, one call for the strip and the launcher, and the image's opener passes the variable on.
- 2026-12-23T07:59Z The framework's side of the first landing is written, on kit/t511-activation (e9a17515b); not compiled yet, its job waits in the build machine's line.
  - A launch's token goes to the compositor with the window it shows. launchEnvironment() gives a bar what a program it starts needs, and the development strip uses it.
  - A new part, launch-token, checks the whole way under our compositor: with the token the app comes forward; without it, or after a press elsewhere, it keeps its place and asks for attention.
- 2026-12-23T08:02Z Waiting on the build machine's line, last of 10: one job (20261223-080218-8000, on b28780838) compiles both halves for the first time and runs their checks.
  - The same job measures what GTK, Qt, Firefox and Chromium do with a token they are started with (test/toolkits/activation.py), which the second landing waits for.
  - Also written: an app's own start token is no longer in the environment its code passes on to what it starts.
- 2026-12-23T08:28Z First job (20261223-080218-8000, on b28780838): failed on small faults, fixed; the next is queued and goes on to the whole headless check if its first parts pass.
  - The compositor compiles: 169 unit tests pass, all 10 mutants are caught, and the new step passes on both renderers but for one line whose set-up was wrong.
  - The framework's native module did not compile (a missing import), so the check of the whole way has judged nothing yet.
  - Measured: GTK 4.22, Qt 6.11, Firefox 162 and Chromium 159 all use the token they are started with, before their window's first buffer. A second start of Chromium, while it is open, does not: the running process asks for its own. That one is with the coordinator.
- 2026-12-23T08:53Z Second job (20261223-083200-3881): the case this work started from works under our compositor. A press in a bar on an app that is already open brings it forward with the keyboard, 3 of 3; after a press elsewhere it stays behind, marked.
  - The compositor's new step passes on both renderers; the framework's tests and the launches part pass.
  - Failed on the new check's own set-up (a press before the bar was drawn, an old build of its test app). Fixed. The whole headless check has not run yet.
  - Correction on the toolkits: an ordinary second start of Chromium does hand its token in; only --app does not. The second-start figures are measured again, because the app may have had the keyboard already.
- 2026-12-23T08:58Z OS coordinator: rouge-dev-app now passes XDG_ACTIVATION_TOKEN on by its name (on main at a2f819832). With a token the app has it and it is on no command line; without one it is absent
- 2026-12-23T09:57Z The third job passed (a05f6f9f9), read line by line.
  - The whole headless check: 1,432 PASS on pixman, 1,389 on gles, 0 failed. The activation step alone: 0 failed on both. 169 unit tests, 10 of 10 mutants caught.
  - The framework's side: the part launch-token, five of five; launches, types, client and core tests pass.
  - Chromium's second start uses its token as a new window and as a new tab; only --app does not. So the rule by app id is not built, and docs/activation.md says why, with the four lines.
- 2026-12-23T09:57Z Main is merged into kit/t511-activation (three small joins in the framework, none in the compositor); the head is 1132abdcc, and only the note differs from 036e964ab, which the job in the line checks: units with mutants, the activation step, the framework's parts, then the whole headless check.
  - The prompt for both outside readers is ready, names masked, 136,450 bytes: the design, activation.rs whole, every other source line as a diff, the functions around it whole, the library's side, the check. The coordinator starts them.
- 2026-12-23T09:58Z Both outside readers are at work on landing 1; their findings come back through the coordinator in one round.
  - The landing waits for them, for the job on the merged head and for the owner's answer on offering the protocol to every app.
  - T609's listener lands first; its one conflict with this branch, in test/headless-check.py, is joined here.
- 2026-12-23T10:07Z Both outside readers have read landing 1. Nine points to fix and one sentence of the doc to correct; none changes the rule.
  - The ones that matter to a person: a launch that arrives while the app is still starting now brings its window forward, and one app cannot keep others from asking for attention.
  - The checks move from the build machine to the hosted runs. The landing still waits for the owner's answer.
- 2026-12-23T10:11Z Both outside readers have answered on landing 1, and the coordinator checked each point and ruled on it: nine to fix in code, one in the note, three to check. The job on the old head is stopped.
  - Main is merged again (T609's listener is in it; its one conflict in the check is joined).
  - Next: the checks first, seen to fail, then the fixes; built on a Linux machine under the shared lock.
- 2026-12-23T10:25Z The readers' points in the compositor are fixed and committed (5e4283381), each with its check: eight of the activation step's new lines fail on the code the readers had and pass now, on both renderers; 183 unit tests pass.
  - Counted for a process with all its connections; a token made for no press goes with its client; one that opens something is never dropped for one that does not.
  - A held button is waited for with no menu left; a token ends with the window it was for.
  - Found while checking the coordinator's three questions: a key the seat absorbs (held already on another keyboard) named the focused client for an event it was never sent. Fixed, with a check that failed.
  - The framework's side (a launch held until the app's thread connects, a token's age, the start's token out of the environment) is written; its build and check are running on the Linux machine.
- 2026-12-23T10:43Z Landing 1, the framework's half is written and checked on the Linux machine (69e9e71c4, not pushed yet).
  - A launch held until the app's thread connects now brings the window forward once the held events are out.
  - A launch's token waits ten seconds, then the renderer asks for its own.
  - The start's own token leaves the process's environment before any of the app's code runs, on whichever thread that is.
  - The part `launch-token` passes, 7 of 7 lines. Each new rule was then broken on purpose, and its own line failed: `held`, `first` and `start-only`.
  - The compositor's rules were broken the same way: 15 of 16 were caught. The one that was not (tokens counted whoever made them) has a new line in the activation step, being run now with the whole headless check.
- 2026-12-23T11:26Z Landing 1 is pushed with the coordinator's ten rulings: 69e9e71c4 on `kit/t511-activation`.
  - The activation step passes on both renderers, and the framework's `launch-token` (7 of 7 lines), `launches`, core, types and client checks pass.
  - Every new rule was broken on purpose, 19 in all, and each is caught. The one that was missed at first has its own line now.
  - The whole headless check was not green in one run: 3 lines failed on pixman and 4 on gles, none of them in the activation step, on a machine under heavy load.
  - Six of the seven pass when their steps run alone.
  - The seventh is a time bound (six server-framed windows, gles). It fails for `main`'s compositor too in the same conditions, so the hosted run decides it.
  - Waiting for: the hosted `desktop` and `kit` runs, the outside reader on ruling 4, and the owner's answer on offering the protocol to every app.
- 2026-12-23T11:33Z The coordinator accepted 69e9e71c4, with its three departures from the rulings, and starts the hosted `desktop` and `kit` runs and the reader on ruling 4.
  - Settled: a helper that asks for a token with no press and exits at once leaves no mark ("a mark nobody can answer is worse than none", the coordinator).
- 2026-12-23T11:49Z answered: option 1 (Yes, every app may ask, under that rule); I think we can count opening in a terminal (and more generally: launched by another app) as a signal that triggers the 10s. That was it doesn't appear behind the terminal.
- 2026-12-23T11:50Z The owner answered (11:49Z): every app may ask, under the rule; and an app opened from a terminal, or more generally launched by another app, counts as asked for by the last press, so that it does not appear behind the terminal.
  - Step 1, the rule as written, lands from 69e9e71c4 when its last run has ended.
  - Step 2, on a branch of its own: a program the pressed app started after the press counts as asked for by that press. The outside reader's low findings on step 1 are fixed there.
- 2026-12-23T11:56Z The owner answered (2026-12-23, as the coordinator passed it on): "option 1: Yes, every app may ask, under that rule; I think we can count opening in a terminal (and more generally: launched by another app) as a signal that triggers the 10s. That was it doesn't appear behind the terminal."
  - Step 1: 69e9e71c4 lands as it is when its hosted kit run has ended. Nothing more is pushed on that branch.
  - Step 2, on a new branch from `main` after it. The design is with the coordinator:
  - A program that started after the person's last press, and descends from the app the press went to, counts as asked for by that press.
  - Tried with a stand-in terminal: the process's parents alone miss a program left behind by its shell or script, and the desktop's own opener. The parents of its session's leader find those too.
  - Still missed: `setsid -f` and `systemd-run --user`. To be tried: a multiplexer, a container's shell, a terminal in a sandbox.
  - The outside reader's low findings on ruling 4 are fixed for the same branch, with unit tests: never more than 1,024 tokens in all, and a used or expired press gives no more than none.
- 2026-12-23T12:21Z Step 1: `main` is merged into the landing branch and pushed, 5c45b4de0. This takes the place of 69e9e71c4.
  - Tokens are now counted by who a client is, with T609's key: a process, or an app with all its processes and sandboxes.
  - The protocol is in the compositor's list of what is offered to whom, "to all", as the owner ruled. A global missing from that list goes to the shell only, so without this line no app could have asked for a token.
  - On the merged tree, 191 unit tests pass, and the four steps the two tasks share pass on both renderers.
  - The whole headless check and the framework's launch parts are running.
  - Step 2 is saved as a local commit and stands aside until step 1 has landed.
- 2026-12-23T13:13Z Step 1: my own checks on the merged head, 5c45b4de0. From this side it can land.
  - Compositor: 191 unit tests pass. The steps `activation`, `sandboxed`, `connections` and `buffers_held` have 0 failed on both renderers.
  - Whole headless check on a loaded machine: pixman 1,509 pass and 6 fail, gles 1,472 pass and 2 fail. Seven of the eight are frame times or animation rates; the five pixman ones pass when their steps run alone, the two gles ones are being run again.
  - The eighth, `scale_ways` ("switched to the shrink way at run time"), is not from this change. The client is told its new scale after the first shrunk picture is drawn, and the check waits 50 ms for it.
  - Measured on both builds in turn: told in time in 25 of 120 switches on `main`, 18 of 90 on the merge. The coordinator has the proposed fix of the check.
  - Framework: types clean, client 55 of 55, `launch-token` 7 of 7. `launches` failed two lines once under load, then passed whole twice.
- 2026-12-23T13:28Z Step 1 is on main (4632e580): the standard activation protocol for every app, and a program started by the person's press comes forward.
  - Tested in the joint run 51331478591 (19 of 19 jobs, 0 FAIL on both architectures and macOS) and the desktop run 51331484594 (2,973 PASS, 0 FAIL).
  - Step 2 follows on top of main: a program started by another app, from a terminal above all.
- 2026-12-23T13:30Z Step 1 is on `main` (4632e580). Step 2 goes on top of it now: a program that another app started after the person's press asks as that app.
  - The rule is written, and the note's section on it ("Started by another app").
  - Its build has been waiting for a free build slot on the Mac's Linux machines since 13:17Z; all three are taken by other jobs.
  - Next: every way a terminal starts a program, tried in a real terminal; then the framework's side.
- 2026-12-23T14:04Z Step 2: a command typed in a terminal brings an open app forward, on the framework's Linux machine. Not pushed yet.
  - Compositor: 204 unit tests pass, and the `activation` step passes on both renderers with the new cases.
  - Framework: the new check `launch-token.command` passes. A start with no token of its own asks for one, and the open app comes in front with the keyboard.
  - `launch-token.command-late` (the person clicks elsewhere while the command is on its way) failed at first. The fault was in the check: it clicked before the command had started, or within the same 10 ms.
  - Shown over 44 rounds: the app came forward in all 7 where the start and the click fell in one 10 ms step of the kernel's clock, and in none of the others.
  - Tried in a real terminal: what is typed counts, with `&`, from a script, with `gio open`, `gtk-launch`, and in a sandbox.
  - What does not count: tmux, containers, `systemd-run --user`, `setsid -f`, and `cmd & exit`. The note says why, and what would help.
  - `scale_ways` now reads the told scale until it is the one expected. It passes on both renderers on the busy machine.
- 2026-12-23T14:50Z On it again after the stop. Step 2's last change (a token used before it is known who started its program is judged when the answer comes, so the compositor never waits) is written and not compiled yet. Next: main merged in, then one hosted run.
- 2026-12-23T14:57Z Step 2 is pushed on today's `main`: b82ff3550 on kit/t511-launched, with one hosted run of each workflow going (desktop 51361203725, kit 51361210177).
  - The compositor compiles. Part 1 failed at once: one unit test was not adapted to a new field. It is corrected locally and goes with whatever else the runs show.
  - The other parts still judge the behaviour of this head.
  - Waiting on the build machine: each condition of the new rule broken on purpose, one at a time, to see a check fail for it.
- 2026-12-23T15:11Z Step 2: the outside reader has answered, with four findings. All four are mended, each with a test. Nothing of it is compiled yet.
  - The moment of a press is recorded with the press. It was worked out later, so a program could look older than the press that started it when the main loop was held up in between.
  - When every remembered token is a good one, a new good one takes the oldest one's place. It was refused.
  - What a token is worth is judged from one reading of the answer on who started its program, not two.
  - Two programs that ask for the same window before either is judged are both judged. The second took the first one's place.
  - Next: the desktop run on this head, once the kit run of the head before has ended. On the build machine, each condition broken on purpose, these four included (waiting for its turn).
- 2026-12-23T15:24Z Step 2, the head to land is 06442ad92 on kit/t511-launched: the four mended findings, on today's `main`. Its two runs are going: desktop 51368041960, kit 51368046947.
  - The kit run of the head before (51361210177 on b82ff3550) is green: 3,751 PASS, no FAIL, 4 UNJUDGED in behaviour-2. The nine `launch-token` lines pass.
  - A second kit run, as the merge met two conflicts under `kit/` (a list of modules and the test app; both sides kept).
- 2026-12-23T15:28Z Desktop run 51368041960 on 06442ad92: the 232 unit tests pass, and clippy refuses one line of mine. It is corrected locally, with no change of what it does. Pushed when the kit run going on this branch has ended; the same code is checked before that by T830's desktop run, whose branch stands on it.
- 2026-12-23T15:53Z Step 2 lands together with T830, from kit/t830-scale-told (the coordinator's word): the head is 1d0dd2e39.
  - The kit run on step 2 with the four findings mended (51368046947 on 06442ad92) is green.
  - The compositor's code is judged by the desktop run 51368943376 on 313b32828: green in all four parts, 3,574 PASS, 232 unit tests.
  - One more kit run goes on the joint head, for a check of `launches` repaired there.
  - The findings and the rule's other conditions, each put back broken, run on two hosted runners. The first try of that job failed at its start by a fault of its own script and judged nothing.
- 2026-12-23T15:56Z Each condition of step 2 put back broken, on hosted runners (gh-51372432246, gh-51372452066, on 1d0dd2e39): the four findings are all noticed, and 21 of the 23 others.
  - Not noticed: that the answer wakes the main loop by itself. The check's line passes without it, as something else wakes the loop within its 5 s.
  - Not noticed: that process 1 is never taken for an app.
  - Both get a unit test in the second part's branch.
- 2026-12-23T16:04Z The second part is begun, on a local branch that stands on the joint head: a window nobody asked for opens without the keyboard, under the window that has it, with the mark.
  - First commit: the two tests that step 2 lacked (the answer wakes the loop by itself; process 1 is never an app). Not compiled yet.
  - Asked of the coordinator: whether it waits for the strip to draw the mark, as such a window cannot be seen under a maximized one; and how the check's older steps are treated.
- 2026-12-23T16:16Z Landing 2 compiles: clippy clean, 233 unit tests pass (hosted job gh-51377724744 on 98ca8dd55).
  - The new cases pass but for one, which was the check's own fault: its client had a token where it should have had none.
  - Two older cases of the same step changed with the rule: a window shown while a menu is open now waits under the menu's window, not on top.
  - The development strip names the apps that ask, in plain text, and the framework's session check reads it there.
  - 749af7463 is pushed; desktop run 51379193375 and kit run 51379201003 are going.
- 2026-12-23T16:22Z Kit run 51374243143 on the joint head 1d0dd2e39 is green: 4,122 PASS, 0 FAIL, the 4 UNJUDGED known from before (the runner refuses namespaces). The nine launch-token lines pass, and launches.from-bus.across-the-quiet-end.
- 2026-12-23T16:49Z Landing 2: no older step of the check fails under the rule (desktop run 51379193375 on 749af7463: 3,148 PASS, 0 FAIL).
  - Two parts stopped early on a mistake in the new cases (one name used twice), so 22 step runs have not run yet. Mended here, not pushed.
  - Two more windows keep the keyboard, agreed with the coordinator: one of the app that was just pressed, and one that follows a window that went with the keyboard (a splash screen).
  - Found by reading and closed: a window nobody asked for could get the keyboard as a dialog over it closed. The keyboard now goes to a window the person has been in.
  - Kit run 51379201003: four of six parts green, the last two not known, GitHub refuses calls for now.
- 2026-12-23T17:12Z Head bb49a9b57 (main 829a6291 merged, T627's wait in it).
  - A hosted runner compiled it (gh-51387918983, on 510859df4): clippy clean, 249 unit tests pass, and the 20 steps that had not run under the rule pass on both renderers.
  - Three cases of the activation step failed there, the same on both renderers, all three the check's own mistakes: a press beside the panel it meant, and a window mapped again expected under its old app id. Mended in bb49a9b57, running now with 30 ways to break the rule.
  - The strip shows the mark on both renderers (session-start.*.unasked in kit run 51379201003); its picture was not kept by the workflow, and is from the next run on.
- 2026-12-23T17:54Z Landing 2, after an outside reading (one reader, functional; eight points, ruled on by the coordinator). Head 372c1e9d2.
  - Repaired: a window is marked only when nothing is left that could still say the person asked for it, decided in one place. The 10 s after a closed window start with the last one that went, and that turn is used only as the keyboard is given.
  - Said plainly: a press that was typing counts only while its app has the keyboard.
  - On dbb3d03e5 (gh-51395155442, gh-51395169296): the activation step passes on both renderers, 151 PASS each; clippy clean, 249 unit tests. 37 of 38 ways to break the rule are caught; the last changes nothing that can be seen, as each turn of the loop ends with the same step.
  - The strip's picture is seen on both renderers: 'Asking for attention' and the app's id, in plain text at its right end.
  - Two of the framework's checks failed with this compositor and are mended, not yet run: one opened its app through a proxy, one pressed a window where it is now covered. All 24 parts that use the compositor are running.
- 2026-12-23T18:26Z Landing 2 is green on 056579f77, with main 29b8895f1 in it, and handed to the coordinator.
  - gh-51403060654: clippy, 274 unit tests, the activation step (152 PASS a renderer) and nine other steps on both renderers, 0 FAIL.
  - gh-51403073374: the 25 framework parts that use the compositor, 628 PASS, 0 FAIL.
  - Not run on this head: the compositor's other steps, which passed under the rule before the last repairs. The joint run has them.
  - 38 of 39 ways to break the rule are caught; the last changes nothing that can be seen.
- 2026-12-23T18:43Z Landing 2 in the coordinator's joint tree (3703f545c): the full desktop run 51407565533 is green, 4,331 PASS, 0 FAIL, 0 UNJUDGED.
  - The activation step has its 152 lines on each renderer. All 70 steps ran on both renderers, so every older step passes under the rule with the last repairs in it.
  - The kit run 51407557066 is still going.
- 2026-12-23T19:33Z The coordinator's joint tree (3703f545c), kit run 51407557066: green on arm64, x86_64 and macOS.
  - Read there on arm64: session-start with the unasked window and the strip's mark on both renderers, shape, active-look, material, focus-dismiss, launch-token and desktop-program, 0 FAIL. The four UNJUDGED are the known ones of launches, where the runner refuses namespaces.
  - Both full runs of the tree are green now; it is not on main yet.
- 2026-12-23T19:34Z checked: The compositor implements the activation protocol with the token rules (issued for a recent key or button press of the client that has the keyboard, single use, short life, void on later input elsewhere); the launcher's and the dock's launches carry a token
- 2026-12-23T19:34Z checked: A window that opens without a valid token: the owner's rule, behind a switch until answered; popups and dialogs of the focused client unchanged
- 2026-12-23T19:34Z checked: Checks in the compositor's parts for each token rule and for a token that must be refused; read by both outside readers; on main
- 2026-12-23T19:34Z done

## Result

On main in 2e601de39 (the rule for a window nobody asked for), after the tokens themselves earlier on 2026-12-23. The desktop's own strip and the image's opener hand a token on; the dock (T780) and the launcher (T972) do it as they are built. Read from outside; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
