---
id: T1110
title: Image: the desktop's next pin, at the sixth joint tree
status: in-progress
owner: t245-app-delivery
area: os
created: 2026-12-23
updated: 2026-12-23T23:47Z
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
