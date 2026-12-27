---
id: T054
title: A machine that crashes at every start must not restart in a loop
status: done
owner: t054-fallback
area: os
created: 2026-12-17
updated: 2026-12-26T17:36Z
---

## Goal

The product now restarts by itself after a kernel crash (D157). A machine that crashes at every start would restart in a loop, and nothing in our boot chain counts failed starts today (tracker Q156).

Design the way out: the boot loader's try counter so a bad update falls back to the previous version; a last-resort entry for a hardware fault.

## Done when

- [x] Design written in the specs
- [x] Built and tested in a VM

## Log

- 2026-12-25T03:57Z started
- 2026-12-25T03:57Z assigned: t054-fallback
- 2026-12-25T03:59Z read bootc 1.17.6 and systemd 261.5 boot loader sources; VM being made from main's run 51702013642 for the trial
- 2026-12-25T04:20Z design direction: boot loader try counters in the entry names, set by our own code with no bootc or systemd patch, plus a small entry of our own that stops when no version starts; building trial images now
- 2026-12-25T04:21Z trial VM up (main's test image); rebuilding the trial images after a fix to the trial script
- 2026-12-25T04:38Z trial so far passes: good update, a version that stops the kernel (old one back after 3 tries, about 90 s), one that hangs (3 power cuts), power cuts during good and new starts, stop entry when no version is left
- 2026-12-25T04:56Z design written and tried in a VM: all cases pass, including both versions failing (stop screen) and recovery; D185 behaviour comes from rouge-update as it is once the loader's choice is made the default; no bootc or systemd patch needed; nothing landed; waiting for review
- 2026-12-25T04:57Z The design is read and accepted, in stages.
  - First, now: a new version gets three tries, counted by the boot loader itself. If it never gets as far as a working system, the version before it starts again by itself and the update is set aside (D185). A version that has once worked is not counted.
  - Good means: storage and accounts work and the graphics card has its driver, or a person has signed in. It never waits for a network. A computer on which a person is signed in is never restarted by this.
  - Later: a computer whose every version fails stops with a message instead of restarting. It needs a signed program of its own and a text, so it goes to the owner first.
  - Tried in a VM: nine cases, all as intended.
- 2026-12-25T04:57Z coordinator accepted the design; stage 1 starts: only a new version on trial is counted; good versions and the stop screen are a later stage
- 2026-12-25T05:08Z stage 1 code written on base/fall-back (count after staging, check, deadline, note, going back); unit tests pass; building trial images for a VM run
- 2026-12-25T05:49Z stage 1 built: three signed commits on base/fall-back, not pushed. Passed in a VM (aarch64): good update, kernel panic, never good, sign-in on trial, power cut while going back, ordinary start writes nothing. The lab update script's one-shot needs a change for counted names
- 2026-12-25T05:50Z The first part is built, read and accepted. In a VM: a new version whose kernel stops is left after three starts and not taken again by itself; one that never finishes starting too; a good one leaves no trace; an ordinary start writes nothing.
  - The limit for a start on trial becomes 5 minutes instead of 3. Giving up a good version because a disk is slow would cost a person more than waiting two minutes longer for a bad one.
  - The test of an image that hangs must now see that image try to start before it counts.
  - Next: the update tests on x86_64 with Secure Boot, then the outside readings.
- 2026-12-25T05:53Z base/fall-back pushed: deadline 5 min, lab script fixed for counted names, F tests want the failing image's own line. Waiting for run 51735070395
- 2026-12-25T06:07Z The first outside reading is done and checked against the code and systemd's source. Ten points are taken, among them:
  - the restart at the deadline no longer depends on the updater's own program;
  - a version set aside earlier stays set aside when a later one does not start;
  - an update that is stopped half way is still counted;
  - one unit less: the display drivers are noted when a version is installed, not at every start.
  - Not counted for now: computers whose start firmware does not hand the loader's variables on (Macs, asked).
  - The second outside reading waits for T1487.
- 2026-12-25T06:08Z first outside reading received; changes under way on base/fall-back, local only. Next step after this stage: graphical checks of a good start, once there is a sign-in screen (T1306)
- 2026-12-25T06:08Z From the Mac's side: their laptop has not yet started through its own start firmware and our boot loader, so whether the counting works there is not known. The check that leaves a Mac's entry alone where the loader's variables cannot be read is right for now. One start with a counted entry is tried there once the laptop starts from its own disk.
- 2026-12-25T06:16Z first reading's points and the coordinator's taken, in three local commits (heads to the coordinator); source checks pass on the Mac; run 51735070395 still going
- 2026-12-25T06:42Z run 51735070395: G1, G2, G3 passed; the only failures were start-time limits (test image's serial getty, fixed locally) and the source check fixed earlier. Emergency-mode trial in a VM: the deadline restarted it at 300 s. Waiting for the coordinator's reading before one push
- 2026-12-25T06:43Z The run's three new tests passed: a good update, a kernel that stops at once, and a version that never gets good are all handled as designed (back after 77 s, and after 217 s).
  - What was red: the login on the serial line came up to 10 s later on a start on trial, over the limit of 18 s. The cause is the test image's own login unit; it is repaired, the limit stays.
  - The changes from the outside reading are in five commits, read and accepted. One push follows.
- 2026-12-25T06:44Z coordinator accepted the commits; base/fall-back pushed (3af09bc9f), run 51741685137. Meanwhile a VM try: the check failing twice then passing on a counted start
- 2026-12-25T06:47Z VM try: the check failed twice then passed on a counted start; the trial's target waited, the entry was marked good after the third try. A small fix committed locally, not pushed
- 2026-12-25T07:14Z The second run: the three tests of a version that does not start pass, but the older tests of going back (B1 to B7) are red, for one reason. A new version now counts as checked only once its counter is off, a few seconds after a person can sign in; an update typed in those seconds was refused with "try again in a few minutes".
  - The command will wait those seconds by itself instead.
- 2026-12-25T07:17Z run 51741685137: part B red on by-hand updates refused seconds after a sign-in. Now they wait for the check (60 s at most); committed, to be pushed when the run has ended
- 2026-12-25T07:20Z run 51741685137: only part B failed (the refusal now repaired); G1, G2, G3 and their start times passed. Pushed 89f80ae28, run 51746370127
- 2026-12-25T07:55Z run 51746370127: all passed but B5, a test that read the record during a first start; the by-hand waits were 2 to 3 s. Test repaired and committed, not pushed
- 2026-12-25T09:35Z blocked: Its first stage is finished and tested. It lands after the second outside reading, which waits for the owner's answer in T1487. Its second stage is T1540.
- 2026-12-26T12:11Z Review points repaired in the updater (counting an entry, staged entries that cannot be read at a start); with T1489's, not pushed.
- 2026-12-26T12:24Z The second outside reading found that a computer could fall back to its old version without writing down why. Repaired and on the joint branch. All its points are answered.
- 2026-12-26T13:31Z blocked: Its review points are repaired and merged into base/joint-1. It lands with that branch, once the last repairs of its other parts are in and its full run is green.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T17:36Z checked: Design written in the specs
- 2026-12-26T17:36Z checked: Built and tested in a VM
- 2026-12-26T17:36Z unblocked
- 2026-12-26T17:36Z done

## Result

On main (D416). A version whose kernel crashes, or that never gets to a good start, is left after three tries, and the one before it starts. What a person sees when no version is left is T1540.
