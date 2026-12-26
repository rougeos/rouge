---
id: T1653
title: Web: reproducible light, dark and localized screenshot pipeline
status: queued
owner: unassigned
area: branding
created: 2026-12-26
updated: 2026-12-26T13:01Z
---

## Goal

Build a reproducible pipeline that generates website app and OS screenshots directly from real native components and first-party apps through kit-canvas, supporting light mode, dark mode and localization.

The owner asked (2026-12-26): "Also, this website will rely on many screenshots from the actuall apps/OS. I think we need to build a pipeline that easily lets us regenerate all these so that we can always track the latest design, easily support light/dark mode, easily location the screenshots with the site. With the canvas system we already have the base bricks for this, but you may have to work with the kit coordinator to give you the exact tools to manage your own canvas that will reference real apps/components with mocked data and the tooling to get images out of that."

Coordinate with kit-coordinator and apps-coordinator on where marketing *.canvas.tsx entries live, locale support in kit-canvas snapshot, and web asset optimization + typed manifest + <ProductShot /> Tiwi component in web/.

## Done when

- [ ] Dedicated marketing canvas entries reference real apps/components over localized fake data (agreed with kit-coordinator and apps-coordinator)
- [ ] Single command regenerates Retina 2x light and dark shots per locale into web/ with a typed manifest
- [ ] web/ renders shots via a shared <ProductShot /> Tiwi component that follows light/dark appearance and locale with zero layout shift
- [ ] Checked by the branding coordinator and landed on main
