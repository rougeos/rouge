---
id: D242
title: After a restart, the apps and their windows come back, each behind a picture of its window until it is ready
status: decided
date: 2026-12-24
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D245, D272]
refines: [D501]
specs:
  - specs/00-vision.md
---

# D242: After a restart, the apps and their windows come back, each behind a picture of its window until it is ready

When a person signs in again, the apps that were open are started again and each window returns to its place. Until a window is ready, its place shows a picture of it as it was, grayed out, with a spinner.

**Status:** decided on 2026-12-24 by the owner, on task T426. Nothing is built yet.

## Context

The owner's goal, 2026-12-21: "The compositor should also be able to restore apps and their windows on restart, like macOS does." Our own apps already keep their working state in their database (D501). What was still open was the rest: after which ends the apps come back, how a person says no, whether apps of other makers come back too, and what is seen in the meantime.

## What was decided

1. **They come back after every end:** a restart, an update, a sign-out, a crash and a power cut.
2. **The person chooses** with a setting that is on, and with a box, "Open these apps again", wherever the desktop asks before a restart or a sign-out. Shift held as the desktop appears leaves everything closed that once.
3. **Apps of other makers are started again too.**
4. **A picture of the window stands in its place** from the start, grayed out and with a spinner, until the window is ready.

An app that quit by a fault is not opened again by itself. A restore that brings the desktop down is not repeated by itself: the menu bar offers it. Since 2026-12-28 the offer is a notification instead ([D272](D272-the-offer-to-open-apps-again-is-a-notification.md)).

## What was considered

- **Not after a sign-out,** which would then mean that the person is done.
- **Only our own apps.** Most apps of other makers cannot show what they had open.
- **Nothing in the window's place until it is ready,** with only its icon saying that the app is opening. The coordinator recommended this for the first version, because pictures of a person's windows would then not be kept on the disk.

## Why

The coordinator recommended the first three, and the owner took them. The reason given for the third: a missing app is worse than one that starts afresh.

On the fourth the owner chose the other way: "Yes, with the picture of the window from the start; Picture of the window, grayed out + a spinner. Like on mac."

## What it costs

- Pictures of the person's windows are kept on the disk. They lie in the person's own folder, which is locked until sign-in.
- After a crash or a power cut the picture is as old as the last one that was taken.
- Apps of other makers open again, and most do not show what they had open.
- Shift, a setting and a box are three ways to say no, and all three have to work.

The same pictures serve the update of an app while it is open (D170).

## Open

- When a picture is taken, how old it may be, and what is never pictured (a password field, a window that asks not to be captured): on the design page, [restoring-apps.md](../kit/docs/proposals/restoring-apps.md), before anything is built.
- Whether a window that the person closed comes back to its old place when the app is opened again: yes, since 2026-12-26 ([D245](D245-a-window-opened-again-is-where-it-was.md)).
