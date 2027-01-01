---
id: T2356
title: Dev environments: links between apps and environments, and the commands of a linked app
status: in-progress
owner: t2356-links
area: os
created: 2026-12-28
updated: 2026-12-30T15:59Z
parent: T826
---

## Goal

The commands of a linked app run inside its environment, never on the computer (D432, D457).

It waits for dev mode's switch, the environments and the service that answers for host commands.

## Done when

- [x] A linked app's command runs in the environment; every other caller is refused
- [x] Taking a link away closes what is open
- [ ] A link follows a rename and a restart

## Log

- 2026-12-28T23:43Z From T2352's tests, for the grant (specs/43 section 3): when the right of an administrator is taken, the account service takes the grant away in the same change.
  - The helper does not go by the person's own file alone, which follows a moment later. A test holds the change half-way and asks for a command then.
- 2026-12-30T04:21Z assigned: t2356-links
- 2026-12-30T04:21Z started
- 2026-12-30T04:23Z started
- 2026-12-30T04:24Z Calls for the desktop and Settings are settled: Link, Unlink, Links, Requests, Answer, Dismiss.
- 2026-12-30T05:09Z A linked app's commands run in its environment and it gets the folders; tried with real containers, not yet on an image. An image and accounts run of base/env-links is started.
- 2026-12-30T05:11Z The first part is written and read: a linked editor's commands run inside the environment, in its folder, and stop when the link is taken away. Tried with real containers, not yet on an image. Three repairs before it lands, then two outside readings. The desktop's and the apps' interface is out.
- 2026-12-30T05:48Z Review repairs made: the bus service only passes a command on, linked folders are mounted by descriptor, a limit per app. Unit tests and the engine test pass on a build machine; the image run of the first form is still building, so nothing is pushed yet.
- 2026-12-30T05:49Z The three repairs are made and tested on a build machine. Two outside readers have the change now. Its first check on an image is still building.
- 2026-12-30T06:01Z Both outside readings are in and the change needs another round, so it comes with image 33 instead of 32. The calls that Settings and the apps use stay as they are.
- 2026-12-30T06:05Z Working through the two readings: a smaller shape for running a linked app's command, one lock for links, limits in the service that hears apps.
- 2026-12-30T08:58Z The repairs after two outside readings go on; the agent's work stopped at 07:35 for a reason outside it and goes on now.
- 2026-12-30T08:58Z Repair round goes on: unit tests of the repairs pass; red runs, image rows and the merges remain.
- 2026-12-30T09:02Z Repairs after the two readings are written and committed locally, with image rows; merging the three branches next.
- 2026-12-30T09:03Z Session restarted: repairs and image rows are committed locally with joint-31 merged; running the checks on the merged code.
- 2026-12-30T09:06Z Checks on the merged code running again after a restart.
- 2026-12-30T09:14Z Repair round whole and pushed to base/env-links (480b3a87f0): local checks and the sessions test pass; F38 and the environments workflow are still to be read.
- 2026-12-30T09:16Z The whole change is read by the coordinator. Review points went back to the agent; an outside reading of the repaired version is running, and so are the first runs on the image.
- 2026-12-30T09:16Z Taking up two review points on how a command's start is followed; rows first.
- 2026-12-30T09:24Z The outside reading of the repaired version is judged. Its points went to the agent, with one change of shape for how a running command is known.
- 2026-12-30T09:26Z Taking up the next round of review points.
- 2026-12-30T09:45Z The first run on the image stopped in its build, on both processors: one new unit test cannot pass there, by the look of it because of where the build has its home folder. The check of links on the image (F38) has not run yet.
- 2026-12-30T09:49Z Review points repaired and pushed; the runs are to be read.
- 2026-12-30T09:51Z The review points are repaired in a new shape (11dabe68a1), and the coordinator has read it: nothing found against it. Its run on the image and one last outside reading of the changed parts are going.
- 2026-12-30T09:58Z The last outside reading of the changed parts is judged: nothing against the promises that no command runs on the computer itself and that an app with no link gets nothing. A few small points are repaired, and then the review is over. The first run of F38 on the image decides the rest.
- 2026-12-30T09:59Z Working on the next review points locally; nothing is pushed until the image's first reading of these rows is in.
- 2026-12-30T10:10Z Review points repaired locally and checked; waiting to push until the image's reading is known.
- 2026-12-30T10:16Z One more review point repaired locally; no push yet.
- 2026-12-30T11:13Z First run on a real image (52724760735): the link works there. An app that is not linked is refused, commands run in the environment with their folder, variables and exit code, and unlinking, renaming and a restart hold.
  - Five rows are red for one reason, a fault of the test: the small test systems have no cat, sleep, pwd or true.
  - Some green rows proved nothing for the same reason, those that say an app sees no folder. They are repaired so that each shows that it could have seen it.
- 2026-12-30T11:15Z F38's rows now use what bash has built in and say that they looked; a trial of F38 alone on the last image is running
- 2026-12-30T11:58Z first trial of F38 alone stopped in its own setup, which left out a step; two trials with it are running
- 2026-12-30T13:42Z the trimmed trials of F38 ran past the job's 45 minutes; running them again with the part's earlier steps in their real order
- 2026-12-30T14:01Z F38 passed alone on the last image, and its no-folder row failed once with the app linked first; merged main and pushed (bb8a0c442e), base run 52765347155
- 2026-12-30T14:01Z Repaired test read by the coordinator: every row that says an app sees nothing now also says that it looked, and a missing program is a red row of its own. All 19 rows hold on a real image (gh-52762158606); with the app linked too early, the two rows that should turn red do. Image 31 is merged and the full run is going (52765347155). It goes into image 33.
- 2026-12-30T15:04Z The full run is green on both processors (52765347155): the link's own test F38 passes in the image, with 39 results and none failed in its group. Accepted for image 33.
  - Next: the same test on arm64 in a virtual machine, then the real editors VS Code and Zed with image 33.
- 2026-12-30T15:50Z F38 also passes on arm64, on the test image of run 52765347155 in a virtual machine (4 KiB pages)
- 2026-12-30T15:50Z checked: A linked app's command runs in the environment; every other caller is refused
- 2026-12-30T15:50Z checked: Taking a link away closes what is open
- 2026-12-30T15:50Z Green on arm64 too: all 19 points of F38, the same as on x86_64. It goes on main with image 33.
  - An editor that is open while its link is taken away keeps the folders until it quits; its commands end at once. Settings says so before.
  - Open: a link after a restart of the whole computer, seen on image 33.
- 2026-12-30T15:59Z In image 33, whose full run goes since 16:01Z (52786450312).
