---
id: T264
title: Reproducibility check: it no longer finishes within a job's time limit
status: done
owner: os-coordinator
area: os
created: 2026-12-21
updated: 2026-12-25T00:39Z
---

## Goal

The reproducibility check finishes again.

Found on 2026-12-21: the run started by hand on 2026-12-19 (50492051212) was cancelled by its own limit: its second build was stopped at 330 minutes, the first had taken 312.

The last good run, on 2026-12-18 and before Node and the framework's module were elements, already took 315 and 198 minutes for the two builds (same work, two hours apart).

A hosted job may run 360 minutes at most, so the check as built (everything of ours twice, each in one job, no cache) cannot hold what the image has become.

AGENTS.md: bit-for-bit identical images are a goal, measured on every build.

## Done when

- [x] Where the 312 minutes go is measured per element (kernel, Node, the module, the rest), and why two builds of the same thing differ by two hours
- [x] The check is split so that no job is near the limit (for instance one pair of jobs per heavy element, compared separately), or made lighter in a way that still proves what it claims;
  - a run on main is green with Node and the module in it
- [x] os/docs/ci.md says how long it takes and when it runs

## Log

- 2026-12-21T10:15Z Coordinator: the run of the reproducibility check that a push started on 2026-12-21 at 06:14Z (50741342081, the services merge touched one of its tools) cancelled by me after four hours: it could only end at its 330-minute limit, as the one of 2026-12-19 did, and held two runners meanwhile
- 2026-12-23T16:17Z OS coordinator: taken up now, after T877 by the same agent. Nobody has measured whether two builds are the same since 2026-12-19.
  - First where the time goes, from the logs that exist; then a proposal of one page before anything is built.
- 2026-12-23T16:18Z started
- 2026-12-23T16:21Z checked: Where the 312 minutes go is measured per element (kernel, Node, the module, the rest), and why two builds of the same thing differ by two hours
- 2026-12-23T16:21Z Where the time goes, from the logs of 50221684510 (2026-12-18) and 50492051212 (2026-12-19):
  - Two builds of the same thing differ by two hours because of the runner's processor: every one of the 30 elements of a minute or more was slower on an AMD EPYC 7763 than on an Intel Xeon 6975P-C, 1.36 to 1.87 times.
  - Minutes on the faster one: Node 94, the kernel 49, bootc 20, the framework's module 15, freedesktop-sdk's 185 unserved elements 103, the rest 21. On the slower one the whole list would take about 480 (worked out), and a job may have 360.
  - A proposal of one page is written for the coordinator: one more build of each group, compared with what main ships, and only when its key has no verdict yet.
  - Nothing is built or pushed before it is read.
- 2026-12-23T16:22Z OS coordinator: the proposal is accepted. Each heavy piece is built once more and compared with what main ships, only when that exact piece has no verdict yet; the images after each green run of main that changed them.
  - Why it stopped ending: the processor a job happens to get makes it 1.4 to 1.9 times slower, and Node and the framework's module were added since.
  - First a trial with the kernel alone, which must also turn red on a planted difference.
- 2026-12-23T16:22Z The proposal is taken: one more build of each group, compared with main's own artifact. The trial first, on base/repro-split: the kernel alone, and the mechanism on a small element.
- 2026-12-23T16:27Z A tool, os/tools/build-again: it keeps main's artifact, deletes it, builds again and compares everything the artifact holds. Pushed to base/repro-split with a workflow of that branch only.
  - Read in BuildStream's source: an artifact keeps no date and no file mode but the executable bit, so only an archive (an image's layers) can differ in those; there the entries are compared one by one.
  - First run: two small elements, then one made to differ each time, which must turn the job red.
- 2026-12-23T16:37Z The mechanism is proven on hosted runners, run 51381706005 (7 minutes, red on purpose at its last step):
  - rouge/layerkeep.bst and rouge/accounts.bst were deleted, built again (21 s and 1 min 54 s) and are identical to what main ships.
  - The planted element was called DIFFERENT, the job red. Named: a file's contents, a link's target, a file more and one less, seven executable bits, and inside an archive one entry's contents and another's date. The files that never change were not named.
  - Now the kernel, its relink kit and NVIDIA's modules, once, on one runner.
- 2026-12-23T17:42Z The kernel, once, run 51383867390 (green, 63 minutes on an Intel Xeon 6975P-C, the fastest processor seen):
  - kernel/linux.bst (3371 files), kernel/relink-kit.bst (1188) and nvidia/kernel-modules.bst (5) were deleted and built again, and are identical to what main ships.
  - The kernel's second build took 50 min 54 s and NVIDIA's modules 4 min 16 s. Restoring and importing the caches took 2 minutes, fetching sources 5.
  - On the slowest processor the same job is worked out at 100 to 110 minutes; its limit is 200.
  - The trial is over. The other jobs are not started: the coordinator reads this first.
