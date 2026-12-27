---
id: T2058
title: Cosmos — Compare browser layouts and switch profiles in the sidebar
status: in-progress
owner: apps-cosmos-design
area: apps
created: 2026-12-27
updated: 2026-12-27T12:55Z
parent: T503
---

## Goal

The owner, 27 December 2026

“Goal is Arc browser replacement + Chrome replacement.”

“Tabs on the left or on top.”

“URL bar or palette type launcher.”

“Profile support in left tab mode will be like arc where profile switching happens with a swipe on the sidebar.”

Compare the four combinations in one interactive window using sample pages. Keep basic navigation and profile changes independent of Kit’s live engine work. Try how a favorite can return to an open tab. Leave that behavior open for review.

## Done when

- [ ] Show both tab positions with either address control, preserving the page, tabs and history as the layout changes.
- [ ] Try profile switching with a sidebar swipe and an accessible alternative. Make the effects on Favorites and open tabs visible.
- [ ] Review the layout and the example interactions with the owner in Open Preview. Record what to carry forward.

## Log

- 2026-12-27T12:53Z started: Comparing a single window with four starting layouts and generated pages. I will check which gestures the current sidebar can receive.
- 2026-12-27T12:55Z Kit supplies horizontal scrolling and pointer tracking. It reports the scroll offset without a separate gesture end or cancellation event for a trackpad. I will try a paging sidebar, with named profiles and arrows as alternatives.
- 2026-12-27T12:55Z T2061 asks Kit for sidebar paging with gesture cancellation and separate page history navigation. Keep profile switching available by keyboard and pointer too.
