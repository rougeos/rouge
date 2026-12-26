---
date: 2026-12-22
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-22

## In short

The touchpad on the laptop now taps to click out of the box. The owner tried it: "Tap to click works." (T370). The desktop also comes back after a console switch on the laptop (relayed by the Mac coordinator), and after a sleep on the lab machine (T443).

The menu bar is a real shell piece on `main`, with the volume keys, a Caps Lock pill and the player behind now playing (T430, T555, T587). The blur behind windows is on `main`, both halves (T530): on our desktop an app window's frame is now translucent over what is behind it. It has not been seen on a real screen yet. A dragged window resists where it lines up with another (T451).

Apps may outlive their last window, a second launch reaches the running app, and launches are bounded against a misbehaving client (T486, T558, T579, T584). Files is the first app of ours in the image. That was the apps and base sides' work, built on these.

The standard motion is on `main` with its record (T291, D229). The owner gave a new rule for every window of ours: "I never want to have a window open blank. We need to have UI painted from the first frame." (T590, D230).

On the board: 61 tasks of this area closed and 116 created. 18 wait in the owner's inbox.

Four things went badly.

- The development Mac's disk reached 97% full, and the coordinator's first estimate of what it could free was ten times too high (T626).
- For about five and a half hours after the plan change at 13:25 UTC, the hosted CI ran a handful of jobs at once, rising slowly from about 5. The coordinator asked the owner to look into it before investigating itself (T492).
- Every agent of this area was stopped for a while, by a weekly usage limit and then by a restart of the coordinator's session. The owner raised the limit, and all were resumed with their work intact.
- At the end of the day three previews the owner had opened stayed closed behind another worktree's build, with nothing of their own to build (T295, fixed the same evening).

## Landed on main

Unless a line says otherwise, the coordinator read the run each one landed on.

**What a person feels**

- Tap to click on, and tap and drag off by default (T370, c1a10f11). The trackpad's scroll curve tried on the laptop is now the default (T404, a713353a). Two fingers resting on the pad stop a glide (T449, 3f53d06b).
- A flick still glides with Reduce Motion on (T469, 61ff9802). The edge stretch matches a native Mac list, and the compare switch is gone (T331, 995c46ae). On macOS a flick glides again after the fingers lift (T457, bd766ff2).
- One translucent material everywhere (T061, bacd3199, D226). Buttons on it have the look the owner chose (T185, 3365bb2c). The window shadow in light is sized like macOS's (T155, d33469c7).
- Tables: primary text, an 8 pt row inset, and filled icons for Files' name column (T523, b8fbef7e and 8197b0d9; T521, a736918a). The sidebar's scroll bar ends (T298, 1574610a).
- Square text selection (T207, 3842c447) and a smoother, longer end for pills (T347, 08bfee93).
- CrossFade keeps up with quick changes (T342, 0e89b4c1). What surrounds an animated resize follows it (T532, 1ed0d02c). A text too long for its box ends in an ellipsis (T547, dd4a38a6).
- A script that Inter lacks is drawn in Noto Sans at the weight asked (T371, 385341ad).
- The standard motion: six purposes as springs with no bounce, as tokens and utilities, with a page in the canvas (T291, 6bef165b, D229). No control uses it yet.

**The menu bar and the system values**

- An early menu bar as a shell piece: the focused app's name, the clock, battery, Wi-Fi and sound (T430, 3f948386).
- The system keys go to the shell piece that takes them (T555, 939fa83e; two outside security readings, desktop run 51151782600: 2,524 passed, 0 failed). The Caps Lock pill (T555, 91b544f6).
- The volume keys change the sound, and the pill shows the level read back (T555 step 2, c42f49d1; 12 volume lines pass on each architecture).
- System values for a TSX app, through a helper process of ours (D228): power, then the sound output (T570, f18dc3d3, 32af5281, ed7230fc), then the media player (T587, 61507078), with a track's length and position (T610, 59f3aee4).
- The bar names Files by its name, and a check holds every shipped app's name (T613 step 1, ed451b36).

**Apps and launches**

