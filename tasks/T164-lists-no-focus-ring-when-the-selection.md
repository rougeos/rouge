---
id: T164
title: Lists: no focus ring when the selection itself shows the keyboard focus
status: in-progress
owner: menus agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:02Z
---

## Goal

The owner, 2026-12-18: "For item lists that have a very clear keyboard focus state already (the item selection becomes accent when focused) we don't need the list to have an outline on keyboard focus."

## Done when

- [ ] A list, table or sidebar whose selected row turns to the accent while the list has the keyboard focus draws no focus ring around the list on keyboard focus; one whose selection looks the same with and without the focus keeps its ring
- [ ] It follows from the selection look the list uses, not from a prop set by hand per list; the case of a focused list with no selected row is shown and stated (what tells the user where the focus is)
- [ ] A behaviour or picture check holds both cases, light and dark; the design notes say the rule with the owner's words; the canvas's compare entry about the focus ring in lists is answered and removed or updated
- [ ] Nothing else about lists or focus rings changes; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T07:02Z started
