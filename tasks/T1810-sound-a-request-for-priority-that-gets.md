---
id: T1810
title: Sound: a request for priority that gets lost
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-31T04:34Z
parent: T1717
---

## Goal

Every sound thread that asks for priority gets it, each time the sound services start.

WirePlumber, the program that decides which device plays what, opens two connections to the sound server, each with a thread of its own. On the test PC, about once in 16 quick restarts, the second thread stays without priority. The program sent its request, and the service that grants it logged neither a yes nor a no.

That thread carries the sound of Bluetooth devices. Our own image test asks for priority on every one of these threads, so it could fail at random too.

## Done when

- [x] It is known why the request gets lost, from the source and from a trial that shows it
- [x] Repaired in the smallest way, and 60 quick restarts on the test PC leave no thread without priority
- [x] If the fault is another project's, its row is in os/docs/upstream.md

## Log

- 2026-12-26T22:18Z started
- 2026-12-26T22:39Z Cause not proven yet.
  - WirePlumber sends its requests through the desktop portal, not to rtkit itself (PipeWire and pipewire-pulse have the portal off).
  - So a lost request can be one the portal refused, with an answer nobody reads.
  - Tried in a container with the real portal: no loss reproduced.
  - A script that records the answers on both buses is in build/t1810, for the coordinator to run on the test PC.
- 2026-12-26T22:57Z build/t1810/turns.sh is ready for the test PC: four variants by turns, one with the portal off for WirePlumber.
  - Tried end to end in a throwaway container: 240 rounds, the portal setting took effect in both of WirePlumber's modules, everything put back.
  - No loss seen there.
- 2026-12-26T23:03Z The cause is found, in 240 restarts on the test PC of which one went wrong, with both sides recorded. The priority service never got the request: WirePlumber sends it through another program in between, and there it was lost. The sound server itself has that way switched off already; WirePlumber gets the same setting, and a check in the image test.
- 2026-12-26T23:05Z WirePlumber asks the priority service itself, as the sound server does: commit 101bc11bb on base/sound-priority, not pushed.
  - G3 reads in WirePlumber's log that both its modules do.
  - The sign-in screen's user starts no sound, so needs nothing.
  - Checked in a container; not in an image.
- 2026-12-26T23:08Z The repair is read: WirePlumber gets the setting that the sound server has, and the image test reads in WirePlumber's own log that both of its parts have it. It goes in with the next joint branch, then 60 restarts on the test PC.
- 2026-12-27T01:20Z In the eighth joint branch; its full run has started (52037241345).
- 2026-12-27T03:55Z checked: It is known why the request gets lost, from the source and from a trial that shows it
- 2026-12-27T03:55Z On main with the eighth joint branch: WirePlumber asks the priority service itself, as the sound server does, and the image test holds it over repeated restarts. Left: 60 restarts on the test PC, with the next image.
- 2026-12-27T06:25Z checked: Repaired in the smallest way, and 60 quick restarts on the test PC leave no thread without priority
- 2026-12-27T06:25Z On the test PC with main's image 1.20261227.6353: 60 quick restarts of the sound servers, none left a sound thread without its priority, and the priority service was not restarted once.
  - Open: item 3, the row in the list of patches for other projects.
- 2026-12-29T19:22Z The row is in os/docs/upstream.md (base/papers 6aabb7ea92); it says that whose fault it is has not been proven. Nothing was sent anywhere.
- 2026-12-31T04:34Z checked: If the fault is another project's, its row is in os/docs/upstream.md
- 2026-12-31T04:34Z done

## Result

The row is in os/docs/upstream.md, and the repair is on main.
