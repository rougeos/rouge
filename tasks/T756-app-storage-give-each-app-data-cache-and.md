---
id: T756
title: App storage — Give each app data, cache and tmp and exclude rebuildable files
status: done
owner: OS agent
area: os
created: 2026-12-23
updated: 2026-12-24T03:01Z
parent: T682
---

## Goal

In T682 on 2026-12-23 the owner chose separate data, cache and tmp folders under ~/apps/<id>/ for each app, with the appropriate environment. Cache and temporary files must stay out of built-in backups. The Files thumbnail cache survives sign-out and must also stay out of file history.

Apply this to image apps and Flatpaks. Coordinate with T657 on private temporary storage. Preserve existing durable data, app records and access boundaries. Agree the exact variables and their values with Kit, including what helpers inherit.

## Done when

- [x] Document the mapping for fresh and existing accounts, including XDG data, cache, configuration and state, and how temporary APIs select the private folder. Distinguish the current image from the target.
- [x] Check two app IDs and both delivery modes. Verify that a second launch can reuse the first cache, normal temporary cleanup still works, and a package cannot read a sibling app’s directories.
- [x] Check that a history snapshot and a backup omit the rebuildable folders while retaining app records and durable data. Tell Apps when Files can write thumbnails and report any remaining dependency.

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
- 2026-12-23T12:09Z The part for installed apps is committed on base/app-folders, not pushed.
  - Tried in a machine from the last green image, with the patched Flatpak in place of its own: the whole Flatpak suite passes, F12 (the folders) included. An app could not replace one of its folders by a link, and twenty first starts at once all worked.
  - One fault of mine was found there and fixed: when a cache could not be made a subvolume, each start deleted it. Now nothing is touched until its replacement exists.
  - Waiting for the coordinator's word before the first push.
- 2026-12-23T12:12Z Coordinator: part 1 read whole at 24cdf3045 and approved: each installed app has data, cache and tmp in its folder, sees only its own folders and not its record, and a snapshot leaves cache and tmp out. It is pushed for its full run after base/player-names lands. Part 2 (apps of the image) waits for the desktop's opener
- 2026-12-23T12:12Z The coordinator approved the part for installed apps as it stands. Two small documentation changes made, the one on renamed apps committed on the branch.
  - Waiting for the coordinator's word that base/player-names has landed. Then: merge main, push, one full run.
- 2026-12-23T12:23Z Coordinator: rides with part 1, asked by Kit for T625: the limit on an app's number of programs (4096) covers apps started as services too, not only those in a scope. Apps of the image have run without it until now
- 2026-12-23T12:25Z Services have the scope's tasks limit: app-.service.d with TasksMax=4096 (commit on base/app-folders, not pushed), one line in spec 32 (2.2.1, beside the scope's), and M1 reads it.
  - Tried on systemd 259 in a user's manager: plain, instance (app-ID@N) and @autostart names all have pids.max 4096. M1 itself has not run with it yet: the full run will show it.
- 2026-12-23T12:51Z Part 1 pushed on base/app-folders, merged with main at 5f90945bc: full run 51336568710, no job named.
  - Checked before the push: the five patches apply in order on the pinned Flatpak with main's newer 0003, and the test harness's own 40 tests pass. The app services' limit (TasksMax=4096) is in it.
- 2026-12-23T13:45Z Run 51336568710 so far (one graphics job still going): F1 to F3, F5 to F7 and F9 to F12 pass on x86_64, F8 is recorded; F4 (a real app from Flathub) passes. Both lints are green.
  - F12: all ten parts true, the daily cleaning and the sign-in included. The services' limit is read by M1: service_tasks_max=4096, the same as the scope's.
  - One job is red, updates MS, on R3 (a power cut while room is taken back), and not from this branch:
  - The machine's answer after the cut is right on the console: rule_gap 0, nothing held, and the update then staged.
  - The test did not read it: the shell's prompt landed on the same line as the answer ("$ {..."), and space() in os/tests/updates.py takes only a line that starts with "{". A race of the test's own.
  - A fix would be one line there. Not made: the coordinator decides.
