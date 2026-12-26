---
id: T773
title: Apps: the list of installed apps, and starting one by its id
status: queued
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T19:11Z
---

## Goal

An app can list the installed apps, with each one's name in the person's language and its icon, and start one by its id.

Two places need the same thing: the launcher, and the apps folder in Files (T771). Each reading desktop entries by itself would give two lists that differ.

T625's package (@rouge-kit/apps) already reads the entries to open a file, so the list belongs there.

## Done when

- [x] installedApps(): id, name, icon, whether it is one of the system's own; it follows an install and a removal without being asked again
- [x] startApp(id): the running app comes forward, another starts; the result says which, or why not, as openFile does
- [ ] Which apps may read the list is written down: the names of what a person has installed are private, so an app that is not ours gets it only by the owner's word
- [ ] The launcher's prototype and Files use it; the start is timed

## Log

- 2026-12-23T12:25Z Task Manager's agent asked for the list's interface. Told what is settled: the id is the entry's file name without .desktop, and an app runs under app-<id>.service or, opened from another app, app-<id>@<number>.service.
  - Still to be designed here: the icon's type, how the list is followed, and how 'not available' differs from an empty list.
- 2026-12-23T12:30Z A need from Task Manager's design (T506), for the interface when this step begins.
  - Its rows are Kit's Table, whose picture takes a DecodedImage: a path or bytes do not work there.
  - The icon must be one stable object per app while the rows' readings change, about 32 pixels for the 16 pt box.
  - So the list gives a decoded picture that stays the same object, or a shared lookup that does. Not designed yet: T625's entry point comes first.
- 2026-12-23T12:41Z Two needs from Files' removal of an app (T771), told by the apps coordinator, for the interface when this step begins.
  - Whether an app is the system's own stays right when that changes: a copy in the image can take the place of the person's.
  - An id alone does not tell a removal, a reinstall under the same id, or that replacement apart. The apps coordinator has asked the base system whether a removal can name the installation it was confirmed for (T770, T807).
  - If the answer is a mark of the installation, the list carries it beside the id. Nothing designed yet.
- 2026-12-23T12:42Z The base system answered the question on removals: its apps service compares, so our list needs no mark of its own.
  - A removal names the id, the source and the place as that service's own List gave them. If the app is no longer from there, nothing is removed and the answer is Changed.
  - An update from the same source is not a change. An app in the image is never removed; the person's copy of one can be, and the system's comes back.
  - For this step: an app that is also in the image counts as part of the system. To settle in the design: whether installedApps() carries the source and the place, or Files reads them from that service.
- 2026-12-23T12:48Z The way a removal names an installation has moved on since the entry above: Files' trial (T818) now uses an opaque installation id given by the base system's apps service, which tells a reinstall apart too.
  - That id is the service's. Whether installedApps() passes it on or Files reads it from the service is settled in this step's design, from the service's interface as it then stands (T807).
