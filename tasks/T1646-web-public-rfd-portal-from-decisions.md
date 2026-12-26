---
id: T1646
title: Web: public RFD portal from decisions/
status: queued
owner: unassigned
area: branding
created: 2026-12-26
updated: 2026-12-26T12:44Z
---

## Goal

Build /rfds and /rfds/:id reading the monorepo decisions/D*.md files directly at build time, with zero manual duplication.

Include search, filtering by status and area, clean Markdown typography and cross-links to related decision records and specs.

## Done when

- [ ] All valid decisions/D*.md records render cleanly at /rfds and /rfds/:id
- [ ] Search and status filtering work without breaking SSR or Worker bundle size
- [ ] Checked by the branding coordinator and landed on main
