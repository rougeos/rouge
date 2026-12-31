---
id: T2334
title: Apps: ask when an app waits for other devices at home
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-31T04:34Z
blocked: Waits for the desktop's words for the question and the switch in Settings.
parent: T2143
---

## Goal

Another device at home reaches a server inside an app only after the person has said yes for that app (T2143, D454). Example: a phone that joins a game hosted on the computer.

The owner, 2026-12-28: "could we detect when an app wants that based on whether it listens on 127.0.0.1 or 0.0.0.0?"

As the moment to ask, yes. An app that listens on 127.0.0.1 is never asked about. One that listens on every address may want other devices, so the person is asked once for that app. Many programs listen everywhere without needing it, so it is never taken for a yes.

With UDP, which many games use, an app that waits looks like one that only sends. There the switch in Settings remains.

## Done when

- [x] Tried with ten common apps which of them listen everywhere, so that it is known how often a person would be asked
- [x] On an image, a second device reaches the app after the yes and not before
- [ ] Kit has the question's words, and Settings the switch

## Log

- 2026-12-29T12:35Z started
- 2026-12-29T12:35Z An agent tries ten common apps and records which of them wait for other devices, and how often a person would be asked.
- 2026-12-29T12:36Z started
- 2026-12-29T13:10Z First trial of Flathub apps on a hosted runner is in; a short second round for those that showed no window.
- 2026-12-29T13:29Z Tried 17 common apps: few listen for other devices at start, so asking at the first listen is recommended. A page is ready for the coordinator.
- 2026-12-29T13:29Z checked: Tried with ten common apps which of them listen everywhere, so that it is known how often a person would be asked
- 2026-12-29T13:31Z Seventeen common apps were tried: three listen for other devices right after their start (a file sharing app, a media server, a torrent client). So a person would be asked rarely, and asking at the first listen is right.
  - Next: a yes must really let another device in, for one app and nobody else's.
- 2026-12-29T13:32Z started
- 2026-12-29T13:50Z A forwarder of the person's own carries the connection in; built with its answer word, now tried on a hosted virtual machine.
- 2026-12-29T15:24Z On a virtual machine a yes lets a second device reach one app and nothing else, with a stand-in for one kernel setting the image lacks. The branch turns the setting on; an image with it must be built before the last trial.
- 2026-12-29T15:25Z The first piece works in a virtual machine: after the person's yes another device at home reaches one app's server, and no other app or person, and turning it off ends the connection. One question to the kernel was answered by a stand-in, since the image's kernel lacks the option for it.
  - The option comes with image 29, and the check is then repeated without the stand-in.
  - The piece itself goes into image 30, after two outside readings.
- 2026-12-29T15:44Z Review points repaired and tried on a virtual machine with the same stand-in.
- 2026-12-29T15:46Z Review points of our own are repaired: one device can take at most a quarter of the connections, and a slow app no longer holds up others. 41 of 41 checks pass in a virtual machine. Two outside readings have begun.
- 2026-12-29T15:55Z The outside readings are in. Review points are being repaired; the piece goes into an image after that.
- 2026-12-29T15:56Z Second round of the first part started: review points being judged and repaired, checked locally.
- 2026-12-29T16:34Z Review points repaired on the work branch; unit tests pass (39). The local check in a virtual machine is next.
- 2026-12-29T18:15Z Review points repaired and committed on the local work branch; unit tests and the whole guest part pass in a local virtual machine. A further run on the newer image is only a confirmation and is not waited for; the report follows within a few minutes.
- 2026-12-29T18:16Z The review points of the first reading are repaired and tried in a virtual machine. A second outside reading follows, because much was rewritten; then image 30.
- 2026-12-29T18:17Z A second reading is under way.
- 2026-12-29T18:56Z Review points are being repaired.
- 2026-12-29T18:56Z The second outside reading is judged, and its review points are repaired. The coordinator has read the service whole and accepts it.
  - Another device at home reaches an app only after the person's yes for that app. Taking the yes back ends what is open at once.
  - A server that waits for data before it takes a connection, or that writes and closes at once, is not reached: who took the connection could not be told.
  - In image 30, which follows image 29.
- 2026-12-29T20:36Z Nobody is at work on it now: it is finished as far as it can be without an image. It waits for image 30, which is run once image 29 is on main; the two open points are read there.
- 2026-12-29T21:36Z blocked: Built and read; in image 30, which goes out after image 29.
- 2026-12-30T04:22Z checked: On an image, a second device reaches the app after the yes and not before
- 2026-12-30T04:22Z On main with image 30: a second device reaches the app after the yes and not before, shown in the full run. Left: the desktop's question and the switch in Settings.
- 2026-12-30T07:04Z On the test PC with image 30. Left: Kit's half, the words of the question and the switch in Settings.
- 2026-12-31T04:34Z blocked: Waits for the desktop's words for the question and the switch in Settings.
