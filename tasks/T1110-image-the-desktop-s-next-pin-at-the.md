---
id: T1110
title: Image: the desktop's next pin, at the sixth joint tree
status: done
owner: t245-app-delivery
area: os
created: 2026-12-23
updated: 2026-12-24T04:42Z
---

## Goal

The image takes the desktop's work since 829a6291, at the commit of Kit's sixth joint tree. It follows T704, which has the last pin.

It is prepared against b93445ce6, the fifth tree, which is on main. Only the references move when the sixth tree lands, and the branch is pushed once, then.

With it go:

- T796's half: the test compositor's library moves to the commit our compositor is built on.
- T574 and T1032: the framework writes Files' unit to follow the session, so our own drop-in goes, and the image's test shows it.
- T511 and T664: our tests that start a second app, and any list of the compositor's globals.

What stays out:

- File dialogs for other apps in the portal's configuration (T935), until Files serves them.
- The desktop program's memory on the test PC (T809): the coordinator measures it.

Files' first frame is judged again. It was 1.26 times main's in T704's run, from the blur behind the window made by the processor (T1061). The limit is 1.10.

## Done when

- [x] The eight references are at the sixth tree's commit on main, with the compositor library's half (T796), and every vendored digest worked out again at that commit
- [x] Our tests follow the rule for a window nobody asked for (T511) and the new globals (T664)
- [x] The image's own at-sign-in drop-in for Files is gone, and the link in graphical-session.target.wants stays (T574)
- [x] The image's test ends the compositor four times and Files comes back each time (T1032), or it is written why that is a change of its own
- [x] One full run on the branch is read job by job, and Files' first frame beside main's is told to the coordinator

## Log

- 2026-12-23T23:28Z started
- 2026-12-23T23:28Z Follows T704, whose own task has no parent, so this one has none either. Branch base/desktop-pin5, from main at 54f3f3153; nothing is pushed until the sixth tree's commit is on main.
  - T704's worktrees, local branches and trial files are removed.
  - First reading, 829a6291 to b93445ce6: 281 commits, and all three Rust lock files changed, so all three digests and the crate lists are to be worked out again. There is a new crate of ours, kit/crates/intl.
- 2026-12-23T23:33Z Prepared against b93445ce6, local only. Read, tried or written so far:
  - T511: one test would have gone red, G3. Its clients are started by nobody's press beside Tasks and the demo, so they would open under them and their pixels be covered. G3 now keeps the play set's two windows out, after a compositor's crash too.
  - The other steps hold by reading: in G7 each window that is typed in opens with nothing else open; G8, G10 and the delivery tests read lists of windows, not the active one or a frame.
  - T664: no test of ours lists the compositor's globals, so there is nothing to change.
  - T574: the image's drop-in for Files is gone. The framework writes the two lines into the unit; the element refuses a unit without them, and G8 checks it. The link in graphical-session.target.wants stays.
  - T1032: small enough to stay here, a step at the end of G8. The compositor is killed four times and Files must come back with the session each time, then a launch; then one kill with a copy of the unit that lacks the two lines, which must read differently. Its logic was tried over a stand-in for the manager; no machine has run it yet.
  - T796's half is taken as it is on its branch.
  - The own steps of the five script elements pass at b93445ce6, and the harness tests. The three vendored digests are being worked out.
- 2026-12-23T23:45Z Ready at b93445ce6, committed on the branch in five parts, not pushed. It waits for the sixth tree's commit.
  - The three vendored digests were worked out with an empty ref, then fetched with the right ones. The system helper's is as before; the other two are new.
  - The three licence steps pass: 81 vendored and 58 compiled crates (system helper), 288 and 118 (native module), 143 (compositor). Kit's new package for texts brings no crate into the module.
  - Added at the coordinator's word: the framework's extension carries the picture helper (T1017). DL1 starts it from inside the TEST app.
- 2026-12-23T23:47Z The coordinator read the whole branch as prepared at b93445ce6 and accepts it. T1016's commit to look for in the sixth tree is f102cc71b, in place of e9941f7a3.
- 2026-12-24T00:00Z Ready at the sixth tree, ad8b82a56, and main is merged. Committed, not pushed: that commit is not on main yet.
  - The native module's vendored digest is new (318 crates, 118 compiled). The system helper's and the compositor's are as before. The licence steps and the five script elements' own steps pass.
  - T972: the desktop's piece has its line `launcher = com.rougeos.Shell.launcher`, and the element refuses a piece without it.
  - T661: the last full run already shows a second start of an installed app ending with 0, with one window. DL1 now judges that. Whether the window comes to the front is recorded only.
  - T455 and T1070: no test of ours starts an app from the shell or opens a window over another app's, so none changes.
  - G8's step on the session waits for the session to be in front, leaves it so, and stands apart from the end of G8. The branch merges with G15's and with T756's second half, tried without committing.
- 2026-12-24T00:08Z The launcher's step in G7 is written, in a commit of its own on base/desktop-pin5 (ad73ad384), not pushed.
  - Tried headless with the sixth tree's own compositor, native module, desktop program and Files: all five checks pass. The panel's first frame came 17 to 20 ms after the key (three presses, no graphics card).
  - With the `launcher =` line taken out, the check fails at its first point. With Files missing from the list of apps, it fails at the typed name.
  - Not tried: the step on an image, with the VM's own keyboard.
