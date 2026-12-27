---
id: T1953
title: List — Leave space below a row scrolled into view
status: queued
owner: kit coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T04:44Z
parent: T644
---

## Goal

Show the owner how a standard list scrolls when selecting a row that is partly below the viewport. Try leaving the same space below the revealed row as at the bottom of the list.

Owner, 26 December 2026 in T644

“For the standard list control we use: when selecting an item that's partly out of scroll, and we scroll into view, it shouldn't align the bottom edge with the bottom of the scrollview, but instead add an extra space, probably to match our bottom padding. We can have a dedicated task for that so that I can properly test it in isolation.”

In Files’ Open With sample on kit/t644-open-choice, select a partly visible row in the long list. AppChoiceList uses TemplateList and native.show with the chosen key. Check the standard List and its shared selection code separately.

## Done when

- [ ] Offer an isolated preview with enough rows to select a partly visible row by click or keyboard. Let the owner compare the space with the list’s bottom padding.
- [ ] After the design is approved, check a middle row, the final row and a fully visible row that should stay put. Tell Apps how the Open With list can use the result.
