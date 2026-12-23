---
id: T943
title: Files — Show links in Open and Save and navigate to a linked folder
status: queued
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:33Z
parent: T659
---

## Goal

Kit T935 expects file links to be visible but disabled in Open and Save. A person can navigate through a folder link and see the real destination.

Files currently knows that a row is a link. The row alone does not say what it points to. Check the Kit interface for navigating without silently changing what a person confirms.

## Done when

- [ ] Keep links to files visible and disabled. Never select one or replace it with Save. Check broken links and loops in a generated folder.
- [ ] Open the real destination of a folder link and show its name and location. Preserve the Save draft and navigation history. Check inaccessible targets and a late answer when changing folders.
- [ ] Review the chooser with T935 and T941. Check the look with the owner through T659 and run both Linux targets before landing any production change.
