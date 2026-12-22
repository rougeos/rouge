---
date: 2026-12-21
area: kit
coordinator: kit-coordinator
---

# Kit, 2026-12-21

## In short

The desktop ran on the laptop for the first time today, with the owner using it. That trial is what most of the evening's work came from.

The renderer moved to upstream's head behind the new gate, with nothing worse measured and several things better.

On the board, 70 tasks of this area were closed and 94 created.

What most needs the owner: 24 questions of this area are in the inbox, and the laptop's lid should stay open while our desktop runs, until the resume fix is proven on a real display.

## Landed on main

Each of these is on `main`. Unless a line says otherwise, the coordinator read the run it landed on.

**The renderer**

- Our patches are ported onto upstream's head of 2026-12-21 and the pin moved (T042, D215). Measured against the old pin: the native module is 7.7% smaller on arm64, the Tasks app uses 169 MB at rest against 177, the first frame is unchanged, and the build's peak memory about halves.
- Of 962 pictures, 32 really differ, in 9 entries, each looked at. Not yet read on a real GPU under Linux: the checks use a software GPU.

**The compositor and the shell**

- Our own cursors (T312), fullscreen with a way out that never depends on the app (T263), shadows on the image (T329), the system's appearance reaching shell pieces (T330), and a piece that reserves its space (T390).
- Rounded corners on the desktop and a feed that tells a shell piece which app has the focus (T431, both halves).
- Typing no longer goes nowhere after an app closes with a menu open (T441).
- The freeze at every return from another console or from sleep is fixed in the code (T443). It is not yet verified on a real display.
- Node starts on 16 KiB pages, which the laptop needs (T334).

**The framework**

- The animated number (T283) and the blur cross-fade as one standard control (T318, D214).
- Autocorrect, stage 1 (T314, D216), and the localization interface (T165, D217).
- Four fixes to live queries, asked for by the apps side (T393, T394, T396, T435).
- A missing app bundle now fails the start loudly instead of showing a blank window (T384).
- One npm workspace at the repository's root, with the apps under `apps/` (T244, stage 2). This one was landed on the agent's reported lines and read by the coordinator just after: all green.

**The Tasks app and the tools**

- Command-Return sends an answer (T336); typing in the answer field no longer lags (T293); the app is rebuilt on the latest components (T296).
- The task tool can wake its caller and read the board, so nobody pipes its output (T366). The messaging tool's source is in this repository (T367).

**Checks**

- The framework's verdict takes about 15 minutes (T418) and the desktop's about 7, in four parts (T365).
- On a branch, x86_64 starts only after arm64 has passed (T417). The parts that need our compositor are always judged (T437).

## In progress

- The closing event, an app's one bounded last moment (T432): merged with `main`, its run in progress.
- The check that a window is never blank during a burst of updates (T433): merged, waiting for its run.
- Four behaviour shards (T436): green, held to land after the two above.
- A click declined right after another (T440): the cause is found, the fix to the test path is being written. The real fault, input judged against an old tree, is T444.
- Text of four scripts drawn in the wrong face on the image (T371): two renderer patches approved, being written.
- App icons, a new round on ten of them (T224), the command system's three choices (T094, D220), and the Reports section of the Tasks app (T447): each with a new agent.
- The image's move to the desktop pin with the resume fix: the console-switch step was seen to fail on the old pin as predicted, and the run on the new pin is in progress.

## Decided

- By the owner: the first controls from the inventory (D201), the display scales offered (D208), the spell checker for now (D211), the cross-fade (D214), how upstream is followed (D215), autocorrect (D216), localization's first choices (D217), cursors for programs that send pixels (D218), the command system's three choices (D220).
- By the owner: a daily report from each coordinator, of which this is the first.
- By the coordinator: the closing event's rule (one event, 200 ms, then the app ends), and the form of these reports. Both are open to the owner's change.

## Waiting on the owner

In the inbox from this area, 24 tasks:

- Design rounds, the owner's turn: the menu bar (T430), the lock screen (T310), Settings (T372), motion standards (T291), the Reports section (T447).
- Choices with a preview: icons at 1x (T041), system overlays (T194), notifications (T203), display scales (T292), pill ends (T347), the sidebar's scroll bar (T298), buttons on material (T185), window shadows (T155), blur (T061).
- Choices in text: the autocorrect rule's license (T343, nothing of it lands before the answer), fonts (T251), trackpad (T271), hybrid apps (T395), other toolkits' look (T378), text selection (T207), drags (T135), localization stage 1 (T170), the stretch at an edge (T331), quick cross-fades (T342).

## Problems and bottlenecks

- **Landing is serial.** Each landing waits for a run of about 25 minutes on the exact head, and three branches touch the same files tonight, so they land one after the other. Four shards (T436) shorten each run; it does not remove the queue.
- **Intermittent checks cost reruns.** Two were found today and are being fixed at the cause: a click sent before the app answered the last one (T440), and a unit test of the feed that failed once on `main` (T446).
- **The resume freeze reached the laptop before a check caught it.** No check switched consoles. The image's graphics test now has that step.
- **The owner's inbox is the longest queue in the area.** 24 tasks; seven agents are waiting on an answer.
- **The owner's Mac still runs the old install.** After the workspace move, the canvas and the Tasks app need a reinstall and a restart, which waits until the owner is not answering in the app.

## Next

1. Land T433, then T432, then T436.
2. The resume fix on the image, then on the lab machine and the laptop; then say whether closing the lid is safe.
3. On the laptop's next image: the scroll curve to try, the menu bar, the corners' radius.
4. Tap-and-drag off by default (T370), from the owner's trial on the laptop.
5. The fonts fix (T371), the icons page (T224), the Reports section's first preview (T447).

## Corrections

- 2026-12-21, late evening: the counts in "In short" were first written from a count made by hand (69 closed, 85 created, 23 waiting); they are now the task tool's (`tools/task day --area kit`) at the end of the day. Landed after the report was first written, the same evening: the feed's intermittent unit test fixed (T446), and the task tool's `day` command (T447).
