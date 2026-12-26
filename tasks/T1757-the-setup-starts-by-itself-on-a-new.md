---
id: T1757
title: The setup starts by itself on a new computer, with the stick's answers
status: queued
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T19:15Z
parent: T863
---

## Goal

A new computer opens its setup by itself, and what a person has already answered on the USB stick is not asked again.

After an installation the new system has no account, and nothing opens a screen that makes one. The base's half of the first account is built (T863). The pages are Apps' (T497).

## Done when

- [ ] Where the computer has no account, the setup program starts in place of the sign-in screen, as the user rouge-setup, and nothing else of a desktop with it
- [ ] The answers given on the stick (language, keyboard, time zone, and what else the pages collect) are on the new disk and in force at its first start
- [ ] What the setup can reach on the installed system is written down, and Kit and Apps have agreed to it
- [ ] Once the account is made the setup ends, the person is signed in, and it never starts again
- [ ] An image test goes from the first start to the signed-in account

## Log

- 2026-12-26T19:11Z Apps has read it against the setup's third iteration (T497): one program with two starting points fits.
  - Carried over from the stick: language, keyboard, time zone and computer name, as the person confirmed them, and the accessibility choices that keep the screens readable (larger instructions, more contrast, less motion).
  - An answer that is missing is unknown, not a no. No network name or password travels in the installer's plan; the setup reads only whether there is a connection.
  - A computer that comes with the system on it, with no answers, starts at Welcome.
- 2026-12-26T19:15Z How the answers get across is in the installer's design already (T1558, stage 5): the stick leaves them in a small file on the new disk's start partition.
  - That file is not protected, so the first start reads each value against a fixed list and only preselects it. The setup shows it as chosen and the person goes on; it never counts as an answer by itself.
  - The computer's name is free text and is not in that design yet: it needs a rule of its own.
