---
id: T2108
title: Builds: what only main does is rehearsed on a branch, the lab's seal and the signing of the development image
status: in-progress
owner: t1937-signer
area: os
created: 2026-12-27
updated: 2026-12-27T15:21Z
parent: T2098
---

## Goal

Two faults this week could only be met on main, because the steps run only there: the seal of the lab's image, and the signature of the development image. One of them held the publication up for four hours (T2098).

A branch run with the word for the development jobs does both with throwaway keys. The real keys and their environments stay on main alone.

## Done when

- [ ] A branch run rehearses the lab seal's checks on what is released, with throwaway keys
- [ ] A branch run signs a real index of the zstd kind with a throwaway key and checks it as a computer does
- [ ] Each of the two faults of this week, put back on a branch, turns its rehearsal red

## Log

- 2026-12-27T15:17Z started
- 2026-12-27T15:21Z Built on base/rehearse-main: a [dev] run seals as the lab job does with throwaway keys under the lab certificates' subjects, and reads the signed index as the updater does. Rehearsal and two proof branches (each fault put back) are running.
