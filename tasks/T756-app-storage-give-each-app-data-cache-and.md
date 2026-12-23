---
id: T756
title: App storage — Give each app data, cache and tmp and exclude rebuildable files
status: in-progress
owner: OS agent
area: os
created: 2026-12-23
updated: 2026-12-23T11:48Z
parent: T682
---

## Goal

In T682 on 2026-12-23 the owner chose separate data, cache and tmp folders under ~/apps/<id>/ for each app, with the appropriate environment. Cache and temporary files must stay out of built-in backups. The Files thumbnail cache survives sign-out and must also stay out of file history.

Apply this to image apps and Flatpaks. Coordinate with T657 on private temporary storage. Preserve existing durable data, app records and access boundaries. Agree the exact variables and their values with Kit, including what helpers inherit.

## Done when

- [ ] Document the mapping for fresh and existing accounts, including XDG data, cache, configuration and state, and how temporary APIs select the private folder. Distinguish the current image from the target.
- [ ] Check two app IDs and both delivery modes. Verify that a second launch can reuse the first cache, normal temporary cleanup still works, and a package cannot read a sibling app’s directories.
- [ ] Check that a history snapshot and a backup omit the rebuildable folders while retaining app records and durable data. Tell Apps when Files can write thumbnails and report any remaining dependency.

## Log

- 2026-12-23T11:15Z assigned: OS agent
- 2026-12-23T11:15Z started
- 2026-12-23T11:19Z Read the code and wrote the design for the coordinator (mapping, who makes the folders, the change to Flatpak, existing accounts). No code yet.
  - Tried as an ordinary user on btrfs: a snapshot leaves the cache and temporary folders out, removing an app's folder works, and a systemd drop-in can have the app's plain id.
  - A restored snapshot shows a placeholder that refuses writes, so whatever makes the folders must replace it.
  - Waiting for the coordinator's answer before any code.
- 2026-12-23T11:22Z Design completed with what an app of the image finds before and after it has its own data folder.
  - Tried: with only its own XDG_DATA_HOME, an app no longer finds the handlers and fonts the person added. With the session's data folder first in XDG_DATA_DIRS it finds both again. Handlers in a stand-in for the Flatpak export folder are found either way.
  - The work is split in two that land apart: Flatpaks first, apps of the image after the desktop's opener restores the session's values (T625).
- 2026-12-23T11:22Z The design is with the coordinator. No code is started and nothing is pushed.
- 2026-12-23T11:22Z Coordinator: agreed with Kit and Apps while the design is being written.
  - Two parts that land apart: sandboxed apps first; apps of the image after Kit's opener gives an opened app the session's own folders back (T625).
  - An app of the image also gets the session's values as HOST_XDG_DATA_HOME and HOST_XDG_CACHE_HOME, and the session's data folder at the front of XDG_DATA_DIRS.
  - Its settings and state folders stay the session's.
  - Checks to add, from Apps: a handler started directly, a second request while Files is already running, and Files' own helper told apart from another app
- 2026-12-23T11:23Z Coordinator: the design is read and accepted, with one change; the sandboxed apps' half is being built.
  - data, cache and tmp as the owner wrote them; an app's settings in a folder config beside them, kept in history and backups. It is Flatpak's own layout, so our change to Flatpak stays small.
  - The app sees its folders, never the record of its permissions beside them.
  - No move of what test accounts have today: nothing is deleted, sandboxed apps there start fresh. Files' window database is already in the right place.
  - tmp is emptied at sign-in, and after 30 days where a machine only sleeps
- 2026-12-23T11:23Z Coordinator: for the second half (apps of the image), from Kit's T625 and from Apps.
  - It is about access too: Flatpak works out the grants xdg-data, xdg-cache and xdg-config from the variables of whoever starts it. Started from Files with Files' own values, an app with such a grant would get Files' private folder. So the variables are not set before Kit's opener is in the pin.
  - An app of the image keeps the session's settings folder. Should that ever change, the session's value has to be given with it, or the person's default apps are not found and the file opens in another app with no error.
  - Checks: an account default that differs from the system's, so that opening the wrong program cannot pass; the file's name and the person's default are unchanged afterwards
- 2026-12-23T11:23Z The coordinator answered the design: no move of existing data (test accounts only), a drop-in per app, tmp emptied at sign-in with an age if the cleaning timer runs.
  - One change: Flatpak's app folder becomes ~/apps/<id> itself, so data and cache come out as the owner wrote them, with config beside them. The patch mounts each folder on its own.
  - Now checking in the code that this holds, then building the part for Flatpaks. The part for apps of the image waits.
- 2026-12-23T11:48Z Wrote the change to Flatpak in a scratch copy; it compiles. The coordinator's layout holds: nothing that names data, config or cache by path had to change.
  - Beyond the mounts and the two subvolumes, two things needed a line each: folders kept with --persist go in data (otherwise --persist=. would show the app's record), and the portal's shared sandbox folder is a mount too.
  - The tests are written (F12). Next: running them in a machine from the last green image, with the patched Flatpak in place of the image's.
