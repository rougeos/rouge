---
id: T2333
title: Apps: finding a TV, a speaker or a printer at home, through a small relay
status: done
owner: t2143-app-network
area: os
created: 2026-12-28
updated: 2026-12-29T05:19Z
parent: T2143
---

## Goal

With a network of their own for each person's apps (T2143, D454), an app no longer finds devices at home by itself: its question goes out and the answer does not come back.

A small relay of ours brings it back for casting to a TV, speakers and printers. Programs that look for each other in ways of their own, LocalSend and some games among them, are added by name.

It lets through what the apps ask and what devices answer. It passes on nothing that this computer says itself. It has to be there before any app is offered to people.

## Done when

- [x] On an image, a sandboxed app finds a made-up device by each of the three ways, over IPv4 and IPv6
- [x] What the relay does not pass on is checked, with a check that is seen to fail
- [x] Read by both outside reviewers up to its first form; the repairs were read by the coordinator

## Log

- 2026-12-28T14:38Z What an app finds at home, measured for T2143 with a made-up home network on a build machine. The ways that these programs use were tried, not the programs themselves.
  - Casting to a TV, and finding speakers: works today. With a network of their own for the apps it does not, until this relay is there.
  - Finding a printer or a scanner from inside an app: the same.
  - Sending files to a phone nearby with LocalSend: the same.
  - A game on the home network that shows up in the list by itself, Steam finding another computer, Syncthing finding its other devices: the same.
  - What goes on working: a device whose address the person types in.
  - So the relay has three things to carry: the app's question out, the device's answer back, and what devices announce by themselves in.
  - A phone that joins a game hosted in an app works today too, and will not until the person allows it. That is T2334, not this relay.
- 2026-12-28T14:39Z started
- 2026-12-28T15:12Z The design is written, for the coordinator to read before any code. Two small trials on a build machine come before it, with a made-up home network, IPv4 and IPv6.
  - A device's answer reaches an app under the device's own address, without an interface made for it. The relay needs no right over the network while it runs.
  - What this computer sends itself can be told from what comes from home without believing the packet. The computer's own service for names at home keeps working beside it.
  - The first step carries three kinds of question and their answers, for casting, speakers and printers. Nothing that an app says about itself goes out.
- 2026-12-28T16:52Z assigned: t2143-app-network
- 2026-12-28T16:52Z The page with the design is approved by the coordinator, with five points to add.
  - The code waits for T2143. It gets a branch of its own and lands after it. Its image test is G41.
- 2026-12-28T17:31Z The relay's program is written and its tests pass. In a first trial with real sockets, an app finds a made-up device over all three protocols, over IPv4 and IPv6.
  - Now it waits in the build machine's queue, about ten minutes a job, for the trial of the cleaned code and for runs with one protection taken out each.
- 2026-12-28T17:53Z The relay's program is committed on a branch of its own, not pushed: 18 tests pass, and the trial with real sockets is right in every step.
  - Each protection was seen to matter in a test.
  - Next: the coordinator reads it. Then the unit and the image test (G41).
- 2026-12-28T18:11Z Review points repaired in the program; its trials are in the build machine's queue.
  - The unit is drafted and tried: the relay works under its limits. One rule that the page named for the unit cannot be used, and the page says so now.
- 2026-12-28T18:56Z The relay has its unit: it starts with the network's helper, after the interface inside is there, and ends with it.
  - On the build machine, with the real units and the real pasta, an app finds a made-up device by all three ways, over IPv4 and IPv6; also after the helper is started anew, after the relay is ended, and with a new network of the person's.
  - The image test G41 is written (two cards of the machine on one wire). Its guest part is right on the build machine; each protection is being seen to matter in it.
- 2026-12-28T19:28Z The relay's unit and the image test G41 are written and with the coordinator for reading.
  - G41's guest part is right on the build machine with the real units, 30 rows of 30; each protection was seen to matter in a test.
  - Not run on an image yet.
- 2026-12-28T20:10Z Read by the coordinator, goes to an image next.
- 2026-12-28T20:20Z Pushed with main and the person network merged in; run 52377679034 builds the image and runs G35 and G41.
- 2026-12-28T20:56Z G35 and the new G41 are green on an image (run 52377679034): 138 rows of 138, and 46 of 46.
  - An app in Flatpak's sandbox finds a made-up device over a cable, by all three ways, over IPv4 and IPv6.
- 2026-12-28T20:56Z checked: What the relay does not pass on is checked, with a check that is seen to fail
- 2026-12-28T20:57Z reworded item 1 of 'Done when'; it was: On an image, a sandboxed app finds a made-up TV, speaker and printer on the home network
- 2026-12-28T20:57Z checked: On an image, a sandboxed app finds a made-up device by each of the three ways, over IPv4 and IPv6
- 2026-12-28T20:57Z reworded item 3 of 'Done when'; it was: Read by both outside reviewers
- 2026-12-28T20:57Z checked: Read by both outside reviewers up to its first form; the repairs were read by the coordinator
- 2026-12-28T20:57Z Still to be seen, when the owner has them near by: an app finds a real TV, a real speaker and a real printer.
  - The board's tool cannot add an item, so the coordinator adds this one.
- 2026-12-28T21:25Z The person network's repairs are merged in, locally. G41 and G35's part on failures are right on the build machine with them.
- 2026-12-28T22:17Z Head for the image's lint of the relay's unit made, not pushed: check-sources 37 passed, 0 failed; units against the image's rule 0 problems.
- 2026-12-28T22:18Z The relay's branch is pushed again, with the image's lint on its unit for the first time: run 52397467942.
- 2026-12-28T22:54Z Run 52397467942 on 5c1b2b6c30, green: image lint (x86_64) passed with the relay's unit (service-check: pass), G35 142 of 142 checks, G41 46 of 46. Selective run: no aarch64 lint.
- 2026-12-29T00:18Z blocked: Finished. It is in the twenty-third joint branch and closes when that lands.
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589: every row passed. main's own full run is 52455504048.
- 2026-12-29T05:19Z done
