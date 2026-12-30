---
id: D569
title: An external drive asks once and then opens by itself
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines:
  - D456
specs:
  - specs/45-external-drives-for-apps.md
  - specs/16-files-app.md
  - specs/04-state-model.md
---

# D569: An external drive asks once and then opens by itself

When somebody plugs in a USB stick or another external drive that they have not used here before, the computer asks once whether they want to use it. From then on the drive opens as soon as it is plugged in. While the screen is locked or nobody is signed in, nothing opens; the drive opens at the unlock, and after a restart at the sign-in.

**Status:** decided on 2026-12-29 by the owner, answering task T2332. It changes the first rule of [D456](D456-two-people-use-an-external-disk-together.md), which asked for a click each time. Not built yet.

## Context

Until now a person clicked a drive each time to open it. When the owner accepted that on 2026-12-28, they kept it open: "we'll have to see how that feels in practice. Agents might want access without needing the user to click first."

A first proposal kept the click and added a switch for each drive. The owner asked: "What's the downside to mount right away, without waiting for a click? (Provided we maybe have a dialog to accept new device connection on first connection, like on mac)"

## Options considered

1. **One question for a new drive, then it opens by itself,** also at the unlock and after a restart. Chosen, and recommended by the coordinator after the owner's question.
2. The same, but a drive that was plugged in while the screen was locked needs one click. It closes most of the way described under "What it costs", and costs a click after each restart for a drive that stays plugged in.
3. A click each time, as before.
4. The first proposal: a click each time, and a switch for each drive that turns it off.

## Why

- The question stops a strange drive from being read before the person agrees. The click did the same, only again and again.
- The click kept a person's apps away from a drive. Apps in a sandbox see nothing of an open drive anyway, only the folders that the person gave them.
- A backup at night, and an agent that works while the person is away, find the drive open.

## What it means in detail

- The question is each person's own: a yes of one person opens nothing for another ([D456](D456-two-people-use-an-external-disk-together.md)).
- A no keeps the drive shut. The person can still open it later in Files.
- Apps and agents have the folders they were given as soon as the drive is open. A drive that opens by itself gives them nothing new.
- A drive that the computer cut off during sleep and that comes back opens again by itself. This answers Q542.
- The other rules of D456 stay: owners on a drive are never changed, and no app gets a whole drive.

## What it costs

- **A drive cannot prove that it is the same one.** Somebody who copies the identity of a person's drive onto another and plugs that in has it opened without a question, and a backup would write the person's files to it. It takes access to the drive and to the computer. This was accepted. A drive with a password will close it, once those can be opened.
- Linux reads the contents of a known drive without anybody at the computer pressing a key, once the screen is unlocked.
- A drive is open more often, so it is more often in use when somebody pulls it out.

## What stays open

Whether the same question should come before every new USB device, as on a Mac laptop, is looked at in task T2714.

## Where the detail lives

- [45-external-drives-for-apps.md](../specs/45-external-drives-for-apps.md)
- [16-files-app.md](../specs/16-files-app.md), "External disks"
- [The disk service](../os/docs/external-disks.md)
