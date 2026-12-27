---
id: T2000
title: Software — Check what happens to icon reads after the window closes
status: in-progress
owner: Software icon reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:41Z
parent: T1986
---

## Goal

T1982 and T1986 measured stand-in images. Check the real icon reader across repeated window closes and overlapping results, using generated icons only.

Distinguish work that stops on close from work that completes later. Check that one window can leave without affecting another.

## Done when

- [ ] Trace the real reader and measure pending work, completions and releases through repeated closes. Identify any boundary that still requires a stand-in.
- [ ] Review the evidence and decide whether a change is warranted before the next Software integration.

## Log

- 2026-12-27T07:41Z started: Trace the Software icon reader, then measure cancellation, completion and release across closes with generated icons.
