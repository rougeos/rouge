---
id: D265
title: The sound of a desktop behind stops, and an administrator may sign its person out
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D252]
specs:
  - specs/02-desktop-environment.md
  - specs/34-session.md
---

# D265: The sound of a desktop behind stops, and an administrator may sign its person out

Several people can be signed in at once, one in front and the others locked behind. When somebody else comes to the front, the sound of the desktop that goes behind stops: music pauses where it was, and other sounds are silent. An administrator can sign out a person whose desktop is behind, with the administrator's own password.

**Status:** decided by the owner on 2026-12-28, in task T1939. Not built.

## Context

A second person signs in beside the first, from the first version ([D252](D252-a-second-person-signs-in-beside-the-first.md)). That record left open what a desktop behind may go on doing, and whether one person may sign another one out. The page that designs it ([several-people.md](../desktop/compositor/docs/proposals/several-people.md)) settled the rest and left these two to the owner.

A sound card's output can be open for one program at a time, and each person has a sound service of their own. So for two desktops to be heard at once, there would have to be a sound service for the whole computer, which Rouge does not have.

## The options

**The sound of a desktop behind**

1. **It stops.** Chosen, and recommended. Whoever sits there has the speakers to themselves.
2. **It goes on.** Good for music in a room. The person in front could not stop it, and it needs the sound service for the whole computer.
3. **Each person chooses for their own desktop.** The same price as the second.

**Signing out somebody whose desktop is behind**

1. **An administrator, with their password.** Chosen, and recommended.
2. **Nobody.** Then only a restart helps, and that ends the desktop of everybody.
3. **Anybody with an account on the computer.** A child could end the work of a parent.

## The owner's answer

> option 1: Both as you picked: it stops, and an administrator

## Why

The owner took both as they were recommended and gave no further reason. What the question had said for them:

- Whoever sits at the computer has the speakers to themselves, and a call behind is not heard by them.
- An administrator can already end everybody's desktop by a restart ([D422](D422-a-restart-with-someone-else-signed-in.md)), so signing one person out gives them nothing new.

## What it costs, and what follows

- An alarm does not ring while somebody else is in front, and a call of the person behind goes silent on both sides. A notification waits for its person.
- Music does not start again by itself when its person comes back. They press Play.
- What the person who is signed out had not saved is lost. The question names the person and says nothing of what they have open.
- The administrator is asked at the sign-in screen or in their own desktop, never on the other person's locked screen: there the password would go through that person's programs.
- Signing somebody out has to work when memory is short, so room for it is kept free.

## Links

- [several-people.md](../desktop/compositor/docs/proposals/several-people.md): the design, and its pieces in order
- [specs/34-session.md](../specs/34-session.md): the session
