---
id: T2108
title: Builds: what only main does is rehearsed on a branch, the lab's seal and the signing of the development image
status: done
owner: t1937-signer
area: os
created: 2026-12-27
updated: 2026-12-27T20:31Z
parent: T2098
---

## Goal

Two faults this week could only be met on main, because the steps run only there: the seal of the lab's image, and the signature of the development image. One of them held the publication up for four hours (T2098).

A branch run with the word for the development jobs does both with throwaway keys. The real keys and their environments stay on main alone.

## Done when

- [x] A branch run rehearses the lab seal's checks on what is released, with throwaway keys
- [x] A branch run signs a real index of the zstd kind with a throwaway key and checks it as a computer does
- [x] Each of the two faults of this week, put back on a branch, turns its rehearsal red

## Log

- 2026-12-27T15:17Z started
- 2026-12-27T15:21Z Built on base/rehearse-main: a [dev] run seals as the lab job does with throwaway keys under the lab certificates' subjects, and reads the signed index as the updater does. Rehearsal and two proof branches (each fault put back) are running.
- 2026-12-27T16:07Z Rehearsal green (run 52129323068); each fault put back turns it red: the screen's address at the x86_64 seal (run 52129342138), the zstd index at the signing (run 52129346010). base/rehearse-main 81a619ace waits to be read; the two proof branches base/rehearse-fault-screen and base/rehearse-fault-index can be deleted when it has been.
- 2026-12-27T16:07Z checked: A branch run rehearses the lab seal's checks on what is released, with throwaway keys
- 2026-12-27T16:07Z checked: A branch run signs a real index of the zstd kind with a throwaway key and checks it as a computer does
- 2026-12-27T16:07Z checked: Each of the two faults of this week, put back on a branch, turns its rehearsal red
- 2026-12-27T16:11Z blocked: waiting for the thirteenth joint branch, which takes base/rehearse-main with it
- 2026-12-27T18:37Z Lands with the thirteenth joint branch. Its full run, 52138384319, is green: 63 jobs, 407 tests, 402 passed and 5 that only record. The rehearsal of signing and tagging ran in it and passed. The lab job on main runs these scripts with the real test keys for the first time; it is read before this is closed.
- 2026-12-27T20:31Z done

## Result

The seal's rehearsal on a branch now runs the same scripts, with keys made for the run. Main's own seal with the real test keys has since passed with no difference in outcome (run 52153791241, version 1.20261227.7006).
