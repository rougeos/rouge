# Other toolkits under our compositor: the glide and the scroll distance

Stages 2 and 3 of the touchpad pipeline (`docs/proposals/touchpad.md`, section 7.4; D222). Stage 2
(T479) was a test only, before anything was built on it. Stage 3 (T755) built what it found:
`src/toolkit.rs` and `src/glide.rs`, tried on the same toolkits in
[the last part of this page](#the-compositors-own-glide-and-distance-on-these-toolkits). Two questions:

- **The glide.** The compositor's own glide is meant for apps of other toolkits. It is sent as more
  finger movement, with the protocol's stop held back until it ends. Does each toolkit follow
  it without a glide of its own?
- **The distance.** The same finger movement scrolls each toolkit's content a different
  distance. How far apart are they, and what would make them agree? The owner, 2026-12-22:
  "we need solutions for the scroll distance differing per toolkit."

Everything here was measured, not read in code, unless it says so.

## How it was measured

- Under our compositor's headless backend at scale 1, on the remote build machine (aarch64, the kit
  container), by `test/toolkits/toolkits.py`.
- The scrolls go through the control socket's `test_axis`. It sends one `wl_pointer` axis frame as
  given, past the compositor's feel (`scroll.rs`), so that a frame of value 0 that is not a stop
  can be sent, and stops alone or together.
- Each window reports its own scroll position at every change: a GTK 4 scrolled area, a Qt Widgets
  scroll area (and a list), a Qt Quick Flickable, and a long page in Firefox and Chromium that posts
  its `scrollY` at each frame to a listener of the check's.
- The programs are Fedora 44's own packages, unpacked without root by `test/toolkits/fetch.sh`.
  Nothing is built.

| Toolkit | Version measured |
| --- | --- |
| GTK 4 | 4.22.5 (PyGObject 3.56.3) |
| GTK 3 | 3.24.52 |
| Qt 6 | 6.11.3 (PyQt6 6.11.0), Widgets and Quick |
| Firefox | 162.0 |
| Chromium | 159.0.8154.107 |
| Electron | 45.8.2, the project's own release (Chromium 156) |

What a person runs can differ:

- Apps from Flathub carry the GNOME and KDE runtimes' own GTK and Qt. Those can be a minor version
  away from Fedora's. None of this was run on a Flatpak runtime.
- The browsers on Flathub are the vendors' own builds of the same engines.
- Libadwaita's swipes were not run.

The cost of the check, measured:

- The packages: 456 MB downloaded in about 50 s, 1.4 GB unpacked.
- A window starts in 1.6 s (GTK, Qt) to 3 s (Firefox).
- One toolkit with three cases takes 13 to 15 s.

## The distance

The content's travel for 100 points of finger movement, sent slowly (25 frames of 4 points, then a
quiet gap, then the stop):

| Toolkit | Points per protocol point | With a wheel's high-resolution value added | As the `continuous` source | As a wheel |
| --- | --- | --- | --- | --- |
| Our apps (T369) | 1 | | | |
| GTK 4 | 2.5 | 4.2 | 2.5 | 4.2 |
| GTK 3, a window 500 points tall (200, 350 and 700: 3.4, 5.0 and 7.9) | 6.3 | | 6.3 | 6.3 |
| Qt Widgets, a scroll area | 6 | 4 | 6 | 4 |
| Qt Widgets, a list (rows of 17 points) | 5.1, by whole rows | | | |
| Qt Quick | 1, after the first three frames of each stroke, which it drops | 1 | 1.6 (animated) | 1.1 (animated) |
| Firefox | 4 | 4 | 11.4 (animated) | 7.6 (animated) |
| Chromium | 12 | 8 | 12 | 8 (animated) |
| Electron | 12 | | | |

So a stroke moves a Chromium page twelve times as far as one of our lists, and a GTK list two and
a half times as far.

## The glide

### Their own glide, with the stop at the lift

This is what every Linux desktop sends today. A flick of 360 points at 3,000 points a second,
then the stop. The content's travel after the stop:

| Toolkit | Its own glide after the stop |
| --- | --- |
| GTK 4 | 1,860 points |
| Qt Widgets, Qt Quick | none |
| Firefox | about 6,000 points |
| Chromium | 1,330 points |

### Our glide as finger frames, its stop held back

The flick, then our glide as finger frames at 60 a second: from 3,000 points a second down to 10,
about 1.9 s. Then section 7.4's ending: three frames of value 0, a quiet gap of 200 ms, and both
axes' stops in one frame.

- **During the glide, every toolkit follows it.** Its travel is what was sent times its own factor,
  within 0.5%, one frame behind (12 to 32 ms).
- **After a glide that slows to its end, no toolkit adds anything.** That holds with each rule
  taken away in turn too: no zeros, no gap, a 100 or 300 ms gap, the vertical stop alone, the
  stops in two frames.

### When a touch catches our glide at speed

The glide is cut at 0.25 s, at about 1,400 points a second. This is where the rules matter. The
content's travel after the stop, one try each unless it says otherwise:

