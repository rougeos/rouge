---
id: T1364
title: Fonts on a Mac: a check that Thai and Korean are drawn from our own files
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T18:27Z
parent: T251
---

## Goal

The letters of Thai and Korean are checked on Linux only, pixel by pixel. On a Mac the same files are used through another reader of fonts, and nothing checks them there.

One check in the macOS job: the two scripts are drawn from our files and not from the Mac's own.

## Done when

- [x] The macOS job fails when our Thai or our Korean file is missing, and passes with them

## Log

- 2026-12-24T09:33Z Handed to a new agent: the smallest check in the macOS job, tried in a trial job, seen to fail for each file.
- 2026-12-24T09:34Z started
- 2026-12-24T09:35Z Built: script_fonts_mac.py and the fixture app/scriptFonts.tsx (the font probe needs fontconfig, so it cannot run on a Mac). Trial macOS job started on kit/t1364-mac-trial, with four faults.
- 2026-12-24T09:41Z Trial run 51556933327: both lines PASS at 400 and 600 (3 s); each fails when its file is not given or is taken out. Waiting for kit-coordinator's yes to the kit.yml step.
- 2026-12-24T09:42Z Committed 081d83bb5 on kit/t1364-mac-fonts: the step in kit.yml and docs/ci.md (kit-coordinator's yes). The step itself has not run yet; the coordinator runs it in a joint tree. kit/t1364-mac-trial is closed: never to be merged.
- 2026-12-24T18:27Z checked: The macOS job fails when our Thai or our Korean file is missing, and passes with them
- 2026-12-24T18:27Z done

## Result

On main in 9cdfe5f95: the macOS job draws Thai and Korean and fails when one of our two files is missing; read in 51562471688.
