---
id: T613
title: Menu bar: an app's name from what it installed, not from a table (Files shows its id today)
status: done
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T17:20Z
---

## Goal

Seen by the OS coordinator on the lab PC, 2026-12-23: with the Files window in front, the menu bar's app name reads "com.rougeos.Files" (the id), where the demo's reads "Demo".

Cause: the bar keeps a small table of our apps' names by id for this early version (focusedAppName.tsx), and an app outside it is shown by its id. The real Files app is not in it.

Two steps:

- now: the apps the image ships are named in the table, Files first, so that no app of ours shows its id;
- then: the table goes. The bar takes an app's name from what the app installed (its declaration, or its desktop entry for an app that is not ours), read by the system helper, in the session's language. A design first: which file is read, who reads it and when, what is shown while it is not known, and what a client that lies about its app id can make the bar show (a name is shown, never trusted).

## Done when

- [x] Every app in the image shows its name in the bar; a check holds it for Files
- [x] A design for names from installed declarations and desktop entries, read by the coordinator
- [x] Built: the table removed; an app that is not ours shows its desktop entry's name; checks; landed on main

## Log

- 2026-12-23T04:12Z Step 1 on kit/t613-bar-names at 36c8038f [skip ci], from origin/main at 256169b9.
  - The bar's table names com.rougeos.Files (Files); the image's other apps with a window (Tasks, Demo, the Messages prototype) were already in it.
  - A new line of the bar's check, menubar.names-our-apps: each shipped app's id read from its declaration (apps/files, kit/apps/tasks, demo, prototypes/messages), sent as the focus, its name read back.
  - One remote job with the bar's part started.