| The ending after the cut | GTK 4 | Firefox | Chromium | Qt |
| --- | --- | --- | --- | --- |
| the stop at once | 1,210 | 3,020 | 1,330 | none |
| three zeros, then the stop | 750 | 2,890 | 1,330 | none |
| three zeros, the stop with no gap | 800 | 2,790 | 1,330 | none |
| three zeros, 100 ms, the stop | 96 | none | 1,330 | none |
| three zeros, 200 ms, the stop | none (4 of 4) | none (4 of 4) | 1,160 to 1,330 in 2 of 4 | none |
| no zeros, 200 ms, the stop | none (4 of 4) | none (4 of 4) | 1,330 in 1 of 4 | none |
| three zeros, 300 or 400 ms, the stop | none (6 of 6) | none (6 of 6) | none (6 of 6) | none |
| no zeros, 300 ms, the stop | none (3 of 3) | none (3 of 3) | none (3 of 3) | none |
| the last frames and the zeros arriving at once, then 200 ms | none (4 of 4) | none (4 of 4) | 1,070 and 1,330 in 2 of 4 | none |

What each rule of 7.4 turned out to be needed for:

1. **Both axes' stops in one frame**: needed by none of them. The vertical stop alone, and the
   stops in two frames, gave the same results.
2. **Three frames of value 0**: needed by none of them. They did not stop Chromium's glide either:
   with them it glided at a 200 ms gap in 2 of 4 tries, without them in 1 of 4.
3. **A quiet gap before the stop**: what every toolkit that glides needs.
   - GTK 4 needs more than 150 ms; 100 ms still left it a short glide.
   - Firefox needs 100 ms.
   - Chromium needs more than 200 ms: at exactly 200 ms it glided in 3 of 8 tries, with or
     without the zeros, and in 2 of 4 when the last frames arrive bunched up. At 300 and 400 ms it
     glided in none of 9 tries.

So a quiet gap of 300 ms before the stop works for every toolkit. Its cost is that every app sees
the stop that much later: its scroll bar fades and its edge returns later. The next section has an
ending without the wait. Not tried: a client busy in its main thread during the glide.

### Ending a caught glide without the wait

The owner, 2026-12-23: "can't we send a different kind of event, like a scroll with no momentum or
something? Or maybe a scroll immediately followed by a stop, so that the app doesn't add momentum?"

The protocol has no scroll that says "no momentum". An app decides for itself: a stop that comes
while the content is moving fast is, to it, a flick. What it does have is an event that says fingers
are resting on the touchpad (a hold, of the pointer-gestures protocol). That is what a touch that
catches a glide is, and our compositor already passes it on for real touches (T449).

The same catch, at about 1,400 points a second. Each cell is the tries in which the toolkit
glided by itself. A last frame already on its way (up to 28 ms, 336 points in Chromium) is not a glide.

| The ending after the cut | GTK 4 | GTK 3 | Firefox | Chromium | Qt |
| --- | --- | --- | --- | --- | --- |
| the stop at once | 4 of 4 | 2 of 2 | 4 of 4 | 8 of 8 | none |
| 1, 3 or 8 movements of 0 at once, then the stop | all | all | all | all | none |
| 8 movements of 0 a frame apart (133 ms), then the stop | 4 of 4, short | 2 of 2, short | none of 4 | 8 of 8 | none |
| 8 movements of 0.01 a frame apart, then the stop | 4 of 4, short | 2 of 2, short | none of 4 | none of 8 | none |
| 18 movements of 0 a frame apart (300 ms), then the stop | none of 4 | none of 2 | none of 4 | 8 of 8 | none |
| our glide as the `continuous` source, the stop at once | 4 of 4 | 2 of 2 | see below | none of 8 | none |
| the resting fingers, then the stop at once | 4 of 4 | 2 of 2 | none of 4 | 8 of 8 | none |
| the stop at once, stamped 300 ms ahead | none of 4 | none of 10 | none of 4 | 8 of 8 | none |
| **the stop at once, then the resting fingers** | **none of 12** | 2 of 2 | **none of 12** | **none of 16** | none |
| the same, the touch lifting after 30 ms | none of 8 | | none of 8 | none of 8 | |
| the same, one finger resting | none of 4 | | none of 4 | none of 4 | |
| the same, the fingers scrolling on after 50 ms | none of 8 | | none of 8 | none of 8 | none |
| the stop stamped 300 ms ahead, then the resting fingers | none of 4 | none of 8 | none of 4 | none of 4 | |

- **The stop at once, then the resting fingers** ends a caught glide in GTK 4, Firefox and
  Chromium with no wait. Electron does the same (2 of 2, where the stop alone glides in 2 of 2).
  When the fingers scroll on, the content moves by exactly what is sent.
