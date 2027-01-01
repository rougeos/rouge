---
id: T3046
title: Desktop: at rest it wakes the processor only for a change
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T19:52Z
parent: T2274
---

## Goal

With nobody at the computer, our desktop wakes the processor several times a second. That costs battery on every laptop.

Measured by the Mac and OS coordinators on 2027-01-01 with image 39, on the M1 Air and the test PC alike, per minute at complete rest:
- kit-system session: about 250
- each of the desktop's own Node programs: about 294 on the PC (five of them), as if from a timer of 200 ms
- kit-system power: three at once; each asks the power service six things at every signal, and the service itself wakes 263 times
- the sign-in screen's program goes on behind a signed-in session: about 40

Found in the source so far: the system menu in the bar watches the list of unfinished work all the time, and while it is watched that list is read every second.

## Done when

- [x] The cause of each of the four is known, with a measurement
- [ ] At rest the desktop's programs and helpers wake only for something that changed: each under 10 a minute, or the reason is written down
- [x] A check counts the wakes of the desktop at rest and was red before
- [x] Measured again on the M1 Air and the test PC

## Log

- 2027-01-01T12:06Z started
- 2027-01-01T12:06Z Reading done. Writing a measurement of wakes per program and thread for the desktop at rest, to run in a hosted job.
- 2027-01-01T12:09Z Committed on the branch (2e92051522): the power helper reads again only for a change of something it tells, and the times come in whole minutes; the system menu follows unfinished work only while it is open. Being checked in a hosted job. A measurement of the desktop at rest runs beside it.
- 2027-01-01T12:55Z Measured in a hosted job (run 53138005859), wakes a minute at rest before the two repairs: session helper 251, bus 121, the desktop's program 156, lock 69, painter 59. After: helper and bus 0; the rest unchanged, mostly the engine's threads in the first minutes (later: painter 0, lock 2-5). No surface commits a frame at rest. A check (part at-rest) is pushed and is being run red and green.
- 2027-01-01T13:39Z The check is red on the old helper and menu (session 252 a minute, bus 60) and green after (both 0). The menu bar's and app menus' behaviour parts pass with the change (hosted run 53144235673). Two more parts are being run.
- 2027-01-01T14:02Z checked: A check counts the wakes of the desktop at rest and was red before
- 2027-01-01T14:02Z Done on my side, head aac0c04fea on kit/t3046-at-rest, not landed: session helper 251 to 0 wakes a minute at rest and bus 121 to 0; the power helper asks nothing after a change of voltage; new behaviour part at-rest. Open: what is left per program (the engine, the renderer, the watchdog) and a new measure on the laptop and the PC.
- 2027-01-01T14:05Z Read by the coordinator and joined into desktop 92 (f2c1c47141). At rest the session helper and the bus wake the processor 0 times a minute, before 251 and 121. Left: measured again on the M1 Air and the test PC with the image that has 92
- 2027-01-01T15:07Z On main with desktop 92 (466f14c760). Left: seen once on image 42
- 2027-01-01T17:26Z Measured before the repair on the M1 Air, image 41 (desktop 91), more than 10 minutes after the sign-in, wakes a minute with the display on and off:
  - session helper 251 and 248, power helper 52 and 48, and 26 behind the sign-in screen
  - the desktop's program 55 and 44, the lock 20 and 20, Tasks with its window open 91 and 98
  - The same is measured again with image 42, which has the repair. What it does not touch: a thread of the renderer that looks for a screen reader (16 a minute in each program), our own watchdog (8), and Tasks' own threads
- 2027-01-01T17:31Z Measured on image 41, the one before these repairs, nobody at the computer, wakes a minute: session helper 247 on the test PC and 251 on the M1 Air; the desktop's program 55 on the M1 Air, and 8,407 on the test PC, where 8,311 are a thread of Nvidia's driver (T3081). The same readings follow with image 42.
- 2027-01-01T17:31Z Before, on the test PC with image 41, no window open, 17 minutes after the sign-in, wakes a minute: the desktop's program 8,407, of these 8,311 by Nvidia's own thread (T3081), so about 96 are ours; the signed-in person's lock 288, of these 240 Nvidia's; the sign-in screen's program behind the session 290; session helper 247
- 2027-01-01T19:06Z Image 42 runs on the M1 Air. The Mac coordinator measures this there, right after the apps' own checks
- 2027-01-01T19:22Z Image 42 at rest on the test PC, ten minutes after sign-in, in wakes of the processor a minute (image 41 in brackets):
  - Permissions 0 (180), the session's service under 4 (247), accounts 26 (84), network manager under 4 (832).
  - The shell is as before: 8,377 (8,407). Nearly all of it is one thread of Nvidia's graphics library, T3081.
  - The same reading on the M1 Air, which has no Nvidia card, follows today.
- 2027-01-01T19:29Z After the repair, on the test PC with image 42, at rest, wakes a minute (before, with image 41): the session's helper under 4 (247), the permissions' service 0 (180), the account service 26 (84), the network manager under 4 (832). Left: the M1 Air
- 2027-01-01T19:52Z checked: The cause of each of the four is known, with a measurement
- 2027-01-01T19:52Z checked: Measured again on the M1 Air and the test PC
- 2027-01-01T19:52Z M1 Air, image 42, more than ten minutes at rest, wakes a minute (before, with image 41): the session's helper 0 (251), permissions 0 (180), power 4 (78), the account service 24 (84), the message bus 97 (267), the processor's load 0.01 (0.07). With the display off and locked the machine draws 0.77 W.
  - Left, so the task stays open, for desktop 95:
  - The desktop's program 59, of which the thread that asks for screen readers 16 and the one that watches for hung apps 10.
  - The Tasks app 103, and 141 with the display off.
  - Every other app 16, all from the thread that asks for screen readers.
