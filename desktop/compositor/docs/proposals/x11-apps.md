# X11 apps: one X server for each (T346)

A design, nothing built. The owner has decided that X11 apps run (D118), by the first release (D190), and each on an X
server of its own (D196: "One per app."). This page says how.

Each fact is marked. **Run**: seen on 2026-12-23 under our compositor without a screen (a build of the day before), with Xwayland 24.1.15 (the
image's version) and xwayland-satellite 0.8.3, both Fedora's builds, on aarch64 with **no graphics card**, outside
Flatpak. **Read**: in public documentation, or in Smithay at our pin. **Told**: by the OS or the Flatpak coordinator.
What has no mark is the proposal.

## 1. The proposal in short

- **Each start of an X11 app gets a pair of small programs of its own:** Xwayland, and a window manager beside it that
  turns its windows into ordinary Wayland windows. The window manager is **xwayland-satellite**, which D118's spec names.
- **The pair reaches the compositor through the app's own security context.** To the compositor its windows are the
  app's Wayland windows. Frames, focus, scale, the clipboard and the rules for apps apply with no second set of code.
- **Flatpak arranges it, the service manager starts it,** at the app's first X11 connection. The compositor starts
  nothing, and no X11 code is in it.
- **It costs** about 13 MB for each further app, and about 0.07 s once per start (run; section 4).
- **One thing is missing: drags** between an X11 app and any other app. The satellite does not carry them (section 5).
  That work decides the date.

## 2. Who speaks for the X server: two ways

X11 needs a window manager. Either Smithay's, inside our compositor, or a program beside each server.

| | Smithay's, in the compositor | A satellite beside each server |
| --- | --- | --- |
| D118: "a separate process, outside the compositor" | The server is outside. The X11 code, about 7,500 lines, is inside (read) | Kept |
| A fault in the X11 code | Takes the session down | Takes one app's windows down (run) |
| A server that is slow to answer | The library waits for its answers on the compositor's own loop, in 17 places (read) | Only that app waits |
| A server of its own for each app | Several window managers at once are possible. But the library only accepts a server it started as its own child, and looks for a free display among 33 (read). We would change the library | Nothing to change |
| Our frames, window alignment, stuck-app sign, scale | Written again for a second kind of window | They apply as they are (frames: run) |
| Clipboard | In the library (read) | Works (run) |
| Drags | In the library, both ways (read) | **Missing** |
| Menus and windows an app places itself | Exact: we know X11's coordinates | Translated to Wayland popups. Fractional scales have open faults (read) |
| Upkeep | Ours, with the library | A project of few people, in the middle of a rewrite (read) |

**The satellite is proposed.** It is what D118 describes, and it makes "one per app" simple: one more process, one more
Wayland client.

The rest of this page (the socket, the unit, the lifetime, the permission) is the same either way. If the satellite
fails on real apps (section 9, step 3), the window manager can be replaced and the rest kept.

## 3. How an app gets its server

An app is an X11 app when its Flatpak permissions ask for X11 and our ceiling grants it. Nothing is guessed from what it
does. An app that also speaks Wayland and only falls back to X11 gets no server in our session.

1. **Flatpak** (a patch of ours, beside the place where it asks for the Wayland security context) makes a folder for this
   start under `XDG_RUNTIME_DIR`, mode 0700, and has the service manager listen on a socket in it.
2. **Inside the sandbox** that socket appears as `/tmp/.X11-unix/X0`, and `DISPLAY` is `:0`. Every app sees display 0, its
   own. This works with GTK 3 (run).
3. **At the first connection** the service manager starts the unit: the satellite, handed the listening socket
   (`-listenfd`), which starts Xwayland. An app that never uses X11 costs nothing.
4. **The unit's Wayland connection goes through the app's security context.** The compositor then knows its windows by the
   app id and instance that Flatpak gave, whatever the app claims. An app with X11 but no Wayland permission needs a
   context made for this alone.

**The rules**

- **No abstract socket.** An app with network access shares the host's network namespace, where abstract sockets live, so
  it could reach another app's server (told, and read). In the trial there was none (run).
- **No security context, no server.** The unit itself checks for it and does not start without it. Falling back to the
  session's own Wayland socket would make an X11 app one of the person's own programs (the OS coordinator's point).
- **No server, no X11.** If any step fails, the app starts without X11 and the log says why. It never gets a shared server.
- **No `DISPLAY` in the session's environment.** [Spec 34](../../../../specs/34-session.md) section 4, point 5 expects one, for
  a shared server. The OS coordinator changes it when this design is accepted.
- **No authority file.** Without one, Xwayland lets in any process of the same user that reaches the socket. With one, it
  refuses those without the cookie (both run). Other apps cannot reach the socket, as it is not in their sandbox. The
  person's own programs could read the cookie as easily as the socket, so it would protect nothing (D183).

**A start is one server.** A second copy of an app started on its own gets its own server. Not settled: a sandbox that an app
starts for a part of itself, through Flatpak's portal, should share its parent's server. How is to be tried with a
Chromium-based app.

### What ends what

| What happens | Then |
| --- | --- |
| The app ends | Its scope ends, and the unit, bound to that scope (`BindsTo=` and `After=`), is stopped. The binding is needed: left alone, the pair stays (run) |
| Xwayland dies | The satellite and the app both ended, and the windows went. The other apps and the compositor went on (run) |
| The satellite dies | The same, expected and not run |
| The compositor dies | The pair loses its connection and ends, and so does the app, as Wayland apps do. Not run |
| Memory runs out | The unit is in `app.slice`, so the memory killer may take it, and never the desktop for it |

The unit is not restarted by itself, since the app has lost its windows by then.

## 4. What it costs

Run, medians of 6 to 8. The machine was shared, so times are rough. Memory is each process's share (PSS).

| | Measured |
| --- | --- |
| From starting the pair to the first answer an app gets | 72 ms (57 to 99; the very first 374) |
| The same for Xwayland alone | 9 ms, so most of it is the satellite's start |
| A small GTK 3 window, from the app's start, its server already up | 100 ms |
| The same, the pair started in the same moment | 150 ms |
| The same window on Wayland, without X11 | 159 ms |
| Memory, one app | Xwayland 42 MB, satellite 7 MB |
| Memory, ten apps, each | Xwayland 14 MB, satellite 3 MB |
| What each further app adds | about 13 MB (10 and 3) |
| Memory added to the compositor | none seen |

**Not known, and likely to be more:** with a graphics card, Xwayland also loads the graphics driver, which costs memory and
time in every server. It has to be measured on our image, on x86_64: on the lab PC with Nvidia's driver and with Mesa,
for one, two and five apps.

## 5. What crosses between apps

Two X11 apps on two servers know nothing of each other. The first server's list of windows held only its own (run). All
that crosses goes through the compositor, by the rules for Wayland apps.

| | Today, with the satellite |
| --- | --- |
| Copy and paste, X11 to X11 on another server | Works (run) |
| Copy and paste with a Wayland app | Works both ways (run) |
| Drag inside one X11 app | Works (run) |
| Drag from a Wayland app into an X11 app | **Does nothing** (run) |
| Drag from an X11 app to any other app | **Does nothing**, to a Wayland app or to another X11 app (run) |

- **What the owner decides on reading the clipboard (T781) must hold here too.** The satellite asks for the contents on the
  app's behalf. Whether it asks only when the app does is to be measured in T781.
- **The drags were tried with GTK 3 apps.** Each began, and the other window was never told. Dragging inside each app worked in the
  same run.
- **They are known to be missing** in the satellite: its issue 133, open since March 2025. A proposed change (534) adds one
  direction, from Wayland to X11, always as a copy. It is not merged, and we have not tried it.
- **The first direction matters most.** A video editor's person drags files in from Files. Two X11 apps on two servers need
  both directions, where on other desktops a shared server gives it for free. This is a real cost of one server each.

## 6. How the window looks

**Name and icon.** The window's title is the app's own. The app's name and icon come from its desktop entry, found by the
sandbox's app id, as for Wayland apps. The X11 window class arrives as the window's claimed app id (run: `Anna`) and counts
only for a program with no sandbox. So the editor needs no `StartupWMClass`, although its class is expected to differ
from its id (told). The icon an X11 window carries is not used.

**Frame.** Ours, as X11 apps rarely draw their own (run, with GTK 3).

**Activation.** [activation.md](../activation.md) says that all X11 apps reach us as one client, so one could take the
keyboard from another. With a server each, that is no longer so, and the same rule holds for all. That page is to be
corrected when this is built.

**A stuck app.** The satellite answers the compositor's ping, not the app behind it, so a stuck X11 app is expected not to be
darkened. To be tried. X11 has a ping of its own that the satellite would have to pass on.

**Scale.** D208 stands: X11 apps get real pixels and scale themselves, and a switch per app has the compositor do it.

- **At scale 2** a GTK 3 window came out sharp and at its right size (run).
- **At 1.5** its text was right and its controls came out at two thirds of their size (run). GTK on X11 scales controls only by
  whole numbers.
- **One server per app makes a true per-app scale possible.** Each pair can be told its own scale by the compositor. D208
  accepted "one scale for all X11 apps" as a cost, and it falls away. The per-app switch becomes: tell this pair 1, and
  enlarge.
- **On two screens of different density** the satellite takes the smaller scale for all its windows (read).

**GTK apps at three quarters (T761).** If the owner says yes, a GTK app on X11 is treated as GTK 3 is there: told a **whole**
scale, and shrunk by the compositor. Told 1.5 on a screen at 2, it would have the fault above. Few should need it, since GTK
apps speak Wayland by themselves.

**Cursors.** X11 programs send pictures, and we recognize those of our own theme (D218).

- **GTK 3 at scales 1, 1.5, 2 and 3:** its pointer and text cursors were recognized and drawn as ours, with the cursor size set to
  24 (run). GTK multiplies that size by itself. Told the size already multiplied (36, 48, 72), it was not recognized (run).
- **Programs that do not multiply** (plain X11, perhaps Qt) are not tried. They may need the other size, and one setting must serve
  both.
- **The app must find our theme:** its name, and its folder, inside the sandbox. In the trial they were given by environment
  variables.
- An app's own cursors (an editor's trim tools) are drawn as sent.

## 7. What the OS side builds

| Piece | What it needs |
| --- | --- |
| **Xwayland** | Nothing new: 24.1.15 is on the image, unpatched, with `xkbcomp` and the keyboard data (told) |
| Its options | `-rootless`, and the socket by `-listenfd`. **Never `-enable-ei-portal`:** it turns X11's fake input into the portal's, which reaches past the app's own server. The satellite does not pass it (run) |
| **xwayland-satellite** | A new element: 0.8.3, MPL-2.0, Rust. It needs `libxcb`, `xcb-util-cursor`, and `clang` to build. Our drag work is carried as a patch file, and goes on the list of patches to report |
| **The Flatpak patch** | Section 3, steps 1, 2 and 4. The app's scope first, then the socket, since the unit is bound to the scope. It only starts the socket unit, so it stays small. When it works, the ceiling is opened for X11, which the OS coordinator does with no new question (told) |
| **The units** | A socket and a service for each start, in `app.slice`, bound to the app's scope. Both are template files in the image (`rouge-x11@NAME`), so that their sandbox can be read and checked there. With the scope's name as NAME, the binding needs nothing more: to be tried. Not a child of the compositor, whose memory is protected |
| **The service's sandbox** | No network, no home folder, a read-only system, a private `/tmp`, no new privileges, a filter on system calls. A list of allowed devices does not work in a person's service manager, so a private `/dev` with the graphics nodes only (told) |

**Try first:** whether Xwayland draws with the graphics card inside that sandbox, with Mesa and with Nvidia.

**Shared memory.** Many X11 apps ask for the host's IPC namespace, to share pictures with the server. Our ceiling does not
grant it, and need not: a GTK 3 app in a namespace of its own opened its window all the same (run). Whether drawing gets slower
in an app that does not use the graphics card is to be measured.

**What the compositor needs:** the scale for each pair, and a way to know that a window is an X11 one, for the switch that only
X11 apps have. The connecting process's unit name says it, and an app cannot forge it from inside its sandbox.

## 8. What a hostile X11 app can still reach

| It can | It cannot |
| --- | --- |
| Do anything to **its own** windows and server: read its keys, fake input, take pictures | List, read or draw on another app's windows, or send them input. They are not on its server |
| See keys while its window has the keyboard, like any app | See keys meant for another app. Of eight presses, each reached only the window in front (run) |
| Read the clipboard while it is in front, until T781 | Read it from behind |
| Learn the screen's size and scale | See the screen |
| Attack **Xwayland and the satellite**, two programs outside its sandbox | Gain more by it than the unit has: no network, no files, and a compositor connection with the app's own rights |
| Attack the graphics driver, which the graphics permission already allows | |

- **What was tried of this table:** the list of windows and the keys. An app that tries on purpose to read or send across is the
  check of step 1 below.
- **The largest new surface is Xwayland itself.** It is a large C program, outside the app's sandbox and fed by the app. So the
  unit's sandbox (section 7) is part of the protection, not an extra. It must be in the first version.
- **The two outside readings** (T346) should be given the Flatpak patch, the units and our patch of the satellite.
- **X11 programs with no sandbox** (the person's own) are not covered by any of this, and can already read what the person can
  (D183).

## 9. Order of work

1. **One app on one server, on the image** (OS and Kit): the element, the Flatpak patch, the units with their sandbox. A check with
   two apps: neither can list, read or send keys to the other; copy and paste works; no abstract socket; no server without a security context; ends as in section 3.
2. **Drags** (Kit), from Wayland into X11 first, then out of it.
3. **The video editor on the lab PC** (Flatpak coordinator): its menus, its inner drags, its second screen, scale 1.5, memory and
   start time. Its menu and dragging faults with the satellite are closed upstream (issues 307 and 325, read), not tried by us.
   **This is where the satellite is kept or replaced.**
4. **Scale, cursors, the switch in the system menu** (Kit).

## 10. Questions

**For the owner**

1. **May the first release ship with drags into X11 apps only?** Dropping a file on the video editor would work. Dragging
   something out of an X11 app into another app would come later. Recommended: yes.
2. **X11 programs with no sandbox** (started from a terminal, or in a dev container): in the first release, none. A server for each
   dev container would come next, the same way. Recommended: yes, as the image has no such program.

3. **The license of our changes to the satellite.** It is MPL-2.0, and changes to its files stay under that license, in a repository
   that is MIT (D122). The OS coordinator has asked the owner, together with the same question for our Flatpak patches. Until the
   answer, the satellite is tried only as it is released, and no patch to it is pushed.

**For the kit coordinator**

4. The satellite, or Smithay's window manager in the compositor (section 2).
