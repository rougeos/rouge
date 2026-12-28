---
id: D425
title: A computer that cannot start says so on one screen, in plain words, with a way to get help
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D185]
specs:
  - specs/os-plan.md
---

# D425: The screen of a computer that cannot start

When a computer cannot start, it first tries by itself: three starts of the newest version, then three of the version before. When nothing starts, it stops and shows one screen. The screen says in plain words what happened, that nothing was deleted, and what can be done: try again, try the earlier version, or turn off. It also says where to get help from us.

**Status:** decided on 2026-12-26 by the owner, answering task T1540 with the first of three options, as recommended, and with one addition: "Let's also provide some pointers to get help from us."

**Added on 2026-12-28 by the owner**, who had looked at the finished screen: it is right as it is, the address for help is `/help` on the project's own domain, and "Let's just round the QR Code." The domain itself is not named yet (Q79).

## The words

    This computer could not start.

    It tried several times and then stopped to wait for you.
    Nothing has been deleted.

      > Try again
        Try the earlier version
        Turn off

    Choose with the arrow keys, then press Enter.
    This computer turns itself off in 5 minutes.

    Need help? Scan this with your phone, or go to
    <the project's domain>/help
    and give the code A-1.20261224.2900

The code says where the last start failed and which version it was. A person can read it to someone who helps.

Beside the words stands a square code for a phone's camera, on a white field with rounded corners. It holds the address with the code of the failure, and nothing about the person. The computer has no internet at that moment, but the phone has.

## Context

Without this, a person would see endless restarts, a black screen, or a login prompt for an account that nobody can use. Three moments look the same from outside, so they have one screen:

- no version on the disk starts;
- the system starts, but something it needs is broken;
- the system runs, but its sign-in screen never appears, for example because of a broken graphics driver, or because the computer holds a part of an account that it does not know.

## The options

1. This screen with these words. Chosen, with help added.
2. The same, shorter: the first line, the three choices, and when it turns off.
3. The same, with a text sign-in when only the sign-in screen is broken.

## Why

The owner took the recommended option and gave no further reason. The reasons given with it: most such faults come with an update, so going back to the version before repairs them, and a text sign-in helps only people who know a terminal.

## Costs and consequences accepted

- The screen is plain white text on black. It is drawn without the system and without the graphics driver, since either may be what is broken.
- Nobody is offered a command line there.
- With two broken versions it takes some minutes until the screen appears.
- A small signed program of our own is part of what starts the computer.
- The address can never change once a version for people has it, since an old computer keeps this screen for years without an update. The domain has to stay ours for as long. No version for people is made before it is settled.
- Not covered: a version that worked before and now stops at every start before any program of ours runs. That computer goes on restarting until a person turns it off.

## Links

- [D185](D185-after-going-back-the-version-left-is-set-aside.md): what happens to a version that failed
- Tasks T1540, T054 and T1306
