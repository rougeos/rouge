---
id: T2037
title: Files' package: on a USB stick an item is known to be the same while the app holds it
status: done
owner: t2037-held-items
area: kit
created: 2026-12-27
updated: 2026-12-27T18:47Z
parent: T2035
---

## Goal

The owner asked for external disks in Files (T2031). Most sticks have the file systems FAT and exFAT.

Files proves today that an item is still the same one by an identity that lasts (`identifyEntries`). These two file systems have none: they make an item's number up at each mount. So Files refuses there what it does in Home: rename, move, copy into a folder that was chosen.

While a program holds an item open, its number cannot go to another item. That is enough for one action, from the choice to its end. It does not last over a restart, and must never be told as if it did.

What is held keeps the volume busy: it cannot be ejected. So everything held on one volume must be let go together, at once, when an eject begins.

## Done when

- [x] On FAT and exFAT, in the check's own mounted images, an app can prove that the item of a name is still the one it holds: after an edit in place and a rename yes; after it was deleted and made again, replaced by another, or the volume mounted again, no
- [x] Each operation of @rouge-kit/fs has a line in the check for FAT and exFAT that says what it does there: rename, move, copy, a new folder, the Trash and back, opening, links; what it cannot do ends with a kind that Files can put into words
- [x] What is held can be let go at once, for all items of one volume together, and the check shows that the volume can be unmounted then and not before
- [x] The README says it, with an example; Apps knows how Files uses it

## Log

- 2026-12-27T11:44Z assigned: t2037-held-items
- 2026-12-27T11:44Z started
- 2026-12-27T11:46Z Read the package, the core and the volume check. Sent kit-coordinator the plan; waiting for the answer.
- 2026-12-27T11:48Z kit-coordinator accepted the plan with conditions (released is its own answer; refused names say the disk refused them; a measure for thousands of held items; case-only rename measured first). Writing the code.
- 2026-12-27T12:37Z 12:37Z: cancelling hosted job gh-52104913660 (compile and plain tests of bb7a4ebe2): 39 minutes in one command, probably standing still in a test. Reading its log and the code for it.
- 2026-12-27T12:39Z gh-52104913660 did not compile (a name used twice in the core) and then stood in the Node tests with no native module. Fixed; the next job has a time limit on every step. Started 12:39Z; usual length 10 to 15 min, I stop waiting at 25 min.
- 2026-12-27T12:44Z gh-52109866718: the module builds and the package's Node tests pass 83 of 83; the core's checks did not compile (one borrow) and clippy refused two casts. Fixed; next job started 12:44Z, usual length 3 to 5 min, I stop waiting at 15.
- 2026-12-27T12:48Z gh-52110410805: core's checks 132 of 132 and 47 of 47, clippy core clean, Node tests 83 of 83; one clippy line in node-host, allowed. Pushed 7a1447b29 to start the kit workflow (the volume step is in its unit job). 12:48Z; I stop waiting after 60 min.
- 2026-12-27T12:49Z Kit run 52110880274 runs; beside it hosted job gh-52110957588 puts six faults into held.rs one at a time (usual length 3 to 5 min, I stop waiting at 15).
- 2026-12-27T12:50Z What the red jobs said:
  - gh-52109866718: the checks of the core did not compile (a borrow in the new pulled-out check) and clippy refused two casts. Module built; Node tests 83 of 83.
  - gh-52110410805: core 132 of 132 and 47 of 47; clippy refused the eight arguments of the copy in node-host.
  - The first job stood in the Node tests with no native module, most likely linkedFolders.test.mjs (the file after the last one printed); not looked into.
  - Repaired from the reading of bb7a4ebe2 (committed, not pushed while kit run 52110880274 goes).
- 2026-12-27T12:53Z Faults on 7a1447b29 (gh-52110957588): clean 10/0; caught let-go-early, no-wait, late-hold-kept, released-as-other, no-limit. NOT caught: every-volume (the old test; the repaired test is run again now).
  - Pushed 8ec3b5385 [skip ci]. Waiting for two hosted runs on it (compile and tests; faults again), until 25 minutes from now, and for kit run 52110880274 (head 7a1447b29), until 13:50Z.
