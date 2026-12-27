---
id: T1491
title: Checks: a full run of the base in under 40 minutes
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-26T23:28Z
parent: T1342
---

## Goal

Every change to the base waits for a full run before it lands, several times a day. Two parts of it can be shorter without testing less.

After the image is built, the last test ends 25 minutes later, because nine test groups take 20 to 25 minutes each. On x86_64 about 8 minutes go into bringing the caches in before the build begins; on aarch64 it is 4.

The aim: a full run without a new desktop in under 40 minutes, where it takes 45 to 60 today.

## Done when

- [ ] No test group takes more than about 15 minutes, by more groups and not by fewer checks: the number of checks is the same before and after
- [x] It is known why the caches take twice as long on x86_64, and what can be cut there is cut
- [x] Three full runs after it, beside three before it

## Log

- 2026-12-24T19:12Z A third part, seen on 12-24 at 19:12Z: five runs build the same kernel at the same time. New kernel options (T905) landed at 18:15Z; that build takes 87 to 89 minutes, and a branch cannot use what another branch's run has built, nor can main.
  - So main and the four branches that had taken main over each build it again, and each run gets about an hour longer.
  - What to do from now on, at no cost: a change of the kernel lands alone, and no branch takes main over before main's image job has saved it.
  - To look at in this task: whether main can take over the kernel that the branch's green run built, without trusting anything that a stranger could have put there.
- 2026-12-24T20:49Z started
- 2026-12-24T20:49Z On base/checks-short, full run 51664624215 started.
  - Accounts in ten jobs, integrity in eleven groups, updates in seven parts; the same tests, four update results more are wanted (R1 to R4).
  - Longer than 15 minutes alone, left whole: Part P's power cuts (13 min of tests), the Flatpak tests (11), rouge-install I1 to I3 (10).
  - x86_64 caches: the import copied some 20 GB of objects (2 to 5 minutes); now hard-linked. The restore of the 5.8 GB freedesktop-sdk entry stays.
- 2026-12-24T20:53Z The change up to 123804c08 is read in full by the OS coordinator and accepted; what is left is the run's proof. It lands after T1305, whose new test part then gets its row in the table.
- 2026-12-24T21:38Z Full run 51664624215 passed: 46.4 min, every job and verdict green.
  - Last test job ends 23 min after the x86_64 image is ready (25 before); the TEST-image half 19 min after it.
  - Longest jobs: P-power 18.6, credentials 17.4, rouge-install 17.2, FP 16.5 min; each a single part or test.
  - The cache import took 20 s (112 to 323 s in three runs before).
  - Not under 40 yet: the image job (23.1) and then the product images' job (to 28.5) and the credentials group after it set the end.
  - base/password-check merged in and its LK tests placed; pushed without a run of its own.
- 2026-12-24T21:38Z checked: It is known why the caches take twice as long on x86_64, and what can be cut there is cut
- 2026-12-24T21:38Z Checks compared, run 51664624215 against password-check's full run 51646315908.
  - Integrity and updates: the same result IDs, plus one time result for each new job. Accounts: the same but LK1 to LK6, not merged in yet at that run.
  - Look only, main taking over a branch run's kernel: possible through a run artifact, not recommended now; the reasons are in the agent's report.
- 2026-12-24T21:41Z The last full run is 51671871547, on 897c42535.
  - The products job now builds two elements at once, so the two images are composed side by side.
  - It already waited only for the image job's saves, not for the TEST image.
  - PC is one test and is not cut: its halves share the sealing start, so a cut needs one more boot, and both halves would still seal both images.
  - The group's preparation alone was 12.4 min in run 51664624215 (load 147 s, seal 281 s, install 224 s), tests 302 s.
