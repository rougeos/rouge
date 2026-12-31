---
id: T2944
title: Setup: the approved screens are the program that a new computer starts
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T12:25Z
parent: T863
---

## Goal

The owner approved the setup's screens (T497, 2026-12-31). A new computer already opens a setup by itself (T1757), but the image has a stand-in with no window in that place.

This puts the real program there, once Apps has it on main: its element in the image, started by the unit that exists. The stand-in stays for the tests that need a program they can steer.

Not in image 36. The first one is the image whose desktop version has the program.

## Done when

- [ ] The TEST image starts Apps' setup program on a computer with no account, and the account it makes is signed in
- [ ] A power cut at each page brings the setup back where it was, and never a second administrator
- [ ] G26 stays green with the stand-in, and one test goes through the real screens

## Log

- 2026-12-31T12:02Z Kit names the version: the first reviewed screens go into desktop 87, so the first image with them is the one after 37. Kit wants one run of the real program on the compositor before the owner sees it on an image.
- 2026-12-31T12:25Z Apps: desktop 87 gets the first panel and the privacy page as a draft. The stand-in stays until the whole program signs a person in and draws on the compositor.
