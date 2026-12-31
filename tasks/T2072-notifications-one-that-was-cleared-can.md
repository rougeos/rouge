---
id: T2072
title: Notifications: one that was cleared can be found for a little longer
status: in-progress
owner: t2072-simple
area: kit
created: 2026-12-27
updated: 2026-12-31T01:20Z
waiting: the owner
parent: T1599
preview: canvas kit/t2072-simple: Notifications: show recently cleared
---

## Goal

A notification that was cleared can still be found for a little longer, in case it was cleared by mistake or too soon.

The owner, 2026-12-27, on T1599: "Also, we should keep an archive of dismissed notifications, like on Android, so they can still be found for a little longer (unless removed by the app of course)."

What is settled by it:
- A notification that its own app takes back is gone from both places at once.
- One that nobody clears goes by itself after a week (D256).

To be drawn and asked, in one round with a preview:
- Where they are found: from the column that the clock opens, without making it busier.
- How long they stay. Android keeps a day.
- Whether one that was pressed is found there too, and one that went after its week.
- Whether one can be removed for good, one by one or all.

They stay in the desktop's own file, on this computer only, as the others do. The limits (50 an app, 500 in all) need a word for the archive, so that one app cannot push out the rest.

## Choice

Is the end of the notification list right now?

1. Yes, as drawn: no Recently Cleared button when nothing was cleared
2. Yes, but show it dimmed when nothing was cleared
3. Not yet, see my note

Lean: 1

## Answer

- 2026-12-31T01:07Z option 3: Not yet, see my note

## Thread

- 2026-12-27T15:55Z agent, iteration 1: where cleared notifications are found, in the column as it is today
  - switch A and B above the picture; clear one, clear all, find them, press one, go back
  - a cleared one stays a day: a slip shows the same day, and what was meant to be gone is soon gone
  - its close button there removes it for good; no button for all of them, since they go in a day anyway
  - what an app takes back is gone from both lists
  - the made-up apps' plain icons are only this preview's
  - your turn: which one, in the inbox question
- 2026-12-28T10:24Z owner: Didn't we have a notification settings button at the bottom? It could be near that.
  - Yes one day sounds good.
- 2026-12-28T10:25Z agent: Yes: the design had Notification Settings at the end of the list, and the built column left it out. I am putting it back with Recently Cleared beside it. One day is settled.
- 2026-12-28T10:51Z agent, iteration 2: Recently Cleared now stands at the end of the list, beside Notification Settings
  - the built column had lost the settings button; it comes back with this
  - try the two switches above the picture: how many notifications, and whether any were cleared
  - with nothing cleared the button is not there, and Settings keeps its place
  - a cleared one stays a day, as you said; the clock in the heading is gone
  - your turn: the inbox question
- 2026-12-28T11:06Z agent: One note: Settings has no notifications page yet, so the built column shows the Notification Settings button only once that page exists.
- 2026-12-31T01:07Z owner: Let's try more simple UI. The button just says "show recently cleared" and it adds then to the list and the button becomes "hide recently cleared". This resets on next open.
- 2026-12-31T01:08Z agent, state: Drawing your simpler version: Show Recently Cleared puts them in the list itself, the button turns into Hide Recently Cleared, and it is off again the next time the column opens.
- 2026-12-31T01:20Z agent, iteration 3: Your simpler version: one button at the end of the list.
  - Press Show Recently Cleared: the cleared ones come in under the current ones, dimmed and with no dot, and the button becomes Hide Recently Cleared.
  - Press the clock to close the column, and again to open it: they are hidden again.
  - With more than a few notifications the button moves down as they come in: scroll the column to its end to find it.
  - With nothing cleared there is no button.
  - The close button on a cleared one removes it for good.
  - Notification Settings stands beside it here. On the real desktop it comes once Settings has that page.
  - your turn: Is this it? (my pick: yes. I would keep them dimmed, so that you see at once which ones you had cleared)

## Done when

