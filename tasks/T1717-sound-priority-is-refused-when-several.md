---
id: T1717
title: Sound: priority is refused when several apps start at once
status: done
owner: t274-smooth
area: os
created: 2026-12-26
updated: 2026-12-26T22:17Z
parent: T1570
---

## Goal

The service that gives sound its real-time priority (rtkit) answers a person at most 25 times in 20 seconds. One start of the sound services takes 8 of these, and each app that plays sound takes some more.

So when several apps open together, as after a sign-in that brings back a person's apps, the last ones are refused. They never ask again, and their sound can stutter on a busy computer until they are started anew.

Found on 2026-12-26: a check in the image tests was red once, and the same restart repeated quickly on the test PC was refused in 14 of 25 rounds, each time with this limit in the log.

The limits are set to what a full desktop needs, and stay limits.

## Done when

- [x] The number of requests is measured: a sign-in, a restart of the sound services, one app of ours and one from Flathub that play sound
- [x] The limits (requests in a burst, threads and processes of a person) are set from that, with room for the apps that come back at a sign-in, and the reason is written down
- [x] G3 restarts the sound services several times in a row and every data thread is real time each time; seen red without the change
- [x] Seen on the test PC: 25 quick restarts, none refused

## Log

- 2026-12-26T15:52Z started
- 2026-12-26T15:53Z Read rtkit 0.14's source: the burst is a fixed 20 s window per person, and only requests that pass polkit and reach the change count; refused ones do not add to it.
  - Threads and processes are counted only while still raised; the entries of others are dropped at the next call.
  - Next: the requests measured in a VM.
- 2026-12-26T16:28Z Measured in a VM: one start of the sound servers asks rtkit 8 times; a sign-in asks only those 8.
  - A native ALSA client asks once; pw-play, pipewiresink and Flatpak apps on the PulseAudio socket ask nothing. No app of ours plays sound.
  - Without the change: the fourth restart in a row runs without real time, 'Reached burst limit' in rtkit's journal.
- 2026-12-26T16:28Z Drop-in for rtkit: 250 requests in 20 s, 40 processes, 100 threads; safety settings unchanged. Committed on base/sound-limits, not pushed.
  - G3's lines rehearsed in the VM: red at round 3 without, all 4 rounds green with, 3 s.
  - 25 quick restarts in the VM: 12 good without, 25 good with. The test PC run is still to do (script with the coordinator).
- 2026-12-26T16:29Z checked: The number of requests is measured: a sign-in, a restart of the sound services, one app of ours and one from Flathub that play sound
- 2026-12-26T16:29Z checked: The limits (requests in a burst, threads and processes of a person) are set from that, with room for the apps that come back at a sign-in, and the reason is written down
- 2026-12-26T16:29Z Item 1: no app of ours plays sound, so there was none to measure.
- 2026-12-26T16:56Z Test PC, 25 quick restarts: without the new limits 11 good, 14 bad; with them 24 good, 1 bad, with nothing refused: a second cause.
  - Found in the VM: rtkit puts its own RLIMIT_RTTIME on itself, the 200 ms add up over its life, and after some thousands of requests the kernel kills it; requests then waiting are lost and PipeWire says nothing. Checking a configuration repair.
- 2026-12-26T17:09Z Repair committed: rtkit starts with --no-limit-resources, its other limits set by our drop-in. No patch; what it requires of clients is unchanged.
  - VM, restarts in a row: without it 6 bad in 1740 rounds, each at a kill of rtkit; with it 0 bad in 1500, no kill. G3's lines rehearsed green.
  - WirePlumber's second data thread does carry sound (Bluetooth devices run there), so G3 keeps judging all four.
- 2026-12-26T17:21Z The second cause is found and repaired (a2d186c42, on the second joint branch): the helper that gives sound its priority put a time limit on itself that adds up over its life, and the kernel ended it after some thousands of requests.
  - In the test machine: 6 bad rounds of 1,740 without the repair, none of 1,500 with it.
  - On the test PC the helper had not been ended, so its one bad round of 150 had another cause or the same limit in another form. With the repair: 870 restarts there, none bad. A second pass runs, with the sound server's own log, so that a bad round would explain itself.
- 2026-12-26T17:21Z Second pass on the test PC: 920 restarts, none bad. Together 1,790 with the repair, and the helper was never ended. The one bad round of before is not explained by name, and has not come back.
  - Left: the test G3 with it in an image (the second joint branch, run 51981831567).
- 2026-12-26T19:02Z In the joint branch base/joint-2, whose full run is under way. Left after the landing: 25 quick restarts on the test PC with the image's own limits.
- 2026-12-26T20:38Z checked: G3 restarts the sound services several times in a row and every data thread is real time each time; seen red without the change
- 2026-12-26T20:38Z On main. Left: 25 quick restarts of the sound services on the test PC, with the new image.
- 2026-12-26T22:17Z checked: Seen on the test PC: 25 quick restarts, none refused
- 2026-12-26T22:17Z On the test PC with the image's own limits: 25 quick restarts, no request refused. In one of them a thread of WirePlumber stayed without priority although nothing was refused: its request got lost on the way. That is a different fault and has its own task.
- 2026-12-26T22:17Z done

## Result

The sound programs' requests for priority fit into the limits: none was refused in 25 quick restarts on the test PC, and the image test restarts them in every build.
