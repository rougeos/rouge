---
id: T1937
title: Updates: a withdrawn signing key is refused by the firmware (D440)
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T16:08Z
blocked: a real computer with a person beside it: whether its firmware asks for a code, and the notice given for real
parent: T246
---

## Goal

A release that must never start again is refused by a computer's firmware, and no computer is left without something that starts.

Decided as D440: a computer trusts two offline keys of the owner's; the key that signs releases is a certificate that one of them issued. This is the part that has to be built before the first real key signs anything.

The design, with what was shown in virtual machines, is in spec 21, sections 5 and 6.5.

## Done when

- [x] Test keys in two levels: an offline certificate in db, releases signed by a certificate it issued, and an image that says its generation
- [x] The updater copies the boot loader when its signer differs, reads it back, and hands the notice to the firmware only under the rule of spec 21 section 5; each missing condition leaves the list alone
- [x] It refuses to stage a release whose signer the firmware's list refuses
- [x] In a virtual machine with Secure Boot: after the notice an old image does not start, going back one version and the fall back after a failed update still work, and a power cut at each step leaves a computer that starts
- [ ] On a real computer, with a person beside it: the same, and whether its firmware asks for a code

## Log

- 2026-12-27T07:19Z started
- 2026-12-27T07:19Z Design accepted with changes; building on base/signers from the tenth joint branch.
- 2026-12-27T07:20Z The design is read and accepted with changes; it is being built. Only what a computer needs to start may hold a withdrawal back (spec 21, section 5).
- 2026-12-27T07:29Z Built on base/signers, not pushed: the withdrawal step, the labelled signer, two-level test keys, unit self-tests passing; the VM scenario (part K of the update tests) is written and has not run. Commit goes to the coordinator before the first push.
- 2026-12-27T07:32Z Built and read: sealing with a generation's key, the step that hands a withdrawal to the firmware, and the tests of it (K1 to K5). Four small additions, then its first run.
- 2026-12-27T07:38Z Coordinator accepted the commits and three changes are in. The image listing command works on a store made from a sealed image: the start file comes out byte for byte. Pushed base/signers with the update tests and one integrity group.
- 2026-12-27T07:41Z Pushed; run 52076132395 has the tests K1 to K5.
- 2026-12-27T07:59Z Both outside readers have read the change; their points are judged and being repaired. They go up together with what the test on virtual machines says.
- 2026-12-27T08:04Z Review points repaired; committed, to be pushed with the result of the running update tests.
- 2026-12-27T08:07Z The review points are repaired in a smaller form (d884e9143, not pushed yet), read whole and accepted by me: no start file is ever overwritten, and one that is not its version's own makes the notice wait.
  - A short second reading by one outside reader is under way; then one push with the updates part and the start tests.
- 2026-12-27T08:19Z The second, short reading is judged: nothing in it changes the form.
  - Its small points are taken with the push that is due anyway: a notice waits when the computer was started from another partition, the build refuses a notice in a form that firmware does not take, and `status` shows only what was found with the version that runs.
- 2026-12-27T08:23Z Review points repaired, with a test each; local checks pass. Pushed; first full run of the VM part under way.
- 2026-12-27T08:24Z The points of the second reading are in and read (d5ce5f18b). Run 52080926509 is the first one of the new test part K, on a virtual computer with real firmware checks.
- 2026-12-27T09:16Z First run of the new update part K (52080926509): it stopped before its tests, because the job writes an image into a folder that still belongs to root. A fault of the workflow's order, not of the program.
  - The image is good, so part K alone is started again on it once the run has ended.
  - Part I is red by the test fault that main has already repaired.
- 2026-12-27T10:10Z Part K of the VM tests passes, K1 to K5 and the timing verdict, on the built image (run 52090094706); integrity tamper-2 passed in run 52080926509. Part I's one failure there is a test fault already repaired on main.
- 2026-12-27T10:18Z Part K is green (run 52090094706), read by the coordinator: K1 to K5 and the timing verdict.
  - The notice waits while an older version is kept, is then given, and the firmware refuses a start file of the retired key.
  - Falling back and going back still work after it, and the machine starts after a power cut at each write.
  - In the eleventh joint branch. What the spec says of when a notice waits is complete now.
- 2026-12-27T10:18Z blocked: In the eleventh joint branch; its full run and the landing are the coordinator's.
- 2026-12-27T11:34Z The eleventh joint branch's full run started at 11:34Z on 022977caf (run 52102315716).
- 2026-12-27T14:12Z checked: Test keys in two levels: an offline certificate in db, releases signed by a certificate it issued, and an image that says its generation
- 2026-12-27T14:12Z checked: The updater copies the boot loader when its signer differs, reads it back, and hands the notice to the firmware only under the rule of spec 21 section 5; each missing condition leaves the list alone
- 2026-12-27T14:12Z checked: It refuses to stage a release whose signer the firmware's list refuses
- 2026-12-27T14:12Z checked: In a virtual machine with Secure Boot: after the notice an old image does not start, going back one version and the fall back after a failed update still work, and a power cut at each step leaves a computer that starts
- 2026-12-27T14:12Z unblocked
- 2026-12-27T14:12Z On main since 14:00Z with the eleventh joint branch (90c7e62ba): K1 to K5 hold it in every full run. Left: a real computer with a person beside it.
- 2026-12-27T14:12Z blocked: a real computer with a person beside it: whether its firmware asks for a code, and the notice given for real
- 2026-12-27T16:08Z Before the first withdrawal notice: the lab's key folder needs KEK.crt and the offline certificates, or an image carrying a notice does not seal there.
