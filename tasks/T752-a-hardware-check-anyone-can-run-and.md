---
id: T752
title: A hardware check anyone can run, and crashes that explain themselves: the base's part
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-26T02:57Z
---

## Goal

A check of the hardware that anyone can run, and crashes that explain themselves.

The owner, 2026-12-23, on the review of Omarchy (T607, point 7): "Yes, but not in the critical path for launch."

The base's part: what is checked (the display, sound, the network, sleep, the security chip, the graphics driver, storage) and through which interface the desktop shows it; and what is kept of a crash, so that a person is told in plain words what stopped and what can be done. What is sent anywhere is another matter, decided with the telemetry of D185.

Waits until after the launch's critical path.

## Done when

- [ ] A proposal: the list of checks with what each can really tell, what is kept of a crash and for how long, and the interface for the desktop

## Log

- 2026-12-26T02:57Z From T1574: one check worth having is a computer that is hot while every fan stands still, for instance after a sleep. The fans take up to a minute to stop, so it cannot be read at the moment of waking. A written proposal exists; it is built with this task, not before.
