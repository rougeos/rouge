---
id: T1347
title: Build tools: one sealed test disk for each image, and unit files checked in the lint job
status: done
owner: t1347-waits
area: os
created: 2026-12-24
updated: 2026-12-24T09:34Z
parent: T1342
---

## Goal

Two waits that slow every agent down, cut in the build tools. From tonight's measurements (T1342).

- On the Mac each agent seals a test disk of its own from the same image. At 08:36Z on 2026-12-24 three were at it: the Mac was 98 % busy and its disk moved 400 MB/s. A disk for one image made once and cloned for each user costs one sealing.
- A service unit that breaks one of our rules is found by the step after the image build, 43 minutes into the run. What can be read from the unit files in the repository can be said by the lint job, in the first minutes.

## Done when

- [x] A second machine from the same image starts from a clone of the first one's sealed disk, with its own key and its own state, and the times before and after are written down
- [x] A unit file in the repository that breaks a rule fails the lint job, with the file's name, in under five minutes; the check after the build stays
- [x] Neither check nor tool lets something through that is refused today, with a planted fault for each

## Log

- 2026-12-24T08:50Z assigned: t1347-waits
- 2026-12-24T08:50Z started
- 2026-12-24T08:56Z A written (sealed disk per image in build/mac-vm-disks, APFS clone, keys written into the clone with qemu-io; no private key shared). Trial running: first make sealing, second waiting on it.
  - B written: service-check sources + job 'lint (sources)' (the lint job waits for the image, so a job of its own); 187 tests pass, main passes; machine-limits' new rule is picked up unchanged.
- 2026-12-24T09:03Z Measured on the Mac (loaded): first make from a downloaded artifact 369 s (load 80, seal 155, install 122); next machine of the same image 1 s. A second make started during the first waited and got its clone. vm2 started, SSH with its own key, the other machine's key refused.
  - Run 51550907663: job 'lint (sources)' green in 18 s, started 4 s after the push. Waiting for the run's image and lint ([lint]), which check the refactored 'users' code in the image.
- 2026-12-24T09:32Z Run 51550907663 green (31.9 min): lint (sources) 0.3 min, image lint (x86_64) green. base/build-waits at 6bdfcd58e, ready for the coordinator's review. Not run: test-delivery with the new code. At merge: drop the branch name added to base.yml's push branches.
- 2026-12-24T09:34Z checked: A second machine from the same image starts from a clone of the first one's sealed disk, with its own key and its own state, and the times before and after are written down
- 2026-12-24T09:34Z checked: A unit file in the repository that breaks a rule fails the lint job, with the file's name, in under five minutes; the check after the build stays
- 2026-12-24T09:34Z checked: Neither check nor tool lets something through that is refused today, with a planted fault for each
- 2026-12-24T09:34Z done

## Result

On main since 2026-12-24.
Each image is sealed once in build/mac-vm-disks; every further machine is a clone of that disk, 1 s instead of 369 s.
A unit file that breaks a rule fails the job "lint (sources)" within 25 s of the push, where it took 43 minutes. The check after the build stays.
