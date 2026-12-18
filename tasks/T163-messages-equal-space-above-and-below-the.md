---
id: T163
title: Messages: equal space above and below the compose button, and the header's name on the line of the button and the lights
status: in-progress
owner: apps restyle agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:02Z
---

## Goal

The owner, 2026-12-18, on the Messages prototype after the compose button landed (T153): "Messages: compose button looks good. We need to have the same spacing under the button before the bar that we have above the button. Bar is too low. We also need to find a way to align the text (name) in the header with the button (and window controls)."

## Done when

- [ ] The space between the compose button's bottom edge and the search field's top edge equals the space between the window's top edge and the button's top edge; the search field moves up, the button and the lights do not move; a check measures the two spaces
- [ ] The name in the thread's header is on the same horizontal center line as the compose button and the window's lights; a check measures it; how the header's height and the thread under it changed is stated
- [ ] Nothing else in the window changes; light and dark, both layouts where the button shows; the workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T07:01Z started
- 2026-12-18T07:02Z Measured (window-relative, scale 1; the T153 check's numbers): the lights and New Message are centred 22 pt down, the button 8 to 36; the side pane starts at the bar's bottom (44) and the search field 10 pt lower (54): 8 above the button, 18 under it. Change: under the button, the search box's top padding 0 (a variant, $under="compose"; the divided layout and the menu-row layout keep pt-2.5), so the field starts at 44 and the space under the button is 8, as above; the list follows it up 10 pt. Header: height 2 * (lights' centre 22 - card inset 8) = 28 pt (was 36), so its centre and the name's are at 22, the lights' line; the thread's top content inset 28 (was 36), so the thread's content moves up 8 pt with it. Nothing else moves (card, lights, button). Checks: messages.name-button-lights-one-line, messages.compose-even-space (behaviour); window-layout.mjs <messages-unified>.one-centre-line and .even-space-round-compose (picture trees, light and dark, scales 1 and 2); content-to-the-top now holds the header's centre on the 22 pt line instead of its bottom at 44. Running locally (remote unreachable, as the coordinator said).
