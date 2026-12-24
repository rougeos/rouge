---
id: T1440
title: Files — Check real dialog requests before any window appears
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:23Z
parent: T659
---

## Goal

T935 exercised Kit’s native transport with a stand-in and T1333 exercised Files with a recording host. Check the real controller with the native transport before presentation. Use only the existing test fixture on a private test bus in an isolated Linux guest and generated folders.

Keep the dialog hidden. No access grant, selection confirmation, simulated approval, installation, or changes to the host or desktop services.

## Done when

- [ ] Record how real requests reach the Files controller, which requests are waiting for presentation and how cancellation retires them. Include overlapping Open and Save if the fixture permits it.
- [ ] Verify that closing one request keeps the other intact and the next request still arrives. Distinguish what required a stand-in. If the environment cannot run the fixture, give the first concrete gap and a runnable test handoff.

## Log

- 2026-12-24T12:23Z started
