---
id: T2371
title: Kit — Establish what it takes to run the bootable USB app on Windows
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T11:44Z
parent: T745
---

## Goal

The owner chose Windows, Linux and macOS for the first USB writer in T745 (D562). The app may follow launch.

T2271 found no Windows Kit backend. Check the minimum path to opening a Kit window with the destination list, confirmation and cancellation on Windows.

Keep this separate from writing a real drive. Apps owns the writer design. OS owns the PC installer image.

## Done when

- [ ] Record what can run on Windows today, the missing Kit interfaces and the smallest targeted build and test that could verify them. Give Apps a route to verify a window with simulated destinations. No disk access is needed.
