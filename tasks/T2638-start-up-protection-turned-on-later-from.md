---
id: T2638
title: Start-up protection: turned on later, from the installed system
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T17:26Z
blocked: Waits for T2625's trial on a real computer, with a person beside it
---

## Goal

A computer whose start-up keys could not be written during the installation can have them written later, by the installed system, without installing again.

Today only the installation stick writes them. If Windows stays and the computer's keys were not fit for it, our system is installed and works, but the protection of its start stays off for good.

- The installed system can tell whether its start is protected, and why not.
- When the computer's keys are fit, one step in Settings, confirmed with the password, writes them, with the same checks as the installer: every system on the computer must still start.
- The advice to restore the factory keys is given only together with the way to finish: with the factory keys alone and Secure Boot on, our own system does not start.

First a page for the coordinator: who may ask for it, which program writes, what a power cut leaves, and how a person gets back.

## Log

- 2026-12-29T17:25Z Writing the design page for the coordinator; no code.
- 2026-12-29T17:25Z Design page ready for the coordinator: states, order of the steps, writer and rights, cuts, chip, tests, pieces.
- 2026-12-29T17:26Z The page is read and decided by the coordinator:
  - A person without Windows whose key lists were emptied is advised to restore them first, but may go on.
  - An administrator's password is asked every time.
  - A small service of its own asks and starts one fixed step; the program that writes is the installer's.
  - The order that is always safe: Secure Boot off, delete only the platform key, write from Rouge, Secure Boot on last.
  - Nine pieces of half a day are named. They start when the installer's own part (T2625) has worked on a real computer; until then keys are written in virtual machines only.
- 2026-12-29T17:26Z blocked: Waits for T2625's trial on a real computer, with a person beside it
