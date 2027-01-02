---
id: T2988
title: Dev environments: a linked terminal finds the person's shell, and none stays behind when its app vanishes
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T11:53Z
parent: T2867
---

## Goal

Two things found with Ghostty on the test PC, image 36 (2027-01-01).

An app that is a terminal asks the environment for the shell of the person's account, by the account's name. The environment knows only root, so the answer is empty. Ghostty then runs an empty command and its window closes at once. With a shell named by hand it works.

A linked app that vanishes without ending its commands can leave its shells running in the environment: the terminal is gone, and the shell waits for ever. Seen with sh and bash started by a small test program; a plain sleep ended as it should, and so did Ghostty's own shell when it was killed.

## Done when

- [x] The environment answers for the person's account name with a shell that it has; T2939 keeps this with its own user
- [x] When an app's end of the terminal is gone, what ran in it is hung up on and ends; commands without a terminal stay as Flatpak has them
- [x] An engine test covers both, and Ghostty opens a shell on the test PC with no setting

## Log

- 2027-01-01T04:13Z assigned: t2988-terminal-shell
- 2027-01-01T04:14Z started
- 2027-01-01T04:26Z Reproduced the left-over shells with real containers: a command's terminal inside the environment has its controlling end held by the engine for as long as the command runs, so the app's terminal going away hangs up on nothing there. The repair passes the hang-up on to the program and the terminal's foreground, as the kernel would; commands without a terminal are unchanged.
- 2027-01-01T04:26Z The account name: each start of the main container adds it to /etc/passwd after root's, as another name of root with a shell the image has. Engine checks EE53 and EE54 pass; red runs and the full test next.
- 2027-01-01T04:45Z Simplified the hang-up after the red runs: passing it to the program alone is enough, the kernel gives it to the foreground when the program ends. Full engine test running on the final code.
- 2027-01-01T05:10Z Committed on the work branch, not pushed: engine test all passed (53, the installed Terminal's check skipped outside an image), each change seen red with it taken out. Left: an image run, and Ghostty on the test PC.
- 2027-01-01T05:10Z assigned: os-coordinator
- 2027-01-01T05:10Z Written and read through, for image 39.
  - The environment knows the person's account name, as another name of its root user, with a shell that the image has.
  - When a linked app's terminal goes away, what ran in it hears a hang-up and ends. What is meant to go on, goes on, and commands without a terminal are as before.
  - 53 checks with real containers pass on arm64, each new one seen red without its change. Left: an image, and Ghostty on the test PC with no setting.
- 2027-01-01T05:55Z assigned: os-coordinator
- 2027-01-01T07:54Z In image 39; its full run has started (base/fdsdk-next, 9497e81373).
- 2027-01-01T10:02Z On main with image 39 (523e09fb31), after a full run with every job green. Left: Ghostty on the test PC opens a shell with no setting, once the PC has 39.
- 2027-01-01T10:02Z checked: The environment answers for the person's account name with a shell that it has; T2939 keeps this with its own user
- 2027-01-01T10:02Z checked: When an app's end of the terminal is gone, what ran in it is hung up on and ends; commands without a terminal stay as Flatpak has them
- 2027-01-01T11:08Z Image 39 is checked in a virtual Mac with 16 KiB pages (start, file dialogs, Trash, web engine: all pass) and goes on the M1 Air now.
- 2027-01-01T11:11Z Image 39 runs on the M1 Air since 11:10Z: started in 20.9 s, no failed unit, both parts of the data disk mounted; image 36 is kept as the way back.
- 2027-01-01T11:53Z checked: An engine test covers both, and Ghostty opens a shell on the test PC with no setting
- 2027-01-01T11:53Z done

## Result

Ghostty opens a shell in the linked dev environment with no setting, seen on the test PC with image 39.
- Opened from the launcher, its window had a shell in the environment's folder; typed commands ran there.
- Its settings file has no active line.
- Engine tests cover the account's shell and the end of what runs when the app's terminal is gone.
