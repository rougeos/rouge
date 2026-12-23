---
id: T632
title: Files — Declare the Home folder limit for desktop requests
status: queued
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T06:10Z
blocked: Waiting for the Kit implementation of the agreed launch check in T630
parent: T594
---

## Goal

Use the Kit launch contract for the refusal chosen in T594. Keep the existing folder checks in Files.

A person using Show in Files outside Home should get feedback from the requesting app without disturbing Files.

## Done when

- [ ] Adopt the Kit declaration and keep the existing checks for readable folders in Home.
- [ ] Verify the error reaches a caller and the current window, folder, selection and saved state stay intact. Verify a valid folder still opens.
- [ ] Land on main and tell OS which revision to test.

## Log

- 2026-12-23T06:06Z blocked: Waiting for the Kit declaration in T630
- 2026-12-23T06:10Z Kit agreed to opensWithin set to home, resolved as the user folder. The caller error will be com.rougeos.Launch.NotInHome with no path. Kit has not shipped this yet. OS will verify the result over the session bus.
- 2026-12-23T06:10Z blocked: Waiting for the Kit implementation of the agreed launch check in T630