- **GTK 3 does not know the resting fingers.** It needs the 300 ms wait, or the stop stamped ahead.
- **Another source is no way out.** `continuous` cures Chromium only. Firefox then moves 11.4
  points a point by animated lines and loses its edge stretch. As a wheel, Firefox and Chromium
  animate each step, about 50 ms behind.

### Our glide ended by a key or by the pointer

The same cut at speed, with left Control pressed right after it, or the pointer moving a point to and
fro. Each cell is the tries in which the toolkit glided by itself (T755, 2026-12-23, on the arm64
build machine).

| The ending after the cut | GTK 4 | GTK 3 | Firefox | Chromium | Electron | Qt |
| --- | --- | --- | --- | --- | --- | --- |
| a key, the stop at once | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | none |
| a key, the stop after 300 ms | none of 4 | none of 4 | none of 4 | none of 4 | none of 4 | none |
| the pointer moves, the stop at once | none of 4, the movement ends it | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | none |
| the pointer moves for the 300 ms, then the stop | none of 4 | none of 4 | none of 4 | **4 of 4** | **4 of 4** | none |

So a key needs the wait and nothing more. A pointer that moves during the wait undoes it in Chromium
and Electron.

A glide that runs out by itself, with the stop at once: GTK 3 moved on by 5 to 18 points and Electron
by 1 to 3 (3 tries each); after 300 ms, none.

### The scroll bar and the edge

From pictures taken while the content moves, 0.4 s after with the fingers still down, and while it is
pushed past its top:

- GTK 4 and GTK 3 show the scroll bar while moving and while the fingers rest, and an edge effect,
  the same for the finger, the `continuous` source and a wheel.
- Firefox stretches its edge for the finger only.
- Chromium and Qt drew no edge effect for any source.

## Making the distances agree: the solutions tried

| Solution | What it fixes | What it breaks or leaves | What it costs to keep |
| --- | --- | --- | --- |
| **A correction by the compositor, by toolkit**: finger values divided by the toolkit's factor for that client | Tried with 100 points sent: GTK 4, Qt Widgets' scroll area, Firefox and Chromium each moved 100 points, within 0.2%. Qt Widgets keeps the fractions. It reaches every app, Flatpak included, with nothing changed in the app. | Qt Widgets has no single factor: 2 × the app's wheel lines × the widget's step (6 for a scroll area, 5.1 by whole rows for a list). GTK 3 depends on the page's size. A process that mixes toolkits gets one factor for all: a Qt app with a web view, a GTK app with WebKitGTK. An unknown toolkit gets none. | A table of about five factors, checked at each toolkit release by this check. How the toolkit is known (below). |
| **How the toolkit is known**, without a list of apps | From the client's pid (the socket's credentials), the files its process maps: `libgtk-4`, `libgtk-3`, `libQt6Widgets` or `libQt6Quick`, `libxul`, and for Chromium and Electron the engine's `chrome_100_percent.pak` (below). Right for all seven here, and with each in a sandbox made as Flatpak makes its own (below). The browsers also map GTK 3, so a browser's mark wins. | Not tried with Flatpak itself. A toolkit's library name can change. | Reading a file at a client's start. |
| **A client that maps none of them** | | It gets the protocol's plain values, as every client does today. Our own apps get the same, under a name of their own, `ours` (T2908), whatever else they map. | |
| **The high-resolution value** (`axis_value120`) on finger frames | Nothing. | It changes GTK 4 (2.5 → 4.2), Qt Widgets (6 → 4) and Chromium (12 → 8), and the protocol gives it to wheels only. | |
| **A setting the toolkit reads** | See the next section: only Firefox's gives exactly our distance. | GTK has none. Firefox's and Qt's change a mouse wheel's distance too. | One default per way an app is installed. |
| **A patch we carry** | Any factor, in the toolkit. | A patch to GTK or Qt reaches only apps on our base's libraries; Flatpak apps carry their runtime's own. Chromium cannot be built on the owner's machine (AGENTS.md). | A rebase at each release of each toolkit. Not tried. |

## Giving a toolkit its multiplier from outside

The owner, 2026-12-23: "Are there frameworks that we can give a variable too that set the multiplier
rather than us having to do it on our end? You said Chromium has a setting, can it be set through
env variable?" Each was run. The variables a program asks for were recorded over a start, a scroll
and a flick (`test/toolkits/getenv.c`).

| Toolkit | A variable | Another setting from outside | What it gives |
| --- | --- | --- | --- |
| GTK 4, GTK 3 | none among those it asks for | none in its settings object | |
| Qt Widgets | none | with KDE's platform theme, `WheelScrollLines` in a system-wide `kdeglobals` | 2, 6 or 12 for 1, 3 or 6 lines; a wheel click changes with it (1.33, 4, 8) |
| Qt Quick | `QT_QUICK_FLICKABLE_WHEEL_DECELERATION`, which acts on a wheel and not on the finger | none | nothing to set: it is 0.88 to 1 already |
| Firefox | `MOZ_DEFAULT_PREFS`, holding preference lines: `mousewheel.default.delta_multiplier_y` 25, `apz.gtk.kinetic_scroll.enabled` false | the same lines in a file in its install folder (`defaults/pref`); `policies.json` does not take them | exactly 1, its own glide gone; a mouse wheel changes with it (7.6 → 1) |
| Chromium | `CHROME_EXTRA_FLAGS=--enable-features=WaylandUnscaledTouchpadScrolling`, read by the program itself; Fedora's start script also reads `CHROMIUM_USER_FLAGS` | the same feature on its command line | 2.5; the mouse wheel stays at 8 and its own glide stays |
| Electron | none | its command line only, app by app | 2.5 |

