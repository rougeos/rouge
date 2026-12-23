---
id: T657
title: App model — private temporary directories and standard temp APIs
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T07:12Z
parent: T636
---

## Goal

The owner, 2026-12-23 UTC, in T636

“One thing for the OS coordinator app model: tmp folders: can they be per-app, and have the system APIs for a new temp folder create in there? Ideally we wouldn't have apps using the systemwide /tmp.”

Please check what existing apps see, whether a system API for creating a temporary directory follows that boundary, and how to avoid dependence on shared system temporary space. Cover helpers used for Quick Look and distinguish temporary work from the rebuildable thumbnail cache.

## Done when

- [ ] Check the current image with two different apps and their helpers. Cover a Flatpak, an image app and the temporary directory selected by ordinary system and runtime APIs.
- [ ] Propose how to give each app private temporary storage, what happens to a literal /tmp path, and when it is cleared. Bring policy choices to the owner.
- [ ] Share what Files and Kit should use with both coordinators and record the result in the app model.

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
