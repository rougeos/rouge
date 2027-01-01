---
date: 2026-12-31
area: os
coordinator: os-coordinator
---

# OS, 2026-12-31

## In short

Images 35, 36 and 37 reached `main` today. The test PC and the M1 Air run image 36, with Notes, Terminal, a first development environment and a Trash for every account.

Image 37 followed in the evening, with Move to Trash in Files and permissions that name their folder. `main`'s own run of it is still going, so no computer has it yet.

The system now stands on the current freedesktop-sdk, the Linux parts we build on.

Your decision on the folders, Home with Files, Apps, config and Trash, is settled between the three teams and being built. It comes with desktop 90, and **it erases the accounts on the M1 Air and the test PC**. On the Air nothing happens before you say so at that moment.

What needs you most: sign in on the Air, so that the rest of its checks can run, and T2980 (apps that want to run commands on the computer).

## Landed on main

**Image 35**

- The system's own apps are shown by their names, not their technical ids (T2851).
- The guard for a full memory also watches the room on the disk (T2841).

**Image 36**

- The move to the current freedesktop-sdk (T1693). On the test PC the image is 60 MB smaller and starts in the same time, 18.2 s.
- Notes and Terminal are part of the system (T2866).
- Turning on Developer Mode makes a first environment, once (T2867). Tried by hand on the test PC: it was there after 1.1 s, and the first shell needs a download of 388 MB.
- Every account has a Trash that apps in a sandbox cannot see (T783). An account from before got its own in 12 ms on the test PC and 55 ms on the Air.

**Image 37**

- Files moves an item to the Trash and back (T2885).
- An app that asks for one folder, such as Downloads, is asked about and given that folder alone (T2882).
- In the TEST image, Files answers the Open and Save dialogs of other apps (T2950). Product images do not offer this yet.
- An app that only shows files cannot change them (T844).
- The terminal inside a linked editor opens in its development environment (T2970). Tested with test apps; VS Code and Zed are still to be tried with it on the test PC.
- There are several Linux images to choose from for an environment, and its color stays (T2937, T2951).
- Joining a network while the computer goes to sleep now ends cleanly, and the computer is back on its network after the sleep (T2972). This explains yesterday's odd red row.

Image 37 was tested in full before it landed: 72 jobs were green. One row was red because its test expected the old behavior; corrected, it is green by itself.

## In progress

- **The new folders in Home** (T2983): an agent builds the accounts' part. Two outside readings follow, since this service runs with full rights.
- **Image 38**: waits for desktop 88. It brings Commit Mono, the setup screens' trial and the privacy choices.
- **The setup that a new computer starts** (T2944): a trial test is written and runs with image 38. The real screens are switched on after it is green.
- **Swap files of our own** (T2785): the change to Linux held in every trial in virtual machines. The service waits for your answer on the disk's share (T2865).
- **The Air's speakers** (T2921): the closer protection is in the image and turned on nowhere.

## Decided

- Home holds files, apps, config and trash, and cannot be changed itself ([D577](../../decisions/D577-home-holds-files-apps-config-and-trash.md)).
- Command-Escape, or a swipe up, always returns to the desktop ([D575](../../decisions/D575-command-escape-or-a-swipe-up-returns-to-the-desktop.md)).
- By the coordinator: an account made before the new folders is refused with a plain sentence and left untouched, not shown as empty.

## Waiting on the owner

- T2568: the agreement for people who contribute code.
- T2329: under which name computers reach the small "am I online?" server.
- T2057: notifications while you show your screen.
- T2865: how much of the disk swap files may take.
- T2362: whether a stolen PC keeps its Wi-Fi passwords secret, at the price of one more step.
- T2882: what happens when an app asks for a folder that you do not have.
- T1827: a small sound server inside apps such as Mumble, so that they are not silent.
- T2909: which of two things an app must ask before it is seen on your network.
- T2667: whether apps of one maker may share a folder.
- T2945: whether a second person sees the privacy page too.
- T2960: who may change the time zone and language of a shared computer.
- T2939: whether programs in an environment may reach programs outside it.
- T2948: which country the list of cities shows for disputed places.
- T2977: how Steam should run on computers with an ARM processor.
- T2980: what happens when an app wants to run commands on the computer itself.
- T600: how loud the Air's speakers may be tried.
- T2576: the one command for the next signing keys.

## Problems and bottlenecks

- **Terminal says "Couldn't start a shell" during an environment's first download**, and needs a second press (T2872). Repaired in desktop 88.
- **Some apps from Flathub do not work without a development environment** (T2980). Tried on the test PC: Zed, Konsole and two others open no window or crash. Of 3,451 apps, 165 ask for this, and about 25 lose their purpose without it.
- **Ghostty 1.4.0 opens no shell.** The fault is its own and is repaired in its source; our catalog will carry the repair.
- **No image is tested on an ARM processor at GitHub**, only built there. Each image for the Air is checked by hand in a virtual machine.
- GitHub's computers differ in speed by up to two times. That alone turns a test with a limit of one second red now and then.

## Next

- `main`'s run of image 37 read, then image 37 on the test PC, with VS Code and Zed.
- Image 38 with desktop 88, which is also the next one for the Air.
- The new folders with desktop 90, and the two resets.
- The weekly review of what slows us down, due on 3 January.
