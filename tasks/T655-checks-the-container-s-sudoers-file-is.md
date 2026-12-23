---
id: T655
title: Checks: the container's sudoers file is writable by anyone, so sudo refuses it
status: in-progress
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T20:41Z
---

## Goal

Found by the emoji measurement (T131), 2026-12-23: in the container the framework's checks run in, the job's user cannot use sudo. The setup script writes the sudoers file without setting its mode, and sudo refuses a file that anyone can write.

No check depends on it today: the ones that wanted root were written around it.

## Done when

- [ ] The setup script sets the file's mode, or the line is removed because nothing needs it; which of the two is argued from what the jobs use

## Log

- 2026-12-23T20:41Z started