- 2026-12-23T14:10Z Run 51336568710 ended, 78.6 minutes: every job green but updates MS (R3, the test's own race, above). Reported to the coordinator.
- 2026-12-23T14:12Z Coordinator: run 51336568710 read. Every job is green but one test, R3 (a power cut while room is taken back). Its evidence shows the system right and the test wrong: the answer stood on the console behind the shell's prompt, with nothing held and the data identical, and the update was then prepared. The line reader is repaired in the merge.
  - Merged into main with the spec text. Two test files met changes that had landed since; both sides are kept.
- 2026-12-23T14:13Z Coordinator: part 1 is on main (4a40ef4fd). Installed apps have their own data, config, state, cache and tmp folders. Part 2, the image's own apps, waits for the desktop's half (T757).
- 2026-12-23T15:40Z started
- 2026-12-23T15:44Z Second half, the apps of the image: begun on base/image-app-folders, from main. Not pushed.
  - The place is the image's launcher, as the coordinator decided; no reason against it found so far.
  - Read: the opener in the coming desktop pin gives a program it starts the session's folders back from HOST_XDG_*, and starts it through the user manager.
  - Next: the checks, as a guest script, seen to fail with the launcher as it is.
- 2026-12-23T15:49Z The checks are written and were seen to fail with the launcher as it is; with the folders in the launcher they pass.
  - Tried on btrfs as an ordinary user, over a stand-in for the image: two ids, a second start, twenty first starts at once, a snapshot, a restored snapshot, plain folders, a start that was cut off, no subvolume to be had, links, no ~/apps, a font the person added.
  - With the coming pin's own framework, started by the launcher: appFolders() answers all three folders, a helper gets the same, and the opener starts the person's chosen program with none of the app's values.
  - A start costs about 2 to 3 ms more, on a loaded machine.
  - Next: the elements (the id beside each bundle), G8 and the texts.
- 2026-12-23T15:57Z The second half is committed on base/image-app-folders, not pushed. It is ready to be read.
  - Every check of the guest script passes on the build machine but one, which needs the tests' Flatpak app: a sandboxed app started by the opened program. With the launcher of main the checks of the folders fail.
  - The part for running apps was tried with a real user manager and stand-ins for the apps' windows. G8 itself has not run on an image yet: it needs the coming desktop pin, whose opener it calls.
  - Time of a start up to Node: 1.5 ms more at the least, 4.9 ms more in the middle of 300 starts on a loaded machine.
  - Two sentences of the framework's documents say that the image does not name the folders yet: for Kit to change when this lands.
- 2026-12-23T15:57Z blocked: The coordinator's reading, and the word that the desktop's pin is on main
- 2026-12-23T15:57Z blocked: The coordinator's reading, and the word that the desktop's pin is on main
- 2026-12-23T15:58Z Coordinator: the second half is read whole and accepted (9868dbc58). It waits for the desktop's pin, whose opener gives an opened app the person's own folders back; then one full run.
- 2026-12-23T16:07Z T255's image test (F16) is on the same branch, 8bc7b002f: it goes with this task's push
- 2026-12-23T23:26Z The pin is on main: merging main into base/image-app-folders
- 2026-12-23T23:35Z Main merged (the desktop's pin 829a6291c is in it) and pushed once: base/image-app-folders at 61b12794c, base run 51464638652, with the accounts tests and the graphics group only. A merge still needs a full run.
  - The pin's opener gives an opened app what it gave at the pin I tested: the code that sets its variables is the same. It fits what the launcher sets.
  - Tried on the merge, on a build machine: all 17 checks of the launcher, and 6 of the 8 of the running apps. The two others need the opener, which the module at hand does not have; the run judges them.
  - Found while reading: each app of the image will keep the graphics driver's compiled programs in its own cache, no longer in one that all share. So its first start in a new account, or after a driver update, compiles its own. Not measured.
- 2026-12-23T23:42Z The full run that the merge needs is base run 51465745011, on base/image-app-folders at 03b1436ba. It replaces the partial one (51464638652), which it cancelled.
  - An empty commit started no run, since the workflow runs only when files under its paths change; so the head is a one-line comment in the branch's trigger.
- 2026-12-24T00:45Z Base run 51465745011 is green: a full run of base/image-app-folders at 03b1436ba, 63 minutes, every job that a branch runs.
  - G8's 25 checks of the folders all pass on the image, in 3.0 s and 4.3 s. Among them the two that need the opener: a folder opened by Files' own variables goes to the program the person chose, with the session's folders, no HOST_ names and a TMPDIR of its own; and a sandboxed app that this program starts is told the session's folders.
  - One recorded figure of mine is wrong: the launcher's time reads 15.5 ms with and without the folders, because Python looks for a program's end only at 7.5 and 15.5 ms when a limit is set. It says only that the folders cost less than 8 ms there.
  - Corrected in a commit that is not pushed. On the build machine, 40 starts each: 4.0 ms with the folders and 3.1 without, at the median.
  - Files' first frame is 1.27 times the older image's (156.6 against 123.5 ms). The pin alone gave 1.26 (T704), so it is not from this change.
  - The first start with an empty cache is not in this run: Files had already run in that account.
- 2026-12-24T00:47Z Both halves are on main at 87eb2f712: the image's own apps have their folders, and Kit, Apps and Mac were told. Left: what a history snapshot and a backup omit (third item), and the first start with an empty cache on a real card (T1046).
- 2026-12-24T03:01Z unblocked
- 2026-12-24T03:01Z checked: Document the mapping for fresh and existing accounts, including XDG data, cache, configuration and state, and how temporary APIs select the private folder. Distinguish the current image from the target.
- 2026-12-24T03:01Z checked: Check two app IDs and both delivery modes. Verify that a second launch can reuse the first cache, normal temporary cleanup still works, and a package cannot read a sibling app’s directories.
- 2026-12-24T03:01Z checked: Check that a history snapshot and a backup omit the rebuildable folders while retaining app records and durable data. Tell Apps when Files can write thumbnails and report any remaining dependency.
- 2026-12-24T03:01Z Closed by the coordinator, on what main's image has shown.
  - The mapping is written in os/docs/apps.md. Two app ids and both ways of delivery are tested in every full run: F12 for Flatpaks, G8 for the image's own apps.
  - A snapshot of an account's apps folder holds cache and tmp as empty folders, because each is a volume of its own (F12, with a start from the restored snapshot). For the image's apps G8 checks that the two are such volumes.
  - There is no backup tool yet. When there is one, it reads a snapshot, or skips the two folders by name.
  - Apps were told on 2026-12-24 that Files may write its thumbnails there. The first start with an empty cache on a real card is T1046.
- 2026-12-24T03:01Z done
