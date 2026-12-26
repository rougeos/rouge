---
id: T430
title: Desktop: an early menu bar, as a piece of the shell
status: in-progress
owner: menu bar agent
area: kit
created: 2026-12-22
updated: 2026-12-23T06:35Z
blocked: The laptop: the trial disk with the menu bar (run 51143856225, passed) is staged for its next restart, which waits for the owner to be at it; nobody has seen it start.
preview: canvas kit/t430-menubar: Menu bar: on the laptop's screen; Menu bar: every case
---

## Goal

An early menu bar as a real piece of the shell, on the laptop.

The owner, 2026-12-21, after trying the desktop on the laptop with the Mac hardware's coordinator:

"Now that we've been abke to test the desktop on [the laptop] with the mac coordinator, I'd love to have an early version of the menu bar + the rounded corners on the wallpaper."

The look is the one the owner tried in the canvas and kept building on (T133, T225, T226): a black bar along the top, outside the desktop, with the desktop in a rounded area under it.

Early means: what is true and cheap, nothing faked.
- The bar itself: black, along the top edge, its space reserved from its first commit, never taking the keyboard.
- At its start: the name of the app whose window has the focus.
- At its end: the time and date, and the battery where the machine has one.
- Not yet, and absent rather than drawn as dummies: an app's menus (they wait for the command system, T094), the status items that need the base system (T197), panels, notifications.

A visual change: it is shown to the owner first, in the focused canvas and on the laptop, and its checks are written after the owner says the design is right.

## Thread

