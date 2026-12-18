---
id: T143
title: Quick launcher with very fast search: apps first, then files, with arithmetic and unit conversion (D174)
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T05:18Z
---

## Goal

The desktop has a quick launcher with very fast search (D174): one key opens it, typing finds and starts an app at once; it also finds files through the index service, and does simple operations such as arithmetic and unit conversion. Apps first. Design it before building: what it searches at launch, how results are ranked, the speed it must meet (measured from the key press to the results on screen), and how it stays that fast.

## Done when

- [ ] A design agreed with the owner: the key, what is searched, ranking, the speed targets and how they are measured (Q168)
- [ ] Apps: the launcher opens and finds an installed app as fast as the target says, measured
- [ ] Arithmetic and unit conversion in the launcher
- [ ] Files, through the base system's index service (the OS task named in D174)

## Log

- 2026-12-18T05:17Z assigned: kit coordinator
- 2026-12-18T05:17Z Taken by the kit coordinator from the OS coordinator, who recorded D174. Queued behind the work in flight (the look, the drag delay, menus, cursors); it starts with the design the first item asks for, and needs the command system (T094) and a text field with results list that already exist in the component library.
- 2026-12-18T05:18Z The owner, the same day: "Haven't decided yet if we'll go more for a spotlight type thing, or more of a gnome type UI." So the form is open (Q168): a panel over the current screen, or an overview of the whole screen with search in it. The goal's "one key opens it" is the coordinator's wording, not a choice of form
- 2026-12-18T05:18Z The owner, the same day: "Spotlight these days on mac is extremely slow, we'll have to design the whole thing for speed speed speed from the ground up." Speed is the first constraint of the design (D174): targets with numbers, measured in every build, and a source that cannot answer within the target is not added to the list
