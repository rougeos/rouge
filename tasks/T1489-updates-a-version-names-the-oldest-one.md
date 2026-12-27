---
id: T1489
title: Updates: a version names the oldest one it can follow, and an older computer goes over a step in between
status: done
owner: t1489-step
area: os
created: 2026-12-24
updated: 2026-12-26T17:35Z
---

## Goal

A computer that was off for months goes from an old version straight to the newest one. Some changes cannot be made in one such jump: a Mac's kernel that needs newer boot pieces (T261), or a new arrangement of a person's folder that the version before must still be able to read (T783).

So a version must be able to say which is the oldest one it can follow. A computer older than that takes the version in between first, by itself, and then the newest.

Nobody should have to know about it: Settings shows one update, and at most a second restart.

## Done when

- [x] An image names the oldest version it can follow; sealing refuses a wrong one
- [x] The updater takes the version in between first, found by its name, and says plainly what it does and why
- [x] A test goes over a stepping stone, and shows that a computer that is new enough goes straight
- [x] What is a stepping stone, and when one is needed, is written for those who publish a release

## Log

- 2026-12-25T06:53Z started
- 2026-12-25T06:53Z assigned: t1489-step
- 2026-12-25T06:54Z Design of one page written (a list of stepping stones carried by each image, found by version tag). Sent to the coordinator; no code yet. Found: the registry's pruning would remove a stepping stone after 30 days, so it has to keep the listed ones.
- 2026-12-25T06:55Z The design is read and accepted: an image lists the versions that an older computer must take first; the updater takes the first one it lacks, then goes on to the newest by itself after the restart.
  - If such a version cannot be found, nothing is installed and it says so. The newest is never taken instead.
  - It is the same mechanism as the change of a signing key in spec 21, not a second one. Building starts.
- 2026-12-25T07:07Z Built on base/step-between, not pushed: updater, the finishing service, checks before publishing and pruning, test ST, docs.
  - Self-tests of rouge-update, rouge_version and dev-publish pass, service-check sources passes; no run and no VM yet.
  - The updater from before this reads a record that holds what is still to come (tried with its own code).
  - Heads sent to the coordinator; the first run comes after it has read them.
- 2026-12-25T07:08Z Built, and read whole by the OS coordinator: accepted, with three small changes. The first run comes next; it is also the first one with the fallback of a bad update (T054) and a Mac's boot files (T261) in one tree.
- 2026-12-25T07:10Z Three changes after the reading (unread labels, the finishing service offline, spec 08), pushed once: run 51744922201, the image and the update tests.
- 2026-12-25T07:50Z Run 51744922201 read: red on B1 to B7 only (the known early command after login, repaired elsewhere; not looked into).
  - ST1 to ST3 and PT-ST pass; the ST job took 12.8 min.
  - E-bundle, C-cuts, G1 to G3 and every other update test pass.
  - Installing with a followed registry name that is not up yet works.
- 2026-12-25T07:51Z The first run, read by the OS coordinator: the three new tests pass.
  - A computer older than the version in between installs that one first and the newest by itself after the restart.
  - A computer that is new enough goes straight and never asks for it.
  - When the version in between is not published, nothing is installed, with one plain sentence.
  - The check before publishing was tried on the real registry, reading only, and works for both architectures.
  - It lands with the shared branch, after the outside readings (T1487).
- 2026-12-25T08:13Z The first of the two outside readings (Gemini), over the updater with the fall-back and the version in between together. Every finding was checked against the code by the OS coordinator.
  - Taken: ten small repairs, in the updater, in the check before publishing and in the sealing. They are being made on this branch.
  - The one that matters most: when an update's download fails, what was still to come after it is now forgotten too.
  - Not taken: findings that the code or bootc's own way of working rules out.
- 2026-12-25T08:20Z Repair round after the review: the ten points are in, committed locally, not pushed.
  - Each new self-test was seen failing before its repair.
  - The order after systemd-bless-boot was tried with throwaway units of the same shape: right on a counted and an uncounted start; without it the counted one runs too early.
  - Not run: a build or the update tests.
- 2026-12-25T08:22Z The ten repairs after the first outside reading are made and read by the OS coordinator (local, on the branch).
  - The check before publishing was tried read-only on the real registry again: today's published images pass its stricter form.
  - They are tested on a started image with the joint branch's next run.
- 2026-12-25T09:35Z blocked: Finished and tested on the shared branch. It lands after the second outside reading, which waits for the owner's answer in T1487.
- 2026-12-26T12:11Z Review points repaired, committed locally, not pushed.
  - Each has a self-test that was seen failing with its repair taken out.
  - A power-cut test P-d is written but not run: no images to try it with here.
  - Not run: any build or update part.
- 2026-12-26T12:12Z The repairs are read and accepted by the OS coordinator and are on the joint branch. A version that may not be skipped is now installed first however the newer one is asked for, and the rest of a two-step update survives a lost network, a restart and a power cut. Codex's reading is still to come.
- 2026-12-26T12:23Z Further review points repaired, committed locally, not pushed.
  - Each new self-test failed before its repair.
  - To decide: a listed version that does not start can now only be replaced by one published before it was listed.
  - Not run: any build or update part.
- 2026-12-26T12:24Z The second outside reading is done, and its six points that hold are repaired, read and on the joint branch. A version that must not be skipped is now itself asked what it needs first, by us before it is published and by the computer before it is installed.
  - Decided by the OS coordinator: a listed version that does not start cannot be replaced by a build made after it, for now. Only our own publishing script stands in the way, no computer does, so the way is written when the case comes.
- 2026-12-26T13:31Z blocked: Its review points are repaired and merged into base/joint-1. It lands with that branch, once the last repairs of its other parts are in and its full run is green.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T17:35Z checked: An image names the oldest version it can follow; sealing refuses a wrong one
- 2026-12-26T17:35Z checked: The updater takes the version in between first, found by its name, and says plainly what it does and why
- 2026-12-26T17:35Z checked: A test goes over a stepping stone, and shows that a computer that is new enough goes straight
- 2026-12-26T17:35Z checked: What is a stepping stone, and when one is needed, is written for those who publish a release
- 2026-12-26T17:35Z unblocked
- 2026-12-26T17:35Z done

## Result

On main. An image names the oldest version it can follow, and the updater goes over the version in between by itself. Tests ST1 to ST3 pass; for those who publish a release it is written in os/docs/ci.md.