- **Two take a variable, Firefox and Chromium, and only Firefox's gives our distance.** It slows
  the mouse wheel to an eighth as well. KDE's setting for Qt, at one line, slows it to a third.
- **Chromium's variable replaces the features named on its command line.** With another feature in
  the variable, the one on the command line was lost. An app whose start script names features of its
  own would lose them.
- **So a variable cannot replace the correction in the compositor**: GTK, Qt and Electron have none.
  Nor can it be added to it: an app that has both would be corrected twice.

Not run, from public documentation:

- `flatpak override --env=` without an app's name applies to every Flatpak app.
- Firefox on Flathub reads preferences from a system-wide extension folder
  (`org.mozilla.firefox.systemconfig`, `defaults/pref`).

## Knowing Chromium's engine

Chromium's engine is part of its program, so there is no library to go by, and every Electron app
names that program differently. Stage 2 first knew Chromium by `chromium-browser` in the program's
path. That is the app's name, which the rule is meant not to need.

Looked at again on 2026-12-23 (T755, `--mapped`), with Electron's program renamed: the process that
holds the window also maps the engine's data files, `chrome_100_percent.pak`, `resources.pak` and
`icudtl.dat`, in Chromium and in Electron. The first is the mark to use. Qt's web engine is built from
the same source and names its own files differently by its documentation; that was not run.

Reading a process's list took 0.4 to 1.0 ms, for 32 to 173 KB.

## Knowing a sandboxed app's toolkit

This is argued from the kernel's and Flatpak's documentation. It was then tried on 2026-12-23 (T755,
`--sandbox`) with bwrap, the program Flatpak makes its sandboxes with: process, user and mount
namespaces of their own, and the toolkit's files under another path. All seven toolkits were known.
Flatpak itself, its proxies and its runtimes were not run.

- **The pid.** The compositor would take it from the Wayland socket's credentials (`SO_PEERCRED`,
  or `SO_PEERPIDFD` since Linux 6.5). A Flatpak app runs in a pid namespace of its own, but the
  kernel gives a peer's pid in the reader's namespace, so the compositor gets the app's pid as
  the host sees it. A Flatpak app connects to the session's Wayland socket itself: the socket is
  bound into its sandbox, so the peer is the app's own process.
- **Reading its libraries.** `/proc/<pid>/maps` needs the reader to pass the kernel's ptrace
  "read" check (proc(5)). For a process of the same user that is dumpable, the session's user
  passes it. Yama's `ptrace_scope` restricts attaching only, not reading. A Flatpak app runs as the
  same user, mapped to the same uid in its user namespace. The library paths inside the sandbox
  are the runtime's (under `/usr` or `/app` as the app sees them), but the file names
  (`libgtk-4.so.1`, `libQt6Widgets.so.6`) are the same.
- **What could go wrong.** A process that made itself not dumpable cannot be read: it gets the
  plain values. A pid reused between the credentials and the read is possible only if the
  process that connected has exited while a child keeps its connection. With a pidfd it cannot
  happen. Either way, the read only chooses a number from the table for that client's scrolls.
  **The worst case is a wrong scroll factor for that one client, nothing else**: nothing is
  executed or trusted from the file, and it is read once per client.

## The compositor's own glide and distance on these toolkits

Stage 3 (T755, 2026-12-23), on the arm64 build machine, which other work was using. A finger's scroll
goes in as from a touchpad (`--fingers`), through the feel, the division by the toolkit's factor and
the compositor's glide. Each window reports its own scroll position, as before.

**The distance**, for a stroke that should move the content 100 points:

| GTK 4 | GTK 3 | Qt Widgets | Qt Quick | Firefox | Chromium | Electron |
| --- | --- | --- | --- | --- | --- | --- |
| 100 | 100, at window heights of 200, 350, 500 and 700 points | 100 | 88: it drops the first three frames | 100 | 100 | 100 |

In the sandbox the distances are the same.

**The glide**, after a flick at 3,000 points a second. Our own apps' content would go 1,041.5 points
if nothing ends it. The others are ended 0.25 s after the lift. Each cell is how far the content went
past the point where our glide ended, the least and the most of the tries. Three tries or more each;
eight or more for GTK 3 and Firefox where a glide is ended, but three in the cells marked with a star.

