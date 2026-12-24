---
id: T1110
title: Image: the desktop's next pin, at the sixth joint tree
status: in-progress
owner: t245-app-delivery
area: os
created: 2026-12-23
updated: 2026-12-24T02:32Z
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

- [ ] The eight references are at the sixth tree's commit on main, with the compositor library's half (T796), and every vendored digest worked out again at that commit
- [ ] Our tests follow the rule for a window nobody asked for (T511) and the new globals (T664)
- [ ] The image's own at-sign-in drop-in for Files is gone, and the link in graphical-session.target.wants stays (T574)
- [ ] The image's test ends the compositor four times and Files comes back each time (T1032), or it is written why that is a change of its own
- [ ] One full run on the branch is read job by job, and Files' first frame beside main's is told to the coordinator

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
