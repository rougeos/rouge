---
id: D405
title: On the Mac variant only the sound protection service may unlock the speakers, by a small check in our kernel fork
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D195, D183]
specs:
  - specs/os-plan.md
---

# D405: Only the sound protection service may unlock the speakers

On an Apple Silicon Mac the kernel keeps the built-in speakers locked until a protection service takes an unlock, and keeps renewing it. Our kernel fork gives that unlock to one fixed user, the protection service's, and to the system administrator (root), and to nobody else. The service holds no special privilege.

**Status:** decided on 2026-12-23 by the owner, answering task T595 (the first of two options). The kernel change is written and read by the base system's coordinator. It is in the Mac variant's image since the same day (kernel `rouge-apple-7.4.0-rev2`), and was tried on a real machine with no sound played: a signed-in person's programs are refused, the service's own user is let in. The service is switched on for no machine.

## Context

A laptop's speakers can be driven hard enough to damage them. The kernel driver for these machines therefore starts with the speakers locked, and expects a program to watch over them: it takes the unlock, must renew it several times a second, and loses it at once when it stops or dies. Ours is the sound protection service (`os/services/audio-dsp`, task T316).

The owner had already chosen, on 2026-12-22, to leave the speakers muted until that service exists, over a fixed volume limit set in the kernel (task T434):

> "Yes let's keep muted. We've already started building the rouge dsp, why do we have to wait?"

An outside review of the service then found the gap this record closes. The way the service would be switched on opened the unlock to any unsandboxed program of the signed-in person while the service was down or restarting. A program that takes the unlock itself can drive the speakers above the level the service would allow.

## The options

1. **A small check of ours in the kernel fork.** About 30 lines: the driver gives the unlock to root and to one user id, set by a file of the image and refused by default when the file does not set it. The service runs with no privilege. The cost is one more patch of ours to carry at each rebase of the fork.
2. **The driver as it is.** No kernel change, but the driver then asks for the broad administrative capability on every write, so the service would hold it for its whole life: a service that reads hardware data, running with close to root's powers.

A device node of the service's own was looked at and not offered: more code in the kernel, and a second protocol in the service.

## Why option 1

The coordinator recommended it because a service of the base holds the least privilege it needs, and here that can be none. The owner chose it and gave no other reason, but asked for one thing to be made clear:

> "And so to be clear, we start muted, and then that service is alone able to unmute?"

Yes, with two precisions, read in the driver's source:

- **"Muted" is the lowest step of the speakers' volume,** about 100 dB down, which is silence in practice. It holds from the start and whenever the service is not running: at once when the service dies, and a moment later when it only stops renewing. That is so for all but two of the models the driver knows; on those two it holds a low fixed volume instead of silence.
- **"Alone" does not include root.** A program running as the system administrator can take the unlock too. Nothing in the kernel can be kept from root, which can replace the kernel itself. No program of a signed-in person runs as root unless an administrator allowed it.

## What it costs, and what is accepted

- One more patch on the kernel fork, brought along at each rebase. It is a change its own project could want, so it is on the fork's list of changes to offer; offering it is the owner's call.
- The user id is written in two places, the service's definition and the kernel's parameter in the image. An image check must refuse a mismatch, and an image that switches the service on without the parameter.
- While the service is down, there is no sound from the speakers. That is the intended failure.

## Not yet shown

On a real laptop: with the service stopped or killed, a program of the signed-in person cannot raise the speakers. This is the last item of T595, and the service is switched on for no machine before it is seen, and before both outside reviewers have read the service again as it then stands.

## Links

- [D195](D195-the-mac-kernel-lives-in-a-fork-of-our-own.md): the kernel fork this patch lives in.
- [D183](D183-an-apps-name-only-restricts.md): the base's rule that services restrict and hold the least they need.
- Tasks T595 (the question), T316 (the service), T434 (speakers stay muted until it exists).
