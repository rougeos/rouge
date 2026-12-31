---
id: T1546
title: Updates: an image is checked for our signature before it is staged
status: done
owner: t246-signers
area: os
created: 2026-12-25
updated: 2026-12-28T04:38Z
parent: T214
---

## Goal

Before a computer stages an update it checks that the image is signed by us, whoever or whatever asked for the update.

Spec 21 section 8 asks for this check, and it is not built. Only TEST keys exist today. It has to stand before the first real key signs a release (T246).

What is known from T246's design:
- it belongs in the image's container policy, which every pull obeys, a typed command too;
- the updater's own flag for it cannot be used together with the way our updater names the image it follows, so the policy is the place;
- our releases have to sign what they publish, and the version that the updater orders by has to be covered by that signature.

## Choice

May I make two lasting test keys, so that the test PC and the public test image check that an update comes from us?

The check itself works. In the test run of today, four kinds of bad images were refused, by our updater and by a typed command, and a good one was taken right after. The keys there are made for each run and thrown away. A computer that keeps updating needs a key that stays.

- The test PC: a key for its images, beside its start-up test keys from 14 December. Without it, the test PC goes on updating unchecked.
- The public test image (`rouge-dev`): a key of its own, that only `main` can use. It is the image people can install today.
- These are test keys. The real key for releases is not made by this and stays your decision (T246).

What it costs: two more secrets in GitHub. If one leaks, the computers that trust it move to a spare key, which you keep offline.

It is not urgent. The check lands after the outside reviews (T1487) in any case.

1. Yes, both. You make them and store them as GitHub secrets, as on 14 December, and I keep the spare of each
2. Only the one for the test PC, for now
3. Neither yet: only the test runs check it

Lean: 1

## Answer

- 2026-12-26T11:45Z wrote: Why do we need different keys for the test PC, doesn't it pull from rouge-dev? Or is there a different path? And yes, we can make a set of 2 keys for rouge-dev and set them on Github.

## Done when