- [ ] The owner has seen in a preview where cleared notifications are found and how long they stay, and said it is right
- [ ] A cleared notification is found again for that time, and is then gone from the disk
- [ ] One that its app takes back, or whose app is removed, is in neither place, at once
- [ ] Never in a backup or the history, never on the locked screen, never in a log line

## Log

- 2026-12-27T15:32Z assigned: t2072-cleared-notices
- 2026-12-27T15:32Z started
- 2026-12-27T15:48Z Design round built on kit/t2072-cleared-notices: canvas entry 'Notifications: cleared ones' (Desktop/Notices), two places for the way in, over made-up data.
  - pictures rendered off screen (English and German, scale 1 and 2); open, back, clear all, take back, remove the last one and reopen were driven in the offscreen host
  - Escape was not run: the Mac host takes no key presses
  - with the coordinator for a look; nothing posted to the owner
- 2026-12-27T15:54Z Coordinator's points on the round done and pushed: made-up times and texts, the line 'Kept for a day' at the heading's end, the back button's shape, two paragraphs above the picture. Pictures rendered again; waiting for the coordinator before anything is posted to the owner.
- 2026-12-27T15:55Z preview: canvas kit/t2072-cleared-notices: Notifications: cleared ones
- 2026-12-27T15:55Z asked: Where are cleared notifications found, and for how long? (1: Under the list, kept for a day; 2: A clock in the heading, kept for a day; 3: Under the list, but kept longer; 4: Not yet, see my note)
- 2026-12-28T10:24Z answered: option 4 (Not yet, see my note)
- 2026-12-28T10:25Z Owner in the thread, 2026-12-28T10:24Z:
  - "Didn't we have a notification settings button at the bottom? It could be near that."
  - "Yes one day sounds good."
  - Settled: a cleared one stays a day. To draw: the way in beside the Notification Settings button at the bottom.
  - Found: the approved design (the prototype of T203) ends the list with that button; the built column does not have it.
- 2026-12-28T10:51Z asked: Is the end of the notification list right now? (1: Yes, as drawn: no Recently Cleared button when nothing was cleared; 2: Yes, but show it dimmed when nothing was cleared; 3: Not yet, see my note)
- 2026-12-28T10:51Z Iteration 2 posted (a973c0ab7): the way to cleared ones beside Notification Settings at the list's end.
  - rendered off screen, English and German, scale 1 and 2: none, a few and thirty, with and without cleared ones
  - types, component structure, style rules and shell-notices tests pass
  - not run: Escape, the hover close button in the cleared view, a screen reader
- 2026-12-28T11:06Z Coordinator, for the build after the owner's yes:
  - merge main first
  - no notifications page exists in Settings yet (T372 is in its rounds)
  - the Notification Settings button calls the shell's one way to Settings with the page's name (as D234's links do), and is left out until that page exists
- 2026-12-28T12:47Z Handoff: nothing open but the owner's answer. Branch kit/t2072-cleared-notices at a973c0ab7, pushed.
  - left after a yes: merge main, keep cleared ones for a day in the database, the settings button once its page exists, checks and a run
- 2026-12-31T01:07Z answered: option 3 (Not yet, see my note)
- 2026-12-31T01:08Z started
- 2026-12-31T01:11Z Iteration 3 (the simpler one) built on kit/t2072-simple (456087fc17): Show Recently Cleared puts cleared ones, dimmed, under the others in the same list; taken by hand from iteration 2, not merged. Type check, component structure and the shell's tests pass. Asked the hosted Mac for the branch's native module, to look at it.
- 2026-12-31T01:19Z Iteration 3 looked at in the focused canvas, drawn off screen on the Mac (no window): shown and hidden both ways, closed and reopened, cleared one and all while shown, a long list, none cleared, light, dark, reduced motion. Branch kit/t2072-simple at 8917616de4; entry 'Notifications: show recently cleared'. With the coordinator for a look; nothing posted to the owner.
- 2026-12-31T01:20Z preview: canvas kit/t2072-simple: Notifications: show recently cleared
