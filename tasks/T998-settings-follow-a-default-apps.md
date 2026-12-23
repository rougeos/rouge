---
id: T998
title: Settings — Follow a Default Apps invitation without changing a preference
status: in-progress
owner: Settings defaults agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:38Z
parent: T645
---

## Goal

Use the Kit T646 public launch contract for the receiving side of Default Apps. A request can select a known file or link type or the page. It never changes a default. Keep the T372 and Files previews untouched.

Prepare the smallest reusable nonvisual logic in the Settings app with controlled launches. Check how Kit supplies the choices and what remains for real launch integration. Reuse Kit’s interpretation of links, kinds and preferences.

## Done when

- [ ] Exercise both a first and subsequent request. Handle a missing or unknown kind, another page, a slow earlier answer, repeated requests and a saved app that disappeared. Never display caller text or write a preference on receipt.
- [ ] Verify the known choice with the public Kit types. Compare the meanings of unavailable, unreadable, implicit and explicit choices with Files. Route missing Kit support before adding any workaround.
- [ ] Review the nonvisual work and check both Linux targets before landing any code. Leave real launches, interaction and restart checks in T645.

## Log

- 2026-12-23T19:37Z started
- 2026-12-23T19:38Z Kit supplies onLaunch and readSettingsLink. Its public appsForFile and appsForFiles require real paths. No public list or lookup by kind for Settings, including link handlers. Reported the gap to Apps for Kit. Controlled checks will use the public AppsResult shape.
- 2026-12-23T19:38Z Routed the missing lookup by kind to Kit T999. Use a controlled lookup for now, with no dummy file or preference write.
