---
id: T663
title: Launch: a file whose name is not text can be opened in an app of ours
status: done
owner: coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

An app of ours cannot be given a file whose name is not text: onLaunch gives paths as strings, so the launch is refused (NotText). Files shows such files, and other apps open them, but Preview could not.

Found by the study of opening a file from an app (T625, kit/docs/proposals/open-file.md).

## Done when

- [x] onLaunch gives the exact bytes when a name is not text, typed so that an app cannot take them for text by mistake; a check opens such a file in an app of ours; changes.md says it

## Log

- 2026-12-23T20:16Z started
- 2026-12-23T20:16Z Read first. What a developer would see is with the coordinator: a path that is text stays a string; only one that is not UTF-8 comes as its exact bytes, so that the types refuse it as text.
- 2026-12-23T20:17Z The shape is accepted: launch.paths is (string | Buffer)[], a Buffer only for a path that is not UTF-8.
  - One change of Files' own code goes in the same branch, so that main's types never fail.
  - A name in a log or an error is written with its odd bytes escaped, as Files shows it.
  - The branch also takes the build's namespace warning off every start of a trial package (T883).
  - Built above the branch of the default apps work, which changes the same files; its head is asked for.
- 2026-12-23T20:23Z Written, above the default apps branch and Files' own part of it (T1019):
  - The bus, the command line and the start again of an app that runs without a window all give the bytes.
  - An app reached on the bus is also given such a file by openFile. One started by its command is not: the user manager takes text alone.
  - Read on the Mac: the types, the command line's rules, the React side, the interface's list. The Rust side is being compiled now on a hosted runner, with the launches check.
- 2026-12-23T20:26Z The first run stopped at the build: the joint tree beneath calls a function of a renderer patch that the pin does not hold yet (T981). The next run builds with that one proposed patch; nothing of T663 was compiled in the first.
- 2026-12-23T20:38Z The run on arm64 (before the merge with the new pin):
  - An app of ours opens a file whose name is not UTF-8, not running and running, by the command line and by the bus, and finds that very file by its bytes.
  - The launches check has 196 passes and no failure. The packages for the command line, apps and React, and Files' own tests, have no failure either.
  - The core's unit tests did not compile: one test handed text where a path is now bytes. Repaired.
  - Merged with the joint tree and its new renderer pin. Two runs go now: everything on x86_64, and the core's tests with nine faults on arm64.
- 2026-12-23T20:54Z Checked at 93401dd0a:
  - x86_64: the core, the packages for the command line, apps and React, Files' own tests and the launches check (196 passes), no failure.
  - arm64: the core's tests pass, and nine faults put in one at a time are each caught by a failing check.
  - Files' part is reviewed by the apps coordinator.
  - Merged with today's joint tree: one conflict, in the list of changes, both sides kept. A short run on arm64 checks the merged head.
- 2026-12-23T20:54Z checked: onLaunch gives the exact bytes when a name is not text, typed so that an app cannot take them for text by mistake; a check opens such a file in an app of ours; changes.md says it
- 2026-12-23T21:02Z The merged head b54c1edc3 is checked on arm64: the core, the command line, the apps package, Files' own tests and the launches parts for opening files and odd names, no failure. Ready to land.
- 2026-12-23T21:05Z Read whole by the coordinator and merged into the fifth tree at b54c1edc3, with T1019.
- 2026-12-23T22:44Z done

## Result

On main in e4faa8c72; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
