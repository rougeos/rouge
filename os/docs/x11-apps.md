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

Into an X11 app from a Wayland one: yes, by the patch, always as a copy. Out of an X11 app: nothing yet (the owner's answer). 20 MB of text is refused while the source is told that it was copied; a source that never answers gives an empty drop after about 2 seconds. The types the source offers reach the X app, the document portal's among them. Tried with GTK 3 outside a sandbox: a receiver with GTK's usual file targets takes `text/uri-list`, a path on the host, which a sandboxed app opens only if its sandbox has that path; one that takes only `application/vnd.portal.filetransfer` gets the files through the portal, which is what a sandbox needs. Which of the two a toolkit picks inside a Flatpak is not tried (item 3).

## What the unit closes

The two programs run as the person, in `app.slice`, with no network (so an abstract socket of theirs is out of an app's reach), their own `/tmp` (in memory), IPC and kernel keyring, their own process numbers, no control groups, `/mnt` or `/media` to see, empty `/run`, `/var` and homes but for the start's folder, a `/dev` with the graphics devices only (none in `rouge-x11-nocard@`), no new privileges and a system-call filter. `MemoryDenyWriteExecute=` is left out for Mesa. A program of the person's can reach the socket; it protects nothing against those (D183).

The tests are X1 to X3 (`os/tests/x11-guest.py`), in which the guest plays
Flatpak's part, and X4, in which our Flatpak starts apps of the tests' own
repository.
