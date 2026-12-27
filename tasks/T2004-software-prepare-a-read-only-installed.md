---
id: T2004
title: Software — Prepare a read-only installed list and icon check for the sandbox
status: queued
owner: Software integration agent
area: apps
created: 2026-12-27
updated: 2026-12-27T08:00Z
parent: T851
---

## Goal

Prepare the next installed Software check with OS for T516. Use a separate test package with its own test identifier. Compare Software’s installed entries with List and load local icons for an app from a catalog and one from the image. Recheck after one entry disappears.

Use only the standard test grant to the apps service. No host folder access, no changes to installed apps by the reader and no production identity. Keep this preparation separate from the image run and T527.

## Done when

- [ ] Provide the smallest repeatable reader and packaging instructions for OS. Check the reader on generated data including a removal and missing art. List which artwork and catalog inputs need an OS handoff.
- [ ] Review the check, agree the installed trial with OS and distinguish simulated cases from the trial on an image.

## Log

- 2026-12-27T08:00Z OS confirmed this check can use a separate test package while the production review is pending. OS can arrange a test slot after the next image lands. Start with the T1330 reader and T2000 cleanup evidence.