| The ending | GTK 4 | GTK 3 | Qt Widgets | Firefox | Chromium | Electron |
| --- | --- | --- | --- | --- | --- | --- |
| it runs out | 2 to 5 | 0 | -1 to 1 | 0 | -1 | -1 |
| two fingers rest | -17 to 0 | -22 to 51 | -12 to 4 | -28 to 60 | 0 to 6 | 0 to 11 |
| a key | -9 to 2 | -10 to -1 * | -11 to -4 | -57 to -18 * | -18 to -8 | -15 to 1 |
| one finger rests for 0.3 s (ends nothing) | 4 | 0 | -2 to 1 | 0 | -1 | -1 |
| one finger rests, then moves the pointer over the window (ends nothing) | 3 to 5 | 0 | -2 to 1 | 0 | -1 | -1 |
| a mouse moves over the window (ends nothing) | 4 | 0 * | -1 to 1 | 0 * | -1 | 1 |
| a mouse moves the pointer off the window | -9 to -3 | -62 to 1 | -10 to 0 | -17 to 52 | 1 to 15 | 3 to 16 |

- **Two fingers stop it, and one does not**, as in our own apps (kit/docs/scrolling.md, "Fingers that
  rest"). The app is told of the one finger in the middle of our glide, and follows the glide on.
- **No toolkit adds a glide of its own**, in any ending. The ones seen before this were of 400 points
  or more.
- At the cut one frame of the glide is about 20 points, so a few points either way are the frame in
  progress. The larger ones came in tries where the busy machine held the app or the trial back.
- Left out: one touch in Firefox, where the machine held the whole stroke back so that the touch came
  with it.
- GTK 4 takes about a second over its last 2 to 5 points, after the stop.
- Qt Quick follows the same way and ends 70 to 150 points short, as it drops the first three frames.
- A lift too slow to glide adds nothing in GTK 3 and Firefox (8 tries each).

**What it changed in the rules.** The first try told every toolkit but GTK 3 of a touch by the hold
event, as the table further up suggests. Firefox then glided on by itself in 2 of 9 tries, by 526 and
1,105 points, although it had not in 12 when the events were sent by hand. Why was not found. It now
gets the wait of 300 ms, as GTK 3 does. For both, when the pointer leaves the window, there is no stop
at all: a stop at once set GTK 3 gliding by 407 to 445 points (3 of 3), and later the app no longer has
the pointer.

## KDE's apps

KDE's apps of widgets first came out as unknown, so nothing was divided for them. Looked at on
2026-12-23 and 24 (T755), in three jobs on hosted arm64 runners, with the apps from Flathub on KDE's
runtime 6.11 (Qt 6.11.3).

**Why.** KDE's style for widgets, Breeze (`breeze6.so`), itself asks for `libQt6Quick`. So an app of
widgets that wears it maps both of Qt's libraries, and which of the two draws could not be told.

| What it has open at its first window | The apps | Known as |
| --- | --- | --- |
| widgets | Ark, qBittorrent | Qt Widgets, as before |
| widgets and Quick, for Breeze alone | KCalc, Kate, Okular, Gwenview | Qt Widgets, unknown before |
| the same and `libQt6QuickWidgets` | Dolphin | Qt Widgets, unknown before |
| widgets, Quick, `libQt6QuickWidgets` and `libQt6WebEngineCore` | Falkon, a browser | Qt's web pages (T1267), unknown before |
| widgets, Quick and `libQt6QuickControls2` (they are written in QML) | Elisa, KClock, Filelight | KDE's desktop style (T1267), unknown before |

Nothing more of these was open 8 s later (Falkon was read once).

**The distance**, for 100 points of a finger, 25 frames of 4 points. The feel was set to 1, so that
only the division is seen. It was read from pictures, by the rows of pixels that came back higher up.
A plain scroll area of Qt's that says its own position ran beside them, in Qt's style and in Breeze,
and said the same numbers as its pictures. The web pages said their own position too.

| | Before | With the rule |
| --- | --- | --- |
| A plain scroll area in Breeze | 600 | 100 |
| Kate (moves by whole lines of 14) | 420 | 70 |
| Dolphin, its icons | 839 | 139 |
| Okular | 1,200 | 200 |
| Gwenview, its thumbnails | 1,260 | 209 |
| Ark, a list (whole rows of 18) | 90 | 90 |
| Elisa, a list (T1267) | 600 | 100 |
| A web page in Falkon (T1267) | 600 | 100 |

- **Breeze changes no distance.** What differs is the app: Kate, Dolphin, Okular and Gwenview each
  move by a multiple of their own. Dividing by 6 brings all four nearer, and none to exactly 100. The
  app's name could tell them apart, and it is not used.
- **Qt's web pages and many programs in QML** went 6 times too far too: the next two parts.
- qutebrowser, on Flathub for arm64 with Qt 5.15, is unknown as every Qt 5 program is. Its page moved
  6 for 1 as well.

**A flick with the compositor's glide**, at 3,000 points a second. An app now known gets it, where an
unknown one gets the stop at the lift. Our own apps' content goes 1,041.5 points. Five tries each, two
of them with no pictures taken meanwhile, which ended at the same place within 7 points.

| | Goes | Its distance times ours | Last moved after the lift |
| --- | --- | --- | --- |
| A plain scroll area in Breeze | 1,040 to 1,042 | 1,041 | 0.75 to 0.78 s |
| Ark | 936 | 937 | 0.71 to 0.72 s |
| Kate | 728 | 729 | 0.60 to 0.61 s |
| Dolphin | 1,459 to 1,460 | 1,448 | 0.81 to 0.82 s |
| Okular | 2,082 to 2,085 | 2,083 | 0.77 s |
| Gwenview | 2,183 to 2,190 | 2,177 | 0.77 to 0.78 s |

- **There is one glide, not two.** Our glide lasts 0.91 s, and its last 0.1 s moves less than a point. No app moved after it, and none stepped back at any time. At 1,000 points a second the same.
- **It ends in ever smaller steps**, down to one point. Kate and Ark go by whole lines and rows to the
  end, as they do under a finger.
- **Two fingers that rest 0.25 s after the lift end it** (three tries each): the content stopped within
  0.03 s, in Dolphin within 0.1 s.
- **None of them coasts by itself.** Sent the flick undivided, with the stop at the lift, five stood
  still from 0.05 s after it at the latest. Dolphin finished a short smoothing of its own, within 0.1 s, as it does under a
  finger.

Not measured: KCalc, KClock and Filelight, which showed nothing that scrolls; a real touchpad;
x86_64.

### Programs in QML: KDE's desktop style (T1267)

2026-12-24, in hosted jobs on arm64, with apps from Flathub on KDE's runtime 6.11, and with small
programs of our own run in that runtime.

**Why they went 6 times too far.** A scroll view of KDE's desktop style for Qt Quick's controls
(`org.kde.desktop`), and so every scrolling page of Kirigami there, scrolls through
`Kirigami.WheelHandler`. KDE's documentation of it says it ignores a touchpad's distance whenever a
wheel's angle is there, and moves by 20 points times the wheel's lines for each 120 of angle. Qt on
Wayland works out an angle of 12 for each point where none is sent. Tried on our own programs, for
100 points of a finger:

| | KDE's desktop style | Qt's Basic style |
| --- | --- | --- |
| A scroll view, or Kirigami's scrolling page | 600 | 88 |
| A bare `ListView` of the same program | 88 | 88 |
| A `Flickable` with a `Kirigami.WheelHandler` of its own | 600 | |

(88 is Qt Quick's: it drops the first three frames of each stroke.)

**So both numbers are sent.** A client that has `libqqc2desktopstyleplugin.so` open at its first
window gets the finger's distance as it is, and beside it, in the same frame, the angle as
`axis_value120`: 2 for each point. The protocol describes that event for wheels, so it goes to these
clients only, and only with a finger's scroll. The distance goes in steps of half a point, so that it
and the angle never differ; what a step leaves out goes with the next.

A sixth of the distance would not do: a bare list of the same program, which maps the same
libraries, would then go a sixth as far. `libKirigami` is no mark: a Kirigami program in Qt's Basic
style has it and moves 88.

**Their stop.** After the compositor's glide is cut (two fingers, a key, the pointer leaving), these
scroll views ran on by about 800 points from any stop: sent at once, 100 or 300 ms later, or stamped
ahead. They do not heed the hold event. They go by the speed of the last frames, whatever time passed
since them. With no stop they stood still, but a bare list then stayed "moving" and took the next
click to stop. So each stop to such a client follows eight frames of half a point, forward and back
in turn, stamped 16 ms apart and sent with it. After a cut at 1,400 points a second:

| Before the stop | A scroll view runs on | A bare list moves at a lift |
| --- | --- | --- |
| nothing | 805 | 0 |
| nothing, and no stop either | 24 to 34 | 0, and it takes the next click |
| 6 frames one way, sent with one time | 2,812 | |
| 3 frames one way, stamped 16 ms apart | 69 to 86 | |
| 6 frames one way, stamped 16 ms apart | 0 to 38 | 3 |
| 3 pairs, forward and back | 0 to 11 | 0 |
| **4 pairs, forward and back** | **0** | **0** |

- With the 4 pairs a scroll view moves 1 or 2 points at a lift of fingers at rest, and 25 with
  nothing before the stop: that is the view's own.
- The last stamp, and the stop's, lie 128 ms ahead. A stroke that began 20 ms after such a stop, up or
  down, moved as far as after a plain stop, with no step back; a click sent at once reached the list.

**With it, as built**, for 100 points of a finger: Koko, Marknote, Kongress and Elisa's list of radio
stations move 100 (600 before), our scroll views 100, our bare list 88 as before. A wheel's click is
as before (60 in a scroll view, 72 in a bare list). A flick at 3,000 points a second goes 1,054 in a
scroll view (our apps 1,042), with one glide and no step back.

- A program that puts `Kirigami.WheelHandler` on a list of its own without the desktop style is not
  known by this mark and still goes 6 times too far. No app was seen to do that.
- A program of QML that has Qt Widgets open and none of Quick's controls is still taken for one of
  widgets (6). That is as before, and was seen only in our own small programs.

### Qt's web pages (T1267)

`libQt6WebEngineCore.so` tells a program with web pages. Such a page takes the wheel's angle, as
widgets do, and has no glide of its own. Falkon (widgets) is divided by 6; Angelfish (QML, in KDE's
desktop style) is sent the angle as above. Both move 100 for 100 (600 before), and a flick goes 1,042
and 1,044 (our apps 1,042). Sent a twelfth, as Chromium is, Falkon's page moved 50 for 100.

## GPUI (T2908)

2026-12-31, after the owner's report of the laptop: in Sonora, a music player written with GPUI, a
scroll was too fast and still had inertia. Hosted jobs on arm64 and x86_64 with the same numbers (runs
52946982397 and 52947013365), by `test/toolkits/gpui/run.sh`: a small window with a list, built
with the GPUI that Sonora 0.55.2 pins (their fork, `6dbe4a7`) and with Zed's (`ae35287`, Zed's main
of 2026-12-29), and Sonora's released program itself. Strokes go in as a touchpad's
(`--fingers`, the feel linear).

**What the two GPUIs do** (read in their sources, then measured):

- A finger's `axis` value is multiplied: by **4.5** in Sonora 0.55.2 (3.0 up to 0.55.1; raised
  2026-12-21), by **3.0** in Zed's. `axis_value120` and `axis_discrete` are not read for a finger.
