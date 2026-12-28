---
id: T1620
title: Power modes: a small service of our own
status: done
owner: t1186-power-modes
area: os
created: 2026-12-26
updated: 2026-12-26T22:28Z
parent: T1186
---

## Goal

The power modes (power saver, balanced, performance) come from a small service of our own, in place of power-profiles-daemon.

The owner in T1186, 2026-12-26: "Does it really make sense to use that program as base or should we do a rewrite inspired by it (clean room) like we did for sound?"

It covers what neither the program nor a small fork gives us cleanly: computers with only two modes, such as the MacBook Air, and a processor that leans a little more to speed while plugged in (T1575), so that apps scroll smoothly.

Clean room: whoever writes it reads the kernel's public documentation, the public description of the interface and our own measurements, never the source of that program.

## Done when

- [x] The menu and any other program that asks the old interface get the same answers as before, tried with the tests of today
- [x] A computer with two modes offers two, and one with none has no such name on the bus
- [x] While plugged in and balanced, an Intel processor leans to speed by the value measured in T1575, and nothing changes on battery
- [x] No GPL source is in the repository or was read by the author, and the old program is out of the image
- [x] Read by both outside harnesses before it lands (it runs as root), and green in a full run

## Log

- 2026-12-26T11:53Z started
- 2026-12-26T11:53Z Reading done: our page, unit, G15, service.md, the kernel's documentation, the interface's public page. No source of the old program opened.
- 2026-12-26T12:00Z Observed the packaged daemon from outside (throwaway container, plain files for /sys): modes, values, two-mode cases, errors, a change made by the firmware.
  - Design written: build/t1620/design.md (local). No code yet.
- 2026-12-26T12:00Z blocked: The coordinator reads the design before any code
- 2026-12-26T12:04Z Design accepted by the coordinator, with a simplification (the ACPI file alone where it is there; no Landlock). Building on base/power-modes.
- 2026-12-26T12:04Z unblocked
- 2026-12-26T12:46Z Code, unit, rules, docs, G15 and the sleep script written on base/power-modes. Waiting for a slot of the shared build lock to compile.
- 2026-12-26T12:55Z Waiting 37 minutes so far for one of the three slots of the shared build lock (the crate's tests).
- 2026-12-26T13:37Z Waiting again for a slot of the shared build lock (release build, lint, pinning the crates): about 30 minutes so far.
- 2026-12-26T13:50Z Crate: 17 tests and clippy clean. The real unit in a Linux machine passed the image test's parts that need no screen; found and fixed there: as PID 1 the service did not end when asked. Now waiting for a lock slot to pin the crates.
- 2026-12-26T14:05Z Committed on base/power-modes (signed, local, not pushed). Not done: the Apple variant's drop-in (the device's path differs per chip and is not in any document), an image build, the parts of G15 that need a session at a screen.
  - The coordinator reads it next.
- 2026-12-26T14:05Z blocked: The coordinator reads the branch; then both outside readings
- 2026-12-26T14:05Z A platform profile the unit does not open is no longer offered (else a Mac without its drop-in would list modes that cannot be set). Testing again, behind the shared lock.
- 2026-12-26T14:27Z Done on base/power-modes, committed and signed, not pushed: 18 tests and clippy clean, the crates pinned and tracked by BuildStream.
  - Waiting for the coordinator's reading.
- 2026-12-26T14:27Z blocked: The coordinator reads the branch; then both outside readings
- 2026-12-26T14:31Z The service is written and read whole by the coordinator: about 760 lines, one setting to change, polkit asked for every change, no value of a caller's reaches a file.
  - Three small repairs are asked for. Then both outside readers get it, since it runs as root.
  - Tried so far in a machine with systemd on made-up files: 7 of 8 parts pass, the eighth differs only in the wording of another bus program.
  - Not tried yet: a real processor, a sleep, an image.
- 2026-12-26T14:31Z unblocked
- 2026-12-26T14:31Z Read and accepted by the coordinator; making its three repairs (the watch of a file that goes, a bound on questions to polkit, one sentence of the page).
- 2026-12-26T14:32Z The three repairs are committed, local: 21 tests, clippy and service-check sources pass. Ready for the two outside readers.
- 2026-12-26T14:32Z blocked: Both outside readings, by the coordinator
- 2026-12-26T14:47Z The platform profile of a computer without ACPI is opened by one line that follows the kernel's own link, so no hardware variant adds anything (dbafb7e54). Both outside readings are running.
- 2026-12-26T14:58Z Both outside readings are done. The review points are with the author: one round of repairs, all about what happens when hardware changes.
- 2026-12-26T14:58Z unblocked
- 2026-12-26T14:58Z Both outside readings are in; the coordinator's list of review points to repair. Merging base/joint-1 first.
- 2026-12-26T15:04Z Review points repaired in the service's source (processors, sleep, watching, kept mode, start); building and testing.
- 2026-12-26T15:15Z Review points repaired and committed locally on base/power-modes (base/joint-1 merged in, nothing pushed).
  - Crate tests 37 pass, clippy clean; each new test fails with its repair removed.
  - Guest parts pass on the real unit with its limits in force, but for the refusal wording (that machine's bus differs; checked under dbus-daemon).
  - Not checked: image build, G15 in the image, udev rules in action, a real sleep, real hardware.
- 2026-12-26T15:15Z blocked: The coordinator's reading of the repairs
- 2026-12-26T15:17Z unblocked
- 2026-12-26T15:17Z OS coordinator: the repairs of both outside readings are read whole and accepted, with one comment reworded by me. Not pushed yet: it goes into the full run after the joint branch, together with the other finished pieces.
- 2026-12-26T17:04Z Waits in the second joint branch: its full run comes once the first joint branch is on main.
- 2026-12-26T18:14Z blocked: Finished and accepted. In the joint branch, whose full run is under way (51987783958); closes when that lands.
- 2026-12-26T18:27Z The service listens for a sleep on a connection of its own; in the joint branch, whose full run began again at 18:21Z.
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z checked: The menu and any other program that asks the old interface get the same answers as before, tried with the tests of today
- 2026-12-26T20:38Z checked: A computer with two modes offers two, and one with none has no such name on the bus
- 2026-12-26T20:38Z checked: No GPL source is in the repository or was read by the author, and the old program is out of the image
- 2026-12-26T20:38Z checked: Read by both outside harnesses before it lands (it runs as root), and green in a full run
- 2026-12-26T20:38Z On main; the older program is out of the image. Left: one look on the test PC over a sleep, and the lean to speed there.
- 2026-12-26T20:41Z blocked: On main. Left: the test PC over a sleep and its lean to speed, with the image that main builds now; and one look on the laptop by the Mac's coordinator.
- 2026-12-26T21:42Z On the laptop, with main's own image: the service runs from the start, offers power saver and balanced, and each choice arrives in the firmware's file and goes back. Left: the test PC over a sleep, and the lean to speed there.
- 2026-12-26T22:28Z checked: While plugged in and balanced, an Intel processor leans to speed by the value measured in T1575, and nothing changes on battery
- 2026-12-26T22:28Z On the test PC with main's image: three modes offered, each arrives on all processors as the table on the page says, and balanced leans to speed by half of the kernel's number. A sleep and a wake leave the chosen mode in force.
- 2026-12-26T22:28Z done

## Result

Our own power modes are in the image in place of the older program: seen on a laptop with two modes and on an Intel desktop with three, over a sleep too. AMD has only been tried on made-up files.
