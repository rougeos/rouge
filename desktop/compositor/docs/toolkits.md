# Other toolkits under our compositor: the glide and the scroll distance

Stage 2 of the touchpad pipeline (T479; `docs/proposals/touchpad.md`, section 7.4; D222). It is a
test only, before anything is built on it. Two questions:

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
| Qt 6 | 6.11.3 (PyQt6 6.11.0), Widgets and Quick |
| Firefox | 162.0 |
| Chromium | 159.0.8154.107 |

What a person runs can differ:

- Apps from Flathub carry the GNOME and KDE runtimes' own GTK and Qt. Those can be a minor version
  away from Fedora's. None of this was run on a Flatpak runtime.
- The browsers on Flathub are the vendors' own builds of the same engines.
- Electron is taken to be Chromium. It was not run.
- GTK 3 and libadwaita's swipes were not run.

The cost of the check, measured:

- The packages: 456 MB downloaded in about 50 s, 1.4 GB unpacked.
- A window starts in 1.6 s (GTK, Qt) to 3 s (Firefox).
- One toolkit with three cases takes 13 to 15 s.

## The distance

The content's travel for 100 points of finger movement, sent slowly (25 frames of 4 points, then a
quiet gap, then the stop):

| Toolkit | Points per protocol point | As a wheel's high-resolution value is added | As the `continuous` source |
| --- | --- | --- | --- |
| Our apps (T369) | 1 | | |
| GTK 4 | 2.5 | 4.2 | 2.5 |
| Qt Widgets, a scroll area | 6 | 4 | 6 |
| Qt Widgets, a list (rows of 17 points) | 5.1, by whole rows | | |
| Qt Quick | 1, after the first three frames of each stroke, which it drops | 1 | 1.6 (animated) |
| Firefox | 4 | 4 | 11.4 |
| Chromium | 12 | 8 | 12 |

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

**So, at a catch, our glide must stop its frames and wait 300 ms before the stop**, and need
send nothing else. That 300 ms is also how much later every app sees the stop: its scroll bar
fades and its edge returns that much later. Not tried: a client busy in its main thread during
the glide.

## Making the distances agree: the solutions tried

| Solution | What it fixes | What it breaks or leaves | What it costs to keep |
| --- | --- | --- | --- |
| **A correction by the compositor, by toolkit**: finger values divided by the toolkit's factor for that client | Tried with 100 points sent: GTK 4, Qt Widgets' scroll area, Firefox and Chromium each moved 100 points, within 0.2%. Qt Widgets keeps the fractions. It reaches every app, Flatpak included, with nothing changed in the app. | Qt Widgets has no single factor: 2 × the app's wheel lines × the widget's step (6 for a scroll area, 5.1 by whole rows for a list). GTK 3 depends on the page's size. A process that mixes toolkits gets one factor for all: a Qt app with a web view, a GTK app with WebKitGTK. An unknown toolkit gets none. | A table of about five factors, checked at each toolkit release by this check. How the toolkit is known (below). |
| **How the toolkit is known**, without a list of apps | From the client's pid (the socket's credentials), the libraries its process maps: `libgtk-4`, `libQt6Widgets` or `libQt6Quick`, `libxul`, the Chromium binary. Right for all five here. The browsers also map GTK 3, so a browser's library wins. | Not tried inside a Flatpak sandbox, whose process the compositor would have to read the same way. A toolkit's library name can change. | Reading a file at a client's start. |
| **A client that maps none of them** | | It gets the protocol's plain values, as every client does today. | |
| **The high-resolution value** (`axis_value120`) on finger frames | Nothing. | It changes GTK 4 (2.5 → 4.2), Qt Widgets (6 → 4) and Chromium (12 → 8), and the protocol gives it to wheels only. | |
| **A setting the toolkit reads** | Firefox: `mousewheel.default.delta_multiplier_y` 25 gives exactly 1, and `apz.gtk.kinetic_scroll.enabled` false removes its own glide (6,000 → 120 points, and none with the multiplier). Chromium: `--enable-features=WaylandUnscaledTouchpadScrolling` gives 2.5 instead of 12; its glide stays. Qt Widgets: the app's wheel lines (1 gives 2). | GTK 4 has none (its factor is a constant in its code, read for the proposal). The `apz.gtk.pangesture.*` prefs did not change Firefox's factor. A setting reaches only the apps we ship or configure (our own browser, D69), not one a person installs into its own profile. | One default per app we ship. |
| **A patch we carry** | Any factor, in the toolkit. | A patch to GTK or Qt reaches only apps on our base's libraries; Flatpak apps carry their runtime's own. Chromium cannot be built on the owner's machine (AGENTS.md). | A rebase at each release of each toolkit. Not tried. |

## Knowing a sandboxed app's toolkit

This is argued from the kernel's and Flatpak's documentation. It was not tried.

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

## Running it

```sh
sh desktop/compositor/test/toolkits/fetch.sh build/toolkits          # once: about 1 min, 1.4 GB
python3 desktop/compositor/test/toolkits/toolkits.py --root build/toolkits/root \
    [--only gtk4,qt-widgets,qt-quick,firefox,chromium] [--cases distance,lift,held,caught,...] \
    [--repeat N] [--correct gtk4=2.5 ...] [--firefox-pref K=V] [--chromium-flag F] [--env K=V]
```

Run it from the repository's root, with the compositor built at `desktop/compositor/target/release/`.
Each case prints one JSON line:

- `sent`: what was sent;
- `during`: the content's travel up to the stop;
- `after`: its travel in the 2.5 s after the stop;
- `follow`: the ratio and the best-fitting delay.

It is not in the desktop workflow: 456 MB and about two minutes on every run, for a path nothing is
built on yet (the coordinator, 2026-12-22). It is run by hand, on the remote build machine
(`kit/tests/tools/remote`). Run it at a release of one of these toolkits, and with any change to
how the compositor scrolls other toolkits' windows (the touchpad work's stage 3 and later).

`activation.py` beside it asks another question of the same programs (T511): what each does with the
activation token it is started with. How to run it is in its header, its results in `activation.md`.
