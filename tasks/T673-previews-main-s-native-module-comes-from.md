---
id: T673
title: Previews: main's native module comes from main's own run, not from a compile on the development Mac
status: queued
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T07:06Z
---

## Goal

The owner's design rounds are meant to show a change in seconds. On the evening of 2026-12-22 they waited on the development Mac instead.

Measured at 07:03 UTC on 2026-12-23: one native build running for over 20 minutes at the lowest priority on a machine at load 93, and seven worktrees behind it. Three of the seven had exactly main's Rust code, and two an older main's.

A module is already shared between worktrees whose Rust is the same, but the first one still compiles it on that Mac, each time main's Rust or the renderer's pin moves. The macOS job of main's own run compiles the same module on a hosted machine.

## Done when

- [ ] It is known whether the hosted macOS job's module can be used on the development Mac as it is (features, SDK, signature), with what differs written down; A worktree whose Rust is main's gets its module without a compile on that Mac, checked by the same stamp of inputs as today; A branch with Rust of its own says how long its build will take, and what it waits for