- 2026-12-23T14:35Z The kit coordinator, 2026-12-23: the names of installed apps have one reader, T613 step 2's (source `apps.names`), and the icon is added there as a step of its own. No second reader is built, so this task's design starts from that one.
- 2026-12-23T14:59Z The list of apps is built on the one reader of T613 and T869 (names, then icons). Two more fields are asked of it: NoDisplay, and whether the entry is the system's own.
- 2026-12-23T15:38Z The proposal is approved (kit coordinator, #6806) and holds the rulings now: one list in `apps.names` of @rouge-kit/system, `activated` and `started` as two answers, only the desktop's parts and our shipped apps.
  - A sandboxed app cannot reach the list. Read in our sources and Flatpak's, not tried on a running image: the framework's extension leaves the helper out, and the entries and the apps service's socket are not among its files.
  - `startApp` will ask for the press's token itself, so an app started from the dock or the launcher comes in front. No code yet: T625's landing and T850 come first.
- 2026-12-23T15:45Z `startApp` is written, on top of T850 in the same branch (local, c81d2dd81): it brings the running app forward or starts the app, and says which.
  - An app that only its command line reaches is `started` every time. A line that could not be trusted with a file starts all the same when there is none.
  - The token of the press goes along by all three ways: in the call on the bus, in the service's environment, and in a program started without a user manager. `openFile` and `openFiles` pass it on too; of several apps, the one of the first file comes forward.
  - Checked so far: types, and the seven plain tests. Its Rust has not been compiled. It goes to the build machine after T850's job.
- 2026-12-23T15:54Z The kit coordinator has allowed the first compile on GitHub's machines, with T850 (#6918). I pushed both at a27be91ed, main merged in, and started a short job there first: the core's tests, the native module and the package's tests. The full run follows once that job passes.
- 2026-12-23T16:04Z Compiled for the first time, on GitHub's machines; head 52b1c7b14.
  - The native module builds, and all of the package's tests that can run there pass, those for several files and for starting an app included. In the core 243 of 245 passed; the two failures were one mistake in a new test, which shared a folder with an older one. It is fixed and not run yet.
  - Going now: the full run 51376505894 (arm64 and macOS), and jobs that put 23 faults back, one at a time. x86_64 waits for the head that has the outside reader's findings in it.
- 2026-12-23T16:33Z A start that was asked for and then given up, or that nobody answers for, is now `noAnswer` and no longer `canceled` or `startFailed`: the app may still open (an outside reader's finding). In the branch at 7bc25454e, being compiled.
- 2026-12-23T16:42Z A check under our compositor is written (launch-token.app, launch-token.app-first): a press in the shell starts an app by its id, and its window is in front with the keyboard, running or not. The lines hold the time from the press.
  - It has not run yet; the full run 51384468087 is its first.
- 2026-12-23T17:13Z The two red checks of run 51384468087 (launch-token.app, app-first) were the check's own fault, not the code's.
  - The same head, twice in one hosted job on arm64 (gh-51389948972). With the line written by console.error the whole part passes: answers activated in 9 ms and started, its window after 86 ms.
  - With process.stderr.write put back, those two fail with no answer, as in the run, and nothing else does.
  - Why: the check's piece of the shell runs in a worker, whose process.stderr waits for a main thread that is busy drawing. The app's answer was there all along.
- 2026-12-23T18:34Z checked: installedApps(): id, name, icon, whether it is one of the system's own; it follows an install and a removal without being asked again
- 2026-12-23T18:34Z checked: startApp(id): the running app comes forward, another starts; the result says which, or why not, as openFile does
- 2026-12-23T18:34Z -
- 2026-12-23T18:34Z Ticked from the joint tree's run 51398035679 at d6579deaa, arm64. Its x86_64 half is still going. (The entry "-" before this one is a slip of mine.)
  - The list is apps.names of @rouge-kit/system and no function of its own: one reader, as ruled. Its name, icon and whether it is the system's own: apps.who-names-an-id, apps.what-an-id-is, and "the apps installed, by their ids, whatever the id".
  - It follows an install and a removal: apps.a-folder-that-comes, apps.an-entry-changed, apps.an-entry-removed, apps.flatpak-apps-in-both-places, each about 0.1 s after the change.
  - startApp: "an app is started by its id, with no file, or comes forward when it runs". Under our compositor, launch-token.app (activated, in front after 10 ms) and launch-token.app-first (started, its window after 118 ms).
  - Left: the owner's word on who may read the list, and the launcher and Files using it.
- 2026-12-23T18:34Z The icon's own checks in the same run, which the entry above left out: apps.the-images-icons-first, apps.whose-icon-an-app-has, apps.an-icon-that-comes-later and apps.an-icon-removed.
- 2026-12-23T19:11Z x86_64 read (run 51398035679, d6579deaa): the list of installed apps and the start by id pass there too, none skipped.
