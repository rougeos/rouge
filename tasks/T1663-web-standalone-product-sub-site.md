---
id: T1663
title: Web: standalone product sub-site architecture (Cosmos and Apple ecosystem support)
status: queued
owner: unassigned
area: branding
created: 2026-12-26
updated: 2026-12-26T13:17Z
---

## Goal

Design and build reusable standalone sub-website support inside web/ for apps we publish independently — starting with Cosmos (our standalone browser, D69) and our Apple ecosystem support app — and scaling to future standalone apps (D92).

The owner asked (2026-12-26): "Also: we'll publish some apps standalone. One will be the browser, Cosmos, another will be the Apple ecosystem support. So we'll need dedicated sub-websites for these (in a way that still belongs to the same identity, and makes it easy to find the main page, but still have their own color identify and work as standalone landing pages to download these other apps)."

Each sub-site shares the Rouge visual family (surfaces, hairlines, Inter/Fira Code typography, Base UI + Tiwi components, mobile-first layout, light/dark modes, day-one localization) with a clear path back to the main OS site, while carrying its own product accent palette (data-product token overrides) and working as a standalone download landing page (supporting both path routes and future custom subdomain/domain routing on the same Cloudflare Worker).

## Done when

- [ ] Reusable ProductShell / data-product accent-theme mechanism in web/ with shared Rouge family navigation back to the main OS site
- [ ] Cosmos browser sub-site design round and standalone download landing page reviewed with the owner via live preview
- [ ] Apple ecosystem support sub-site design round and standalone download landing page reviewed with the owner via live preview (with trademark/clean-room copy review)
- [ ] Checked by the branding coordinator and landed on main
