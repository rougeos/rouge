---
id: T2944
title: Setup: the approved screens are the program that a new computer starts
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T18:31Z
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
- 2026-12-31T14:49Z The form of the package is agreed with Apps and Kit: one package with two programs, the setup of the computer and the part after the first sign-in, and five wallpapers beside them.
  - The second part gets its place in the desktop only once Apps says that it is complete: a new person would otherwise see black for up to five seconds.
- 2026-12-31T14:49Z assigned: t2944-setup
- 2026-12-31T14:52Z started
- 2026-12-31T14:54Z The image can take Apps' program: its element and the script at the setup's program path are written, in a local branch. No stack names the element until the desktop's pin holds the program.
  - The tests' stand-in has a path of its own; G26 and G30 have the setup's unit start it, or their program, with a drop-in made from the unit's own line. Until the real program is in, the stand-in is at the program's path too.
  - Run by hand on Apps' branch: the element's commands build it, and each of its checks fails on its own fault. The source checks pass. Not run: a BuildStream build, an image, G26, G30 and the network test.
- 2026-12-31T14:54Z assigned: os-coordinator
- 2026-12-31T14:54Z The image's part is written and read: a place for Apps' setup program, with checks that stop the build when a translation or a picture is missing. The tests' stand-in has a place of its own, and the program knows nothing of tests.
  - It goes into image 38. Nothing of it has been built into an image yet. The real program takes the stand-in's place once it signs a person in; today it stops at the Wi-Fi page.
- 2026-12-31T16:22Z Agreed with Apps: before the default changes, the real setup program is tried on a disposable TEST machine.
  - Its package goes into the TEST image at its final place; the stand-in stays what a new computer starts.
  - A test of its own has the setup start the real program, goes through it with keys to a signed-in person, and checks from outside what was saved, and that a restart does not come back to the setup.
  - It needs an image at desktop 87's commit, so image 38's branch. Apps sends the checked revision, the keys for each page and how a page is recognized.
- 2026-12-31T20:11Z The TEST stack of the next image holds Apps' setup program; nothing starts it there, the stand-in keeps the setup's program path.
  - New test G52, in the setup group, walks the real program by the machine's keyboard on a computer with no account, with no network and with a cable, and judges the result from outside its panels. It keeps no typed value, recovery key, tree or picture.
  - Tried without an image: the walk and the judging against a made-up program, with faults planted that it reports; the source checks pass. It has never run on an image.
- 2026-12-31T20:11Z Read and accepted, in image 38's branch: the TEST image holds the real setup program, and a new check, G52, walks it with real keys on two computers without an account, one with no network and one with a cable.
  - It judges from outside: the account, the language, the keyboard, the zone, the privacy answers, the computer's name, and the sign-in screen after a restart.
  - It has not run on an image. New computers still start the stand-in, until this walk is green.
- 2026-12-31T20:16Z Repaired after a remark of the Apps' coordinator: in G52 a judge that stopped after some true checks still counted as finished. It must now come to its last line and end without an error; tried with a judge that is interrupted, one that leaves early and one with a false check.
- 2027-01-01T04:58Z G52 walked the real setup program on image 38, twice, with no network and with a cable: the account is made and signed in, and every answer is kept as it was given.
  - One fault, in both runs: on the account panel the field Full name does not have the keyboard as the panel comes; Tab takes one there. Apps has it with the likely cause. The test says it as a known fault until then, and judges all the rest.
- 2027-01-01T06:41Z The setup program is in the TEST image on main (image 38), and a test walks it by the keyboard, offline and with a cable: green, but for the first field of the account panel (T2999, repaired for desktop 90). Left: the image starts this program instead of the stand-in, once that repair is in.
- 2027-01-01T18:31Z Waits also for T3089: what Return does in the setup's searches with no result picked, since desktop 93.