- [x] Tried in a virtual machine: whether the policy holds on the way our updater pulls (T246's trial D)
- [x] Releases sign the image and what names its version, with the TEST key until the real one exists
- [x] An unsigned image, one signed by another key, and one with a changed version are not staged, by our updater and by a typed command, in every build's update tests
- [x] A second trusted key works, so that a key can be changed without locking a computer out
- [x] Specs 08 and 21 say what was built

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
- 2026-12-25T15:25Z Run 51801284002 (updates only) passed: TS1 to TS4 and every other update part green. Signing takes 12 to 19 s in each of G, ST and B.
  - Stages 1 and 2 are done on base/image-policy. Still to come before landing: the outside readings and a full run.
- 2026-12-25T15:26Z asked: May I make two lasting test keys, so that the test PC and the public test image check that an update comes from us? The check itself works. In the test run of today, four kinds of bad images were refused, by our updater and by a typed command, and a good one was taken right after. The keys there are made for each run and thrown away. A computer that keeps updating needs a key that stays. - The test PC: a key for its images, beside its start-up test keys from 14 December. Without it, the test PC goes on updating unchecked. - The public test image (`rouge-dev`): a key of its own, that only `main` can use. It is the image people can install today. - These are test keys. The real key for releases is not made by this and stays your decision (T246). What it costs: two more secrets in GitHub. If one leaks, the computers that trust it move to a spare key, which you keep offline. It is not urgent. The check lands after the outside reviews (T1487) in any case. (1: Yes, both. You make them and store them as GitHub secrets, as on 14 December, and I keep the spare of each; 2: Only the one for the test PC, for now; 3: Neither yet: only the test runs check it)
- 2026-12-25T15:26Z The four signature tests are read by the OS coordinator (51801284002, 47 checks, all pass). Each bad image is refused by the updater and by a typed command, nothing is staged and nothing is set aside, and a good one is taken right after.
  - It lands after the joint branch (T1521), after both outside readings and one full run.
  - A refused update leaves no trace that Settings could show. That is a small piece for later, with the Settings page for updates.
- 2026-12-25T15:26Z checked: Tried in a virtual machine: whether the policy holds on the way our updater pulls (T246's trial D)
- 2026-12-25T15:26Z checked: A second trusted key works, so that a key can be changed without locking a computer out
- 2026-12-26T02:31Z The first outside reading is done, and its points are being repaired on base/image-policy. The second reader follows.
- 2026-12-26T02:44Z Review points repaired. Local self-test, unit tests and source checks pass; pushed for one run with [updates]: 51885738813.
- 2026-12-26T03:26Z Review points repaired. Run 51885738813 on 14c0ef0c4 passed, all update parts.
- 2026-12-26T03:26Z The first outside reading's points are repaired on base/image-policy (14c0ef0c4), and the updates run is green: 47 of 47 (51885738813). Read by the coordinator.
  - Tests now cover a signature that cannot be read, one made for another repository, the second key through the updater, and an image published for two architectures.
  - For the publishing stage: the index and each architecture's own image are both signed, because a computer takes its image by its own digest.
  - Next: the second outside reading, then it lands after the joint branch.
- 2026-12-26T03:26Z blocked: Waits for the second outside reading (T1487), for the joint branch, and for the owner's answer on the two lasting test keys.
- 2026-12-26T11:45Z answered: Why do we need different keys for the test PC, doesn't it pull from rouge-dev? Or is there a different path? And yes, we can make a set of 2 keys for rouge-dev and set them on Github.
- 2026-12-26T11:47Z The owner's question, "Why do we need different keys for the test PC, doesn't it pull from rouge-dev? Or is there a different path?": today there is a second path, and it is not needed.
  - The test PC pulls rouge-lab, the name under which builds from work branches are tried on it before they reach main. A build of main has both names, and it is the same image.
  - So the test PC follows rouge-dev from now on, like every other computer, and checks the same signature. rouge-lab stays for a build tried by hand before it is on main.
  - One set of two keys, for rouge-dev, as the owner said.
  - Done: the two test keys are made. The first is stored on GitHub, where only runs of main can read it. The second is the spare and is not on GitHub, because a spare kept beside the first would leak with it; the owner keeps it.
  - Next, on base/image-policy: the public test image carries both public keys and asks for a signature, every published build is signed before the moving name points to it, and the test PC follows rouge-dev.
- 2026-12-26T11:47Z blocked: Waits for the second reading (T1487) and for the joint branch. The publishing part is being built meanwhile.
- 2026-12-26T12:13Z Publishing part (one key scope, rouge-dev): written on base/image-policy, not pushed. Image element, sign and read-back in dev-publish and base.yml, lab disk and update.sh follow rouge-dev:latest. Waiting for the Mac's shared build lock to rehearse it against a local registry.
- 2026-12-26T13:16Z Added: a refused update is now counted like any failed staging (the second reader's point), self-test 0 failed. The local signing rehearsal waits for a free build slot on the Mac, which is heavily loaded.
- 2026-12-26T14:38Z Publishing part written and committed locally on base/image-policy, not pushed: 3 commits. Local signing rehearsal passes (unsigned and wrong key refused, signed taken, only the run's own images signed); lint checks and 348 unit tests pass; the new element builds. Not tried: the workflow jobs, the update tests, a signing run on main.
- 2026-12-26T14:42Z The published TEST/dev updates are now signed and checked, on base/image-policy. Run 51962861104 (with the dev rehearsal and the update tests) started.
- 2026-12-26T14:47Z The publishing part is read and accepted. A run with the rehearsal and the update tests is under way (51962861104).
- 2026-12-26T16:23Z Run 51962861104 is still building after 100 minutes: the branch's old base finds its cached elements gone, so the images build them again. Waiting on; nothing has failed.
- 2026-12-26T17:56Z Merged main into base/image-policy and pushed with [all] [dev]. New: an unsigned version-in-between is refused (ST1), and the rehearsal's key file name is put right.
- 2026-12-26T19:57Z Run 51985956169 is still going after 120 minutes, nothing failed: the images built the kernel and bootc from scratch (on aarch64 that step took 1 h 49 min). Asked the coordinator; waiting on.
- 2026-12-26T20:30Z The full run of the branch, read: 304 results, 297 pass, 6 recorded, 1 red. The red one is the known mistake in our own check of the sign-in screen, which main has too; its repair lands with the second joint branch.
  - Next: one joint branch with the installer (T1559, T1561) and the desktop's thirty-first build (T1779), so that one full run serves the three.
- 2026-12-26T20:38Z Run 51985956169: the dev jobs pass. The rehearsal refused the unsigned image, signed the index and both images, and read them back with the image's own policy; 'dev sign' is skipped on a branch, as meant.
  - Joint branch base/joint-6 made locally (not pushed): image-policy, the installer, the desktop pins.
- 2026-12-26T20:41Z blocked: Read, tested and accepted. It lands in one joint branch with the installer and the desktop's thirty-first build, which is being made; then a full run.
- 2026-12-26T20:41Z base/joint-6 is ready and not pushed: image-policy, the installer and the desktop pins, checks pass after each merge. No test yet shows that a system put on disk by the installer asks for the signature; a small one is proposed to the coordinator.
- 2026-12-26T20:42Z The joint branch with the installer and the thirty-first desktop build is made; every unit test passes on it. The rehearsal of the signing on GitHub worked with the test key's stand-in: an unsigned image is refused, a signed one is taken.
  - Two small tests come with it: that what the installer follows is what the signature rule covers, and that an installed disk carries the rule.
- 2026-12-26T20:47Z base/joint-6 has main merged in, the two installer tests, and the install question now says whether a signature is checked. Refusing before the erase is T1783. Checks pass; not pushed.
- 2026-12-26T20:48Z Read and accepted: the joined branch with the installer and the desktop's thirty-first build. The installer now says whether the image it copies is checked for a signature, and two tests tie it to the rule. Refusing an unsigned image before the disk is erased is a task of its own (T1783). The branch gets one full run once main's image is built.
- 2026-12-26T21:09Z blocked: The joint branch base/joint-6 (installer, signature rule, the desktop's thirty-second build) is in its full run, 52009046582.
- 2026-12-27T00:21Z checked: An unsigned image, one signed by another key, and one with a changed version are not staged, by our updater and by a typed command, in every build's update tests
- 2026-12-27T00:21Z checked: Specs 08 and 21 say what was built
- 2026-12-27T00:21Z unblocked
- 2026-12-27T00:21Z On `main` with the seventh joint branch. In its full run, 52017867956, the update tests refuse an unsigned image, one signed by another key and one with a changed version, by our updater and by a typed command (TS1 to TS4).
  - Left: the first image that `main` signs with the lasting test key, and the test PC following it.
- 2026-12-27T01:18Z Main has signed for the first time with the real test key (run 52030909826): the index and both images under rouge-dev, read back with the policy inside each image and accepted.
  - The name latest did not move, as it should: one test of the desktop was red (T1887). That test runs again; then the test PC moves over.
- 2026-12-27T01:55Z The test PC follows the public development image now, and runs the signed build of 29d4c7774.
  - One command, 56 seconds until it answered again; the build before it stays as the way back.
  - Tried there: an older build without a signature. Our updater ends with "This update could not be shown to come from us, so it was not installed. Nothing on this computer changed."; the engine underneath refuses it too.
  - The release run signed the image with the TEST key, moved the name, replaced the release files and deleted nothing.
- 2026-12-27T01:55Z checked: Releases sign the image and what names its version, with the TEST key until the real one exists
- 2026-12-27T01:56Z done
- 2026-12-28T04:38Z The spare key's files need not be saved by the owner any more: both keys are replaced by T2294, whose layout is D440's.

## Result

The development image is signed by the run that publishes it, and a computer installs only what carries that signature.
- In every build: an unsigned image, one signed with another key and one with a changed version are refused, by our updater and by a typed command. A second key is trusted from the start.
- On the test PC: it follows the public name since today, and refused an unsigned build.
- Left for later: the old lab name goes away with the next change to the release files (T1571); the real key and its keeping are the owner's questions in T246.
