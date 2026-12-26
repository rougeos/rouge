# X11 apps: an X server for each

Each start of an X11 app has its own Xwayland and xwayland-satellite, which end with it (D118, D196; task T919). The design is the desktop's (`desktop/compositor/docs/proposals/x11-apps.md`). This page is the base's half, and the contract our Flatpak has to meet.

**In the image.** `rouge/xwayland-satellite.bst` (the program, with one change of its project's that is not merged: os/patches/xwayland-satellite/) beside freedesktop-sdk's Xwayland. `services/x11/x11.bst` (TEST and dev images until both outside readings are done): the templates `rouge-x11@.socket` and `rouge-x11@.service` of the person's service manager, and `context-check`. Nothing enables or starts them: with no app asking there is no process and no socket. No `DISPLAY` is in the session.

## The contract

The app's scope is `app-flatpak-<id>-<n>.scope` (every `-` of the id written `\x2d`), as Flatpak makes it. `K` is that name without `app-flatpak-` and `.scope`. For an app that may use X11, after its scope exists and before the app starts:

1. Make `$XDG_RUNTIME_DIR/rouge-x11/` and `$XDG_RUNTIME_DIR/rouge-x11/K/`, mode 0700.
2. Make a security context for this start and bind its listening socket at `.../K/wayland`: engine `org.flatpak`, the app id, the instance id; `close_fd` is the sandbox's sync descriptor. It must be the socket itself (or a hard link to it): the server's unit sees nothing else of the runtime folder, so a symbolic link leads nowhere. An app with X11 and no Wayland permission gets a context for this alone.
3. Start `rouge-x11@K.socket` in the person's service manager and wait for the job.
4. Give the sandbox `.../K/X0` as `/tmp/.X11-unix/X0` and set `DISPLAY=:0`. No authority file (the server runs with `-ac`: the socket file's permissions are the control), no `XAUTHORITY`, nothing of the host's `/tmp/.X11-unix`.

If a step fails, the app starts without X11, the log says why, and Flatpak removes `.../K/`. It never gets a shared server. There is nothing to clean up otherwise: the end of the scope stops the socket and the server and removes the folder.

**What follows.** The first connection to `X0` starts the server. One start gets one server: after it has ended, the socket closes at the next connection and stays closed. `context-check` refuses a connection that is offered `wp_security_context_manager_v1`, which ours offers to the person's programs and to no app.

**A limit.** A socket's path holds 107 bytes, so with a four-digit user id `K` may be 79: an app id of about 70 characters. A longer one gets no X11.

## Drag and drop

Into an X11 app from a Wayland one: yes, by the patch, always as a copy. Out of an X11 app: nothing yet (the owner's answer). 20 MB of text is refused while the source is told that it was copied; a source that never answers gives an empty drop after about 2 seconds. The types the source offers reach the X app, the document portal's among them. Tried with GTK 3 outside a sandbox: a receiver with GTK's usual file targets takes `text/uri-list`, a path on the host, which a sandboxed app opens only if its sandbox has that path; one that takes only `application/vnd.portal.filetransfer` gets the files through the portal, which is what a sandbox needs. Which of the two a toolkit picks inside a Flatpak is not tried (item 3).

## What the unit closes

The two programs run as the person, in `app.slice`, with no network (so an abstract socket of theirs is out of an app's reach), their own `/tmp` and IPC, their own process numbers, empty `/run`, `/var` and homes but for the start's folder, a `/dev` with the graphics devices only, no new privileges and a system-call filter. `MemoryDenyWriteExecute=` is left out for Mesa. A program of the person's can reach the socket; it protects nothing against those (D183).

The test is X1 to X3 (`os/tests/x11-guest.py`), in which the guest plays Flatpak's part.