- A wheel goes by `axis_value120`, three lines a click.
- Sonora's fork **glides by itself** after `axis_stop` on Wayland, if the last movements were over
  500 of its pixels a second (111 points a second of the finger) and no more than 40 ms old. Zed's
  has no glide.
- Neither maps a library of a toolkit, so **both were unknown**: the compositor sent the scroll as
  it is and added no glide. There was one glide in Sonora, its own.

Sonora moved for 3.3 s after the lift of the faster flick in the table below. ("Ours" there is the
path of our apps' own curve for the same frames, which the check works out.)

**Sonora's release** (the plain program, 104 MB on arm64) is taken for unknown, as its window says.
It names no toolkit library to open later either. It holds GPUI's source paths, among them
`gpui_platform_linux` and the checkout `gpui-b140c6dfd3c02439/6dbe4a7`.

**What was built** (the coordinator's choice, 2026-12-31): `Toolkit::Gpui`, divided by 3 (Zed's
number) and glided by the compositor, its stop 300 ms after the last movement, so that Sonora's own
glide never starts. A wheel is as before.

| Content's travel, in points | Ours | Sonora 0.55.2, before | after | Zed's, before | after |
| --- | --- | --- | --- | --- | --- |
| A slow stroke of 100 | 100 | 450 | 150 | 300 | 100 |
| A flick of 360 at 3,000 a second | 1,042 | 5,611 | 1,562 | 1,080 | 1,041 |
| A flick of 72 at 600 a second | 152 | 1,671 | 228 | 216 | 152 |
| Three clicks of a wheel | not measured here | 234 | 234 | 234 | 234 |

Sonora goes 1.5 times as far as ours: its own copy makes it 4.5. A row for that is in
[upstream.md](upstream.md).

**How it is told** (`src/gpui.rs`). GPUI is linked into the program and maps no file of its own. Its
panics carry its source paths into the program: `crates/gpui/src`, and `crates/gpui_platform_linux/src`
(`crates/gpui_linux/src` in older ones). A program that holds the first and one of the others is GPUI's.

- Only a program that no mapped file classes is read: its own executable, 256 MB at most, one at a
  time, on a thread of its own. Nothing waits: the first window comes as before (1 ms in the check,
  with a read of 1.5 s under way). The class counts from the client's next stroke.
- The answer is remembered by the file (device, inode, size, both times), 64 of them.
- **How it can be wrong.** A GPUI app whose build strips those paths, or takes GPUI from crates.io
  (there the paths are `gpui-<version>/src`), is not told, and scrolls as before. A program that
  holds both paths as text and is no GPUI app is divided by 3: its finger scroll goes a third as far,
  and nothing else changes.

**The read, timed** (hosted runners, their pages dropped before the cold read; runs 52951866029 and
52951872972):

| | cold | warm |
| --- | --- | --- |
| 117 MB with no mark, read whole, arm64 | 163 ms | 26 ms |
| the same, x86_64 | 42 ms | 18 ms |
| Chromium's program (302 and 348 MB, given up at 256) | 0.58 s | 41 to 60 ms |
| Sonora's program, arm64 (to the second mark) | 171 ms | 17 ms |
| the same, x86_64 | 4 ms | 1 ms |

**Tried on large programs that are not GPUI's** (Fedora 44's): Chromium, Firefox's `libxul.so` and
`omni.ja`, WebKitGTK, Qt's web engine, Blender, Inkscape's and LibreOffice Writer's libraries, rustc's
driver and LLVM, cargo, GCC's compilers, clang's libraries, Go's compiler, Mesa's drivers, ICU's data.
None matched.