- 2026-12-22T04:46Z agent, iteration 1: The early menu bar, iteration 1: the Desktop prototype's black bar (28 pt, white at 90%), on a screen of the laptop's size (1463 by 915 points).
  - At its start the focused app's name in semibold; at its end the battery and the clock ('Thu Jan 15 4:40 PM'), each 16 pt from the screen's edge. Nothing else is drawn: menus and status items come later, in the room left for them.
  - Look at: the Case switch under the screen (no focused app, a long name, charging, low battery, no battery) and the Wallpaper switch; 'Menu bar: every case' shows them all on both wallpapers. The rounded area under the bar stands in for the compositor's corners (16 pt here).
  - Two things not decided: the battery is the icon set's four steps (empty, low, medium, full) plus charging, not filled to its level, and has no percentage beside it; on power but not charging (full, or held at a charge limit) it shows its level's step.
  - your turn: is the bar right as it is, or what to change (a percentage beside the battery, the clock's form, anything else)?
- 2026-12-22T07:18Z agent, iteration 2: Iteration 2: the bar now shows the name of the app in front.
  - On the desktop, the start of the bar now shows the name of the app whose window has the focus, as the compositor reports it. It is in the bar's semibold, as in the prototype, and shows nothing when no window has the focus. It was tried on Linux with a test session.
  - The preview has no compositor behind it, so it shows made-up apps; 'Menu bar: every case' adds one more case, an app whose name is a pile of accent marks, kept inside its box.
  - Still yours to answer from iteration 1: a percentage beside the battery or not, the battery icon's four steps, and the clock's form (day, date and time).
- 2026-12-22T13:45Z owner: - We'll need an equivalent of the Apple menu all the way to the left.
  - Let's try a battery icon with a fill bar inside rather than discrete steps. Also, that icon is very small, let's see more icons from the same set next to it (Wifi/Sound) to judge if the scale is right.
- 2026-12-22T13:45Z agent, state: seen
- 2026-12-22T13:46Z agent, state: Working on it: a system menu at the far left, a battery with a fill bar, and Wi-Fi and sound beside it in the canvas to judge the scale.
- 2026-12-22T13:50Z agent, iteration 3: System menu, battery and the icons' scale, in "Menu bar: on the laptop's screen":
  - System menu: a mark at the far left, before the app's name. We have no mark of our own, so the System menu knob switches among five from the same icon set (hexagon, circle dot, aperture, flower, asterisk). It opens nothing yet. What should it hold? About this computer, settings, sleep, restart, shut down, lock, log out?
  - Battery: a body with a bar inside, filled to the level. When charging, a bolt is cut through it. Try the Case knob: Charging (46%), Full, Low (8%).
  - Scale: Wi-Fi and sound sit beside the battery, from the same set (canvas only; the bar has no such items yet). The Icon size knob gives 16 pt (the prototype's), 18 and 20.
  - Waiting for: which mark, which size, and whether the battery reads right.
- 2026-12-22T13:51Z agent: One note on the system menu: the five marks are stand-ins from the icon set. A real mark of our own would be its own design task, not part of this bar.
- 2026-12-22T13:52Z agent: Added one entry, "Menu bar: battery levels": the battery at 0, 5, 20, 50 and 100%, charging and not, at 16, 18 and 20 pt, to compare the sizes side by side.
- 2026-12-22T14:13Z owner: Let's try a filled icon for sound, and a thicker icon for Wifi (with only 3 bands).
- 2026-12-22T14:13Z agent, state: seen
- 2026-12-22T14:13Z agent, state: Working on it: filled sound, thicker Wi-Fi with three bands.
- 2026-12-22T14:14Z agent, iteration 4: Sound and Wi-Fi in "Menu bar: on the laptop's screen" (both still canvas only):
  - Sound: the set's filled twin.
  - Wi-Fi: three bands, two knobs. Wi-Fi: three arcs without the dot (the default), or the set's dot and two arcs (which sits low in its box). Wi-Fi stroke: 2.25 (the default), 2.5, or 1.75 (the set's, the battery's).
  - Waiting for: which Wi-Fi form and stroke. Also still open from iteration 3: the mark, the icon size, and the battery.
- 2026-12-22T14:15Z agent: The battery can be made to match whichever Wi-Fi weight you pick: the new Battery outline knob sets it to 1.75, 2.25 or 2.5.
- 2026-12-22T14:59Z owner: Wifi icon looks ridiculous. Take inspiration from macOS wifi icon, and adapt to our icon library.
- 2026-12-22T14:59Z agent, state: seen
- 2026-12-22T14:59Z owner: Also if possible: make battery icon slightly wider.
- 2026-12-22T14:59Z agent, state: Working on it: a Wi-Fi of our own in the shape of macOS's (a wedge and two bands on one centre), with the set's round ends.
- 2026-12-22T15:01Z agent, iteration 5: Wi-Fi redrawn, battery wider, in "Menu bar: on the laptop's screen":
  - Wi-Fi: our own glyph in the macOS shape: a wedge and two bands on one centre, all on the same 90 degree angle. It is a filled shape like the sound icon, with our set's round ends, on its 24 unit grid. Still canvas only. I removed the two Wi-Fi knobs from the last round.
  - Battery: wider. The body runs from 1 to 19.5 instead of 2 to 18, the same height as before, and the tip is a unit nearer. The bolt is re-centred. "Menu bar: battery levels" shows it at every level.
  - Waiting for: the Wi-Fi and the battery's width. Also still open: the mark, the icon size, and the battery outline's weight.
- 2026-12-22T15:12Z owner: Ok. That's better. I think the Wifi icon can be just a little taller. And we'll go with the asterisk for the left menu icon as a temporary placeholder.
- 2026-12-22T15:12Z agent, state: seen
- 2026-12-22T15:12Z agent, state: Working on it: Wi-Fi a little taller, the asterisk as the system menu's mark.
- 2026-12-22T15:13Z agent, iteration 6: Asterisk and a taller Wi-Fi:
  - System menu: the asterisk is now the bar's mark (a temporary placeholder) and the mark knob is gone. It follows the Battery outline knob's weight, as the battery does.
  - Wi-Fi: a little taller, 15.5 units from its point to the top instead of 14. The wedge and bands are a touch thicker, so the proportions stay.
  - Still open: the icon size (16, 18 or 20 pt), the battery outline's weight, the battery's new width, and whether the design is right as a whole.
- 2026-12-22T15:15Z owner: The wifi icon is too wide, and still not tall enough. I want the bottom edge to align with the speaker's bottom edge.
- 2026-12-22T15:15Z agent, state: seen
- 2026-12-22T15:17Z agent, iteration 7: Wi-Fi narrower and taller, its point on the speaker's bottom edge:
  - Its lowest point now sits exactly on the filled speaker's bottom edge.
  - It reaches about as high as the speaker's top.
  - A new Wi-Fi spread knob sets how far it fans either side of vertical: 26°, 30° (the default) or 35°. The last try was 45°. At 26° and 30° it reaches the speaker's height; at 35° it is a little shorter, to keep it inside the icon's box.
  - Waiting for: which spread. Also still open: the icon size, the battery outline's weight, the battery's width.
- 2026-12-22T15:29Z owner: Clicking open preview doesn't do anything.
- 2026-12-22T15:29Z agent, state: seen
- 2026-12-22T15:30Z agent, state: Looking into why Open Preview does nothing.
- 2026-12-22T15:31Z agent: About Open Preview: the preview window from 7:14 this morning was still running when you pressed. On macOS 27 the button cannot bring a window that is already open to the front; that is a known gap. The window sits in the Dock and in Command-Tab under the name "node".
  - That window has since closed, so pressing Open Preview now should open a fresh one with the latest changes.
  - If it still does nothing, say so here and I'll take it to the coordinator.
- 2026-12-22T15:35Z agent: A correction to what I wrote about Open Preview: I was wrong about the cause. The coordinator reproduced it: the button's script was ending silently before doing anything, which had nothing to do with a window already being open. It is fixed now. Press Open Preview once more.
- 2026-12-22T15:47Z owner: Wifi new height is good. Make it a little wider.
- 2026-12-22T15:47Z agent, state: seen
- 2026-12-22T15:47Z agent, state: Working on it: Wi-Fi a little wider at the same height.
- 2026-12-22T15:48Z agent, iteration 8: Wi-Fi a little wider, same height:
  - It fans 33° either side of vertical instead of 30°. The height you kept is unchanged, and its point still sits on the speaker's bottom edge. The spread knob is gone.
  - Your turn: is the width right? Also still open: the icon size (16, 18 or 20 pt), the battery outline's weight, the battery's width, and whether the bar is right as a whole.
- 2026-12-22T15:58Z owner: Have the wifi icon be just a little less tall. Take the height from the lower band, which shouldn't be that much taller than the others.
- 2026-12-22T15:58Z agent, state: seen
- 2026-12-22T15:59Z agent, state: Working on it: a shorter wedge, the Wi-Fi a little less tall.
- 2026-12-22T15:59Z agent, iteration 9: Wi-Fi a little less tall, the height taken from the lower band:
  - The wedge at the bottom is now 5 units tall instead of 7: a little more than a band, which is 3.6.
  - The two upper bands and the gaps are unchanged, so the icon is 16.6 units tall instead of 19. Its point still sits on the speaker's bottom edge.
  - To keep the width you asked for last time, it now fans 38° either side instead of 33°.
  - Your turn: is the Wi-Fi right now? Also still open: the icon size (16, 18 or 20 pt), the battery outline's weight, the battery's width, and whether the bar is right as a whole.
- 2026-12-22T16:03Z owner: It's a little too low. Center it vs the sound.
- 2026-12-22T16:03Z agent, state: seen
- 2026-12-22T16:04Z agent, iteration 10: Wi-Fi centred on the sound:
  - It now sits halfway between the speaker's top and bottom, raised about 0.7 units, roughly half a pixel at 16 pt.
  - Its size and shape are unchanged.
  - Your turn: is the Wi-Fi right now? Also still open: the icon size (16, 18 or 20 pt), the battery outline's weight, the battery's width, and whether the bar is right as a whole.
- 2026-12-22T16:19Z owner: Ok that's good. Ship it. Icon size 16.
- 2026-12-22T16:19Z agent, state: seen
- 2026-12-22T16:19Z agent: Thank you. Now the bar's checks and packaging, then the coordinator lands it. Each of these icons will be 16 pt in the bar.

## Done when

- [x] A canvas entry shows the bar over fake data, and the task's preview opens it; the owner's remarks are answered in the task's thread.
- [ ] The piece runs on the laptop in the owner's session, started as a piece of the shell, with the focused app's name, the time and the battery true.
- [x] The owner says the design is right; then: its checks, its place in the image's session, and the workflow's verdict.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:34Z started
- 2026-12-22T04:35Z From the Mac hardware's coordinator: the laptop's image holds a framework from 286 commits before main (before the localization package and the renderer update); a trial bundle goes under a folder that does not survive a restart, with a piece file in the machine's shell.d folder, removed after; the battery shows under the kernel's generic power-supply files (level and charging state), with nothing specific to the machine.
  - Ruled by the coordinator: the bar is written on main and not built against the old commit. Order for the owner: the bar in the focused canvas first; the rounded corners on the laptop as soon as T431's commit is green (they need only the trial compositor); the bar on the laptop when the laptop's image has the new framework pin.
- 2026-12-22T04:36Z Branch kit/t430-menubar from origin/main (d62aa6d7). Read the pieces (dev-strip, shell-background), the black bar of the Desktop prototype and T133, T225, T226.
  - The bar's values, from the prototype as the owner saw it: 28 pt, black, inks white at 90%, the app's name 13/18 semibold in a 24 pt box with 8 pt sides, the status row 12 pt apart, icons 16 pt at stroke 1.75, the first and last ink 16 pt from the ends.
  - The laptop's framework is at 16fe7d76, before the localization package: the coordinator's ruling is to write the bar on main and try it on the laptop once the image takes the new pin.
  - The focus feed agreed with the compositor's agent (T431): a descriptor handed to shell pieces only (ROUGE_SHELL_FEED), JSON lines, the current focus first then one line a change.
  - Battery on the laptop: the generic power-supply files (type Battery, capacity, status), as the Mac coordinator read them.
- 2026-12-22T04:46Z preview: canvas kit/t430-menubar: Menu bar: on the laptop's screen; Menu bar: every case
- 2026-12-22T04:46Z Canvas entries ready on kit/t430-menubar (203938f1): 'Menu bar: on the laptop's screen' (switches for the case and the wallpaper) and 'Menu bar: every case'.
  - The piece: kit/apps/shell-menubar (id io.rouge.MenuBar), a ShellSurface 'menu-bar' at the top edge, thickness 28 (T390, merged from main), keyboard never.
  - Controllers: useFocusedApp (the compositor's feed, T431), useClock and useBattery, both woken by one shared tick at each minute's start (minute.ts): the bar wakes once a minute.
  - Checked: the type check of kit/ (tsc), and an off-screen render of both entries at scale 1 and 2, looked at (inks 16 pt from the edges, as the prototype).
  - Preview set; iteration 1 posted. Waiting on the owner's answer in the thread.
- 2026-12-22T04:46Z Iteration 1 is in the task's preview: the bar on a screen of the laptop's size, and every case side by side. The coordinator looked at its pictures before telling the owner: the prototype's black bar, the focused app's name at its start, the battery and the clock at its end.
  - Accepted for the early version: our own apps' names come from a small table in the piece; any other app shows the id its window gives.
  - Known limits: a plug-in or unplug shows within a minute; after a sleep the clock may show the old minute for up to a minute.
- 2026-12-22T04:56Z The piece started on Linux, on the remote build machine: its bundle built from kit/t430-menubar (255 KiB, no warning), started as the only shell piece of our compositor, headless at 2560x400 pixels and scale 1.75 (the laptop's), pixman.
  - The bar is drawn: 49 pixels of black (28 pt at 1.75) along the top, the clock at its end in the container's zone ('Tue Dec 22 4:55 AM'); no name (no feed yet) and no battery (none in the container), as expected.
  - First frame 1118 ms after its start, drawn on llvmpipe.
  - The compositor was a binary already on that machine (built 2026-12-21 14:51 UTC), older than main: it has no 'scale' request, so the usable area was not read; the reservation is for the behaviour check after the design.
- 2026-12-22T04:56Z The piece starts on Linux: built on the remote build machine from the branch and started as the only shell piece of our compositor, headless, at the laptop's scale. The coordinator looked at its picture: 49 pixels of black along the top (28 points at 1.75) with the clock at its end; no name (no feed yet) and no battery (none on that machine), as expected. First frame 1.1 s after its start, on the software GPU.
  - Not read there: the space it reserves (the compositor on that machine is an older build); that goes in the behaviour check after the owner's word.
- 2026-12-22T05:03Z The compositor's side of the focus feed is on kit/t431-desktop-corners (df182928), not on main yet: the form agreed, a title cut at 512 characters and an app id at 255, the piece's end shut for writing. The bar's reader matches it (opened read-only, never writes).
- 2026-12-22T05:25Z Feed security, kit side (T431, ruling 1b/1c), on kit/t431-feed-kit:
  - Proof on Linux: Node v26 marks inherited descriptors close-on-exec at its own start, so no child of a piece held its display connection or the feed. But every child had WAYLAND_SOCKET and ROUGE_SHELL_FEED in its environment (the worker's copy).
  - The check shell-feed, seen failing at 7d5f4713 (5 failures: the variables in every child, and the feed read by a piece that does not declare it).
  - The fix at 0561db82: the launcher takes both in the main thread (close-on-exec natively, the feed's variable removed, neither in the worker's environment); kit.readsShellFeed writes feed = yes; shellFeed() in @rouge-kit/react gives the number. Checks running on the remote machine.
- 2026-12-22T05:31Z Feed security fix, kit/t431-feed-kit 0561db82:
  - On the remote machine: shell-feed passes all 12 (no variable and no descriptor in a child early and late, both close-on-exec in the piece, the feed only through shellFeed() and only when declared); shell passes; the CLI's unit tests 12 of 12.
  - The full workflow run (with x86_64 and macOS) started.
  - On the bar's branch, d3e9e607: the code says the focused app's id is a claim, drawn in a text element of its own.
- 2026-12-22T05:38Z Feed kit side, 6fd7beac (kit-coordinator's two remarks): a feed handed to a piece that does not declare it is now closed by the launcher (check shell-feed.unread.piece-closed-the-feed, passing on the remote machine); the doc and the review checklist say that a piece in a main-thread model starts no program before it is shown (the painter starts none). Full workflow run (ci all) started on 6fd7beac.
- 2026-12-22T05:55Z Feed kit side, second pass (the outside readers' findings H, I, J, Q, R, S, as ruled by kit-coordinator), kit/t431-feed-kit f17df32d:
  - The launcher takes the shell's descriptors first and fails closed: numbers from 3 to 1048576 that name an open socket only, else they are left alone with a line; one that can't be marked close-on-exec is closed (for the display, the start ends); a native module without closeOnExec ends the start with its line.
  - A piece that draws nothing gets WAYLAND_SOCKET removed at once, and the painter connects from the descriptor the launcher kept.
  - shell-feed passes 24 of 24 on the remote machine (new: the painter's kind, a feed that is not a socket, a stale module). Full run 50985264622 started (x86_64, macOS, and our compositor for the painter's check).
  - The bar, cdc86069: the app's name is clipped to its box, and every case has a case of stacked combining marks (looked at in an off-screen render).
- 2026-12-22T06:17Z Feed kit side, kit/t431-feed-kit f17df32d: full run 50985264622 green (x86_64, macOS, our compositor).
  - shell-feed: 23 PASS on arm64 and on x86_64.
  - painter: 43 PASS against our compositor (the painter connects from the launcher's kept descriptor).
  - shell: 15 PASS on both.
  - Reported to kit-coordinator for landing.
- 2026-12-22T06:21Z Feed kit side: merged origin/main into kit/t431-feed-kit (65fa883c; conflicts in the shards, the parts list and changes.md, resolved with main's shards and shell-feed beside shell). The shard guard passes (50 parts in 3 shards). Run with [painter] [x86_64] started by the push.
- 2026-12-22T06:57Z Feed kit side: kit/t431-feed-kit 65fa883c (main merged): run 50989266834 green, x86_64 included.
  - shell-feed: 23 PASS on each architecture.
  - painter: 43 PASS against our compositor with the new renderer pin.
  - shell: 15 PASS on each.
  - Reported to kit-coordinator for landing.
- 2026-12-22T07:15Z The bar reads the compositor's feed (kit/t430-menubar 784a9c8a, main merged): it declares readsShellFeed (its piece file gets feed = yes) and reads shellFeed().
  - Tried on the remote machine under sway, with a feed handed as our compositor hands it: the bar shows Tasks for io.rouge.Tasks, the id itself for org.example.Other, and nothing for no focus. The clock is at the end. Pictures looked at.
  - This is a try, not the behaviour check: that waits for the owner's word on the design.
- 2026-12-22T07:18Z Iteration 2 posted in the thread: the bar's start shows the focused app's name from the compositor's feed; a case of stacked marks in every case; iteration 1's questions (percentage, the icon's steps, the clock's form) are still the owner's. Waiting for the owner; no remote runs meanwhile.
- 2026-12-22T07:21Z blocked: Waiting for the owner's word on the bar's design in the thread (iterations 1 and 2: the battery's percentage, its icon's steps, the clock's form). The laptop trial waits for the image with desktop pin aa58988a.
- 2026-12-22T07:38Z Merged origin/main (T244 stage 2, one npm workspace at the root) into kit/t430-menubar, 85cabe26:
  - The bar is a workspace of the root package.json and its lock; npm ci at the root and tsc are clean.
  - The preview's entry draws as before (off-screen render looked at).
- 2026-12-22T09:51Z Paused per the owner's request relayed by kit-coordinator (#1800): no local build, snapshot or npm job of this task is running; only the board and message listeners. Nothing local starts until the resume.
- 2026-12-22T11:10Z The pause is lifted (owner, relayed by kit-coordinator #1872). Nothing of this task needs local work now: still waiting for the owner's word on the design in the thread.
- 2026-12-22T12:09Z The laptop trial, state at 12:09Z (the Mac coordinator's answer): the laptop's running system is still an image from before the desktop pin the bar needs; its compositor is already main's. What is in the way is one build of the Mac variant, waiting on the OS coordinator's reading of two other pieces of that branch, expected today; about 20 minutes once pushed. The Mac coordinator then starts the laptop on it and says so, and the trial bundle is started beside the session. The design round in the thread stays the owner's.
- 2026-12-22T12:09Z The laptop trial's steps, written down, not built (kit-coordinator #1912). The laptop is waiting for a variant build that holds desktop pin 152a5462 (mac-coordinator #1914).
  - Build, by this agent on the remote build machine, in about 2 minutes:
  - a branch kit/t430-menubar-trial made from 152a5462 (the image's pin for the launcher, the native module and the play set), with only kit/apps/shell-menubar/ taken from kit/t430-menubar;
  - npm ci; in kit/apps/shell-menubar the build of src/main.tsx to dist/app.mjs, and kit-react shell-piece --name menu-bar --installed /run/rouge-menubar-trial --order 20 --reserves;
  - checked: the piece file holds reserves = yes and feed = yes; a tarball of package.json, dist/app.mjs and menu-bar.shell, with its sha256, under this worktree's build/.
  - On the laptop, by the Mac coordinator, as root:
  - the bundle in /run/rouge-menubar-trial/ (package.json, dist/app.mjs), folders 755 and files 644;
  - /etc/rouge/shell.d/ made 755, with menu-bar.shell in it at 644, both root's (the compositor skips a folder or file anyone else can write);
  - the compositor restarted, since the folders are read at its start; its log names the piece menu-bar and its feed.
  - What the owner should see: a black bar 28 points high across the top, windows placed below it, the focused app's name at its start (Tasks, Demo; any other app by its id), the battery and the date and time at its end.
  - Ending the trial: remove the piece file, its folder and the bundle, then restart the compositor. /etc and /run are rebuilt at every boot anyway.
- 2026-12-22T13:46Z started
- 2026-12-22T13:46Z Owner, in the thread, 2026-12-22:
  - "We'll need an equivalent of the Apple menu all the way to the left."
  - "Let's try a battery icon with a fill bar inside rather than discrete steps. Also, that icon is very small, let's see more icons from the same set next to it (Wifi/Sound) to judge if the scale is right."
  - Working on iteration 3.
- 2026-12-22T13:50Z Iteration 3 pushed (8bd6ae9e, [skip ci]):
  - system menu's mark at the far left (knob: five of the icon set's; opens nothing yet);
  - battery drawn here as one glyph on the set's battery: a bar filled to the level, a bolt cut through it when charging (the set has only four steps);
  - Wi-Fi and sound beside it in the canvas only, icon size knob 16/18/20.
  - Checked: tsc clean; off-screen render of both entries looked at.
- 2026-12-22T13:50Z blocked: Waiting on the owner's answer to iteration 3 (mark, icon size, battery), and on the laptop's image with desktop pin 152a5462 for the trial.
- 2026-12-22T13:52Z Battery glyph read at 1x, as the coordinator asked (0, 5, 20, 50, 100%, charging and not, at 16, 18 and 20 pt):
  - with the narrowest bar at 0.75 units, 5% could not be told from 0%; raised to 1.5 units (one pixel at 16 pt and 1x), and 5% now shows;
  - 20, 50 and 100% read; the bolt reads at 18 and 20 pt and is small but legible at 16.
  - New entry "Menu bar: battery levels". Pushed as da43c038 [skip ci].
- 2026-12-22T14:13Z Owner, in the thread, 2026-12-22: "Let's try a filled icon for sound, and a thicker icon for Wifi (with only 3 bands)."
- 2026-12-22T14:14Z Iteration 4 pushed (c5f6206c, [skip ci]):
  - sound filled (the set's twin);
  - Wi-Fi in three bands, as three arcs or as dot and two arcs, at stroke 1.75, 2.25 or 2.5 (canvas knobs; default three arcs at 2.25).
  - Checked: tsc clean; off-screen render looked at.
- 2026-12-22T14:15Z Pushed 9a1e609a [skip ci]: the battery's outline follows the icon context's stroke; a canvas knob Battery outline (1.75 default, 2.25, 2.5), at the coordinator's request, so that the battery can match the Wi-Fi's weight. Rendered once at 2.5 and charging, and looked at it.
- 2026-12-22T14:59Z Owner, in the thread, 2026-12-22: "Wifi icon looks ridiculous. Take inspiration from macOS wifi icon, and adapt to our icon library."
- 2026-12-22T15:00Z Owner, in the thread, 2026-12-22: "Also if possible: make battery icon slightly wider."
- 2026-12-22T15:01Z Iteration 5 pushed (1c1aad2b, [skip ci]):
  - Wi-Fi: a glyph of our own, a wedge and two bands on one centre (half angle 45 degrees, wedge 4.8, bands 2.8 thick, gaps 1.8, outer radius 14), filled, round ends; canvas only; the earlier Wi-Fi knobs removed;
  - battery wider: body 1 to 19.5, tip at 22.5, bolt re-centred.
  - Checked: tsc clean; all three entries rendered off screen at 1x and looked at, enlarged.
- 2026-12-22T15:12Z Owner, in the thread, 2026-12-22: "Ok. That's better. I think the Wifi icon can be just a little taller. And we'll go with the asterisk for the left menu icon as a temporary placeholder."
  - Settled: the system menu's mark is the icon set's asterisk, as a temporary placeholder.
- 2026-12-22T15:13Z Iteration 6 pushed (f23bf39c, [skip ci]): asterisk folded in as the system menu's mark (knob removed); the canvas's Wi-Fi 15.5 tall (was 14), wedge 5.3, bands 3, gaps 2.1. Checked: tsc clean; three entries rendered at 1x and looked at, enlarged.
- 2026-12-22T15:15Z Owner, in the thread, 2026-12-22: "The wifi icon is too wide, and still not tall enough. I want the bottom edge to align with the speaker's bottom edge."
- 2026-12-22T15:17Z Iteration 7 pushed (f3eb1d47, [skip ci]): the canvas's Wi-Fi with its point on the speaker's bottom edge (21.31), reaching 19 (26 and 30 degrees) or 17 (35), narrower than the 45 degrees before; knob Wi-Fi spread, default 30. Checked: tsc clean; each spread rendered at 1x and looked at, enlarged, beside the speaker.
- 2026-12-22T15:31Z The owner, in the thread: "Clicking open preview doesn't do anything."
  - Read: the preview opened at 7:14 (first frame in its log). Its status file and build log were not touched after that, so the press found the window's process still alive and only asked macOS to bring it forward. macOS 27 refuses that: it is the known open item in kit/docs/design-rounds.md.
  - That process has since ended (no crash report, no error in its log), so the next press starts a fresh window.
  - I opened nothing myself.
- 2026-12-22T15:35Z Correction: my reading of the Open Preview failure was wrong. The coordinator reproduced the real cause: preview-mac's first line piped the worktree list through head under pipefail, and with 211 worktrees it ended with status 141 before doing anything. It is fixed on main. I told the owner to press once more.
- 2026-12-22T15:47Z Owner, in the thread, 2026-12-22: "Wifi new height is good. Make it a little wider."
  - Settled: the Wi-Fi's height (reach 19, its point on the speaker's bottom edge).
- 2026-12-22T15:48Z Iteration 8 pushed (54503ecf, [skip ci]): the canvas's Wi-Fi at 33 degrees (was 30), reach 19 kept; the spread knob removed. Checked: tsc clean; the three entries rendered at 1x and looked at, enlarged.
- 2026-12-22T15:59Z Owner, in the thread, 2026-12-22: "Have the wifi icon be just a little less tall. Take the height from the lower band, which shouldn't be that much taller than the others."
- 2026-12-22T15:59Z Iteration 9 pushed (dffe076b, [skip ci]): the canvas's Wi-Fi with a wedge of 5 (was 7), bands 3.6, gaps 2.4, so 16.6 high (was 19); half angle 38 degrees to keep the width (0.8 to 23.2). Checked: tsc clean; rendered at 1x and looked at, enlarged.
- 2026-12-22T16:04Z Owner, in the thread, 2026-12-22: "It's a little too low. Center it vs the sound."
- 2026-12-22T16:04Z Iteration 10 pushed (edba7adb, [skip ci]): the canvas's Wi-Fi centred on the filled speaker's middle (12.0) instead of resting on its bottom edge. Checked: tsc clean; rendered at 1x and looked at, enlarged.
- 2026-12-22T16:19Z Owner, in the thread, 2026-12-22: "Ok that's good. Ship it. Icon size 16."
  - The design is declared right, as of iteration 10.
  - Settled: status icons at 16 pt (the prototype's), the battery outline at the set's 1.75 (no change asked), the wider battery, the asterisk as the system menu's placeholder, sound filled; the Wi-Fi glyph as in iteration 10 (canvas only: the bar has no network item yet).
  - Next: the checks, the packaging list, the changes entry and the workflow's verdict.
- 2026-12-22T16:20Z The owner declared the design right, 2026-12-22T16:19Z, read by the coordinator in the thread: "Ok that's good. Ship it. Icon size 16." The coordinator's go for the checks: the two glyphs of our own stay in the bar's folder for this landing (the shared set is a later task); proof of the merged head on the remote machine in one job, then one workflow run on the coordinator's word; the packaging list goes to the image's agent through the coordinator.
- 2026-12-22T16:24Z Checks written and pushed (e2f8a610, [skip ci]):
  - the behaviour part menubar (shard 1, kit/apps/shell-menubar/test/menubar.py): shown, reserves its height, never takes the keyboard (also after a press on the bar), name from a fake feed, clock in a fixed zone, battery only with one;
  - kitapp.App takes pass_fds; changes.md entry; the canvas tidied to the settled values.
  - The batched proof job for the remote machine is ready, with a keyboard=whileShown build of the bar to show the keyboard check fails on it. The remote machine could not be reached at 16:4x UTC; trying again shortly.
- 2026-12-22T16:25Z Remote proof job submitted once: run 20261222-162522-3084 at e2f8a610 (build, type check, shard guard, the menubar part with its time, the same part on a keyboard=whileShown build of the bar, the pictures suite). Packaging list sent to the coordinator for the image's agent.
- 2026-12-22T16:35Z First proof run 20261222-162522-3084 (e2f8a610), read:
  - passed: npm ci, build, typecheck, the shard guard, the pictures suite (786 pictures);
  - menubar part, 13 s: reserves its height PASS, never takes the keyboard PASS; on the keyboard=whileShown build, never-takes-the-keyboard FAILS (field empty), as it must;
  - menubar.shown, the name and the clock FAILED: a shell app's inspect tree lists its surfaces only (crates/backend-rune/src/shell.rs), so no testID inside the bar can be read. The battery check passed only because of that, so it is dropped.
  - Changed: the name and the clock are now read from the display's pixels (db4a922d). Second, smaller run submitted: 20261222-163520-cffe.
- 2026-12-22T16:36Z The first remote proof (20261222-162522-3084): the build, the type check, the shard guard and the pictures suite pass; the bar reserves its 28 pt and never takes the keyboard, and that check fails on a build of the bar that takes it. Three checks could not work: a shell app's inspect tree lists only its surfaces, so no text inside the bar can be read; the battery check had passed for that reason only and is removed. The name and the clock are now read from pixels. The coordinator: the bar lands with those, saying plainly what they do not check; reading a shell piece's content is T543.
- 2026-12-22T16:39Z Name check's bounds argued from the font, as the coordinator asked (4f6a05f4, [skip ci]).
  - Inter at 13 and weight 600: the advances (hmtx with HVAR) sum to 37.9 px for "Tasks" and 118.8 px for "org.example.Other".
  - Bounds: 30 to 40 and 111 to 121. That is 8 below the advances for bearings, kerning and antialiased edges, and 2 above for rounding.
  - The part's header and the check's docstring say what the pixel checks do not check: the name's words, the clock's words, the battery. T543 (the inspect tree describes a shell surface's content) replaces them.
  - Nothing to close on the remote machine (coordinator: the tool's sweep closes its own windows).
- 2026-12-22T16:55Z Second proof run 20261222-163520-cffe (at db4a922d), on the remote machine: all five checks of the part pass.
  - shown (1920 x 28, black, mark ink at columns 19 to 28), reserves-its-height (window at y 28), never-takes-the-keyboard (field abcxyz), name-follows-the-feed (Tasks 36 px, org.example.Other 117 px, none 0), clock-follows-the-zone (407 and 393 lit pixels, different).
  - The measured widths are inside the font-argued bounds of 4f6a05f4 (30 to 40, 111 to 121).
  - Built with keyboard whileShown, the bar fails never-takes-the-keyboard only (field empty), as it should.
  - Part time: 4 s by behaviour.sh, 16 s with the bar's build; added to kit/docs/ci.md (shard 1).
  - Not verified: the name's and clock's words, the battery (T543), the compositor-restart behaviour, our own compositor (sway only).
- 2026-12-22T16:56Z Second remote proof passed (163520-cffe): the bar's five checks pass, and a bar built to take the keyboard fails only that check. The name's measured widths (36 and 117 px) fall inside bounds argued from the font. The coordinator gave the go for the one workflow run.
- 2026-12-22T16:58Z Workflow run started on the coordinator's word: run 51116298447 on be308a72 (main merged at d26324b4).
  - The plan: the arm64 jobs and the compositor's build, then x86_64 after the arm64 tests (the branch changes package-lock.json); no macOS job.
- 2026-12-22T17:13Z Workflow run 51116298447 on be308a72: the jobs that count (arm64) passed.
  - Build 4m15s, conformance 10m41s, unit-pictures 9m52s, the four behaviour shards 9m21s to 10m15s, the shards check passed.
  - The part menubar in behaviour-1: all five checks PASS, 14 s.
  - x86_64 still running after arm64, as planned.
- 2026-12-22T17:38Z Workflow run 51116298447 on be308a72 passed whole, x86_64 included (its seven jobs 4m50s to 10m40s); no macOS job (no Rust changed).
  - The part's arm64 time, 14 s, is in kit/docs/ci.md (a Markdown-only push, no run).
- 2026-12-22T17:39Z Landed on main as 3f948386, on run 51116298447 (head be308a72, every job green on both architectures). The coordinator read six test logs: 0 FAIL, 0 UNJUDGED; the bar's lines on arm64 and x86_64: shown at 1920 by 28, the window placed at y 28, the field keeps the keyboard, the name follows the focus (36 px, 117 px, none), the clock follows the zone.
  - The packaging list is with the image's agent for the next desktop pin; the Mac and OS coordinators are told.
  - Not checked: our own compositor (the checks ran under sway), a compositor restart, the laptop. Open: the image, the laptop trial, the glyphs into the shared icon set (a task of its own), the checks moved to text (T543).
- 2026-12-22T17:40Z Landed by the coordinator as 3f948386 on run 51116298447. The packaging list is with the image's agent. Staying reachable for the laptop trial.
- 2026-12-22T17:40Z Laptop trial: the bar comes with the image's pin, prepared by the image's agent; this agent builds nothing for it and answers the Mac coordinator's findings (coordinator's word).
- 2026-12-22T17:45Z The image's agent prepared the next desktop pin (3f948386) on a base branch: the launcher's element builds the menu bar and installs its piece (order 20, reserving its height), the autocorrect lists and their notice are installed with it, and the image's integrity test gains a check for the bar (black at the screen's middle column for 20 to 40 rows, the first windows' tops at or under it). The OS coordinator reads the files before the push.
- 2026-12-22T18:16Z checked: A canvas entry shows the bar over fake data, and the task's preview opens it; the owner's remarks are answered in the task's thread.
- 2026-12-22T18:16Z checked: The owner says the design is right; then: its checks, its place in the image's session, and the workflow's verdict.
- 2026-12-22T18:16Z checked: Checked by the coordinator and on main.
- 2026-12-22T18:16Z On main and read on main's run 51129720537. What is left is the laptop: the bar in the owner's session there, which waits for the image that carries it (the base branch is prepared and held for the OS coordinator's word) and for the laptop to be back online.
- 2026-12-22T18:34Z The image with the menu bar waits for main's base run (started 15:03Z): its x86_64 image job is building what the public cache cannot serve, and a run of ours started now would build the same from nothing and end later than one started once main has saved it (then about 35 minutes). The OS coordinator has no honest time for that job's end and gives its word the minute it ends; the kit coordinator then pushes the branch itself.
- 2026-12-22T18:48Z Change of plan from the OS coordinator, to save runs: the menu bar's pin rides one integration branch with two landings of the base (versions, and the desktop entries' MIME cache), one full run for the three, started when main's image job has saved its entries; then three merges to main, the pin as its own. The kit coordinator agreed and pushes nothing.
- 2026-12-22T19:02Z The OS coordinator stopped waiting for main's image job (it would have been cut by its five-hour limit before saving) and started the combined run now: 51143501673, the menu bar's pin in it unchanged. Its x86_64 image builds most of the system cold: about 22:15Z, the test jobs after. Asked: when the aarch64 image of the Mac variant, which is the one the laptop takes, is ready in that run, and whether the trial can install from it before the rest ends.
- 2026-12-22T19:03Z The laptop's image is not made by the combined run at all: the Mac variant's image comes from its own job, started by hand, with its kernel cached on its own branch. The short way, agreed by the OS coordinator as a trial: that branch fast-forwards to the menu bar's pin commit and the Mac coordinator starts the variant job (about 40 to 50 minutes, not measured), then builds the trial disk in a few minutes. The kit coordinator asked for it now. The laptop is asleep and off the network until the owner is next at it, so the bar shows at its next restart. It is a trial of a pin whose full run has not ended, sealed with test keys.
- 2026-12-22T19:04Z The Mac coordinator fast-forwarded the variant's branch to the menu bar's pin and started the variant job as a trial: run 51143856225. It stages the trial disk from that image when the job ends.
- 2026-12-23T06:35Z blocked: The laptop: the trial disk with the menu bar (run 51143856225, passed) is staged for its next restart, which waits for the owner to be at it; nobody has seen it start.
