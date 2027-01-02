# X11 apps: an X server for each

Each start of an X11 app has its own Xwayland and xwayland-satellite, which end with it (D118, D196; task T919). The design is the desktop's (`desktop/compositor/docs/proposals/x11-apps.md`). This page is the base's half, and the contract our Flatpak has to meet.

**In the image.** `rouge/xwayland-satellite.bst` (the program, with one change of its project's that is not merged: os/patches/xwayland-satellite/; the project's own tests are not in the image's build, and `os/tests/satellite-upstream.sh` runs them at each move of the pin or of a patch) beside freedesktop-sdk's Xwayland. `services/x11/x11.bst` (TEST and dev images until both outside readings are done): the templates `rouge-x11@.socket` and `rouge-x11@.service` of the person's service manager, and `context-check`. Nothing enables or starts them: with no app asking there is no process and no socket. No `DISPLAY` is in the session.

## The contract

Our Flatpak does this (patch `0020`). An app may use X11 when what it is
given, after every layer and the ceiling, holds the socket `x11`, or
`fallback-x11` and not `wayland`. An app given `wayland` and `fallback-x11`
gets no X11. A no to `x11` from any layer (an override, the command line, the
ceiling) takes `fallback-x11` away too. The X server of whoever runs `flatpak`
is never given.

An app that is not given the graphics card (`dri`, or `all`) gets a server
without it: `rouge-x11-nocard@`, the same units with no device of the card's,
which the element makes from the others, with one line more: only Mesa's EGL is
read, since NVIDIA's ends Xwayland at its start when it finds no device. Its
server draws in software: the app
has no direct rendering through X (GLX, hardware video decoding), which it could
not use without the card in its own sandbox, and the server draws what X itself
is asked to draw on the processor too. Below, `rouge-x11@` stands for either.
`ipc` stays refused: X11's shared memory of the old kind then fails for the
app, which draws the slower way; a toolkit that passes the memory as a file
descriptor keeps the fast one. A sub-sandbox of an app is a start of its
own, so it has a server of its own.

The app's scope is `app-flatpak-<id>-<n>.scope` (every `-` of the id written `\x2d`), as Flatpak makes it. `K` is that name without `app-flatpak-` and `.scope`.

X11 is offered only when Flatpak itself created this start's scope: on "exists already" or any failure there, no X11. Before anything is made, the path `$XDG_RUNTIME_DIR/rouge-x11/K/X0` must be at most 107 bytes (a socket's limit); longer, no X11. With a four-digit user id that leaves `K` 79 bytes, and each `-` of the app id takes 4 of them.

Then, before the app starts:

1. Make `$XDG_RUNTIME_DIR/rouge-x11/` (mode 0700; it may be there) and `.../K/` (mode 0700), **exclusively**. When `K/` is there already: no X11, and nothing is removed.
2. Make a security context for this start and bind its listening socket as `wayland` in `K/`, relative to that folder, so that the path's length does not count: engine `org.flatpak`, the app id, the instance id; `close_fd` is the sandbox's sync descriptor. It must be the socket itself (or a hard link to it): the server's unit sees nothing else of the runtime folder, so a symbolic link leads nowhere. An app that also speaks Wayland keeps its own socket elsewhere: `K/wayland` is never its only one. An app with X11 and no Wayland permission gets a context for this alone.
3. Start `rouge-x11@K.socket` in the person's service manager and wait for the job.
4. Give the sandbox a folder of its own at `/tmp/.X11-unix`, whatever it may otherwise see of `/tmp`, with `.../K/X0` in it, read-only, and set `DISPLAY=:0`. No authority file and no `XAUTHORITY` (the server runs with `-ac`).

The service manager has 10 seconds over all of this (the connection, the
calls, the jobs and the stop after a failure); a connection that it closes ends
the wait at once. Flatpak finds the folder and the manager under
`/run/user/<uid>`, which is `$XDG_RUNTIME_DIR` and the units' `%t` on this
system, and takes no variable's word for it.