Not measured: the Flatpak and AppImage of Sonora, a real touchpad, its own list views.

## wxWidgets (T1881)

2026-12-27, in a hosted job on arm64, with Fedora's wxPython on GTK 3 and small windows of our own.

**Why a slow scroll was lost.** For each movement wxWidgets hands its widgets a whole number, 120 for
a wheel's click, and drops what is behind the point (read in `scroll_event` of
[3.2.8](https://github.com/wxWidgets/wxWidgets/blob/v3.2.8/src/gtk/window.cpp)). GTK 3 makes 12 of
these from each point it is sent. A slow finger's movement, divided as every GTK 3 app's is, came out
as less than one.

**So it gets quarter points**, which are three of them, and what is left goes with the next movement.
One of them is a 12th of a point, which the protocol cannot carry exactly, and wxWidgets would drop it
again.

How far the content went on the screen for 100 points of a finger, in steps of 4, 1, 0.5, 0.25 and
0.1 points a movement:

| | Before | With the quarter points |
| --- | --- | --- |
| A widget that reads the wheel itself (in its own units) | 200, 200, 200, 0, 0 | 213 each time |
| wxWidgets' editor, by three whole lines at a time (57 points) | 57, 114, 114, 0, 0 | 57, 114, 114, 114, 57 |
| wxWidgets' scrolled window, by whole steps of 10 | 50, 60, 50, 50, 60 | the same |
| wxWidgets' own list, by whole rows of 25 | 125, 150, 125, 125, 150 | the same |
| Its text field, which GTK draws | 223 each time | the same |
| A list that GTK draws, by whole rows | 92 each time | the same |
| A plain GTK 3 window | 100 each time | the same |

- **At three quarters of the size** (D235) the distance is divided once more on its way to the app. It
  goes to the nearest number the protocol carries there, where it was cut before. The first two rows
  read 214 each time, and 99 or 148.
- **That helps every GTK app shown so**: the plain GTK 3 window went 100, 100, 98, 97 and 91, and now
  goes 100 each time.
- **Only what a scroll loses is mended**, and only widgets that read the wheel themselves lost any. A
  slow finger moves a widget as far as a fast one now.
- **wxWidgets' list and text field go further than the finger at every speed**: 125 to 150 points and
  223 for its 100, before this change and with it. At three quarters of the size it is 147 (once 168)
  and 223 or 224. That is how far these widgets go for a point, and no fault of the slow scroll. The
  division goes by the window's height (above), and nothing seen from outside tells which widget is
  under the finger.

Not measured: a real touchpad; x86_64; wxWidgets on GTK 4 or Qt.

## Running it

(What these toolkits' windows hold in their first frame is another trial, `first_frame.py` beside this
one: [proposals/first-frame.md](proposals/first-frame.md), T620.)

```sh
sh desktop/compositor/test/toolkits/fetch.sh build/toolkits          # once: about 1 min, 1.4 GB
python3 desktop/compositor/test/toolkits/toolkits.py --root build/toolkits/root \
    [--only gtk4,gtk3,qt-widgets,qt-quick,firefox,chromium,electron] \
    [--cases distance,lift,held,caught,stop-hold-0,...] \
    [--repeat N] [--correct gtk4=2.5 ...] [--firefox-pref K=V] [--chromium-flag F] [--env K=V] \
    [--mapped] [--fingers] [--sandbox]
```

With `--fingers` the scrolls go in as a touchpad's, so the compositor corrects them and glides, and
the cases are `distance`, `own`, `own-slow`, `own-touch`, `own-one`, `own-pointed`, `own-key`,
`own-mouse` and `own-mouse-away`. `brief.py` beside it prints the lines short.

Run it from the repository's root, with the compositor built at `desktop/compositor/target/release/`.
Each case prints one JSON line:

- `sent`: what was sent;
- `during`: the content's travel up to the stop;
- `after`: its travel in the 2.5 s after the stop;
- `follow`: the ratio and the best-fitting delay.

`dialogs.py` beside it asks a third question of the same programs (T664): what their modal dialogs do
once the compositor offers `xdg-foreign` and `xdg-dialog`, in a sandbox too. How to run it is
in its header, its results in [proposals/foreign-dialogs.md](proposals/foreign-dialogs.md), section 8.

It is not in the desktop workflow: 456 MB and about two minutes on every run (the coordinator,
2026-12-22). The workflow runs the `toolkits` and `glides` steps of the headless check, with stand-ins.
This one is run by hand, on a build machine. Run it at a release of one of these toolkits, and with any
change to `src/toolkit.rs`, `src/glide.rs` or how the compositor scrolls other toolkits' windows.

`activation.py` beside it asks another question of the same programs (T511): what each does with the
activation token it is started with. How to run it is in its header, its results in `activation.md`.
