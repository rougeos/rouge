---
id: D489
title: Every app shows its menus in the bar and the launcher, with no question
status: decided
date: 2026-12-30
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D276]
specs:
  - specs/02-desktop-environment.md
---

# D489: Every app shows its menus in the bar and the launcher, with no question

An app that a person installs shows its menus in the bar at the top of the screen, and its commands in the launcher, from its first start. The person is not asked. It holds while the app is in front.

**Status:** decided by the owner on 2026-12-30, in task T741. Apps in a sandbox have this from T2981 on; before it the compositor did not take their menus' address.

## Context

An app that a person installs may do nothing until it is allowed to. The menu bar and the launcher belong to the system, and an app's menus put the app's own words in them. So it had to be said who allows this: the owner once for all apps, or the person for each app.

What an app gets is small. Its words stand in two places of the system, beside its name. Choosing an item only tells that app that it was chosen. The app notices when its menus are opened, and when the launcher is opened while the app is in front. It is not told what the person types.

## The options

1. **Yes for every app, with no question.** Menus are in the same place for every app that has them. Chosen, and the coordinator's recommendation.
2. **Ask the person, once for each app.** Nobody sees an app's words in the bar without having agreed. One more question for every app that has menus.
3. **Only the apps that come with the system.** The bar and the launcher only ever show our own words, and an installed app keeps its menus in its window.

## Why

The owner:

> It's only when the app is focused, so the risk is minimal.

## What it costs

- An app can show misleading words in the bar and the launcher while it is in front, until the person removes it. Its name stands beside them.
- There is no switch to turn an app's menus off. One was offered with this choice and not asked for.

## What stays

An app shows its own menus only, and no app reads another's ([D276](D276-apps-menus-go-one-common-way.md)).

## Links

- [02-desktop-environment.md](../specs/02-desktop-environment.md)
- [D151](D151-global-menus.md): global menus
