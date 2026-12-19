---
id: T234
title: Nvidia: the device nodes a user's session needs are missing at start
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T02:25Z
---

## Goal

A signed-in user's compositor starts on Nvidia hardware with nothing done by hand: Nvidia's device nodes exist with the right access before a session starts

## Done when

- [ ] The Nvidia image creates /dev/nvidiactl, /dev/nvidia0, /dev/nvidia-modeset and the uvm nodes when the driver loads (a udev rule or a unit of ours, the way distributions do it, with the access a session's user needs and no more), from our own files and with Nvidia's files unmodified
- [ ] Checked by the coordinator on the lab desktop from main: after a fresh start, rouge-session start dev brings anvil up on the Nvidia card as the user, and clients draw

## Log

- 2026-12-19T02:25Z started
- 2026-12-19T02:25Z started
