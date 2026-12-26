---
id: T655
title: Checks: the container's sudoers file is writable by anyone, so sudo refuses it
status: done
owner: ci-hosted-jobs
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

Found by the emoji measurement (T131), 2026-12-23: in the container the framework's checks run in, the job's user cannot use sudo. The setup script writes the sudoers file without setting its mode, and sudo refuses a file that anyone can write.

No check depends on it today: the ones that wanted root were written around it.

## Done when

- [x] The setup script sets the file's mode, or the line is removed because nothing needs it; which of the two is argued from what the jobs use

## Log

- 2026-12-23T20:41Z started
- 2026-12-23T20:43Z The line and the sudo package are removed, not repaired: kit/t655-sudoers, 90ecc7c23.
  - By reading: nothing that runs in the container calls sudo. Every use in kit/tests/ci (the test volumes, the runner's preparation) and in the desktop workflow is on the runner itself, and what needs root in the container enters it as root from outside.
  - A user with a way to root would also hide a check that passes only as root.
  - A trial is running: the state today (gh-51433693391) and the container without the line (gh-51433718073).
- 2026-12-23T20:43Z assigned: ci-hosted-jobs
- 2026-12-23T20:46Z Corrected: sudo is refused only on the private build machine. On a hosted runner it works today, so the job's user has root there (gh-51433693391: umask 0022, sudo exit 0).
  - Without the line it asks for a password (gh-51433718073). The program itself stays: the base image brings it.
  - The branch is kit/t655-no-root, 26a04d7db, the same change with a true message; it replaces kit/t655-sudoers.
  - gh-51433718073 was red by my own command: npm test ended in an error there. gh-51434340205 asks which, and gh-51434378563 asks the same of main's container.
- 2026-12-23T21:02Z npm test gives the same with and without the line: 1,323 passed, 3 failed on both (gh-51436749866 without, gh-51436767073 with). Those jobs had no native module; the three were not looked at one by one.
  - Ready to land: kit/t655-no-root, 26a04d7db. The setup script is part of the prepared image's tag, so the next kit run after it installs its packages itself and makes a new image, once an architecture.
  - Not run: a full kit run on it.
- 2026-12-23T21:02Z checked: The setup script sets the file's mode, or the line is removed because nothing needs it; which of the two is argued from what the jobs use
- 2026-12-23T21:05Z Merged into the fifth tree (kit/joint-e0 at 2307dd7cf). The first full run after it makes a new prepared image.
- 2026-12-23T22:44Z done

## Result

On main in 901acc9f9; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