- 2026-12-23T23:26Z The coordinator accepts the form. Steps 2 and 3 begin: the other jobs, the lint, repro.yml off pushes, the docs. Main is merged into base/repro-split.
- 2026-12-23T23:39Z The whole check is written and runs once from the branch, by hand: run 51465304482, against main's run 51365989487.
  - Five jobs: kernel; Node; bootc with the framework's module and tools; freedesktop-sdk's elements that its public cache does not serve; our other elements with the three images.
  - An element is built only when its key has no verdict yet. The verdicts are one small file that each run hands to the next, 90 days a verdict.
  - An image's layers are paired by their place before a file in them is named. The planted element now holds an image with one layer that changes.
  - own-elements check, in base.yml's lint, refuses an element in no group; proven on three planted ones.
  - Read from the old check on main (51354768752, cut again: one build ended after 291 minutes, the other was cut at 330 in the middle of Node). Fast processor and slowest, in minutes: kernel 46 and 87, bootc 18 and 31, Node 81 and not finished, freedesktop-sdk's 184 elements 89 and 146 for 173 of them.
- 2026-12-24T00:31Z The new check's first real finding, run 51465304482: kit/node-host.bst does not come out the same twice.
  - One file differs, /usr/share/rouge-kit/build/memory.txt: the memory and the seconds its compile took, which the element installs. The module itself and its 129 other files are identical.
  - It is in the TEST and dev images only. The old check never got far enough to see it: the module was added after its last finished run.
  - Two jobs have ended. image: 60 of 60 identical, the three images among them, and every planted difference found, in 51 minutes. bootc and the framework: 4 of 5, red for this file, in 50 minutes.
  - The kernel, Node and freedesktop-sdk's part are still building.
- 2026-12-24T00:32Z The coordinator's answer on kit/node-host.bst: both files go out of the element, memory.txt and settings.txt, with the next desktop pin (T1110), which moves the module's key anyway, so its compile is paid once.
  - Cause: the element installs the memory and seconds its own compile took, and the processor count, which are the build machine's and not the source's.
  - Until then the rust job is red for that one file, and that is the right answer. This branch lands with it known.
  - The first daily run after the pin is the green run on main this task asks for.
- 2026-12-24T02:15Z Run 51465304482 has ended after 156 minutes, every job far from its limit. 246 elements were built again; 245 are identical to what main ships.
  - A correction to the entry above: the image job compared 53 elements, not 60. I had counted today's list; main's run is some commits older and does not have seven of them. All 53 are identical, the three images among them.
  - Kernel: 3 of 3, 105 minutes on an EPYC 7763, the slowest processor. Node: 1 of 1, 87 minutes on an EPYC 9V45.
  - freedesktop-sdk's part: 185 of 185, 156 minutes on a Xeon 8573C. 184 were built; cryptsetup its own cache serves again, so that copy was compared.
  - bootc and the framework: 4 of 5, 50 minutes on an EPYC 9V74, red for the one known file.
  - The 245 verdicts are saved in one file of 12 kB for the next run.
- 2026-12-24T02:50Z Ready to land: base/repro-split, code at 5b6a67daa, the docs after it. The second run on that code, 51489851023, took 34 minutes and 65 of runner time.
  - The verdicts carry over: kernel, Node and freedesktop-sdk's part had nothing new and ended in a minute and a half each.
  - The image job built the 29 of 60 elements that had moved, all identical, and found every planted difference. The framework's module is red for the one known file.
  - Built two times by hand works on a hosted runner: run 51489855353, 3 minutes, test/cargo-vendor.bst, identical.
  - os/docs/ci.md says when it runs (every day at 18:17 UTC and by hand), what it costs a day, what to do when a job is red, and what is lost: nobody builds the whole chain from nothing any more.
- 2026-12-24T02:54Z checked: os/docs/ci.md says how long it takes and when it runs
- 2026-12-24T02:54Z Read whole by the coordinator and landed on main. What cannot be compared is never called identical, and every run shows with a planted element that a difference is found.
  - The daily run is read by the coordinator with the day's report. A red run holds nothing up, so nobody else would see it.
  - Left: the first green run on main with Node and the module in it. It needs the desktop's next pin (T1110), so it is started by hand once that is on main.
  - How a release compares what it signs is written as open in the boot integrity spec.
