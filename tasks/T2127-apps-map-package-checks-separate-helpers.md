---
id: T2127
title: Apps — Map package checks, separate helpers and installed checks
status: queued
owner: apps-check-map
area: apps
created: 2026-12-27
updated: 2026-12-27T16:23Z
parent: T2112
---

## Goal

T2112 found checks that the five app test scripts do not run. Give contributors a short guide to choosing the right checks from the project root.

Compare the actual scripts and Linux jobs with the proposed commands. Reuse existing instructions for running a window or installing the image.

## Done when

- [ ] Cover each workspace, type checking, Settings provider and Flatpak checks, the incoming native reader and the separate installed Files checks.
- [ ] Check commands and links against tracked inputs. Keep setup, native requirements and what each check establishes explicit. No changes to the checks themselves.