- 2026-12-24T00:34Z kit/node-host no longer installs the two records of its own compile, memory.txt and settings.txt (T264): 80f85aef5 on base/desktop-pin5, a commit of its own, not pushed.
  - Searched again on the branch, on main and at the sixth tree: nothing reads the two files or their folder.
  - The build step was tried with a stand-in for the compile: both texts are still printed, and a failed compile still fails the step. BuildStream loads the element. The real element has not been built with this change.
- 2026-12-24T02:15Z Still waiting for the desktop's commit on main. The desktop's coordinator says their sixth joint tree is in its last tests (02:12Z). Nothing for the agent to do until then.
- 2026-12-24T02:32Z The pin is at b6fe0bf4, on main, and base/desktop-pin5 is pushed once: base run 51492199995, a full run.
  - Checked before the push: the three vendored digests worked out again from nothing, all as prepared (the compositor's lock file is the same as at b93445ce6; Kit's changed after it, and not since ad8b82a56). The fetch, the licence steps, the five script elements and the harness tests pass.
  - Files' limit of two memory pools is in the merged kit-react and kit-run, after T756's folders and right before the start.
- 2026-12-24T03:40Z Base run 51492199995: DL1 fails at one of its fifteen checks, the picture helper's PNG. Its JPEG is read, and both architectures' images, their lint and DL2 to DL4 pass.
  - The fault is in the test. Its stand-in for the Flatpak platform lacks one file of the MIME database (magic), by which the picture library knows a picture from its first bytes. Tried with the same library: without the file it gives the run's error, with it the PNG is read. The real platform has the whole database.
  - The fix is committed and waits for the run to end: d6ddf0422.
- 2026-12-24T03:40Z OS coordinator: the full run 51492199995 has one red check so far, DL1, in the test's own stand-in for the app platform: it lacked the file by which the picture library knows a PNG. The repair (one file name under os/tests/) is read.
  - If the rest of the run is green, that one test group runs again and the landing rests on both runs.
- 2026-12-24T03:46Z Base run 51492199995, graphics: G8 is red in two of T756's folder checks. Everything else in the group passes, the launcher's step in G7 included.
  - The fault is in the test. It calls the framework's opener by hand, and the new tree's module names that call openFiles, for a list of files. It was openFile. No product code calls the old name.
  - The new call was tried with the real module: the program chosen for folders is opened with the folder. That the program gets the session's own folders is seen only on an image.
  - The fix is committed, not pushed. The coordinator decides how both fixes are run.
  - Figures: the launcher's first frame 4 ms after the key, three times. Files' first frame: median 142.1 ms, 138.8 for main's, 1.02 times. It is not faster.
- 2026-12-24T03:46Z The coordinator agrees: both test fixes go in one push with [integrity:memory] [integrity:graphics], once run 51492199995 has ended with nothing else red.
  - One condition: G8's folder check must show on the image that the chosen program gets the session's own folders. If it is red, it is a finding, and the test is not changed.
- 2026-12-24T03:46Z OS coordinator: a second test of the same run is red for a reason of its own: G8's folder check calls the framework by a name that has changed (openFile, now openFiles). The repair, two lines of that test, is read. Both groups run again in one push, once the full run has ended with nothing else red.
  - The launcher passes on the image: first frame 4 ms after the key. Files' first frame is no faster than before (142 ms against 139), which Kit had expected; they are told.
- 2026-12-24T03:59Z Base run 51492199995 has ended, 85 minutes. Red only in memory (DL1) and graphics (G8), each explained by its own test. Both images, the product images, lint, accounts, updates and the other integrity groups pass.
  - Both test fixes are pushed once, with [integrity:memory] [integrity:graphics]: base run 51504923165.
- 2026-12-24T04:39Z Both runs have been read, and the branch is ready for the landing.
  - 51492199995, the full run: red in DL1 and G8 only, by faults in those two tests.
  - 51504923165, memory and graphics again: green, 37 minutes. The image's archive has the same sha256 in both.
  - The coordinator's condition is met on the image. The program chosen for folders, opened with Files' own variables, gets the session's data, cache, config and state folders, and nothing of Files'. So does the sandboxed app that it starts.
  - Files' first frame: 142.1 ms against 138.8 for main's, and 155.5 against 150.4 in the second run (1.02 and 1.03 times, limit 1.10).
- 2026-12-24T04:42Z checked: The eight references are at the sixth tree's commit on main, with the compositor library's half (T796), and every vendored digest worked out again at that commit
- 2026-12-24T04:42Z checked: Our tests follow the rule for a window nobody asked for (T511) and the new globals (T664)
- 2026-12-24T04:42Z checked: The image's own at-sign-in drop-in for Files is gone, and the link in graphical-session.target.wants stays (T574)
- 2026-12-24T04:42Z checked: The image's test ends the compositor four times and Files comes back each time (T1032), or it is written why that is a change of its own
- 2026-12-24T04:42Z checked: One full run on the branch is read job by job, and Files' first frame beside main's is told to the coordinator
- 2026-12-24T04:42Z On main as f63033f09. The coordinator read both runs: 51492199995 (all jobs; red in DL1 and G8 only) and 51504923165 (both groups with their tests repaired, green, the same image).
  - G8's condition is met: a program the person chose, opened by Files, gets the session's folders and none of Files'.
  - Left on the x86_64 test machine, in other tasks: the launcher's times (T1046), Files' first frame (T1061), memory (T809).
- 2026-12-24T04:42Z done