- 2026-12-24T03:14Z The agent's worktree, local branch and scratch files are removed; the logs of the runs named here are kept. The remote branch and its caches are the coordinator's.
- 2026-12-24T06:39Z Run 51524230431 (by hand, main's artifacts of 3be34aea2): the job for freedesktop-sdk's own elements stopped before it compared anything.
  - os/tools/own-cache export-keys copies the artifacts it is given and died on an object that is named and not in the cache (FileNotFoundError). The same job passed in 51489855353.
  - The other four jobs are still building. What to do about it is decided when they have ended.
- 2026-12-24T08:07Z Run 51524230431 has ended: image, rust, kernel and node are green, each built twice and identical. With them the framework's module is identical for the first time.
  - The job for freedesktop-sdk's part stopped on one incomplete artifact in the restored cache, before it compared anything. An agent repairs it: the element is named, the others are compared, and it is found out how a cache entry can hold half an artifact.
- 2026-12-24T08:08Z assigned: t264-repro
- 2026-12-24T08:08Z Started on the fdsdk job's FileNotFoundError (run 51524230431); worktree base/repro-missing.
- 2026-12-24T08:11Z Cause found in the code, being confirmed: own-cache.py traverses only the first ref of a strong key and copies every ref of it; two elements with one key (cryptsetup and cryptsetup-lvm2-stage1) then leave the second's log out of the saved entry.
  - Repair pushed to base/repro-missing; a temporary diagnostic run on it: 51542837041 (restores main's two fdsdk entries, builds only test/cargo-vendor).
- 2026-12-24T08:22Z Confirmed on main's own entries (run 51543068334): in the fdsdk-cache entry (run-51227671453) cryptsetup-lvm2-stage1's refs lack their high diversity meta (2f54e9e5) and build log; the fdsdk-all entry is whole (934 of 934).
  - BuildStream 2.8.2 shows that element as buildable, not cached, so an image build pulls or builds it and is not misled.
- 2026-12-24T08:29Z Repair proven on main's own entries (run 51544748560, green): main's own-cache dies on object 2f54e9e5 again; the repaired one copies 184 artifacts and leaves out and names cryptsetup-lvm2-stage1 (high diversity meta, build log); test/cargo-vendor built twice goes through the whole comparison, identical.
  - Ready on base/repro-missing (repro.yml unchanged in the net diff; the temporary diagnosis commits are in its history). Left for the coordinator: base.yml's 'cp -an fdsdk-new' keeps a restored broken ref over a rebuilt one.
- 2026-12-24T08:30Z The repair is read and on main: an artifact that lacks a piece is left out and named, and the others are compared. Elements with one and the same key are told apart.
  - A saved entry with a missing piece is mended when the element is built again; before, the old one was kept.
  - Until then the daily check names one element as not compared.
- 2026-12-24T10:08Z On main's full run 51550102608 the change of the cache tool behaves: every image job green. Left: one daily check on main that is green with Node and the module in it.
- 2026-12-24T20:25Z The daily run has not started by its clock: the first turn was 18:17Z today, and at 20:25Z GitHub had started none (it has never started any run of this repository by a clock). GitHub reports no trouble.
  - Today's check is started by hand as soon as main's run 51640776557 has ended, on what main then ships.
  - If tomorrow's turn passes as well, the cause is looked for, or main's own run starts the check once a day.
- 2026-12-24T21:16Z Today's identical-build check is started by hand on main, after main's green run. Tomorrow after 18:17Z: whether GitHub starts it by its clock.
- 2026-12-24T22:56Z assigned: os-coordinator
- 2026-12-24T22:56Z Today's check (51668423135): image, Rust, Node and kernel are green, each built twice and identical. The part for freedesktop-sdk's own elements is still building (1 h 40 min so far). The coordinator reads it when it ends.
- 2026-12-24T23:14Z GitHub's clock did start today's check, 4 h 47 min late: due at 18:17Z, started at 23:04Z (51683179520, on 909d540dd). It waits until the one started by hand has ended.
  - So nothing is moved into main's own run. A daily check that has not come by the evening is late, not missing.
- 2026-12-24T23:53Z Today's check (51668423135) has ended: 183 of 185 parts that we build of freedesktop-sdk are identical, none differs, and image, Rust, kernel and Node are green. It is red for two parts that were not compared.
  - cryptsetup: main has freedesktop-sdk's own copy, which its cache serves. Nothing of ours was built, so there is nothing to compare.
  - cryptsetup-lvm2-stage1: main's saved copy lacks a part since 23 December. BuildStream takes it as absent, so main would build it when it next needs it.
  - The check now settles both: the first is named as not ours, the second is built two times and compared. One of our own parts that is missing stays red.
  - It is run once more by hand on main with that.
- 2026-12-24T23:54Z Built twice on their own (51688883235): cryptsetup-lvm2-stage1 is identical. cryptsetup came from freedesktop-sdk's own cache both times, as thought.
  - The full check with the repaired tool is queued on main: 51689640057.
- 2026-12-25T00:39Z checked: The check is split so that no job is near the limit (for instance one pair of jobs per heavy element, compared separately), or made lighter in a way that still proves what it claims;
- 2026-12-25T00:39Z done

## Result

The check ends, and is green on main with Node and the framework's module in it (run 51689640057).
- Of 258 parts, 257 come out the same, byte for byte, when built again. The last one is freedesktop-sdk's own copy, served by its cache, and not ours to compare.
- A planted difference still turns it red.
- It runs once a day; a part is built again only when its key is new, so a day with few changes takes minutes.
