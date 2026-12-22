---
id: T412
title: Restoring work across reopening, updates and crashes
status: done
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T04:21Z
---

## Goal

Make restoration part of how our apps are designed. Review the existing decisions, the reference app and the split of responsibility with the desktop.

The owner, 2026-12-21, with the reference app name omitted

“Just like [the reference app], the current UI state of an app (window position, panel sizes) should be DB driven as much as possible so that re-opening the app restores the state almost identically, including a message draft entered in a composer, or a window on a separate screen.”

“There’s a limit of course (we don’t want a dropdown open/closed state to be in DB), but the idea is that we can update apps seamlessly and the user barely realizes because they never lose anything.”

## Done when

- [x] Reconcile the direction with the existing specs and identify what is available now.
- [x] Describe when to save and restore, how to handle updates and unavailable displays, and the checks for each app.

## Log

- 2026-12-22T04:15Z started
- 2026-12-22T04:15Z D170 already sets the goal of seamless app updates. T112 covers the wider design. This task is about what each app must preserve on its own, including ordinary reopening.
- 2026-12-22T04:17Z Source review found a gap between saving preferences and preserving work. The Messages prototype has a single in-memory draft across conversations. Switching the active conversation changes the simulated recipient while retaining that text.
  - The reference app distinguishes panel preferences from the fitted layout and stores message text and attachment references. A delayed save leaves a loss window. A planned restart must wait for a confirmed save.
- 2026-12-22T04:17Z Kit confirms the compositor manages placement and currently has no persistent window identity. OS confirms local state must already be saved when a process stops.
  - D170 and T112 cover restart coordination. D172 and T122 cover monitor layout. Apps will describe its side in D501 and spec 10.
- 2026-12-22T04:17Z checked: Reconcile the direction with the existing specs and identify what is available now.
- 2026-12-22T04:17Z The owner, 2026-12-21
  - “The concept applies to things like an onboarding flow for example: instead of storing steps in temporary state, just derive the current state from what was already written in DB. This way a restarted onboarding resumes exactly where it was.”
- 2026-12-22T04:18Z The owner, 2026-12-21
  - “The compositor should also be able to restore apps and their windows on restart, like macOS does. Let’s add it as a goal and notify the kit coordinator.”
- 2026-12-22T04:18Z Added the user’s restart goal as Kit T426 and notified Kit and OS. It covers relaunching the open apps. T423 covers matching each window and restoring its placement.
  - T425 found the onboarding rule requires explicit answers, including an intentional skip, and saving partial input. The next applicable question can then be derived on every render.
- 2026-12-22T04:21Z D501 landed on main at 2584ec18. The vision and app guidance now include restoring work after a restart, with a worked example for deriving onboarding from saved answers.
  - Kit placed T423 and T426 in its plan and OS updated D170 and Q165. Verified decision links and board format. No executable restore path exists yet.
- 2026-12-22T04:21Z checked: Describe when to save and restore, how to handle updates and unavailable displays, and the checks for each app.
- 2026-12-22T04:21Z done

## Result

Recorded the owner’s direction in D501, the vision, the app plan and spec 10. Notified Kit and OS. T423 and T426 cover the desktop work alongside T112 and T122.

This was a design and source review. Restoring apps across a system restart remains to be built and verified.
