---
id: T2201
title: Networks: the Wi-Fi helper under its own user
status: in-progress
owner: t1901-design
area: os
created: 2026-12-27
updated: 2026-12-27T23:33Z
parent: T1901
---

## Goal

The program that does the Wi-Fi handshake (wpa_supplicant) runs under a user of its own, with only the rights that it needs.

It is the part of the system that speaks with networks nobody knows. The trial of T1901 ran it this way through 140 joins and 140 moves between base stations, and 12 joins through NetworkManager, without a failure.

Nothing changes for a person, for Settings or for NetworkManager.

## Done when

- [x] The Wi-Fi helper runs under its own user, with the two rights and the locks that the trial had
- [ ] The Wi-Fi tests with virtual radios are green on an image of both kinds, joins through NetworkManager included
- [x] A wake from sleep, a radio switched off and on, and a restart of the helper join the network again
- [x] On the test PC's own Wi-Fi card: it finds networks as before

## Log

- 2026-12-27T21:27Z started: Started: a branch from the fifteenth joint branch. The plan is the trial's page on the helper.
- 2026-12-27T21:34Z On the branch base/wifi-helper, from the fifteenth joint branch: the Wi-Fi helper under its own user, number 860
  - The settings are those of the trial, with /sys and the run folder read-only as well, as our own services have them
  - Tests to come from a first run: the Wi-Fi tests, a new one for the helper (NW24: started again, killed, started by NetworkManager, the radio off and on, a real sleep), and the locks' check (G22)
  - A script for the test PC's own card: lab/wifi-card.sh
- 2026-12-27T22:17Z The lab script tried twice in a test machine with virtual radios, on an image from before the change (runs 52174991636, 52177566330)
  - It lists networks with the helper as it comes and under its own user, and puts everything back each time
  - It counts only what the helper heard since it was started: the first version also counted what the kernel remembered
  - The first run of the branch's own image is still building
- 2026-12-27T22:34Z The new test NW24 and the lab script, on an image from before the change (run 52179972821)
  - The lab script says yes twice in a row, and puts everything back
  - The test fails there in its six questions about the user and the rights, and in no other: so it sees the difference, and the restarts, the switch and the real sleep work in the test machine
  - Two of its questions were made stricter after that: they now ask the helper's new process and the base station
- 2026-12-27T22:57Z Tested on the branch's own image (x86_64, runs 52174851291 and 52182905194); the branch is ready to be read
  - Green: every Wi-Fi test that joins through NetworkManager (NW1 to NW10, NW13, NW14, NW16 to NW18), who may ask for what (G16), and the locks of the unit against its process (G22)
  - Green: the new test NW24. The network is joined again by itself 4 s after the helper was started again, was killed, or was stopped and started by NetworkManager, after the radio was off and on, and after a real sleep
  - Red in the first run: NW24 alone, by the rehearsal of the lab script that was in it for that run. The second run is the final test on the same image
  - Not done yet: the image for aarch64, the full run (the joint branch's), and the test PC's own card, with lab/wifi-card.sh
- 2026-12-27T22:57Z checked: The Wi-Fi helper runs under its own user, with the two rights and the locks that the trial had
- 2026-12-27T22:57Z checked: A wake from sleep, a radio switched off and on, and a restart of the helper join the network again
- 2026-12-27T23:00Z Tried on the test PC's own card, an Intel one: under its own user the helper finds the same networks as before, also after Wi-Fi was off and on, and nothing it asked for was refused. It joined nothing there.
  - Everything was put back afterwards. Next: both outside readings, then a full run.
- 2026-12-27T23:08Z checked: On the test PC's own Wi-Fi card: it finds networks as before
- 2026-12-27T23:17Z The review points are being repaired on a branch of their own, base/wifi-helper-2, from the joint branch of today.
  - A first try of the new rows of NW24 runs on an earlier image.
- 2026-12-27T23:33Z Review points repaired: one commit on the joint branch of today, base/wifi-helper-2.
  - The first try of NW24's new rows is green on an earlier image (run 52186962453): 44 of 44 checks.
  - A run with the image and the tests NW1, NW4, NW8, NW10, NW18, NW24 and G7 is going; the full run comes after it.
