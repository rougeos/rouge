---
id: D286
title: "Settings is a sidebar of areas, each about one subject, with an area's parts on tabs"
status: decided
date: 2027-01-02
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/18-settings.md
---

# D286: Settings is a sidebar of areas, each about one subject, with an area's parts on tabs

> **Draft** for the coordinator: not yet in the index of [open questions](../specs/open-questions.md).

Settings has a sidebar of areas in plain words, each about one subject, the person's own account first, and search at the top of the window. An area of several parts shows one at a time, on tabs that stay over the page. A swipe back or forward shows an arrow in a circle at the side of the page.

**Status:** decided by the owner on 2027-01-02, at the end of the design rounds of task T372. It is a prototype; the app is not yet built to it.

## Context

The owner, on 2026-12-22:

> I find the macOS settings utterly confusing. We need to really find a way to crack a simpler organization structure and layout that makes it truly easier for people to find what they're looking for. Also: great, fast search.

## What the owner said

On the grouping:

> I'm not sure that all these groupings fully make sense. Get some review from other agents to tighten it up a little bit.

> Hierarchy: accounts might need to be first, with maybe your own account info being very first like on mac.

> Too many items have "X & Y", let's see if we can find title that encompass both for more clarity.

On the layout:

> Let's go for progressive blur.

> For the single screen setting, let's go with teh A option, where we see little mignatures of the screen.

> Let's go with the maintenance option that starts on Updates.

On the swipe, with the two ways side by side:

> Side by side, let's also try the cover navigation. If it doesn't look good, we'll keep the side pill navigation.

> Ok. Left version with the circle coming out for the gestures is good. Everything else is good for this iteration. We'll tweak once it's live. Finally! Ship it, great job.

## What was decided

- **Areas,** in six groups with no title: Account; Network, Devices; Screen, Appearance, Sound, Notifications, Keyboard & Mouse; Apps, Agents, Privacy; Battery, Storage, Maintenance; Language & Time, Accessibility. [The map](../kit/apps/prototypes/settings/AREAS.md) says what each holds.
- **Tabs** for an area's parts, with a progressive blur behind them once the page is under them. Their words and the page cross-fade.
- **Search** at the top of the window.
- **Lists without an end** are the last section of their page.
- **The Screen page** follows what is connected.
- **Back and forward by a swipe** show the arrow.

## Options considered

- **How an area shows its parts:** one page that scrolls, tabs, rows under the area in the sidebar, or rows that are gone into. Tabs. The owner was "not yet convinced" by one long page.
- **Behind the tabs:** a progressive blur or a translucent bar. The blur; no reason was given.
- **A swipe:** the arrow, or the new page covering the old. The arrow; no reason was given.
- **A fade beside a row of wallpapers,** full width, then half. None: "Doesn't look good actually."

## What it costs

- Twelve of fourteen area names were pairs ("X & Y") at one point; finding one word for each cost rounds, and two pairs remain.
- A part of an area is one press away and not seen until then.

## Open

- What search looks like in the built app (T3206).
- The pictures of the wallpapers and their license.

## Links

- [18-settings.md](../specs/18-settings.md)
- [The map of areas](../kit/apps/prototypes/settings/AREAS.md)
