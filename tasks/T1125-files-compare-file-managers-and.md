---
id: T1125
title: Files — Compare file managers and prioritize missing workflows
status: in-progress
owner: Files research agent
area: apps
created: 2026-12-24
updated: 2026-12-24T00:11Z
parent: T775
---

## Goal

Owner, 2026-12-24 UTC, in T775

Also, get an agent to start a competitive analysis of other OSes file explorers (+ popular 3rd parties), to understand what key features we might want to implement.

Compare the everyday workflows in built-in file browsers and popular alternatives with what Files actually does. Cover entry points, speed with a keyboard, accessibility, safety and recovery as well as feature differences.

## Done when

- [ ] Check first-party sources for built-in and third-party file managers with links and dates. Mark anything not verified and distinguish documented behavior from hands-on use.
- [ ] Map the findings to the existing browser, live work, design samples and open decisions. Rank the gaps with concrete examples of what someone could do. Identify reusable Kit needs and separate architecture choices.
- [ ] Review the recommendations and land the comparison. Keep larger product decisions for their own owner questions.

## Log

- 2026-12-24T00:10Z started: Checking which workflows ship, which have designs, and which need platform support before reviewing public product guides.
- 2026-12-24T00:11Z The Linux entry point currently shows a read-only list in one window. Search matches names in that listing and only folders open.
  - The cache, transfer queue, chooser, and preview readers support more than the window offers. I am tracking these separately from the design samples.