- 2026-12-23T04:14Z Step 2's design note pushed: kit/docs/proposals/app-names.md on kit/t613-bar-names at c900811b [skip ci], for the coordinator to read. No code.
  - Read: our apps' installed declarations (kit.name), other apps' desktop entries (Name in the session's language), by <id>.desktop then StartupWMClass.
  - Reader: the system helper, a family apps with one value, the map of id to name; inotify on the folders.
  - Not known yet: no name for 1 s at most, then the id; no entry: the id.
  - A lying client: can borrow any installed app's name or show any text through an id, as today; new rule: an id the image names keeps the image's name, the person's and Flatpak's folders name only other ids.
  - Length: cleaned as the feed cleans an id, cut at 64 characters; the bar truncates.
- 2026-12-23T04:16Z Remote job on 36c8038f, the bar's part (arm64, 141 s): every line PASS, menubar.names-our-apps among them (Files, Tasks, Demo, Messages each named).
  - One FIXED line: menubar.caps-lock-pill.on-time asks for its known mark (T577) to be removed; not this change's.
- 2026-12-23T04:25Z Step 1 built (branch kit/t613-bar-names): Files named in the bar's table, and a check that reads each shipped app's id from its own declaration and reads its name back from the bar; the bar's part passes on the build machine; the hosted run is going.
  - Step 2's design note read by the coordinator and accepted as the direction: names from our installed declarations and from other apps' desktop entries, read by the system helper as one map; an id the image names keeps the image's name.
  - The coordinator's rulings: with no entry the whole id is shown, never its last part alone; our apps' names in other languages come from the apps' catalogs, to agree with the apps coordinator; a sandboxed app's real id waits for the compositor's security-context work.
  - Conditions for the build: the reader parses files any process of the person can write, so both outside readers read it before it merges and its parser is tested against hostile entries with stated bounds.
- 2026-12-23T04:26Z The coordinator accepted the note as the direction, with rulings (2026-12-23), now in its sections 8 and 9 (commit 8aebe9d4, held locally so as not to cancel the hosted run on the branch).
  - No entry: the whole id.
  - Localized names: through the declaration and the intl catalogs (D217); kit.name until then.
  - A sandboxed app's id waits for the compositor's security-context work (T609); when known, the bar takes it over the window's claim.
  - Icons later, same family.
  - Build conditions: both outside readers, a property test over hostile entries with bounds as numbers, the inotify crate and licence named first, the first scan measured with 500 entries.
- 2026-12-23T05:00Z The note with the coordinator's rulings on its own branch: kit/t613-names-note at cd7d9811 [skip ci], cut from main at ed451b36 (step 1, landed). Markdown only. Step 2's build waits for the coordinator's word.
- 2026-12-23T05:00Z Step 1 landed on main as ed451b36: the bar names Files, and its check reads every shipped app's id from the app's own declaration. Read on kit run 51245394418, green on both architectures. The proposal for names read by the system helper is in the tree; nothing of it is built. Not checked: in the image, on a screen.
- 2026-12-23T05:00Z checked: Every app in the image shows its name in the bar; a check holds it for Files
- 2026-12-23T05:00Z checked: A design for names from installed declarations and desktop entries, read by the coordinator
- 2026-12-23T05:00Z The design note with the coordinator's rulings and the two conditions for the build is on main (kit/docs/proposals/app-names.md). Step 2 is not started: it waits for the now-playing round and for the coordinator's word.
- 2026-12-23T06:07Z The apps coordinator, 2026-12-23, on step 2's names: agreed on app catalogs and one marked name for the bar, the launcher and the desktop entry; Files has a plain kit.name today and uses the intl package for its interface, with nothing in its build against it; the stable id stays for storage and launch.
- 2026-12-23T06:30Z The apps side agreed to app names from the app's catalogs, with one marked name for the bar, the launcher and the desktop entry (told by the coordinator). Step 2's build still waits for the coordinator's word.
- 2026-12-23T08:10Z Quiet on purpose: step 1 is on main. Step 2 (names of installed apps, read from what they installed) waits for the coordinator's word, after the same agent's artwork program (T677) has been read.
- 2026-12-23T09:50Z blocked: step 2 (names read from installed apps' own files) starts after T677's artwork has landed: the same agent does both
- 2026-12-23T12:25Z Step 2 started, on the coordinator's word (after T677 landed). Three findings before the first line of code:
  - inotify needs no new crate: rustix 1.1.7 has it, is built already for the bus library, and is in the licence list.
  - The bar gets no XDG_DATA_DIRS: the compositor starts its pieces with a chosen environment. So the helper looks in Flatpak's folders by itself, the person's in config/flatpak as the session sets it, or no Flatpak app would ever be named.
  - Catalogs of other languages are not built yet (stage 4 of the intl plan): our own names stay the declaration's name for now.
- 2026-12-23T12:25Z started
- 2026-12-23T12:34Z Step 2 is written and pushed, not compiled yet: branch kit/t613-installed-names [skip ci].
  - The helper has a new family, apps; the package a new source, apps.names; the bar's table is gone.
  - The bar shows what an app declares: the Messages prototype will read Messages (prototype) there, where the table said Messages.
  - Its checks wait for the build machine: one job of mine at a time, and T793's has been in the line since 12:22Z (place 5 of 9).
- 2026-12-23T13:47Z Step 2 passed on the build machine (aarch64), first compile: 57 unit tests, apps.py twice with every check passed, 41 package tests, the bar's checks (names-installed-apps among them), licenses.
  - Measured: 500 entries named 4 to 7 ms after the start; a new one 110 ms after it is installed; hostile files 2 ms and 0.6 MB; no wakeup at rest. The numbers are in the note's section 10 and in kit/system/README.md (5fcc43ca).
  - Left: both outside readers, main merged in (two small conflicts: changes.md and the package's index), a hosted run.
- 2026-12-23T14:01Z Both outside readings of 5fcc43ca are in: no panic, no unbounded memory, no way to change an id of the image. Faults to repair:
  - one folder that never answers stops all names;
  - events that are no news spin outside the time budget;
  - the 16 MB a folder is not kept for a file with no newline;
  - some changes are missed for good;
  - a Hidden entry does not hide the same id further on;
  - four of the checks pass with their fault put in.
  - Repairing them now, on the same branch.
- 2026-12-23T14:13Z The repairs are written and pushed; a hosted run (arm64) is their first compile.
  - one thread a folder, the image's names told before any other folder is touched, a stuck folder keeps its last names and is said once after 5 s;
  - a tenth of a core for all the threads together, everything they do counted;
  - 16 MB a folder whatever comes of what was read;
  - every folder read again each five minutes, each minute where a watch or a reading failed;
  - Hidden removes the id from later folders, and a shadowed entry's window class goes;
  - the four checks repaired. A small tool now sees every call the helper makes about a file, so a check can leave one unanswered (a hung file system) and can say what was opened.
  - Next: that run, then each fault put in on the build machine to see its check fail, and the numbers measured again.
- 2026-12-23T14:52Z On it again after the restart. Its run of 50add09f (51353071146): every check of the apps passes but one, and the fault was in the checks' own tool.
  - Folders that are not there were said not to answer. The tool that sees the helper's calls never answered one whose path it could not read, and Rust's library makes such a call once, with no path, to learn whether the kernel has it. The folder's thread was stuck on the tool, not in the helper.
  - The tool now lets such a call go on.
  - Found in the numbers of the same run, and changed: one more app installed was told after 212 ms, 110 before the repairs. The file an installer writes beside the entry cost a rest of its own. All that comes in one rest is now looked at together.
  - Main is merged in, so that the run that goes now is of what would land.
- 2026-12-23T15:17Z The hosted run on 844e83754 is green on arm64, and the coordinator has read and accepted the reader's three files whole.
  - One comment corrected since (42d84b5cc).
  - The fourteen faults are waiting for a place on the build machine. After them: the numbers and the as-built notes in the documents.
- 2026-12-23T15:30Z The documents now hold the green run's figures and what was built otherwise (ea1557da7). The faults still wait for a place on the build machine.
- 2026-12-23T15:35Z Main is merged in (8fa84d907). It had gained the running apps (T788) under the same family as the names.
  - A fault found by the apps coordinator and here: the package runs one reader a family, so the second of the two to be watched never started. The running apps have a family of their own now, with a test in both orders that fails when the fault is put back.
  - The type of the names is AppNames, as the coordinator ruled; InstalledApps stays the store service's.
  - Lands after the pin and the tree with T817, with main merged once more; the fourteen faults still wait for the build machine.
- 2026-12-23T15:56Z The fourteen faults on the build machine: thirteen are caught by name.
  - The fourteenth showed a fault of its check, not of the reader. It replaced one file 65,000 times a second and wanted its name to follow, which a listing of the folder there seems to pass by.
  - The check now follows a second file beside it, and holds the thread to 3% of a core in place of 12% (it uses 1.4%). It runs again on the same machine, with a measurement of the listing alone.
- 2026-12-23T16:05Z All 14 faults are now seen by name, on the build machine (aarch64).
  - The check 'written-to-without-end' was wrong and the reader was right: 299 of 300 listings of a folder miss a file that is replaced without end, and none misses another file. The check follows a second file now, and passes in three runs of three: 1.6% of a core, a change beside it told in 3.8 s at most.
  - Not run yet: the head with main merged in, on a hosted runner. It is run once, after main is merged in again with the pin and T817's tree.
- 2026-12-23T16:06Z Coordinator: no run of its own and no further merge of main. a25a70d75 lands from the joint tree, whose two runs have d88e555f6 in them; what came after is a comment and figures.
- 2026-12-23T17:20Z checked: Built: the table removed; an app that is not ours shows its desktop entry's name; checks; landed on main
- 2026-12-23T17:20Z done

## Result

On main (f75797a9b). The bar's names come from what is installed, for our apps and for others; the table is gone.

All 14 faults put in were seen by name. Not seen yet: the names in the bar on the image, which comes with the image's next pin (T704).
