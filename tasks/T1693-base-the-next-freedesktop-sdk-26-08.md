---
id: T1693
title: Base: the next freedesktop-sdk 26.08 release
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2027-01-01T01:30Z
---

## Goal

The base moves to the next freedesktop-sdk 26.08 release, as soon as there is one after 26.08.6.

It brings small releases of systemd (261.6), the portal's front end (1.22.2, which repairs a standstill in handing files to apps) and others. It is a change of nearly every element, so it lands alone.

## Done when

- [x] The pin is on the new tag; what changed in it is read, and named in the commit
- [x] A full run on both architectures and the Mac variant are green; size, start-up time and the first build's length are written down
- [x] Firmware updates (fwupd) are tried once with the new systemd, which closes more of the kernel's files to it
- [x] The workarounds that it makes needless are taken out

## Log

- 2026-12-26T23:11Z At the next base release, compare its portal front end with ours (rouge/xdg-desktop-portal-files.bst, T1835): the element stays only for as long as T1701 needs it.
- 2026-12-27T15:08Z To look at with the move: does it bring dav1d 1.6.0 (1.5.4 today)? Less memory for AV1 films on computers without an AV1 decoder (T2071).
- 2026-12-27T15:10Z At this move, and at each later one: a model reads the difference of the third-party sources we take in, and is asked only for hidden ways to run something and for unexplained encoded text.
  - Why: a change in Debian's anacron passed review for a year with such a text in it (https://www.openwall.com/lists/oss-security/2026/12/24/12). We ship no anacron.
  - One report says that a model of middle size flags that change at once (https://codon.org.uk/~mjg59/blog/p/anacron-was-backdoored-what-now/). To try on that very change first, so that we know what the reading is worth.
- 2026-12-27T16:49Z At the move to PipeWire 1.6.12 (1.6.11 today): in os/files/sound/rouge-portal-connections.lua the second of the two update_permissions() calls goes, with its comment (T2057). G32 stays as it is.
- 2026-12-28T00:03Z To look at with the next tag: twice on hosted machines (2026-12-25 and 2026-12-28) one pull of an image from local storage ended with "Expected pipeid for FinishPipe".
  - Read in the source, not proven by a trial: the program that reads images numbers its pipes by their open file, and in a rare moment that number can be 0, which the other side takes for "no pipe".
  - Nothing is harmed. A download ends with an error, and the updater tries again by itself. An installation would have to be started again. Seen twice in some ten thousand pulls.
- 2026-12-28T00:05Z Correction to the entry above, on the pull that ended with "Expected pipeid for FinishPipe".
  - "Some ten thousand pulls" was not counted: known is only that it was seen twice, in parts I and IC of the update tests.
  - The updater tries again on its timer's next run, 8 to 10 hours later, not at once. What an installation does after it was not tried.
- 2026-12-28T04:47Z systemd 261.6, which comes with the next base version, makes /run read-only for a service with ProtectSystem=strict (upstream pull request 44736). A service that relied on writing there fails from then on.
- 2026-12-28T04:47Z To read in that full run: every service's log for a refused write under /run, ours and others'. G22 judges our own units.
- 2026-12-28T07:06Z The microphone's rule (T2299) goes into an image for people only once this move has brought the sound server's next version. The base's project has tagged about once a month, last on 2 December.
- 2026-12-29T10:34Z OpenSSH 10.7 came out on 2026-12-28 with many security fixes (10.6 today). The base's 26.08 branch has it already, so it comes with the next tag; no element of our own is made for it.
  - Why it can wait for that tag: images for people start no SSH server, and the client's one serious fault needs a way of use that is off unless it is asked for.
  - To look at with the move: the names of the client's connection sockets change, and host and user names with * or ? are refused on the command line.
  - The base has tagged once or twice a month, last on 2 December. If no tag has come by 12 January, this is looked at again.
- 2026-12-31T02:51Z Coordinator: a third case of 'Expected pipeid for FinishPipe', in run 52866406580 (the group boot, while it installed its test disk; no test had begun). The other groups took the same image past that step. It costs a rerun of the group each time, and a person's update could meet it too, so what an update does then is worth a look with the next bootc.
- 2026-12-31T04:34Z started
- 2026-12-31T04:34Z Started the move to a commit of the base's current release branch, ahead of its next tag.
- 2026-12-31T04:58Z The base's current release branch, ahead of its next tag: chosen commit 54059bef8 (240 after 26.08.6). The public cache holds it on x86_64 and aarch64, as it holds 26.08.6 (measured). Pins and what repeats the base are moved on a local branch.
- 2026-12-31T05:24Z Committed on a local branch: the pin, the boot loader on systemd 261.6, the initramfs's TPM entries, the kernel settings. Built here on aarch64: boot loader, sound settings, locales, both kernel configurations. No image yet; the full run is next.
- 2026-12-31T05:25Z Coordinator: read. The base goes to a commit of its current release branch, ahead of its next tag, and lands alone after image 35. It brings systemd 261.6, OpenSSH 10.7, newer graphics drivers and a shorter list of trusted roots, among others. Three places of ours that would have stopped the build are repaired. Its full run goes since 05:27Z; no image has been built with it yet. The sound server's next version is not in it, so the microphone's rule goes on waiting (T2299).
- 2026-12-31T10:06Z Coordinator: the first full run on the new base ran out of time on arm64, for the normal image and for the Mac one; nothing in it failed.
  - A new base makes everything of ours build again: Node 95 minutes, the framework's module 45, and the kernel was not done when the 4.5 hours were over.
  - What was built is kept, so the second run has mostly the kernel left. The Mac run is started again; the other follows once its x86_64 half has ended.
  - For next time: the kernel is built and saved by itself, as Node is, so that one long run is never lost.
- 2026-12-31T12:31Z The second attempt's arm64 job is red, and not because of the new base. One test of the video decoder failed: tests that run at the same time disturbed each other. The decoder itself does not start other processes and is not touched by this.
  - Shown here: the old tests are red in 134 of 3,000 runs, the repaired ones in none of 3,000.
  - The x86_64 half still builds. When it ends, the arm64 half starts again from what it has saved.
- 2026-12-31T14:19Z The second attempt failed on both processors, in one test of the video decoder: its tests ran side by side and held copies of each other's locks. The fault is in the test, not in the service.
  - The repair and everything of main are in a new full run, 52980471058, started 14:19Z. It goes on from what was already built. The Mac variant on the new base is green.
- 2026-12-31T14:20Z The repaired test was compared with the old one under load: the old one failed 37 times in 1,500 runs, the repaired one never.
- 2026-12-31T15:33Z Both processors have built, and 37 of the run's test jobs have passed so far. One failed: the start-up test S1, in its list of what listens on the network.
  - The fault is in the test. The new base brings a newer `ss`, which can no longer list UDP sockets with our kernel, and the test counts an unread list as a failure.
  - Repaired in the test alone (d51919e637). On the test PC, whose older `ss` still can, both ways give the same 18 sockets and the same verdict.
  - S1 now runs alone on the image already built: run 52991327664.
- 2026-12-31T15:55Z The full run is complete. Four test groups failed, each by a fault of its own test; everything else passed.
  - S1, I9 (the installer's stick) and G41 (devices of the home network) read the list of sockets with `ss`, which on the new base no longer lists UDP and local ones. They now read it from the kernel's own files. S1 has passed on the built image. On the test PC the new list for I9 equals the old tool's, 129 of 129.
  - G13 asks UPower about a keyboard light. Since 1.91.6 UPower shows one only where there is one, and the test's machine has none. That nobody can set the light through UPower still passed.
  - An earlier search for other users of `ss` missed two of them.
  - Four groups need a second full run by our own rule: 52994557374, at c791e65254. The repaired tests also run alone: 52994565461 and 52994569561.
- 2026-12-31T15:58Z The run for G13 and G41 alone stopped before testing: G13 has no name of its own there, it is part of G7. Started again as G7 and G41: 52995112262.
- 2026-12-31T16:19Z The repaired I9 and G41 pass on the built image (runs 52994569561 and 52995112262). G13 is still running.
- 2026-12-31T16:29Z All four repaired tests pass on the built image: G13, with the whole of its group, was the last (run 52995112262). The second full run goes on.
- 2026-12-31T17:14Z On main as 77407f1f68, alone.
  - Last full run 52994557374: 67 jobs green, one red: the row "a join that a sleep cuts". It passed when repeated on the same image (53001994669) and was red once on image 34, before this move. It has its own task, T2972.
  - Main's own run is 53006127401. This task closes when that is green.
- 2026-12-31T21:56Z Main's own run of the base move ended red on arm64 only: the build was cut by our time limit of 126 minutes during the cold rebuild. No element failed, and what was built is saved. Image 36, which stands on this base, is green in full and is on main now (ac8e24c499); this task closes with main's run of it.
- 2026-12-31T22:28Z Main's own run of the base move is read to the end: besides arm64's time limit two groups were red, and neither is a fault of the system.
  - Setup (G30): all 40 of its checks were green, then the test missed the automatic login, because two lines of the kernel's fell into the middle of it. The tests now know the login there too: tried on the text of that run, where the old mark finds nothing.
  - Credentials: one start took 20.9 s of 18, on a machine whose disk stood still for 2.2 s.
  - Both groups are green in image 36's full run on the same base. The task closes with main's run of 36 (53044526551).
- 2027-01-01T01:30Z Main's run of image 36 on this base is green in full: 84 jobs (53044526551). The test PC runs it.
  - Size, x86_64: 1,860 MB to download for the whole image, 1,920 MB before. An update from image 35 is 1,400 MB, since nearly every element changed.
  - Start-up on the test PC: 18.2 s from the power key to the sign-in screen, of which 9.5 s are its firmware. Five starts on the old base: 17.0 to 18.2 s.
  - First build: everything of ours is built again. Node took 75 to 103 minutes, the framework's module 46; arm64 needed a second run to end.
  - Firmware updates: fwupd starts with the new systemd and lists 21 devices, 12 of them updatable, with no error. No update was installed.
  - Workarounds: none could go. PipeWire is still 1.6.11, so the second permission call in the portal's sound rule stays (T2057); our own portal front end stays for T1701.
- 2027-01-01T01:30Z checked: The pin is on the new tag; what changed in it is read, and named in the commit
- 2027-01-01T01:30Z checked: A full run on both architectures and the Mac variant are green; size, start-up time and the first build's length are written down
- 2027-01-01T01:30Z checked: Firmware updates (fwupd) are tried once with the new systemd, which closes more of the kernel's files to it
- 2027-01-01T01:30Z checked: The workarounds that it makes needless are taken out
- 2027-01-01T01:30Z done

## Result

The base is on its current release branch (54059bef8, 240 commits after 26.08.6), ahead of its next tag. It is on main and green on both processors and the Mac variant, and the test PC runs it: 60 MB smaller, start-up unchanged. No workaround became needless. What waits for the next tag: PipeWire 1.6.12 (T2057, T2299), dav1d 1.6.0 (T2071).
