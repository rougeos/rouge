---
id: T3010
title: Dev environments: say when a download waits for the network
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T16:32Z
parent: T2872
---

## Goal

Found on image 38 with a real first download, on both processors. The network was taken away at about 200 MB. For the four minutes watched, the service kept saying fetching with the same count, so Terminal said “Downloading…” and nothing else. When the network came back the download went on by itself, which is right.

A person cannot tell a slow download from a lost network. From image 39 downloads start by themselves, so this is seen without any press.

Asked for: the list says that a running download has received nothing for a while, for example 15 seconds, or that there is no network. The download keeps trying as now. Terminal and Settings then show it; the words and the look are designed with the owner in T2987.

Steps: a fresh account, Developer Mode on, open Terminal, New Shell, unplug the network in the middle, wait.

## Done when

- [x] The list tells a download that receives nothing from one that runs, and says so again when it goes on
- [x] It still goes on by itself when the network is back, and it is known whether it ever gives up
- [x] Kit’s reader gives it to Terminal and Settings

## Log

- 2027-01-01T07:58Z assigned: os-coordinator
- 2027-01-01T08:01Z started
- 2027-01-01T08:01Z Started: reading how the download's counts are learnt, and podman's retries
- 2027-01-01T08:18Z Built on a local branch: List says fetching with reason no_network after 15 s with nothing received; unpacking is not said (checked with real Podman). EE55 passes; whole suite running
- 2027-01-01T08:29Z Signed commit 19e4c10786 on local branch base/env-quiet, not pushed. Unit tests, clippy, check-sources and the whole engine suite pass (EE39 skipped)
- 2027-01-01T08:29Z Does it give up: refused or unreachable network ends within seconds (failed, no_network). A silent connection is ended by the service after 10 minutes, as failed with reason failed, which is not retried by itself. Remedy proposed to the coordinator
- 2027-01-01T08:29Z The list says it now: 19e4c10786, local, read and accepted. Measured on the way: a download gives up when the network stays away for ten minutes, or stays silent after it is back, and is then not tried again by itself. That is repaired next in the same branch: it asks again on new connections, and one that failed for lack of network starts again by itself.
- 2027-01-01T08:31Z Building the remedy as a second commit: drop a silent pull after 2 min, retry after an outage, retry a failed one on a later List
- 2027-01-01T09:21Z The second half is read: after two silent minutes the connection is made anew, and after a lost network the download tries again by itself for ten minutes.
  - One point went back before the commit: a download begun on an ordinary line must not go on by itself on a metered one, such as a phone's hotspot.
- 2027-01-01T11:36Z Second commit on local base/env-quiet: a download goes on by itself after an outage; none begun unmetered asks anew on a metered line. Unit tests, clippy, check-sources, whole engine suite pass (EE39 skipped)
- 2027-01-01T11:36Z Read and accepted (0f4e8d7578, local base/env-quiet); it goes into image 41.
  - A download whose connection is silent for two minutes is asked for anew. One that lost its network is tried again for ten minutes, and after that whenever somebody asks for the list.
  - One begun on an ordinary line does not go on by itself on a metered one.
  - The engine suite passes (55, one skipped for want of an installed image), each repair was seen red without it.
  - Not seen yet: a real network that goes away, on an installed image. Left with T3015: on a metered line List should say that the line is metered, not that there is no network.
- 2027-01-01T14:18Z assigned: os-coordinator
- 2027-01-01T14:18Z Finished and read; it is in image 41, whose full run is under way. The task closes when 41 is on main.
- 2027-01-01T15:15Z checked: The list tells a download that receives nothing from one that runs, and says so again when it goes on
- 2027-01-01T15:15Z checked: It still goes on by itself when the network is back, and it is known whether it ever gives up
- 2027-01-01T15:15Z checked: Kit’s reader gives it to Terminal and Settings
- 2027-01-01T15:15Z done
- 2027-01-01T16:32Z Seen on image 41, x86_64 hosted (run 53164533031), network cut at 40.6 of 388.3 MB: after about 15 s the service says no_network; with the network back, no press, the download goes on within 20 s, ends, and the shell opens. Settings says nothing of a download at any time: the list reads 'Debian 13, 1 folder, 0 apps' and the page has no progress.

## Result

On main with image 41. A download that receives nothing for 15 seconds is told apart from one that runs, and Terminal and Settings can show it.
After a lost network it goes on by itself for ten minutes, and after that whenever somebody asks for the list. Shown by the engine's tests; a real network that goes away on an installed image has not been tried yet.
