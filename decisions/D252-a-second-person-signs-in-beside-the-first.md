---
id: D252
title: A second person signs in beside the first, from the first version
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D265]
refines: []
specs:
  - specs/02-desktop-environment.md
  - specs/34-session.md
---

# D252: A second person signs in beside the first, from the first version

When one person's screen is locked, another person can pick their own name there and sign in to a desktop of their own. The first one's desktop stays open and locked behind it, with its apps. This is part of the first version of Rouge, and the first version may come later for it.

**Status:** decided on 2026-12-26 by the owner, answering the third question of task T1276, against the recommendation. Not offered yet; the account service's half of the change between two people is on `main` since 2026-12-28.

## Context

Rouge has several people on one computer, each with an encrypted folder that opens with their own password ([D22](D022-multi-user.md), [D28](D028-verified-os-encrypted-users.md)). The design of the lock and sign-in screens had one desktop at a time in the first version. Then somebody who finds another person's locked screen can do nothing there but restart the computer, which ends that person's apps.

The question was first put with two answers, now or later. The owner asked what else was possible, and it was put again with three.

## The options

1. **Sign the first person out, with a password that allows it.** Their apps are asked to save, and come back at their next sign-in. A desktop beside theirs would have come right after the first version. Recommended: it is much less work, and all of it is needed for the second option too.
2. **Sign in beside the first person from the start, as on a Mac.** Chosen.
3. **Nothing.** The first person unlocks or signs out, or the computer is restarted.

## The owner's answer

> option 2: Sign in beside the first one from the start, as on a Mac. The first version comes later for it

## Why

The owner chose the option and gave no reason beyond it. What the question had said for it: it is the most comfortable way, and nobody's apps are closed for somebody else.

## What it costs, and what follows

- It is the largest piece of work around the lock screen. Two desktops share one screen, the sound, the camera and the memory, and each of these needs a rule.
- The first version waits for it. How much longer is not known before the page of T1939 is written.
- The locked screen shows the other people of the computer, as the approved look does ([lock-screen.md](../kit/design/lock-screen.md)). Whoever stands there reads their names, as at the sign-in screen ([D111](D111-account-cards.md)).
- A restart or a shutdown while somebody else is signed in asks for an administrator ([D422](D422-a-restart-with-someone-else-signed-in.md)). That case is now an everyday one.

## Open

- Whose apps are paused first when memory runs out.
- How many people can be signed in at once.

The page that settles them is T1939's ([several-people.md](../desktop/compositor/docs/proposals/several-people.md)). What a desktop behind may go on doing, and who may sign another person out, are answered since ([D265](D265-the-sound-of-a-desktop-behind-stops.md)).

## Links

- [lock-and-sign-in.md](../desktop/compositor/docs/proposals/lock-and-sign-in.md): the design of the two screens
- [specs/34-session.md](../specs/34-session.md): the session
- [D404](D404-a-folders-shrink-is-made-cheap-and-leaves-the-sign-out.md): the end of a session
