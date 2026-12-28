---
id: T2254
title: Cosmos — Keep an article open when the controls move
status: in-progress
owner: apps-cosmos-layout
area: apps
created: 2026-12-28
updated: 2026-12-28T00:12Z
parent: T503
---

## Goal

Try the same two local articles as T2253 with the public Kit component on Linux. Change the space around one mounted page the way Cosmos will when tabs move or the address field gives way to the palette. Test whether a link and its history survive.

Keep this independent of the open design round. Use a temporary technical fixture on a hosted runner. Leave both app previews and their checks alone.

## Done when

- [ ] Exercise all four arrangements. Record the view dimensions and the current title, address and history while the page moves or resizes.
- [ ] Follow the link and use Back and Forward across those changes. Compare the requests to the unchanged view. Record any reload, lost state or limitation with Kit.

## Log

- 2026-12-28T00:12Z started