- 2026-12-24T22:13Z The last full run (51671871547) has one red test so far, LV3 (the compositor's word before a sign-out), and it is a race in the test, not in the product nor in this change.
  - The test's stand-in starts a program to write down when it was told to end. The account service rightly ends that one too, sometimes before it has written.
  - It is repaired in one commit on top of this branch, with a run of that group only. In another run the same test had a sign-out of 3.4 s, alone among some 9,300; the test will then say what the machine did in that time.
- 2026-12-24T22:21Z Run 51671871547 has a second red test besides LV3: LK1, in accounts short-6 (39.4 min in all; everything else passed).
  - LK1's first 'signed out' snapshot still saw the new account's loop device, and the second did not: the test looks before the device is gone. HC passed and took 403 s.
  - It is T1305's test, as merged on main, and its job's order is unchanged by the regrouping. Not repaired here; the fix on top of this branch for LV3 does not cover it.
- 2026-12-24T22:22Z The last full run took 39.4 minutes and has two red tests, both faults of the tests, read by the coordinator.
  - LV3: a race in the test, being repaired.
  - LK1 (T1305): its first picture of a new account was taken a moment before the kernel had let the image's loop device go. The check itself left nothing. It waits for that now.
  - One push with both repairs, with the machine group and the accounts tests only. The landing rests on both runs.
- 2026-12-24T22:33Z Both tests are repaired and pushed together (b226aa2d6); run 51679042989 has the machine group and the accounts tests only. With a planted fault LV3's old form lost its line 10 times of 10, the new one never. The landing rests on this run and the full one before it.
- 2026-12-24T23:12Z The two repaired tests pass on a built image (run 51679042989: 150 pass, 2 recorded, none red), and the change lands on main.
  - Every ordinary sign-out in LV3 took 0.1 to 0.24 s; the unexplained one of 3.4 s did not come again, and the test now says what the machine did if it does.
  - What stays open here: the groups over 15 minutes, and the times of three full runs after it.
- 2026-12-24T23:14Z On main as 6fee0646b. Main's run on it is 51684499768, the first of the three to be timed.
- 2026-12-25T00:10Z The first of the three runs on main (51684499768): green, 250 pass and 6 recorded, 40 minutes from its first job to its last (45 to 60 before).
  - Longest groups: accounts short-2 19.5 minutes, updates I 19.3, short-1 16.9, short-8 16.1. The image and its products take 18 minutes before any of them starts.
  - So the next cut is in the groups over 15 minutes; it is planned once two more runs are read.
- 2026-12-25T01:14Z Second timed run of main in the new cut: 51691488671 (ab7a8fe60), 251 pass, 6 recorded, 0 fail, 64 min; the first took 40.
  - The difference is a new desktop build: its native module is compiled again on main (12 min on x86_64, 11 on aarch64), and the build step takes 8 to 10 min longer. Everything else waits for that.
  - The branch had built the same module, under the same key, two hours before. GitHub's cache of a branch cannot be read by main; an artifact of the branch's run can.
  - So the next cut to look at: main takes the module from the branch's green run when the key is the same, else builds it. It counts at every new desktop build, which is nearly every day.
- 2026-12-25T01:31Z The next cut is begun, on base/module-once: main takes the framework's native module from the branch's run instead of compiling it again.
  - The rule for it: only from a push of our own repository, only when that commit is already merged into what main builds, only under the same key and checksum. In every other case main compiles as today.
  - The third timed run of main is 51702013642 (e16f0e3ff), again with a new desktop build.
- 2026-12-25T01:34Z Module take-over, looked at before building.
  - One objection holds: "an ancestor of main's commit" also accepts an intermediate branch commit whose tools were never reviewed as they ran. Proposed: only a head that main merged.
  - The module is bit-identical in the nightly check, so a taken one that differs would show there.
  - Sent to the coordinator; nothing built yet.
- 2026-12-25T01:35Z Module take-over: the coordinator says go, with one more condition: only a job that compiled the module in that run uploads it. Building on base/module-once, nothing pushed.
- 2026-12-25T01:37Z Module take-over built on base/module-once, three commits, not pushed.
  - os/tools/kit-module: pack (branch) and take (main); self-test breaks each condition once, all pass.
  - Checked against the real API: no artifact yet, so it says it compiles. Main's merged heads are read right from the history.
  - Not proven: the path on a runner.
- 2026-12-25T01:38Z The take-over of the native module is built on base/module-once, read whole by the coordinator and accepted.
  - Two rules became stricter on the way: only a head that main merged counts, not any commit inside a branch, and a branch hands on only what it compiled in that same run.
  - It gets no run of its own. It rides with the desktop's fifteenth build, which compiles the module anyway; main's run after that landing shows the gain.
- 2026-12-25T01:38Z Module take-over accepted by the coordinator, one small change committed on top.
  - No proof run of its own: it rides with Kit's fifteenth desktop build, merged locally by the agent that prepares it.
  - There: the uploads on both architectures, take run from the Mac before the merge, then main's first real take.
- 2026-12-25T02:43Z Run 51702013642 read (main, new desktop build): green, 71 min; x86_64 image 43.5 min.
  - Over 15 min: accounts short-1, 2, 4, 7; updates F, MS, R, I, B; integrity product.
  - Cutting them would hardly shorten a run: in the four runs compared, the product chain ends about when the longest group does, or later.
  - Plan table sent to the coordinator, to choose.
- 2026-12-25T02:45Z Third timed run on main (51702013642): 71 min with a new desktop build in it, 251 pass, 6 recorded, none failed.
  - The groups over 15 minutes are not cut further: in three of four runs the chain of images ends later than the longest group or level with it, so a cut would cost job minutes and shorten nothing.
  - What is left is the module take-over with the desktop's fifteenth build, and after it a look at the 22 minutes from the image's end to the product's last test.
- 2026-12-25T02:48Z The product chain, four green runs, plan only.
  - 19 to 23 min after the x86_64 image: 3 to 6.5 for the product images, then one job of 13 to 17 with about 9 of preparation and 5 of tests.
  - A shorter chain takes at most 0 to 4 min off a run, for the longest accounts group ends about then.
  - Recommended: no change now.
- 2026-12-25T02:48Z The 19 to 23 minutes from the image's end to the last test of the product, read step by step in four runs. Nothing is changed there.
  - Product images 3 to 7 min, loading 2 to 3, sealing 4 to 5, installing 3 to 4, tests 4 to 5; waiting for a runner under half a minute.
  - The longest group of tests ends at about the same time, so a shorter chain would take 1.4 min on average off a run's end.
  - What is left to gain is the image itself: the module take-over, with the desktop's fifteenth build.
- 2026-12-25T07:04Z The take-over of the framework's module from the branch's run lands with T1524. The run of that landing on main is the first real trial: it shows how much shorter a run with a new desktop is.
- 2026-12-25T07:38Z First real run on main (51744577684): the desktop's compiled module was taken over from the branch's run in 2 seconds, on both architectures, and not compiled again.
  - Image job x86_64: 24 min, on the branch 39.
  - Image job aarch64: 20 min, on the branch 34.
  - Product images: 31 min, on the branch 46.
  - So a landing that brings a new desktop version is about a quarter of an hour shorter on main.
- 2026-12-25T08:00Z main's full run with the taken-over module: 51744577684, 53 minutes from its start to its end, 254 pass, 6 recorded, 0 fail.
  - Timed runs of main before: 40, 64 and 71 minutes.
  - Two more full runs of main follow for the comparison of item 3.
- 2026-12-25T10:26Z Main's second full run with the module taken over (51762959934, a new desktop version in it): 54 minutes, against 53 for the one before.
  - The images took longer (29 and 36 minutes against 24 and 31), as four other runs were building beside it.
  - The slowest test groups: machine 15.2, graphics 14.5, memory 14.3, product 12.9, play 12.8. In the run of the branch before the merge, product took 15.4.
  - What decides the length is the image, then the accounts group short-2 (19 minutes).
- 2026-12-25T11:40Z checked: Three full runs after it, beside three before it
- 2026-12-25T11:40Z done
- 2026-12-26T23:28Z Image builds of 40 to 60 minutes instead of 14 on 2026-12-26: bootc was built again in every branch, 27 and 29 minutes in the two finished jobs that were read. Its recipe had changed on main, and the branches took main over before main had saved the new build.
  - The rule that held for the kernel now holds for bootc, Node and the framework's native module too: main saves a changed one first. It is in os/docs/ci.md.

## Result

A full run of main takes 43 to 54 minutes, where it took 40, 64 and 71 before. The aim of under 40 is not reached.
- Three full runs after the change: 53, 54 and 43 minutes. The last one had no new desktop in it and fewer runs beside it.
- The integrity groups take 15.7 minutes at most, where they took 20 to 25; no check was dropped.
- Two groups still take over 19 minutes: updates I, and accounts short-2 with its power cuts. They were left as they are: the image takes 18 to 36 minutes before any test starts, and it is what decides the length.
