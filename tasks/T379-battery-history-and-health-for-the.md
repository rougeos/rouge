---
id: T379
title: Battery history and health for the Settings app: what the OS records and how an app reads it
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T01:13Z
---

## Goal

A wish of the owner's for the Settings app, relayed by the desktop coordinator on 2026-12-22 (an agent's message, the words as relayed): 'on laptops, it would be cool to have a battery graph with usage over time, and maybe battery health for supported hardware', and 'that might be an OS thing too'.

The desktop side draws the screen over invented data first and then sends the list of fields it needs.

What the OS part has to answer then: who records the battery's level over time on our image, at what interval and for how long (ten days asked), whether the record survives a restart, whether energy can be attributed to an app (apps are units and Flatpaks, so by cgroup), and through which interface an app with no privilege reads it.

Read on the lab PC's image the same day: UPower is in the image and its service is running. That machine is a desktop with no battery, so whether its history is kept, for how long, and whether it survives a restart is not read yet.

## Done when

- [ ] The fields the Settings screen needs are received from the desktop side
- [ ] A short report: what records battery history and health on our image, what is missing, and the options with their cost
