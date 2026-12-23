---
id: T1103
title: Files — Connect work in the session queue to Kit before starting transfers
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:16Z
parent: T856
---

## Goal

Kit T1055 and the T1056 queue are on main. In T1053 a controlled host accepted Quit but the production session could still start a copy or move until the closing event arrived. Connect the actual session queue to the public work and quit calls. Keep it alive across browser closures and separate from chooser lifetime.

This prepares the existing nonvisual session for T856. Keep transfer commands, the Quit question and actual windows under T797 and T856. Never enable an interaction that can leave a person waiting on an invisible question.

## Done when

- [ ] Exercise real Files startup with the host boundary controlled. Reproduce the previous problem, then show that host refusal before closing leaves source and destination intact, including a move. Confirm a later accepted job and summary clearing in a live session.
- [ ] Check closing the last browser, a repeated Quit request, Cancel, Finish and Stop through the session queue. Preserve committed outcomes and never expose paths in the summary. Review the integration and verify affected checks, types and structure.
- [ ] Verify the signed change with Kit on both Linux targets and land it. Record the limits of the controlled host test separately from the native presentation in T856.

## Log

- 2026-12-23T23:16Z started
- 2026-12-23T23:16Z Tracing the production lifecycle and the one shared queue on 79a8e1b5. Comparing an identity read held across Quit on copy and move, and checking whether every possible caller has an answer path.
