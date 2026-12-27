---
id: T1937
title: Updates: a withdrawn signing key is refused by the firmware (D440)
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T07:41Z
parent: T246
---

## Goal

A release that must never start again is refused by a computer's firmware, and no computer is left without something that starts.

Decided as D440: a computer trusts two offline keys of the owner's; the key that signs releases is a certificate that one of them issued. This is the part that has to be built before the first real key signs anything.

The design, with what was shown in virtual machines, is in spec 21, sections 5 and 6.5.

## Done when

- [ ] Test keys in two levels: an offline certificate in db, releases signed by a certificate it issued, and an image that says its generation
- [ ] The updater copies the boot loader when its signer differs, reads it back, and hands the notice to the firmware only under the rule of spec 21 section 5; each missing condition leaves the list alone
- [ ] It refuses to stage a release whose signer the firmware's list refuses
- [ ] In a virtual machine with Secure Boot: after the notice an old image does not start, going back one version and the fall back after a failed update still work, and a power cut at each step leaves a computer that starts
- [ ] On a real computer, with a person beside it: the same, and whether its firmware asks for a code

## Log

- 2026-12-27T07:19Z started
- 2026-12-27T07:19Z Design accepted with changes; building on base/signers from the tenth joint branch.
- 2026-12-27T07:20Z The design is read and accepted with changes; it is being built. Only what a computer needs to start may hold a withdrawal back (spec 21, section 5).
- 2026-12-27T07:29Z Built on base/signers, not pushed: the withdrawal step, the labelled signer, two-level test keys, unit self-tests passing; the VM scenario (part K of the update tests) is written and has not run. Commit goes to the coordinator before the first push.
- 2026-12-27T07:32Z Built and read: sealing with a generation's key, the step that hands a withdrawal to the firmware, and the tests of it (K1 to K5). Four small additions, then its first run.
- 2026-12-27T07:38Z Coordinator accepted the commits and three changes are in. The image listing command works on a store made from a sealed image: the start file comes out byte for byte. Pushed base/signers with the update tests and one integrity group.
- 2026-12-27T07:41Z Pushed; run 52076132395 has the tests K1 to K5.
