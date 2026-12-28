---
id: D544
title: Publish Cosmos and Apple ecosystem support as standalone apps
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refines: [D69, D92]
refined_by: []
specs:
  - specs/17-first-party-apps.md
  - specs/39-website.md
---

# Publish Cosmos and Apple ecosystem support as standalone apps

The browser is called Cosmos. Publish it and the app for Apple ecosystem support separately, each with a download page in the same family as the main site.

**Decided on 26 December 2026 by the owner in [T1663](../tasks/T1663-web-standalone-product-sub-site.md).**

## Context and choice

[D69](D069-a-chromium-web-view-in-the-framework-and-a-browser-built-on-it.md) put the browser on the shared web view. [D92](D092-the-starting-set-of-first-party-apps.md) included it among the apps built for the system. The website work needed to identify which products people could download separately.

The owner named the two products and chose the browser’s name. No alternative names were recorded. The owner wanted each product to have a recognizable color and a direct path to its download while making it easy to find the main site.

## Consequences

Both apps need their own download pages. The platforms for Cosmos remain those in D69. The name and platform coverage of the Apple ecosystem app remain open, as do the packaging and update mechanisms for standalone releases.

This refines D69 and D92. It supersedes neither.

## Specifications

- [First-party apps](../specs/17-first-party-apps.md#standalone-apps)
- [Website, section 6](../specs/39-website.md#6-standalone-app-sub-sites-decided-2026-12-26)
