---
id: T997
title: Apps — Check existing previews against the latest Kit changes
status: in-progress
owner: t997-apps-kit-review
area: apps
created: 2026-12-23
updated: 2026-12-23T19:37Z
parent: T854
---

## Goal

Kit b7b300fd6 changed style validation, minimum window size and player identity. Check the active Apps designs and open implementation branches as well as main. Keep the current owner previews intact.

T994 prepared the Files recovery patch on an earlier renderer. Identify whether the current module is available and what that design still needs.

## Done when

- [ ] Identify the covered commits and screens. Record concrete compatibility problems and where a preview still relies on a separate control or older host. Keep findings about running the app separate from source inspection.
- [ ] Report necessary changes to Apps and Kit and connect each to its task. No unreviewed visual changes or launch on the owner’s display.

## Log

- 2026-12-23T19:35Z started: Comparing main, registered app previews and open local implementation branches against Kit’s listed changes. Source-only review and local module stamps. No preview changes or workflow queries.
- 2026-12-23T19:37Z Mapped the 16 T854/T855 previews plus T866 and T875. Kit b7b300fd6 and c6471b11f both require 7adcb897d10b053364a0a898.
  - The local main and prebuilt module stamps have no match. T994 still needs a comparison on the current host. The earlier drawing used 171946f81. Workflow availability is a separate coordinator check.
