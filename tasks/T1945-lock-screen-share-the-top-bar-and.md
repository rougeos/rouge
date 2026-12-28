---
id: T1945
title: Lock screen — Share the top bar and desktop transition with Onboarding
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-28T01:02Z
parent: T497
---

## Goal

Onboarding needs the lock screen’s top-right bar and the move from the chosen wallpaper into the desktop. Today LockControls owns its sample menus, and the timing and transition live in the lock screen comparison.

The owner in T497 on 2026-12-27 UTC

“Go to desktop: use the standard lock screen animation to go from wallpaper to desktop. Don't duplicate, re-use existing components, and make them moregeneric if needed.”

Apps can draft the shared controls in the design branch. Agree on the shared interface and check it with Kit before landing.

## Done when

- [ ] The same bar accepts an action for Accessibility, the current network and layout. Compare the usual surface and a version styled like the setup Accessibility control in T497.
- [ ] The lock screen and setup both use one transition into the desktop over the chosen wallpaper, with reduced motion respected.

## Log

- 2026-12-27T03:56Z Agreed with Apps: Apps drafts the shared pieces on its design branch, Kit reviews. They go into one private package of the desktop, kit/packages/lock-look: the bar, the background and the way into the desktop. The lock screen's prototype and the setup both import it.
- 2026-12-27T03:56Z started
- 2026-12-27T04:28Z The coordinator read the draft (080dc7a7f on the setup's design branch) whole. The cut is right: one bar that draws and tells, one transition that both use. Before landing: the package must not import from the prototypes, imports by name, one way in for the screen, right to left, and the look that is not chosen goes.
- 2026-12-27T22:36Z The cut goes to T2218 as its first hand-in: the package kit/packages/lock-look from today's approved lock screen, without the round's new looks. The setup and the lock program both import it from main.
- 2026-12-27T23:57Z The shared look (`@rouge-kit/lock-look`) is accepted and comes with the forty-seventh.
- 2026-12-28T01:02Z The shared cut is on main with 1df86d3c0: `@rouge-kit/lock-look` holds the bar, the time, the person, the gold and the move into the desktop. The setup's round can take it from there.
