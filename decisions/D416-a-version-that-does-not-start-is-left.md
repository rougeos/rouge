---
id: D416
title: A new version that does not start is left by the computer itself
status: decided
date: 2026-12-26
decided_by: orchestrator
supersedes: []
superseded_by: []
refined_by: []
refines: [D185]
specs:
  - specs/08-base-build.md
  - specs/21-boot-integrity.md
---

# D416: A new version that does not start is left by the computer itself

After an update the new version is on trial. The boot loader tries it three times at most. If none of the three starts comes up well, the computer starts the version before it, by itself, and does not install the failed one again by itself.

**Status:** decided on 2026-12-26 by the coordinator of the base system. This is the first of three stages. What happens when every version on the disk fails, and what restarts a computer that hangs without an error, come later.

## Context

The system is delivered as whole versions, and a computer keeps the one before. Until now going back to it needed a person: someone had to choose it in the boot menu, or sign in and give a command. A version whose kernel stopped at every start restarted for ever, and nobody without a keyboard and some knowledge could get out of that.

[D185](D185-after-going-back-the-version-left-is-set-aside.md) says what follows after a computer has gone back. It left open how a computer goes back by itself.

Our updater (bootc) has no counting of failed starts for the way we store versions.

## Options

1. **The boot loader's own counter, written by our update command** (chosen). systemd-boot counts the tries of an entry whose file name carries a number. Our command gives a new version that name.
2. **Start the new version once, and make the old one the default.** One power cut during the first start would then give up a good version. The settings this needs are also changed by the updater at each step, and would have to be written again each time.
3. **A record of our own that the boot loader reads.** It needs a changed boot loader.
4. **A second boot file for each version, which does not restart after an error.** About 100 MB more on a partition of 1 GB, and a fault early in the start would still loop.

## Why this one

- Only the boot loader runs before a version that fails, so only it can count reliably. It already knows how.
- No change to the updater or to the boot loader is needed: the updater finds its entries by what is in them, not by their names.
- Three tries leave room for a power cut or two. In the tests a cut in the first start did not cost a good version.

## What counts as a good start

A person signs in; or the system has finished starting, and the computer's storage, the account service and the display drivers that were there when the version was installed have been in place for ten seconds.

A network, an app or a failed service of another kind is not asked for. A computer without a network or with one broken part must not give up a good version for that.

A start on trial that is not good five minutes after the kernel started is restarted, unless someone is signed in. A person at work is never restarted by this.

## Consequences accepted

- Only new versions are counted. A version that has once been good and later fails at every start still restarts in a loop. Counting it too would write to the boot partition at every ordinary start; it is part of the next stage, with the message to show when nothing is left to try.
- A computer that hangs without an error is not restarted by this unless a deadline in the started system can still run. A person has to hold the power button, and each time counts as a try.
- On a computer whose firmware does not let the system read the boot loader's counting, no version is counted, and the update command says so.
- Nothing more is installed while the running version is on trial. A command typed by hand waits for the check, which takes seconds.
- The counters are on a partition that is not protected. They choose between versions that we signed and are no evidence of anything. Whether a version is set aside is decided from the computer's own record.
- A version is protected only if the version that installed it already had this.

## Checked

Every build tries it in a virtual machine: a version whose kernel stops (back on the old version after 76 seconds and three tries), one that never gets good (after three deadlines, shortened for the test), power cuts around the installation, in the first start and during the way back, and a sign-in that ends the trial.

## Links

- How it works: [specs/08-base-build.md](../specs/08-base-build.md), section 10; what a person and a developer see: [os/docs/install.md](../os/docs/install.md), section 7.
- Why the counters are only hints: [specs/21-boot-integrity.md](../specs/21-boot-integrity.md).
- Board task T054; the question it answers in part: Q156.
