---
id: T397
title: Sealing: a missing relink kit for the image's kernel fails the step instead of being skipped
status: done
owner: small-faults
area: os
created: 2026-12-22
updated: 2026-12-25T09:27Z
---

## Goal

Found on kernel 7.4's branch (T363, run 50946683362): the sealing step, given seal tools that hold no relink kit for the image's kernel version, skipped the kernel's steps without failing. The sealed image had no module certificate and unsigned modules, and never reached a login under enforced module signatures.

The workflows never do this on a real path (an image is sealed with the tools of its own run; the one test that mixed them is fixed on that branch). But a sealing that ends 'done' on an image that cannot start is a trap for the next person who mixes them: a second key's signing, a re-seal of an older image, a variant.

The sealing step should fail with a plain message when the image's kernel is ours and the tools hold no kit for its version, and skip only when it is told the kernel is not ours.

## Done when

- [x] os/tools/seal-image fails, with the kernel's version and the kits it holds in the message, when the image's kernel needs a kit that the tools lack; a check written first and seen to pass wrongly today
- [x] The cases where skipping is right (a kernel that is not ours) are named in the tool and in os/docs/sealing.md

## Log

- 2026-12-25T07:15Z assigned: small-faults
- 2026-12-25T07:16Z started
- 2026-12-25T07:17Z Done on base/small-faults. Check first (os/tools/seal-image-test, a stand-in podman): before the change seal-image went on with no kit; after it, it stops and names the kernel's release and the kits held. Kernels with no certificate slot (freedesktop-sdk's) and swap-kernel without --kit (says so in the environment) are sealed as before. Not yet run on a real image.
- 2026-12-25T07:17Z checked: os/tools/seal-image fails, with the kernel's version and the kits it holds in the message, when the image's kernel needs a kit that the tools lack; a check written first and seen to pass wrongly today
- 2026-12-25T07:17Z checked: The cases where skipping is right (a kernel that is not ours) are named in the tool and in os/docs/sealing.md
- 2026-12-25T08:13Z The first run is green (51749500917), read by the OS coordinator. It goes to its full run together with the desktop's next version (T1533).
- 2026-12-25T08:15Z Test run 51749500917 passed: the seal-image test on both architectures, and sealing as usual.
- 2026-12-25T09:27Z done

## Result

On main since 2026-12-25 (run 51753638440).
