---
id: T2201
title: Networks: the Wi-Fi helper under its own user
status: in-progress
owner: t1901-design
area: os
created: 2026-12-27
updated: 2026-12-29T02:14Z
blocked: On main with the sixteenth joint branch, and green on x86_64. Left: the same Wi-Fi tests on an arm64 image.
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
- 2026-12-28T00:48Z Read by the OS coordinator, whole: base/wifi-helper-2 at d41a026ce, accepted.
  - It lands with the sixteenth joint branch, whose full run is its full run.
- 2026-12-28T00:48Z The run with the image (52188814174): NW1, NW4, NW8, NW10, NW18, G7 and G22 are green.
  - NW24 is red: NetworkManager did not take up the test's radio, which came after the start; its later rows follow from that. The same step is green in NW4, NW8 and NW10 of that run.
  - G8 is red there, and is not of this work: its test was repaired on the joint branch after the image's commit.
  - Next: the step repeated over 48 starts, with the helper as it is and as it was, with NetworkManager's log.
  - No full run here: the joint branch has it.
- 2026-12-28T00:50Z One row of NW24 is red in one run and green in another: "a radio that comes later is in it" (part prepare). The rows after it fail because of it.
  - Green: run 52186962453, the new rows on an earlier image. Red: run 52188814174, on d41a026ce's own image.
  - Going, all started by hand on the image of 52188814174: NW24 once more (base/wifi-helper-2), and the one step over 48 starts (52197604350 and 52197610875).
- 2026-12-28T01:10Z NW24 is green on d41a026ce's own image, 44 of 44 checks (run 52197852652).
  - The red row of run 52188814174 did not come again: over 48 starts of that image the radio was seen each time, 24 with the helper as it is and 24 as it was (runs 52197604350 and 52197610875). Why it was red once is not known; that run kept no log of NetworkManager.
  - Ready for the joint branch: base/wifi-helper-2 at d41a026ce. It had no full run of its own.
- 2026-12-28T01:13Z Accepted by the OS coordinator, in the sixteenth joint branch (base/joint-16).
  - The final settings were tried with the test PC's own Wi-Fi card: it finds networks on all three bands under the new user, also after Wi-Fi was off and on, and nothing it tried was refused. The small differences between two looks are the same without our settings.
  - Open: in one run of three (52188814174) a radio that came after the start was not found by the network service. It did not come back in 48 further starts of that step, half of them with the helper as it was before. NW24 now keeps NetworkManager's log, so that a second time says why.
- 2026-12-28T01:13Z blocked: Accepted; lands with the sixteenth joint branch, whose full run is what is left of its second item
- 2026-12-28T03:08Z blocked: Accepted; lands with the sixteenth joint branch.
- 2026-12-28T06:04Z blocked: On main with the sixteenth joint branch, and green on x86_64. Left: the same Wi-Fi tests on an arm64 image.
- 2026-12-29T01:54Z One check of NW24 was red in main's full run (52413087791): the helper wrote "TDLS: Failed to open l2_packet connection" once, and the check counts any failed opening as a refused right. The network was joined again each time, and nothing says that a right was missing. It is being read in the helper's source, and the test job runs once more.
- 2026-12-29T01:59Z The red row of NW24 on main: by the helper's source the line comes when the card is gone at the moment it is opened, or a right is missing, and a missing right says so in words the test looks for. The run did not print the reason's line, so which card moment it was is not known.
  - A change of the test alone is a local commit on base/wifi-helper-3, not run on an image: refused rights stay red, and the reason's line is printed.
- 2026-12-29T02:14Z The corrected check of what the Wi-Fi helper is refused is green on the image of main (run 52429467340). It now tells a card that is gone from a right that is missing.
- 2026-12-29T02:14Z To be exact: the line that made the check red on main did not come in this run. So the run shows that the corrected check still works, not how it takes that line; that part is by reading.
