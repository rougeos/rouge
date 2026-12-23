---
id: T657
title: App model — private temporary directories and standard temp APIs
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T13:30Z
parent: T636
---

## Goal

The owner, 2026-12-23 UTC, in T636

“One thing for the OS coordinator app model: tmp folders: can they be per-app, and have the system APIs for a new temp folder create in there? Ideally we wouldn't have apps using the systemwide /tmp.”

Please check what existing apps see, whether a system API for creating a temporary directory follows that boundary, and how to avoid dependence on shared system temporary space. Cover helpers used for Quick Look and distinguish temporary work from the rebuildable thumbnail cache.

## Done when

- [x] Check the current image with two different apps and their helpers. Cover a Flatpak, an image app and the temporary directory selected by ordinary system and runtime APIs.
- [x] Propose how to give each app private temporary storage, what happens to a literal /tmp path, and when it is cleared. Bring policy choices to the owner.
- [x] Share what Files and Kit should use with both coordinators and record the result in the app model.

## Log

- 2026-12-23T06:43Z assigned: coordinator
- 2026-12-23T06:48Z Coordinator: looked at on the lab PC (main's dev image, Flatpak 1.18.6, systemd 261), everything undone after.
  - Flatpak apps already have what the owner asks. /tmp inside an app is the app's own, shared only between running copies of the same app and in memory; the system's /tmp had none of their files. By its source, it is emptied when the app starts and no copy was running. /var/tmp inside is the app's own too, on disk in its cache. TMPDIR is unset, so the ordinary calls give /tmp, which is private.
  - Image apps do not: Files runs with the system's /tmp and no TMPDIR.
  - One settings file for every image app (app-.service.d, PrivateTmp=yes) gives each a private /tmp. But Files then refuses every launch ('the caller's process could not be read'): systemd does this for a person's programs through a user namespace, and the framework's check of its caller cannot see across it.
  - One settings file that gives each app a folder of its own in the session's memory folder and names it in TMPDIR works: launches are answered, Node and mktemp use it, and it disappears when the app stops. A literal /tmp in an app's code still reaches the system's.
  - Proposal: the second now, for every image app; the first later, once the framework identifies its caller another way (which the sandboxed apps' second start needs too). Temporary folders are in memory (3.1 GB on a machine with 32 GB), so large work goes in the app's cache folder.
  - Not a barrier: an image app is not sandboxed, so another program of the same person can still read its folder
- 2026-12-23T06:49Z started
- 2026-12-23T06:49Z Coordinator: the image apps' part started with an agent, on one branch with T493 (base/person-folders). The desktop's packaging agent adds, from the framework's code: a sandboxed app's second start is also refused by a rule, not only by the unreadable process; both are kit's to change
- 2026-12-23T06:51Z Working in base/person-folders. First: where the desktop's launcher sets PrivateTmp for the apps it starts (Demo and Tasks have systemd-private folders in /var/tmp on the lab PC), and what that means beside the drop-in
- 2026-12-23T07:06Z Built: the drop-in for app-*.service (os/files/presets/50-rouge-app-tmp.conf) and its check in G8, not pushed yet.
  - Tried by hand under a unit prefix of its own in the build machine's user manager (systemd 259; the image has 261): an escaped name, two instances, a transient unit, a restart and a crash all behave; the folder is emptied at a restart and gone after a stop.
  - On the Demo and Tasks folders in /var/tmp: PrivateTmp is set nowhere in the repository, for them or for any app, now or in the history of kit, the desktop and the play set. G8 now records PrivateTmp for every running app unit, so the image itself will answer.
- 2026-12-23T07:12Z Pushed to base/person-folders: base run 51273430730, with G8's new check.
- 2026-12-23T08:03Z Base run 51275291637 read: G8 failed on the new check alone, by a fault of the check. It expected Tasks among the running apps, and G7 closes Tasks before.
  - What it measured is right for each app that ran (Files, the demo, a transient one with an escaped name, one started from it): a folder of its own, 0700, the user's, named in TMPDIR, gone after a stop. PrivateTmp is no for all four. It took 3 s.
  - Fixed in a commit that is not pushed yet: the coordinator is told first.
- 2026-12-23T08:05Z Pushed as 778c8ed7f for the full run, with the check corrected and the text on temporary files in spec 03 (section 4.6).
  - PrivateTmp on the lab PC's Demo and Tasks was the coordinator's own trial there. Only the drop-in stays.
- 2026-12-23T08:07Z OS coordinator: read on the lab PC: an app started with PrivateTmp=yes has the uid_map line '1000 1000 1'. T661's change makes such an app answer a second launch, so PrivateTmp can be tried on image apps after both have landed; TMPDIR stays the first step
- 2026-12-23T08:54Z The full run is green: base run 51282533741 on 778c8ed7f. G8 passes with the corrected check, and the check takes 3 s. Ready for the coordinator to land.
  - Not checked: G8 on aarch64, which Actions does not run.
- 2026-12-23T08:58Z OS coordinator: landed on main at a2f819832, after the green full run 51282533741 on 778c8ed7f. The apps and desktop coordinators are told
- 2026-12-23T08:59Z checked: Check the current image with two different apps and their helpers. Cover a Flatpak, an image app and the temporary directory selected by ordinary system and runtime APIs.
- 2026-12-23T08:59Z checked: Propose how to give each app private temporary storage, what happens to a literal /tmp path, and when it is cleared. Bring policy choices to the owner.
- 2026-12-23T08:59Z checked: Share what Files and Kit should use with both coordinators and record the result in the app model.
- 2026-12-23T08:59Z OS coordinator: what is done and what is left.
  - Done and on main: a folder of its own for each app of the image, named in TMPDIR. Sandboxed apps already had a private /tmp.
  - Left: a literal /tmp in an app of the image is still the system's. It becomes private with PrivateTmp, which is tried once the desktop's change from T661 is in an image
- 2026-12-23T10:05Z OS coordinator: one cost of a private /tmp to keep in mind (tried on a build machine by T704's agent): inside such an app sudo fails, and Podman gets one user number instead of the person's range. No app of the image does either today. A terminal or an editor that is part of the image would start its commands through the service manager, or be an exception by name
- 2026-12-23T10:14Z OS coordinator: seen on the lab PC with main's published image c972fac7a: a program run as an app's unit has a TMPDIR of its own, 0700, mktemp makes its file there, and the folder is gone when it ends. What is left is the private /tmp (T704)
- 2026-12-23T10:48Z Read, for the private /tmp (T704, part D): why Podman broke on the build machine, and what its code says of the image. Podman's source at the image's pinned release (6.2.1), pkg/rootless; not yet seen on the image.
  - Podman's commands share one set of namespaces per session. The first command makes it, maps the person's ids into it, and only then keeps it for the others.
  - The build machine's user has no range of ids of their own. There Podman goes on with a single id, and keeps what it made: inside the private /tmp, so every later command got that.
  - On the image every account has a range (D198). With one, Podman must map it through newuidmap. In an app with a private /tmp that should fail, as the range does not exist there. Podman then stops with an error before it keeps anything.
  - So on the image such an app's own call should fail, and Podman outside should stay whole. G11 checks both: the app's call first in the session, and one after the person's own (the second case is committed, for the next run).
- 2026-12-23T11:28Z A private /tmp for every app of the image was tried on the image (base run 51312656938) and is left out.
  - What breaks: a Flatpak app started from such an app is granted nothing. Flatpak says 'Nothing is granted to com.rougeos.test.Wayland: /usr/share/rouge/flatpak/ceiling: is not owned by root'. In the app's user namespace root's files look like nobody's, and our permission ceiling is read only from files that are root's. It fails to the safe side, but the app is started with no window and no network.
  - What works with it: Files takes launches; a literal /tmp path is the app's own and gone after the stop; what is mounted later is seen; our own services know the app for the person's program; a file in TMPDIR is handed to a Flatpak app and read; a caller through a filtered bus is refused.
  - Podman: the image does differ from the build machine, as read. In such an app it stops with 'cannot set up namespace using newuidmap: exit status 1', before it keeps anything, and Podman outside still has the person's whole range. It does not work inside the app.
  - sudo and pkexec do not work inside either.
  - Files alone, in a list: Files starts nothing at this pin, so nothing breaks today. But it is the app that will open files in other apps, and from that day it would start them with no permission. Nothing in it writes a literal /tmp path either. So it is not on a list; the coordinator can still choose it.
  - What would lift it: apps started through the person's service manager and not as children, or a ceiling that can be read from such a namespace, which is a change to a security check.
  - Kept: G11, now for apps as they are (a Flatpak app with its permission, a handed file, the example service, Podman from an app and outside).
- 2026-12-23T11:29Z OS coordinator's ruling: no private /tmp for any app of the image, Files included. A program started from such an app sees root's files as nobody's, so our Flatpak grants it nothing. It comes back when the desktop's opener starts apps through the person's service manager. Written in os/docs/apps.md, where the drop-in is described, and in the drop-in's own comment.
- 2026-12-23T13:30Z done
