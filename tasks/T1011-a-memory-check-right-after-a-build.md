---
id: T1011
title: A memory check right after a build counts the native module's own file
status: done
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

A check that reads an app's private memory right after a build misreads it by 32 MB (found in T858).

The kernel counts a mapped file as private until it is on the disk. An app started seconds after its native module was linked therefore shows 61.4 MB where it holds 30, and `lifetime.sway.memory` is red.

The script that starts the behaviour checks writes the module to the disk first. Test code only; for the fifth tree.

## Done when

- [x] behaviour.sh writes the native module to the disk before the parts start, with the reason beside the line
- [x] With a new copy of the module just made, the memory check reads about 30 MB; without the line it is red
- [x] The owner of T522, which measures the same figure right after a build, knows it

## Log

- 2026-12-23T20:02Z started
- 2026-12-23T20:02Z The line is in behaviour.sh, on kit/t1011-module-on-disk at 367684dc4 (from main).
  - A hosted x86_64 job runs the memory check on a new copy of the module, three rounds with the line and three without; it is red itself if either does not come out as expected.
- 2026-12-23T20:02Z The owner of T522 has been told, with the figures and what to do.
- 2026-12-23T20:07Z checked: behaviour.sh writes the native module to the disk before the parts start, with the reason beside the line
- 2026-12-23T20:07Z checked: With a new copy of the module just made, the memory check reads about 30 MB; without the line it is red
- 2026-12-23T20:07Z checked: The owner of T522, which measures the same figure right after a build, knows it
- 2026-12-23T20:07Z Proven on x86_64 with a new copy of the module each time (hosted job gh-51425784026): with the line about 30.0 MB and green, six starts of six; without it 60.9 to 61.3 MB and red, six of six.
  - Ready to land for the fifth tree: kit/t1011-module-on-disk at 367684dc4, one signed commit on main, four lines of a test script. Not run: the other behaviour parts.
- 2026-12-23T21:47Z Waits for the fifth tree, nothing left to write.
  - Seen again on two other hosted jobs, from a branch without this fix (T1055): sway.memory was red in 5 of the 6 first runs after a build, at 57 to 62 MB, and in none of the 4 later runs. It is the same cause on arm64.
- 2026-12-23T22:44Z done

## Result

On main in 5300b62cb; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
