---
id: T1622
title: Memory guard: what changes before it may pause apps
status: done
owner: t1622-guard
area: os
created: 2026-12-26
updated: 2026-12-31T04:20Z
parent: T1308
---

## Goal

The memory guard may pause apps when memory runs out, and nobody at the computer can be hurt by it.

The guard lands as a watcher: it writes down when it would pause, and pauses nothing. The second reading, on 2026-12-26, judged it with pausing switched on. It found three things that have to change first, and four smaller ones. None of them touches what is shipped.

The desktop's dialog (T1485) and this come before the switch. The switch itself is a change of its own, with a full run and a trial on the test PC.

## Done when

- [x] The three points that must change and the smaller ones are repaired, each with a test that fails without the repair
- [x] An app of ours that was ended while paused opens again
- [x] One person's programs cannot end the pause for the others, tried in a test
- [x] Both outside harnesses have read the guard as it is after that

## Log

- 2026-12-26T12:08Z Codex has read the guard too. Its points are again about pausing, not about what lands. Beside the first reader's: a group that is renamed or moved while it is paused, a list that cannot be read at a start, freeing memory that goes on after "go on", and readings that failed and count as calm. The full text is with the OS coordinator.
- 2026-12-27T14:58Z started
- 2026-12-27T14:58Z Branch base/guard-pause from main, own worktree. First: each point of the two readings as a failing test, and a page on pushing a paused app's memory out.
- 2026-12-27T15:51Z Repairs for the review points and the memory push written; unit and helper tests pass. Now: each test run with its repair undone. A check of mine used up the inodes of the build machine's /tmp for a while; cleared.
- 2026-12-27T15:53Z Review points repaired on base/guard-pause (066b6fd3a); 66 unit and 2 helper tests pass, each new one failed with its repair undone. Pausing stays off. Waiting for the image run [integrity:memory] (52133346231).
- 2026-12-27T17:40Z Review points repaired and pushed to base/guard-pause; base run [integrity:memory] and accounts-root started. Pausing stays off.
- 2026-12-27T18:06Z Third reading: the form changes (wish against fact); writing the all-orders test first, to run on today's code.
- 2026-12-27T18:17Z The third reading's points are sorted. The core gets a simpler form instead of single repairs: one table of what is wanted and what is known, one function that compares them, and a test that tries every order of events against a stand-in kernel. Pausing stays off.
- 2026-12-27T18:40Z Rebuilt as wish against fact, with the all-orders test; green locally, committed, not pushed: it came out larger, so the coordinator sees it first.
- 2026-12-27T18:49Z Four points done, main merged, one stale and one reworded guest check; pushed for [integrity:memory].
- 2026-12-27T20:08Z base/guard-pause at 9eea99ea0: base run and accounts-root green; with the coordinator to merge, pausing off.
- 2026-12-27T20:09Z blocked: Accepted, pausing off; lands with the fifteenth. Before pausing is switched on: the desktop's dialog, and both outside readers once more
- 2026-12-28T00:31Z MG1 pushed-out: the guard is right, the check depended on timing; repair on base/guard-enough eb5be1431 (no run of the image), unit faults being tried on a hosted runner.
- 2026-12-28T00:32Z base/guard-enough eb5be1431 ready to merge into base/joint-15: unit faults in both directions turn red (hosted gh-52195075403); the image checks are not yet run.
- 2026-12-28T00:49Z Room in MG1 judged against the pause's own start (0645aac2d); three runs of MG1 on the images of 52185682085 under way.
- 2026-12-28T01:04Z MG1 green three times side by side on 0645aac2d (runs 52197641621, 52197654151, 52197667253). Available at the pause and at the end: 11 to 1004, 8 to 934, 32 to 921 MiB. The margin of 200 MiB stays.
- 2026-12-28T01:45Z blocked: On main with the fifteenth joint branch, pausing switched off. Before it is switched on: the desktop's dialog, and both outside readers once more.
- 2026-12-28T22:20Z To do before pausing is switched on, asked for by the desktop (T1485):
  - the guard reads an app's id also from the unit of its X server (rouge-x11@ID-N.service), so that the question has one line for the app and End ends both.
- 2026-12-29T03:10Z unblocked
- 2026-12-29T03:10Z The desktop's question for memory is on main with its sixty-eighth version. The last piece begins: the app's X server counts as the app, and the switch. It lands after the twenty-fourth joint branch, once both outside readers have read it.
- 2026-12-29T03:11Z started
- 2026-12-29T03:11Z Preparing the switch on base/guard-switch: the desktop's X server units first, then pausing as shipped.
- 2026-12-29T03:26Z X server units count as their app (tests, red without). Pausing is installed by its own element, only beside the desktop (TEST/dev images); MG1 and M1 updated. Source checks pass; no image run yet.
- 2026-12-29T04:18Z base/guard-switch is ready to read (3 commits, local). It must not land before the image's compositor and desktop pins carry the memory question: the pins on main do not yet.
- 2026-12-29T04:18Z Correction to the pins: the twenty-fourth joint branch's compositor and desktop pins have the memory question, main's do not yet. The switch lands after it, never before.
- 2026-12-29T04:22Z Read by the coordinator: base/guard-switch 288153f787 (three commits). Pausing goes only into images that have the desktop, for now TEST and dev.
  - It lands after the twenty-fourth, whose desktop has the question. Both outside readers have the text now. Its first image run comes after their points.
- 2026-12-29T04:29Z The first outside reading is in. The coordinator's decision from it: a person's apps are paused only while that person has a desktop that is connected and can ask. With nobody to ask, the guard only watches.
  - That also settles what was open for an image for people: somebody signed in without a desktop. Review points are being sorted; the second reading is still running.
