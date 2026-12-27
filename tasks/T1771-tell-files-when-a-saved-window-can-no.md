---
id: T1771
title: Tell Files when a saved window can no longer be restored
status: done
owner: t486-app-lifetime
area: kit
created: 2026-12-26
updated: 2026-12-26T22:12Z
parent: T1678
---

## Goal

The installed Files database retained 47 windows on a test computer. Explicit close already retires a window. For other cases Files needs to distinguish a placement the desktop can still offer from one it has forgotten.

T1678 gives an example. Accept the offer just before day seven and end the session before Files receives it. On day eight the placement may still belong to a pending offer. An empty launch and the age of the row cannot establish retirement.

## Done when

- [x] Provide a supported way to check saved placements after T1509, or document an existing equivalent. Distinguish a known retirement from an unanswered or delayed check, including a restore set aside across sessions.
- [x] Show how Files should preserve placements that are still loading or held and identify a retired placement that can no longer be delivered. Give Apps an example and the limits of the guarantee.

## Log

- 2026-12-26T20:06Z assigned: t486-app-lifetime
- 2026-12-26T20:06Z The coordinator's proposal, given to the agent that built the restore, who judges it before any code:
  - The desktop tells an app of ours every id of its own windows that the record still holds, also those set aside or taken and not finished.
  - An id gets into the record only when the app opens a window with it. So one that is not in the list, and that is not open or opening in the app just then, can never be asked for again. No days are counted.
  - A record that is not read yet, or could not be read, is "not known", never an empty list.
- 2026-12-26T20:13Z started
- 2026-12-26T20:13Z The plan is with the coordinator, from reading the source; nothing is built or run yet.
  - The guarantee without days holds with four additions: the list also has what the file on the disk may still say; the app asks about ids it had before the question; what a restore handed over stays held; a session the desktop does not know is "not known".
  - One case cannot be repaired and goes on the page: a backup of the desktop's record that is older than the app's rows.
  - Waiting for the coordinator's word on the form of the call, and for the build before it to be on main.
- 2026-12-26T20:13Z The plan is read and approved. The proposal holds, with four things added:
  - The answer covers what the desktop remembers and what its file may still say, as a power cut can bring the file's state back.
  - The app asks with the ids that it had before, and gets back those that can never come again. A mistake then keeps a row.
  - Ids that a restore is still loading are kept out by the framework.
  - A session that the desktop does not know is "not known", not empty.
  - One case cannot be repaired and is said on the page: a backup of the desktop's record that is older than the app's rows.
- 2026-12-26T20:14Z The coordinator approved the plan (message #11842):
  - The call is forgottenWindows(ids): which of these can never come back, or undefined for "not known".
  - A record that was put aside is "not known" for that whole session, and forgotten at the next start. One sentence on the page.
  - An older backup of the record is said on the page, and nothing is built for it.
  - The page also says what "forgotten" is not: whether the app itself wants the window again after a quit or a crash.
  - Most of the work goes into the unit test over made-up orders. One case each is enough for the others.
  - The branch starts when the coordinator writes that the build before it is on main.
- 2026-12-26T20:40Z The desktop's side is written and its checks are green in trials: 461 unit tests with the 8 faults put in, each red, and windows_come_back with 119 passed.
  - The ten faults of that check run now on the build machine; the framework's side, its tests, the page and the example with 15 faults run on a hosted runner (gh-52005660941).
- 2026-12-26T20:59Z The ten faults of windows_come_back are red, each at its own case, and the check itself is green with 119 cases (build machine). The compositor's part is committed.
  - The walk over made-up orders is 318,865 states up to nine events, 9 seconds.
  - The framework's trial is still on the hosted runner.
- 2026-12-26T21:04Z The framework's first trial (gh-52005660941, arm64): 606 tests of the core with the interface list, clippy, typecheck, and 362 tests of the React, live query and CLI packages are green; the first five faults are red.
  - The check with a real app and compositor stopped at a fault of its own (a name in the stand-in for an older desktop), and one test waited without end where its fault was in; both are repaired.
  - The rest runs as gh-52008452857.
- 2026-12-26T21:19Z The framework's part and the page with its example are committed, main is merged (the thirty-second build), and the head is pushed: 45f999dea.
  - Second trial (gh-52008452857, arm64): window-restore 17 PASS with a real app and compositor, the older and the silent desktop included; the example on a real database green; the other ten faults red.
  - Both workflows run on the head, on both architectures and macOS.
- 2026-12-26T21:21Z Read whole by the coordinator (45f999dea): the protocol's second version, what the disk may still say, the framework's side and the page. Accepted; it goes into the next build once its whole runs are read.
  - Told is only what is the app's own, to the same programs as today, and nothing changes by asking. So it is read by the coordinator alone and not by the outside readers.
  - What convinced: every order of up to nine events is walked, and 20,000 longer ones, and in each it is asked whether a window can come back that was said to be forgotten.
- 2026-12-26T22:06Z checked: Provide a supported way to check saved placements after T1509, or document an existing equivalent. Distinguish a known retirement from an unanswered or delayed check, including a restore set aside across sessions.
- 2026-12-26T22:06Z checked: Show how Files should preserve placements that are still loading or held and identify a retired placement that can no longer be delivered. Give Apps an example and the limits of the guarantee.
- 2026-12-26T22:06Z done
- 2026-12-26T22:12Z Both whole runs on 45f999dea are read to the end, 0 red; the last four x86_64 parts ended after the landing.
  - Compositor (52010252397): 7,638 checks on each processor type.
  - Framework (52010249421): arm64 6,696 passed and 9 unjudged, x86_64 6,697 and 8, macOS 181 and 2, macOS 27 182 and 2. The four new cases of window-restore pass on both types; nothing unjudged is of this task.

## Result

On main since 2026-12-26 (eed399c41, the thirty-third build).

An app of ours can ask which of its saved windows the desktop will never ask for again: forgottenWindows in @rouge-kit/react. Nobody knows is an answer of its own and never an empty list.

The page is kit/docs/app-structure.md, Windows that are forgotten, with a function to copy that a test runs as it stands there.
