---
id: D256
title: A notification stays a week, its app can take it back, and a cleared one can be found for a little longer
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D207]
specs:
  - specs/02-desktop-environment.md
---

# D256: A notification stays a week, its app can take it back, and a cleared one can be found for a little longer

Notifications are kept in the column that the clock opens. One that nobody clears goes by itself after a week. An app can take its own notifications back, and does so when they no longer matter, for instance when the person has opened the conversation they were about. One that the person cleared is not lost at once: it can still be found for a little longer, unless its app has taken it back.

**Status:** decided by the owner on 2026-12-27, in task T1599. The week and the taking back are built in the desktop and in its receiver, which is not switched on for apps yet. The place for cleared notifications is not designed yet (T2072).

## Context

The column at the end of the screen keeps what the banners showed ([D207](D207-notifications-top-end-and-a-column-on-black.md)). While it was built for real, one thing was left to choose: what happens to a notification that is seen and never cleared.

## The options

1. **A week, then it goes by itself.** The column stays short, and what matters is seen within days.
2. **Until the person clears it.** Nothing goes by age, but the pile grows, up to 50 an app.
3. **Until the person signs out.** The least is kept, but a restart for an update loses what had not been read.

The first was recommended.

## The owner's answer

The owner chose the first, and added:

> Let's make sure that apps have ways to clear notifications. When I open a conversation in Slack, it should clear the notifications for that conversation since they're not relevant anymore. Also, we should keep an archive of dismissed notifications, like on Android, so they can still be found for a little longer (unless removed by the app of course).

## Why

- **A week** keeps the column short. That was the recommendation's reason; the owner gave none of their own.
- **Apps take theirs back** because a notification about something already read is no longer relevant.
- **Cleared ones can be found** because clearing is quick, and sometimes too quick. The owner named Android as the model.

## What it costs, and what follows

- **The week counts for what was seen.** One that was never on the screen in the column does not go by age, so that a clock that is wrong for a moment cannot remove what nobody has read.
- **The standard way for apps in a sandbox has the call that takes a notification back,** and our receiver follows it. Whether an app uses it is up to the app: we cannot know which conversation is open in it. Real apps are tried on an image before notifications are switched on for them.
- **A cleared notification stays on the disk a little longer.** It lies in the person's encrypted folder, in no backup and in no history, and is never shown on the locked screen.
- **The limits of 50 for an app and 500 in all** need an answer for the cleared ones too, so that one app cannot push out the rest.

## Open

- Where cleared notifications are found, and for how long. Android keeps a day.
- Whether one that was pressed, or one that went after its week, is found there as well.

## Links

- [notifications-and-controls.md](../kit/docs/proposals/notifications-and-controls.md): the plan, with what is kept and where
- [notifications.md](../desktop/portal/docs/notifications.md): the receiver, and how an app takes a notification back
- [specs/02-desktop-environment.md](../specs/02-desktop-environment.md)
