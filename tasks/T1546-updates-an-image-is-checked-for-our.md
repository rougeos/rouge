---
id: T1546
title: Updates: an image is checked for our signature before it is staged
status: in-progress
owner: t246-signers
area: os
created: 2026-12-25
updated: 2026-12-25T14:54Z
parent: T214
---

## Goal

Before a computer stages an update it checks that the image is signed by us, whoever or whatever asked for the update.

Spec 21 section 8 asks for this check, and it is not built. Only TEST keys exist today. It has to stand before the first real key signs a release (T246).

What is known from T246's design:
- it belongs in the image's container policy, which every pull obeys, a typed command too;
- the updater's own flag for it cannot be used together with the way our updater names the image it follows, so the policy is the place;
- our releases have to sign what they publish, and the version that the updater orders by has to be covered by that signature.

## Done when

- [ ] Tried in a virtual machine: whether the policy holds on the way our updater pulls (T246's trial D)
- [ ] Releases sign the image and what names its version, with the TEST key until the real one exists
- [ ] An unsigned image, one signed by another key, and one with a changed version are not staged, by our updater and by a typed command, in every build's update tests
- [ ] A second trusted key works, so that a key can be changed without locking a computer out
- [ ] Specs 08 and 21 say what was built

## Log

- 2026-12-25T14:09Z assigned: t246-signers
- 2026-12-25T14:09Z started
- 2026-12-25T14:13Z Design drafted, nothing built: the containers policy, which every pull obeys; two trusted keys, one signs.
  - Measured: the check adds 3 requests and about 1.5 KB to a pull.
  - Two questions for the owner, on TEST signing keys for the lab and dev channels.
- 2026-12-25T14:14Z The design is accepted. The system's own rule file for images asks for our signature on every download of our names, by the updater or by a typed command. The updater's way of working stays.
  - Being built now: signed images in the update tests, with keys that each run makes and throws away, and one plain sentence when an update is refused.
  - Later: the test PC and the public test image, which need lasting test keys. That is a question for the owner when the first part works.
- 2026-12-25T14:14Z Design read and accepted by the coordinator, two keys and one signature included. Building stages 1 and 2 on base/image-policy, from base/joint-1; it lands after that branch.
- 2026-12-25T14:21Z Stage 2 committed on base/image-policy: a refused image is one sentence and exit status 4, bootc's text in the journal; self-test passes on macOS and Linux.
- 2026-12-25T14:24Z Stage 1 committed on base/image-policy: TEST keys per job, every tag of every part signed, refusal and second-key cases in part G (TS1 to TS4).
  - Checked here: the runner's skopeo makes and uses the keys; the signing steps on a small layout, read back by the image's skopeo from the read-only registry.
  - Not run: the update tests themselves; nothing pushed.
- 2026-12-25T14:38Z Tried in an aarch64 VM with the real bootc, new updater and tiny test images: unsigned, other key and copied signature give the one sentence and status 4, nothing staged or set aside; a typed bootc switch is refused; another error still reaches the person.
  - Still not run: the update tests (x86_64), so no part timings; nothing pushed.
- 2026-12-25T14:39Z The first two parts are read by the OS coordinator. Two things are made smaller before they go to a run: how the updater reads the refusal, and which of the update tests sign their images (three of twelve).
- 2026-12-25T14:41Z Both commits read; two changes made and pushed to base/image-policy (cc95b2540): bootc's error output read from a file, and signatures only in the update parts G, ST and B. Updater self-test and the lint job's source checks pass here. Run 51801284002 (updates only).
- 2026-12-25T14:54Z The smaller version is read by the OS coordinator: the refusal is read from a file once the program has ended, and three of the twelve update groups sign their images. Its first run is going: 51801284002.
