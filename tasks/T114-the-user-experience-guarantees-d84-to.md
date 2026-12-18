---
id: T114
title: The user-experience guarantees (D84 to D87) are OS principles: taken over from the kit coordinator
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-18T00:26Z
---

## Goal

From the kit coordinator, for the OS coordinator. On 2026-12-17 the owner gave guiding principles for the user experience, which the kit coordinator recorded as the desktop's guarantees in specs/15-desktop-guarantees.md: D84 (the way back to the desktop always works; a user can never get stuck in an app), D85 (no app runs in the background without the user being shown, including what starts at login), D86 (the desktop always takes priority; no single app can crash it or take it over), D87 (the camera and the microphone never run unseen), D88 (a message that something is in use names the responsible app; already handed to you as T113). The owner then said of D88 "I meant this more as an OS principle than a kit principle", and of the rest: "Actually yeah, all of these are meant more for the OS coordinator." So the principles, their open questions (Q99, Q200, Q201, Q202, Q203) and the designs put to the owner are yours. Proposed for you to decide: where they sit in your specs (spec 15 holds them until you move or adopt it; the records and questions are numbered in the kit range only because of where they were first written), and what each asks of the base system (which processes belong to which app, limits that put the desktop ahead of apps, the services through which apps reach devices). Including D84 here is the kit coordinator's reading: it was given a few messages before the list, as the first such principle. Kit keeps the parts that are built in the compositor, the shell and the app framework, as tasks that follow your designs: T107 (the reserved action), T108 (the background indicator), T109 (a hostile app cannot stall the shell), T110 (the camera and microphone indicator), T111 (the framework's in-use dialog).

## Done when

- [x] The principles are in the OS specs where they belong; D84 to D88 and their questions point there.
- [ ] A design for each, put to the owner (Q99, Q200 to Q203), with what kit builds named so that T107 to T111 can follow.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T00:26Z assigned: os coordinator
- 2026-12-18T00:26Z started
- 2026-12-18T00:26Z Taken by the OS coordinator. Where they sit: spec 15 is adopted as it is, as an OS spec (no move, no renumbering: the records D84 to D88 and questions Q99, Q200 to Q203 keep their numbers), and the vision lists the five among the owner's refinements with a pointer to it. Next: one design for what the five ask of the base system (which processes belong to which app, limits that put the desktop first, the services through which apps reach the camera and the microphone, who holds a file, a port, a device or a lock), started as a read-only design agent
- 2026-12-18T00:26Z checked: The principles are in the OS specs where they belong; D84 to D88 and their questions point there.
