---
id: T1700
title: Store — Compare catalog readers with the same listing details
status: queued
owner: Store catalog agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:01Z
parent: T1003
---

## Goal

T1003 compared the system AppStream library with a small streaming reader. The latter omitted details. Compare the same fields on both before deciding what the signed Store needs.

Use generated local catalogs and an isolated prototype. Preserve the existing source and branch matcher. Keep T1697’s index work separate.

## Done when

- [ ] Compare publisher, category IDs, typed icons with sizes and scale, localized descriptions and the existing common fields. Check missing values and locale fallback. Record disagreements without treating either reader as a reference for every choice.
- [ ] Measure peak memory and time for the same generated input and output. Report the cost of maintaining the extra code, library versions and limits of the comparison. Keep packaging open.
