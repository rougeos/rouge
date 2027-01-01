---
id: T2971
title: Dev environments: after Link, a closed app is offered to be opened
status: in-progress
owner: t2971-open-after-link
area: kit
created: 2026-12-31
updated: 2027-01-01T21:34Z
waiting: the owner
parent: T2357
preview: canvas kit/t2971-open-after-link: After Link: the app is closed
---

## Goal

On the test PC (image 35), Zed's first start ends in the question to link it to an environment, because Zed sends a command outside its sandbox at once and closes when that is refused.

After Link the dialog says "Run the command again." with the button Done. The person ran no command, and Zed is gone.

Where the app is no longer running, the dialog offers to open it.

A proposal for the owner to see:
- Words: "Zed gets the folders of ENVIRONMENT when it opens."
- Buttons: Open Zed, and Done.

The dialog already knows whether the app is running. It follows T2969, which repairs where the app's window comes after Start Again.

## Thread

- 2026-12-31T20:01Z agent, iteration 1: After Link, for an app that has closed meanwhile, as Zed does at its first start: which words and buttons?
  - 1 and 2 are today's. In 2 the person is told to run a command again, though they ran none, and Zed is gone.
  - 3 says "Zed gets the folders of work when it opens." with Done and Open Zed. I would take this one: it is the shortest, and the link is made whichever button is pressed.
  - 4 also says that Zed is not open, with Not Now and Open Zed.
  - Open Zed does nothing in the preview yet. It is built once you have chosen.
  - One more question: 1 also begins with "Run the command again." for an app that still runs. Shall that line go as well, so that only the sentence about starting again stays?

## Done when

- [ ] The owner has seen and settled the dialog's words and buttons for an app that is no longer running
- [ ] After Link, Open starts the linked app in front, with the environment's folders
- [ ] An app that still runs is offered Start Again as today

## Log

- 2026-12-31T19:59Z started
- 2026-12-31T20:00Z Design round: a canvas entry compares the dialog after Link (app running, app closed today, the task's proposal, one other wording). Making pictures. Portal and start halves not built.
- 2026-12-31T20:00Z Design pictures made and looked at, light and dark, on kit/t2971-open-after-link (entry "After Link: the app is closed").
  - The real program looks as before; Open is not built.
  - Waiting for the coordinator to look before the owner is asked.
- 2026-12-31T20:01Z preview: canvas kit/t2971-open-after-link: After Link: the app is closed
- 2026-12-31T20:01Z The design is looked at by the coordinator and is with the owner: d4663c9771, the entry 'After Link: the app is closed'. Known for the build: the dialog knows that an app has no window, not that it has ended; what to show for an app that cannot be started (probably Done alone).
- 2026-12-31T22:31Z priority: high
- 2027-01-01T19:30Z priority: cleared
- 2027-01-01T21:34Z Open Preview works again: it refused the owner's press on branches with the window rule of T2924, since the Tasks app has been open from before that rule. Repaired on main (85199e2de9)
