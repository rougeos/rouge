---
id: T1644
title: Web: design tokens, light/dark shell and brand config
status: in-progress
owner: web shell agent
area: branding
created: 2026-12-26
updated: 2026-12-26T13:02Z
---

## Goal

Port the visual tokens from kit/design/tokens.md and kit/design/theme.css into web/ (Inter, Fira Code, neutral light and dark surfaces, hairlines, warm accent).

Build the base page shell (header, navigation, appearance switch, footer) and centralize brand name, tagline and domain strings in one config module so renaming under Q79 is a one-file change.

## Done when

- [ ] Light and dark appearances match kit/design/tokens.md surfaces, ink and accent tokens
- [ ] All brand name and domain strings come from one centralized config module
- [ ] Checked by the branding coordinator and landed on main

## Log

- 2026-12-26T12:58Z assigned: web shell agent
- 2026-12-26T12:58Z started
- 2026-12-26T13:02Z owner update (2026-12-26): fully responsive and great on mobile, plus localization from day one; forwarded to web shell agent
