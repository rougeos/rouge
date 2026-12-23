---
id: T1051
title: Default apps — Keep simultaneous choices from Settings and Files
status: done
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
parent: T625
---

## Goal

Settings (T1043) and Files (T1050) can both save a default. They can run in separate processes. In cc1c91cfb the mutex in save_by and the test with two threads cover one process. The platform tool replaces the whole list.

Try choosing one viewer for images in Files while choosing an editor for text in Settings, with two processes and an isolated list. Check whether both choices survive after both report success. A lost choice across processes is a risk from inspection, still to be reproduced.

## Done when

- [x] Check simultaneous changes to different kinds from two processes. Record what each caller sees and what a fresh lookup returns for both kinds. Include a third unrelated choice.
- [x] If one choice can erase the other, protect the shared update across our callers, including a slow write after the caller timed out. Keep the wait bounded, preserve the existing refusal rules and test both Linux targets.

## Log

- 2026-12-23T21:16Z started
- 2026-12-23T21:16Z Taken with the writer (T625, kit/t625-save-choice), before it lands. The coordinator's rule:
  - One lock file for the person in the run-time folder, held by whoever does the disk work and not by the caller that waits.
  - A save that cannot have it within its limit answers that it is not known, and writes nothing later.
  - The read back also looks whether the other kinds' choices are still what they were.
- 2026-12-23T21:20Z Written (14601f8bc on kit/t625-save-choice). One lock file for the person, in the run-time folder.
  - The command that writes inherits the lock: a program that ends while its command still runs does not let it go.
  - A save waits at most 10 seconds for it, then says that it is not known and writes nothing later.
  - The answers saved and failed say whether the choices for other kinds changed meanwhile, which only a program of another maker can do.
  - Checks run now on both architectures: gh-51440702715 (with 28 faults) and gh-51440721518.
- 2026-12-23T21:21Z assigned: t625-default-apps
- 2026-12-23T21:30Z x86_64 at 14601f8bc passes: the core's tests, and 28 faults put in the code are all caught (gh-51440702715).
  - Without the lock, two processes that save at once lose a write in 10 runs of 10, five of them with the real command (gh-51441988296). There the reading back noticed, and the answer was that it was not saved.
  - The test now puts the two out of step, to show also the case where both say saved and one choice is gone (fce662df8, gh-51442573948).
- 2026-12-23T21:37Z What two processes see and what a fresh lookup returns (gh-51443160701, six runs of six without the lock, the command slowed):
  - Each process was told ten times that its choice was saved, and nothing said that other choices had changed.
  - Afterwards the list has all ten choices for images and none for text. The third choice, that nobody touched, is there.
  - With the lock both are kept, in five runs of five (gh-51442573948).
  - arm64 at 14601f8bc passes: 322 tests of the core, and the package three times (gh-51440721518).
  - The branch is merged with the joint tree (ff68bb620); its check runs on x86_64 (gh-51442973337).
- 2026-12-23T21:45Z checked: Check simultaneous changes to different kinds from two processes. Record what each caller sees and what a fresh lookup returns for both kinds. Include a third unrelated choice.
- 2026-12-23T21:45Z checked: If one choice can erase the other, protect the shared update across our callers, including a slow write after the caller timed out. Keep the wait bounded, preserve the existing refusal rules and test both Linux targets.
- 2026-12-23T21:45Z Ready to land: ff68bb620 on kit/t625-save-choice, merged with the joint tree. It passes on x86_64 (gh-51442973337): the core, the types, and the package three times (160 tests, 1 skipped as before).
  - Not tried: the image itself. There, two saves in a row are worth one look, since the lock goes only when the command and all that it started have ended.
- 2026-12-23T22:44Z done

## Result

On main in 9ebf4be07: two programs that save a default app at once both keep theirs; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