- An app may outlive its last window, and a second launch reaches the running app (T486, fc8d124a and 8f26d575, D225).
- A kept app gives its memory back. Files kept with no window grew 4.4 MB over 60 closes, against 78.9 MB before (T541, 88012e40 and f4c3e3f5; measured by the apps side).
- An app declares what it opens, and other launches are refused before its code runs (T558, a26397bb). Its unit follows its bus name, with no gap at closing (T579, dda277c7). Window size and title bar come from its package file (T561, 266e8305).
- Launch serving bounded against one misbehaving local client, steps 1 and 2 (T584, aaa818af and 310bd8ab). Three lines that need a caller with a root of its own cannot be judged on hosted runners. They were judged once on a Linux machine with root: four of four. Step 3 (074ec8af): an open on a slow disk no longer holds the app's other launches.
- With a trace variable set, an app prints when its first content was applied and when the frame showing it was presented (T590, 96c35739). It gives the image's test a cold-start figure on real graphics.
- One bounded last moment when an app ends (T432, 4cb50a0c, D219). App ids moved to `com.rougeos` (T533, bfa777b9, D227).

**The compositor**

- The blur behind a window. The compositor's half (T530, 3cc024bd; run 51236897046: 2,679 passes, 0 failed), then the framework's (e2b84dd2): the `translucent:` variant and `isWindowMaterial`, used by the app window's frame, so that an app changes nothing. Worst case recorded on a hosted runner: 32 thin full-width materials, each blurred every frame, take 36 ms a frame on the CPU painter. No real-GPU figure yet.
- One unreadable buffer no longer loses the whole frame on the CPU painter (T588, 96722a46; 0 frames lost in 100 rounds).
- Resize areas follow the rounded outline (T448, b77a9d70; the owner's look on the laptop is pending). The keyboard returns to the parent when its popup goes (T583, ef3e554d). An open menu closes when its window loses focus (T560, 890d1fbd).
- Menus in a surface of their own, so that they may leave their window, behind a switch (T535, 5e019449), now built into the native module with the switch still off (436e26dc).
- A dragged or resized window resists where it lines up with another window, the usable area or the screen, for 32 points; a fast drag and Alt pass through (T451, d7a3c538; desktop run 51267649567: 2,769 passes, 0 failed). The values are for the owner to try on the laptop.

**Checks and tools**

- Input in order in the checks: a click waits for the app's answer to the one before (T440, 74b72dee; T444, b6e85e44). Each behaviour part is its own file in one of four shards (T436, 50ee45c4). A debug build is checked on every run of main (T480, 46e3a8d4).
- The Tasks app has a Reports section (T447, e619ea7b).
- The test input tool holds its pipe open, so that a line sent at any moment is read (T596, 445d7740).
- Open Preview no longer waits for another worktree's build when its own module is current: 0.4 s, tried while another build held the lock (T295, d3866e91).
- Designs on `main`, nothing built yet: Quick Look's interface (T102, c0629818), opening a file from an app (T625, bd835451), what no app opens by a click and a link to a page of Settings (T625 and T646, a73f240c), and what the packaging step hands over (T656, 7bce3ba5).
- The remote build machine: a bound on disk use (T456, 0359311b), waiting jobs in order (T540, bde108aa), each run executing its own job scripts (9e04d770), and slots locked against pruning (17b3122e).

## In progress

Four pieces (T530's framework half, T535, T596, T584's step 3) landed together at 06:51 UTC. Each was green on its own branch, but `main` had moved about a hundred commits under two of them. So one branch held `main` and all four, and run 51262188453 judged that tree. It was read job by job on both architectures and macOS: no failure. The code on `main` equals that tree. One macOS group was not judged: the test window did not come back after macOS showed the desktop.

Other work:

- **No window opens blank (T590).** Built on a branch: a window's first frame waits for the app's first content, and `isLoading` holds it up to 150 ms more. The macOS build passed the first time. The Linux run failed: after the hold, a window on the CPU painter drew but its motion stayed off. The cause is found and the fix is being checked. The agent had run only the checks for the new behavior before asking for that run.
- **Native menus on macOS, a trial (T624).** Started on the owner's question; our menu entries are plain data and map to the system's menu. The proposal is written, and the code has started now that T535 is on `main`.
- **An app crashes when the compositor goes away (T623),** seen on the laptop by the Mac coordinator. Reproduced 20 of 20 for a window with our shape objects, 0 of 20 without. The cause is ours: the objects were destroyed on a display the renderer had closed. With the fix, 160 of 160 rounds ended cleanly; before it, 80 of 80 with those objects crashed. After merging `main`, the agent found the same fault in the blur's new code, by reading; the second fix is being counted.
- **Design rounds opened today:** the emoji picker (T616, iteration 1), the resize areas as a canvas preview (T448; the port agrees with the compositor's rule on 1,668,792 points), the window edge in light (T622, three candidates), spacing (T454, iteration 2), notifications (T203, iteration 6), the wallpaper tint (T612), app icons round 5 (T224).
- **The emoji font (T131).** The owner has the pictures and four sizes to choose from (about 3 to 89 MB). What the font costs in memory when it is read from the disk is still being measured.
- **For Files and the apps side:** a text field that opens with part of its text selected (T639) and a rename that never replaces (T641) are built, each with its hosted run going. Pictures in table rows (T642): the first step is in its run, the second is being built. Quick Look's panel (T102) was moved first in the plan on the owner's word.
- **Autocorrect (T343).** The owner's choice, common slips only, is built and lands after T639.
- **Default apps (T576's readings, T625).** The OS coordinator showed on the test image that a Flatpak can become the default for kinds it never declared, and that an explicit system default wins every time. The design's claim is narrowed. What no app opens by a click (scripts, installers) is agreed, and the call Files makes to open a file is being built.
- **Other toolkits' scrolling (T479).** The owner said yes to presets by framework and asked two questions; both are being measured on five toolkits.

## Decided

- By the owner:
  - attribution-licensed data with notices (D221);
  - our own touchpad library in eight stages, tap to click on (D222);
  - other toolkits' apps take our settings and colors, size first (D223);
  - hybrid apps later (D224, "Let's not do this for now. We'll tackle hybrid apps later.");
  - an app may outlive its last window (D225, on the coordinator's proposal);
  - one translucent material (D226);
  - app ids under `com.rougeos` for now (D227);
  - exact drawing between 1x and 2x for now (D208 refined, T292);
  - no window opens blank, and nothing is shown until there is content (D230): "You're right that we need a mechanism to show an app that hangs in the dock." That mechanism is T662, not built;
  - the standard motion (D229): "Let's go for option A for now (springs no bounce). We'll see after some use if a little bounce can be useful. Don't update the current switch animation, I like it as-is."
- By the owner, without a record yet:
  - square selections (T207), the native edge stretch (T331), a glide with Reduce Motion on (T469), the table's text (T523), the overlays as one system with now playing (T194);
  - every app may blur what is behind its window (T609): "I want every app to be able to support blurring. How do other OSes handle this risk?" The answer is in the task;
  - the wallpaper tint (T612): the whole picture's color, strong, on the chrome only, over the translucent material;
  - autocorrect fixes common slips only (T343): "Correcting wifi into wife is never acceptable.";
  - the interface's fallback fonts (T251): Inter, Inter Thai, Pretendard, then Noto. Two points are still open;
  - Quick Look comes before Preview (T118), and ships with Files, as the open and save dialogs do (T651, recorded by the apps side as D508);
  - presets by framework for other toolkits' scroll distance (T479): "So yes, let's have presets by framework.";
  - window alignment resists as macOS does, resize included from the start (T451);
  - for later, each a task: virtual desktops and trackpad gestures in the compositor (T629), and features that carry work between devices (T628).
- By the coordinator, open to the owner's change:
  - one bounded last moment (D219);
  - system values through a helper (D228);
  - the blur frozen while a window moves on the CPU painter when one blur costs over 4 ms;
  - the blur's frame-timing leak accepted for our own apps (T609);
  - after the fourth outside look found new faults, no fifth round: the blur's scheduler was cut down instead (T530);
  - a branch far behind `main` with files in common is merged and run again before it lands, several together on one run;
  - hosted runners take the overflow when the build machine's queue is long.

## Waiting on the owner

In the inbox from this area, 18 tasks. The ones that hold other work:

- the emoji font's size (T131), which holds the emoji picker's landing;
- whether any app may invite the person to a page of Settings (T646), which holds that link;
- the two open points of the fallback fonts (T251), which hold the fonts in the image.

The others are design rounds and choices with a preview: Settings (T372), the sidebar's scroll fade (T539), now playing in the bar (T555), notifications (T203), spacing (T454), where motion is adopted first (T291), the resize areas (T448), app icons (T224), icons at scale 1 (T041), other toolkits' control sizes (T481), drags (T135), the Omarchy list (T607), the shell's process shape (T323), and what corrects text on a Mac (T343).

Rounds with their agents after the owner's remarks this evening: header navigation (T545), the wallpaper tint (T612), the emoji picker (T616) and the window edge (T622, still counted in the 18). On the last, the owner called its three options "really bad" and liked the border drawn in the tint round, so that border goes to the real windows.

Outside the inbox, the owner's to decide: deleting three old comparison machines on the development Mac (66 GB) and pruning Docker's unused cache and images (up to 118 GB).

## Problems and bottlenecks

- **The hosted CI's concurrency (T492).** At the plan change (13:25 UTC), five branch runs were cancelled, and the jobs running at once fell from 86 (13:10) to about 5. While jobs were waiting, the count rose to 12 by 14:50, 19 by 15:50, 30 by 17:05 and 34 by 18:30. The account's page showed a limit of 180 to the owner, not the published 500. Since 19:00 almost nothing has waited. At 03:46 UTC, 65 jobs waited a median of 4 to 5 s for a runner. Under the cap, landings went in trains: several branches merged, one run on main.
- **The owner's correction.** The coordinator asked the owner to check the enterprise settings before measuring anything. The owner answered on T492: "You're the one who asked me to move to enterprise, own that decision and if things are not panning out like you wanted, investigate online and find answers before asking me to do things." The investigation that followed is in T492 and D401. The owner said they will email support "if we don't get 500 after a while".
- **The remote build machine, three incidents.**
  - From about 16:06 to 16:32 UTC, every agent's calls failed. The session was at its 64-window limit: 56 windows were left over by a finished task. The tool now tells "full" from "unreachable" (T540).
  - From 19:49 to 20:00, both slots lost their git records after a job pruned worktrees inside its container. Nine jobs of six agents failed. The slots are now locked.
  - At 21:01 the disk fell under its 15 GB floor and refused a job. Leftovers were removed, leaving 16.5 GB free.
  - Through the evening the machine, not the workflow, was where work waited: two jobs running and five waiting at 18:12.
- **The development Mac's disk (T626, the OS coordinator's).** It reached 97% full. This area freed 226 GiB, measured by free space: 163 to 389 GiB. Most came from old task folders inside the framework's Linux machine (93) and under `build/` (52), then 44 finished worktrees (33) and Mac build caches (22).
- **Landing far behind main.** Two branches were green on a tree about a hundred commits behind `main`, with backend files in common. Neither was landed on that run. The cost is one more run of about 50 minutes for the four pieces together.
- **The build machine's queue.** Five to six jobs waited around 05:15 to 05:30 UTC with two slots. A job waited 15 to 25 minutes for a slot. A third slot needs the macOS test VM stopped there, which is the owner's call.
- **The coordinator's own mistakes.**
  - T626: the owner was told about 225 GB would come back from the Mac build caches. It was 22: the folders are copy-on-write copies of one build, and the size tool counts each in full. The build script says so and was not read first.
  - T626: the list of 49 finished worktrees held three of live agents. Git refused one; two were removed, clean and with their heads on the remote, and were created again at the same commits.
  - T451: the agent's "all pass" covered one part only, and the hosted run was started on it.
  - T535: a failed stage in a hosted run was missed, because a failed stage prints no FAIL line. The same failure showed in the next run. The stage table is now read along with the lines.
  - T609: the question's first wording said "sandboxed apps" and missed that our own apps are sandboxed too. It was reworded within ten minutes.
  - T541: a landing's id was logged before the push's result was read. The push had been refused; the landing is f4c3e3f5. Corrected a minute later.
  - T041: the icon comparison put to the owner never looked at centering. The owner found it: "A problem of the fitted appraoch is that for icons like the + button that are centered, the fitted version is off of center." Three centered candidates followed.
  - T291: the standard says that something appears from 96% of its size. The code asked for 85% and drew from 90%, and the owner was shown the entry before that was noticed. The entry is corrected, and the same change is in its hosted run.
  - T131: an agent printed its process environment, with a session token in it, into its own output. It stayed on this machine and the owner was told.
  - Also: two Done-when items ticked by mistake (T448, T579), and a search cut short and read as "nothing there" (T555).
- **Checks.** On x86_64 the canvas switching check went unjudged in three runs in a row, on runners 1.5 to 2 times slower than the reference. The first pill's on-time line (T577) goes either way on software rendering. One Files test fails on the remote machine only, because its shared mount does not keep non-UTF-8 names.
- **A style fault found by the motion inventory (T614).** A `transition` class beside a spring class silently overrides the spring in both resolvers. For example, the notch's title pill moves in 0.15 s, not 0.5. It is placed before any component adopts the motion standard.

## Next

1. The owner sees the blur, the window alignment and the menu bar on the laptop, at its next restart. The real graphics figures are read then.
2. Quick Look's panel in Files (T102, T650). The owner found that Space does nothing in the sample; the cause is found (a focused list keeps the key). The fix is pushed and passes its unit tests; a run with real keys is still to come.
3. Read the runs and land: the selected name in a rename field (T639), rename without replacing (T641), pictures in table rows (T642), the corrected scale (T291).
4. No window opens blank (T590): the fix for motion after the hold, then the full run. The dock's part (T662) gets its design.
5. The crash when the compositor goes away (T623), then native menus on macOS (T624).
6. A second start of an installed app must reach the open one (T661). It blocks the first real installed app.