**Without X11** (a rule above, or a failed step): the app starts with `DISPLAY` and `XAUTHORITY` unset and nothing at `/tmp/.X11-unix`, and the log says why. It never gets a shared server. Only what this start made is removed, and once the socket unit was asked for, in this order: stop it, wait until it has stopped, then remove `K/`. `K/` is removed even when the manager did not stop the unit: a start still waiting then finds no security context and fails.

**What is promised at a start** is that the socket is there. The server itself starts at the first connection; when that fails, the app gets a refused connection and the unit's journal says why. One start gets one server: after it has ended, the socket closes at the next connection and stays closed. The end of the scope stops the socket and the server and removes the folder; a socket that is stopped takes its server with it (`PartOf=`). `context-check` refuses a connection that is offered `wp_security_context_manager_` of any version, which ours offers to the person's programs and to no app.

## Drag and drop

Into an X11 app from a Wayland one: yes, by the patches, always as a copy. Out of an X11 app: nothing yet (the owner's answer).

**Nothing is read before the drop.** What the X app asks of `XdndSelection` while the drag is over it is remembered and not answered, with no clock: 64 requests, as many as our compositor holds; one more is refused at once (property `None`), and of two into one property the older one is. A request while no window under the drag takes one is refused too. At the drop the source is read and the answers are given, then `XdndDrop` is sent, so that an app which only uses what has come by then has it (winit 0.30 does that). What is asked after the drop is answered as it comes. When the drag leaves the window, is cancelled or its source ends, each remembered request is refused. This holds whether or not the compositor holds reads itself.

**A window that says yes only after it has read** is served: while a read of its is held, the Wayland side is told that the drag is accepted, as a copy, so that there can be a drop. At the drop the reads are answered; once the window has not asked for a tenth of a second, one more `XdndPosition` is sent, and again after each no: a yes gives `XdndDrop`; ten noes, or 2 seconds with neither a yes nor a read (12 after the drop at most), give `XdndLeave`, the offer is destroyed unfinished and the source is told that the drag was cancelled. Chromium 159 on X11 takes a file this way (tried with the tests' own compositor and with ours); it reads every type before its first `XdndStatus`, and that status comes before its page has answered. A window that had said yes gets `XdndDrop` at once, and one that says no and asks for nothing is no drop, as ever. **The price:** over a window with a held read the pointer says that it can be dropped, also when the window refuses after the drop.

An app that waits in place for its read (Qt's `urls()` called while the drag is over it) still waits until its own limit.

After the drop, a source that sends nothing for 2 seconds gives a refused request, never part of the data; the rest of that drag's data is then refused without waiting. The reads of one drag have 10 seconds together, in which the program does nothing else; when they are used up, the rest is refused. One read takes 256 MiB at most, and so do all the pieces kept together; past it the request is refused. Data too large for one request goes in pieces (INCR); a drop that is turned down takes its pieces with it. An `XdndFinished` that says no (version 5) leaves the offer unfinished, as does none within 60 seconds of `XdndDrop` and of the window's last read. Each drag has a source window of its own. The clipboard, from Wayland into X, is read under the same 256 MiB and 30 seconds, and gives nothing rather than a part. The types the source offers reach the X app, the document portal's among them. Tried with GTK 3 outside a sandbox: a receiver with GTK's usual file targets takes `text/uri-list`, a path on the host, which a sandboxed app opens only if its sandbox has that path; one that takes only `application/vnd.portal.filetransfer` gets the files through the portal, which is what a sandbox needs. Which of the two a toolkit picks inside a Flatpak is not tried (item 3).

## What the unit closes

The two programs run as the person, in `app.slice`, with no network (so an abstract socket of theirs is out of an app's reach), their own `/tmp` (in memory), IPC and kernel keyring, their own process numbers, no control groups, `/mnt` or `/media` to see, empty `/run`, `/var` and homes but for the start's folder, a `/dev` with the graphics devices only (none in `rouge-x11-nocard@`), no new privileges and a system-call filter. `MemoryDenyWriteExecute=` is left out for Mesa. A program of the person's can reach the socket; it protects nothing against those (D183).

The tests are X1 to X3 (`os/tests/x11-guest.py`), in which the guest plays
Flatpak's part, and X4, in which our Flatpak starts apps of the tests' own
repository.