- 2026-12-27T12:58Z On 8ec3b5385: all six faults caught (gh-52111482557, clean 10/0). Compile run gh-52111454598: core fs:: 132/0, file_requests 47/0, core clippy and typecheck clean, fs Node tests 84/0; node-host clippy failed on two argument counts, fixed in 3e8fa30d7.
  - Holding 1,000 items: 18.6 ms, the app's thread stood 3.6 ms; 10,000: 104 ms, stood 7.2 ms; let go, it stood 0.9 and 2.9 ms. At most 32768 at once on that runner.
  - Waiting for kit run 52110880274 until 13:50Z.
- 2026-12-27T13:08Z Kit run 52110880274 (7a1447b29): unit red, both fs-volumes all-checks: my stick check expected 4 names where 3 are right, after exFAT; FAT was therefore not reached. Passed there: unmount EBUSY while held and free after release, mounted again is other, detached mount released, read only is EROFS (FAT and exFAT), disk pulled out during a copy gives failed EIO (a held item of it still answers same). exFAT: a rename that changes only the case answers exists; a plain rename says done and changes nothing.
  - Fixed and pushed; waiting for the new kit run until 40 minutes from now.
- 2026-12-27T13:27Z Kit run 52113233625 (8b526f981): unit red on one line of my stick check: exFAT answers EOVERFLOW, not EINVAL, to a name that is not text. FAT, by the kernel's code, answers a look at such a name with no such item, so the refusal is now read from the mount's options (482774193, pushed [skip ci], not yet built).
  - Sent the coordinator the measurements. Waiting: a hosted compile and test run on 482774193, then the behaviour jobs of 52113233625, until 40 minutes from now; then the next kit run.
- 2026-12-27T13:33Z Coordinator said yes to the case-change repair (second name <old>.renaming). Committed 9e21efc21. Waiting for hosted run gh-52116215043 (until 15 minutes from now), then a kit run for the volume checks, then the three faults on that step.
- 2026-12-27T13:37Z gh-52116215043 on 9e21efc21 passed (lint, typecheck, fs Node 84/0, core). Started a kit run with macOS for the volume checks; waiting until 40 minutes from now.
- 2026-12-27T13:55Z Kit run 52116714560 (94fd3bb90): every volume check passed (FAT and exFAT both, 135/0 twice); unit red only because the interface list was not rewritten, done in 0d2092f57. Now pushed three faults on the volume step (no name check before a copy, stick holds not kept open, a pulled disk told as the source's side); waiting for its unit job until 25 minutes from now.
- 2026-12-27T14:20Z Fault run 52118819543: all five volume-step check lines red, each for its fault (stick checks: a byte written before the refusal; own volume: unmount not busy; pulled out, FAT and exFAT: the wrong side). Reverted. Now the fault of the number without its mount; waiting for its unit job until 25 minutes from now.
- 2026-12-27T14:46Z Fourth fault seen (run 52121928498: own volume, another mount answered same). Reverted, main merged (one conflict, in the change notes). Waiting for the clean kit run on the merged head, until 45 minutes from now.
- 2026-12-27T15:14Z Clean kit run 52125081893 on 9152eae73 (main merged) passed: every job, volume checks 0 failed. Ready for the coordinator's review and landing.
- 2026-12-27T15:14Z checked: On FAT and exFAT, in the check's own mounted images, an app can prove that the item of a name is still the one it holds: after an edit in place and a rename yes; after it was deleted and made again, replaced by another, or the volume mounted again, no
- 2026-12-27T15:14Z checked: Each operation of @rouge-kit/fs has a line in the check for FAT and exFAT that says what it does there: rename, move, copy, a new folder, the Trash and back, opening, links; what it cannot do ends with a kind that Files can put into words
- 2026-12-27T15:14Z checked: What is held can be let go at once, for all items of one volume together, and the check shows that the volume can be unmounted then and not before
- 2026-12-27T15:14Z Handed in to the coordinator: head 9152eae73. Unticked: Apps being told how Files uses it.
- 2026-12-27T16:40Z On main with the forty-second version (c8de522f3). Apps has been told how Files uses it. Left: the README's example, tried in Files itself.
- 2026-12-27T18:47Z checked: The README says it, with an example; Apps knows how Files uses it
- 2026-12-27T18:47Z done

## Result

On main since c8de522f3 (the forty-second version). An app holds items of a USB stick with holdEntries, knows that they are still the same ones on FAT and exFAT too, and lets go of all of them with releaseHeld before an eject. The README has the example; Apps used it for the selection a dialog hands over (T2158): the unchanged file was accepted, both replacements refused, and nothing stayed open. Checked on made-up disks of the kinds that sticks have. A real stick comes with Files' own part (T2031, T2035).