- 2026-12-29T04:44Z assigned: t1622-guard
- 2026-12-29T05:46Z Tried on a machine of our image: pausing with and without telling the person's service manager. The answer is with the coordinator; no code changed.
- 2026-12-29T05:46Z Tried on our image: the guard does not have to tell a person's service manager that it pauses an app. That part is taken out, about 950 lines.
  - Review points are being repaired. Pausing stays switched off until then.
- 2026-12-29T05:47Z Taking the helper out; the rules for pausing are tried on a test VM first.
- 2026-12-29T05:59Z Tried the three repair rules on a test VM: they work, but one needs a different check than the one ordered (that one would take a new right). Code unchanged; the coordinator decides.
- 2026-12-29T05:59Z The rules for pausing were shown to work on a machine. They need no new right for the guard. The code is changed now.
- 2026-12-29T06:21Z Memory guard, local commits: units are frozen and thawed by their file alone (the helper is gone), and a unit that its manager is busy with is not left frozen. Unit tests pass. Trying the binary on a test machine next.
- 2026-12-29T06:47Z Memory guard checked on a test machine: the memory test's parts pass but one line that the way of installing explains, and a paused app now sees its end signal at a sign-out. Two local commits wait for the coordinator's reading; nothing is pushed.
- 2026-12-29T07:11Z Review points repaired in code, unit tests pass; now checking them on a test machine.
- 2026-12-29T07:47Z Review points are repaired on a local commit: unit tests pass and the memory test's parts pass on a test machine. It waits for the coordinator's reading; nothing is pushed.
- 2026-12-29T07:52Z The review points are repaired and read. Apps are paused only while a desktop is there that can ask.
  - In image 25; two last readings are under way.
- 2026-12-29T09:32Z Review points repaired, and it is in the twenty-fifth image, whose full run is under way (run 52484854570). Its own tests (MG1, MG2) run there on an image for the first time.
- 2026-12-29T11:06Z Image 25's full run: the question came, the chosen app ended and the others went on. Three services of the desktop were listed beside the apps; they now stand with the desktop. Being tried again.
- 2026-12-29T11:11Z Image 25's second full run has started, with the repairs of the first.
- 2026-12-29T12:13Z Tried in a virtual machine with image 25: the desktop's services run in the session's own slice, the question at an app's first start comes, and the services behind it answer. The portal has its private network. The test of the memory guard on it is running.
- 2026-12-29T12:15Z Tried with memory running out: the question names apps only, only apps are paused, and nothing of the desktop's or of a second person's is. It closes when image 25 is on main.
- 2026-12-29T12:15Z Tried in a virtual machine with the changed units over the test image: the desktop's services are beside the desktop, and the memory question lists apps only.
- 2026-12-29T12:50Z checked: The three points that must change and the smaller ones are repaired, each with a test that fails without the repair
- 2026-12-29T12:50Z checked: Both outside harnesses have read the guard as it is after that
- 2026-12-29T12:50Z Image 25 is on main. When memory runs out, the desktop asks; the chosen app ends, the others wait and go on, and a person without a desktop is not paused. Both parts of its test were green on the image.
  - Two points stay open because no test shows them yet: that the ended app opens again, and that one person's programs cannot end the pause for somebody else.
- 2026-12-29T14:30Z The tests for the last two points are being written.
- 2026-12-29T14:32Z Writing the two missing rows; trying them on the arm64 test image.
- 2026-12-29T15:38Z The two rows are written and were seen failing and passing on the arm64 test image; a local commit waits for the coordinator's reading.
- 2026-12-29T15:38Z Two open tests are written and green on a virtual machine: an app of ours that is ended from the question opens again afterwards, and the guard's rules between two signed-in people hold. The first goes into image 29's suite.
- 2026-12-29T17:18Z Its two new checks go in with image 29, whose full run comes next. No agent is at work on it until then.
- 2026-12-29T18:58Z Nobody works on it at the moment: its rows are in image 29, whose full run began at 18:34Z. It goes on with that run's result.
- 2026-12-29T20:39Z checked: An app of ours that was ended while paused opens again
- 2026-12-29T20:39Z checked: One person's programs cannot end the pause for the others, tried in a test
- 2026-12-29T20:39Z Both open points are seen on image 29 (full run 52586903756, tests MG1 and MG2):
  - an app of ours that was ended from the question opens again with a window, and the programs of one person cannot end the pause of another's apps.
  - It closes when image 29 is on main.
- 2026-12-29T22:19Z blocked: Finished and part of image 29, whose tests are green. It closes when image 29 is on main.
- 2026-12-29T23:17Z done
- 2026-12-31T03:09Z Coordinator: in image 34's full run the guard paused the apps, and then gave up on moving their memory to swap after 138 MiB, with 3.8 GiB of swap free. In image 33 the same test moved 2.2 GiB. The person was asked, and ending one app gave the memory back, so nothing hung. Whether the guard gives up too early is being looked at.
- 2026-12-31T03:45Z Coordinator: repeated on the same image, the memory test is green: the guard moved the paused apps' memory out as in image 33. So it stops early now and then, not always. The look at why goes on.
- 2026-12-31T04:09Z Coordinator: the cause is found. The guard judged a paused app by the first 16 MiB it pushed out. Where just that part compressed badly, it left the app, with 3 GiB still to push. It now judges by eight such steps together; a test with a bad first step was added. Read by the coordinator, for image 35.
- 2026-12-31T04:20Z Coordinator: in image 35, whose full run goes since 04:20Z (52900457815).

## Result

On main with image 29. The memory guard's review points are repaired, an app that was ended while paused opens again, and one person's programs cannot end the pause for another.
