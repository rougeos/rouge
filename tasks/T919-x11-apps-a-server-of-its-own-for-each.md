---
id: T919
title: X11 apps: a server of its own for each, the base's half
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-30T14:39Z
parent: T346
---

## Goal

The base's half of one X server per X11 app (D196, T346): an app that asks for X11 gets a server of its own when it starts, and that server ends with it.

The compositor stays without any X11 code. The server is a small program between the app and the compositor (xwayland-satellite, MPL-2.0), started by the person's service manager, one for each running app.

What is the desktop's: the windows' look, dragging in, and what the compositor shows of them (T346).

It starts once the ids kept for our own apps are on main (T527), since both change our Flatpak. Until the owner has answered T888, the program ships unpatched.

## Done when

- [x] The program is an element of the image, pinned, with its licence and the few patches the owner allowed (D423); its size and what it links are written
- [x] A socket and a service for each app's start, which end with the app's scope, and refuse to start without the compositor's security context
- [x] Our Flatpak gives an app that may use X11 its own server's socket and no other; an app that may not gets none
- [x] Tested on the image: two X11 apps at once see neither each other's windows nor keys, and a killed app leaves no server behind
- [x] Memory and start time of one server measured on the lab PC
- [x] Read by both outside harnesses before it merges

## Log

- 2026-12-26T11:32Z assigned: t919-x11
- 2026-12-26T11:32Z The owner answered T346 today: "Yes, dragging out comes later." So the desktop's design for X11 apps stands, and the first two items start now.
  - They do not need the change in our Flatpak. That third item still waits for T527.
  - The program starts as released. The desktop's patch for dragging into X11 apps follows, with its notice (D423).
- 2026-12-26T11:32Z started
- 2026-12-26T11:32Z Items 1 and 2 (element, units, contract, test) started on base/x11-satellite; item 3 waits.
- 2026-12-26T12:15Z Items 1 and 2 written and tried in a VM (aarch64): X1 to X3 pass in 20 s. The coordinator added one patch (project's change 534, drops into X11 apps): applies on 0.8.3, now being built and tested.
- 2026-12-26T12:48Z Local builds and VM stopped (Mac out of memory). Pushed base/x11-satellite dc0529710 with [image] [aarch64]; the element now runs the project's tests.
- 2026-12-26T13:54Z Run 51953769831 on 6e5423c55 is green: both images, lints, the project's 30 tests in the element, X1 to X3 in G7 (x86_64). Now the drop trial in a VM.
- 2026-12-26T14:31Z Items 1 and 2 ready on base/x11-satellite (run 51953769831 green on 6e5423c55, then a docs-only commit). Drop of a file from a GTK 3 Wayland window into a GTK 3 X11 window works, also through the file-transfer portal type. VM removed. Item 3 waits; two outside readings still due before merge.
- 2026-12-26T14:47Z Read whole by the coordinator: the two unit templates, the check program, the page and the packaging. Both outside readings are running. A full run comes after the joint branch is on main.
- 2026-12-26T15:09Z OS coordinator: both outside readings are in and read. The design holds; review points on the unit, the check program, the contract page and the tests went to its agent as one round of repairs.
- 2026-12-26T15:13Z Review points repaired on base/x11-satellite (local, joint-1 merged in, not pushed). X1 to X3, extended, pass in a VM (aarch64). Waits for the joint branch to land and a full run.
- 2026-12-26T15:14Z OS coordinator: the repairs of both outside readings are read and accepted (074e2ff11, not pushed). New with them: an app's server used to end as failed at every ordinary stop, which the test had hidden; it ends cleanly now.
  - X1 to X3 pass in a virtual machine on the Mac with these parts laid over an older image. Next is the full run, after the joint branch has landed.
- 2026-12-26T16:31Z The satellite's tests are out of the image build (os/tests/satellite-upstream.sh runs them). They show a fault of the program: an X event can stay unhandled until something else wakes it, so a paste from a Wayland app can stall. Not fixed.
- 2026-12-26T17:07Z Paste that could wait: an X event read while the satellite awaited a reply sat in its queue while it slept. Patch 0003 (ours) checks the queue before sleeping; 116 tests pass on arm64 and x86_64, edb78a860 (local).
- 2026-12-26T17:08Z edb78a860 read and accepted: the third patch, by which the companion handles every waiting event before it sleeps. In the second joint branch with the rest of items 1 and 2.
- 2026-12-26T17:54Z All three patches are in the second joint branch. Its image is built with them, and its tests are running.
- 2026-12-26T18:14Z blocked: Finished and accepted. In the joint branch, whose full run is under way (51987783958); closes when that lands.
- 2026-12-26T19:21Z The joint branch's full run is read (51989069045): 316 results, 306 pass, 6 recorded, 4 red, all four in the desktop's test group and all for the checks' own expectations: the sign-in screen's password field, and windows that now come back after a sign-out. The checks are changed to look for exactly that; their group runs once more, then the branch lands.
- 2026-12-26T20:38Z checked: A socket and a service for each app's start, which end with the app's scope, and refuse to start without the compositor's security context
- 2026-12-26T20:38Z checked: Tested on the image: two X11 apps at once see neither each other's windows nor keys, and a killed app leaves no server behind
- 2026-12-26T20:38Z checked: Read by both outside harnesses before it merges
- 2026-12-26T20:38Z On main, in the test images: a server for each X11 app, its socket and its end with the app. Three tests pass on the image. Codex did not read the security parts, Gemini did.
  - It carries three patches of ours or taken from its project, so "unpatched" in the first item no longer holds; they are listed in os/docs/upstream.md.
  - Left: memory and start time on the test PC, and the folder of its sockets on the list of what no app is ever given (after T527).
- 2026-12-26T20:41Z blocked: On main, in the test images. Left: memory and start time on the test PC with the new image, and the folder of its sockets on the list of what no app is ever given, which waits for T527.
- 2026-12-26T20:49Z Kit's own check of two X11 apps on two servers passes against our program, on both kinds of processor: windows, keys, copy and paste (T346, closed). With both on one server it fails, as it should.
  - Still to add to our tests on the image: copy and paste between two apps through the service. Kit's test client on main can do it.
- 2026-12-26T23:08Z Measured on the test PC with the image of today, eight starts in a row. One server's start is not something a person notices, its memory is that of a small app, and each start left nothing behind. The figures are with the coordinator.
- 2026-12-26T23:08Z checked: Memory and start time of one server measured on the lab PC
- 2026-12-26T23:09Z reworded item 1 of 'Done when'; it was: The program is an element of the image, pinned, unpatched, with its licence; its size and what it links are written
- 2026-12-26T23:09Z The program is 5.9 MB and links the C library and the small libraries of the X protocol (xcb), all from the base. Xwayland beside it is 2.6 MB.
- 2026-12-26T23:09Z checked: The program is an element of the image, pinned, with its licence and the few patches the owner allowed (D423); its size and what it links are written
- 2026-12-29T03:19Z Game mode and X11, for the day apps get X11 (asked by the desktop for T1961): the desktop finds the game's own scope by the name, `rouge-x11@K.service` belongs to `app-flatpak-K.scope`.
  - To do then: the game's X server gets the same share of the processor as the game, because it draws for it (`os/files/game-mode/rouge-game`), with a row in the game mode's test.
- 2026-12-29T18:20Z What the last part waited for (T527) has been on main for days; it goes on today. Without it an app that only knows X11, such as VLC from Flathub, opens no window: seen on the test image, and the Flatpak coordinator confirms that VLC asks for nothing else.
- 2026-12-29T18:20Z started
- 2026-12-29T18:21Z Flatpak's part (item 3) started on base/x11-flatpak.
- 2026-12-29T18:35Z Flatpak patch 0020 written and building in a hosted trial; it gives each start its own X server and never the caller's. Test F34/F35 written.
- 2026-12-29T18:52Z unblocked
- 2026-12-29T19:47Z Flatpak's part is on base/x11-flatpak (f727c68883): a hosted trial passes all its rows and they fail without it; VLC plays a clip in a window. Left: two outside readings, then a full run.
- 2026-12-29T19:47Z Coordinator: an app that knows only X11 opens its window. VLC from Flathub plays a film on the desktop, seen on a picture.
  - Our Flatpak starts a server of its own for each such app, and never gives it another one's.
  - 27 of 27 checks pass on a virtual machine; without the change 13 of them fail.
  - Before it lands: both outside readings, then a full run. Sound and a real graphics card were not tried.
- 2026-12-29T21:27Z Coordinator: the review points are repaired and a third trial on the test image is running; it is read when it ends. Then the branch goes into image 31.
- 2026-12-29T21:27Z Coordinator: the third trial is read. An app that may use the graphics card opens as before. One that may not gets no server yet: the second kind of server, new with the review points, does not start. That is repaired and tried again before the branch goes anywhere.
- 2026-12-29T22:16Z Review points repaired on the branch. A trial on a virtual machine passes all rows but four about an app's helper sandbox, where the test found no helper to look at; that is being looked into.
- 2026-12-29T22:24Z The helper-sandbox rows are still open: an app's helper sandbox ends at once on a test machine, with the system's own Flatpak too, and the reason is not found yet. Everything else passes on the virtual machine; a video player that needs X11 opens and plays.
- 2026-12-29T22:25Z Looking at why a sub-sandbox asked of the portal ends at once in the trial: the child's own words first.
- 2026-12-29T22:25Z Coordinator: the repairs after the readings are read and accepted. The second kind of server, for an app that is not given the graphics card, did not start because a library of another maker ended it when there is no card; it reads only the common one now, and starts. A no to X11 now also means a no to its fallback.
  - VLC opens and plays, and its title reaches the compositor. Open: four checks of a sandbox that an app starts inside its own. They are red with the image's own Flatpak too; the cause is being looked for.
- 2026-12-29T22:51Z Cause found (gh-52629778450): the portal does its part. The test's own gdbus call put other bytes on the bus for the long command word, so the child ran an empty python and ended with status 0. The test now sends the command byte by byte.
- 2026-12-29T22:55Z The whole trial of F35 and F36 runs again with the repaired call (gh-52631807771), with a Flatpak broken on purpose for the rows about sub-sandboxes.
- 2026-12-29T23:52Z Whole trial of F35 and F36 passes on x86_64 (gh-52637126803, 55 of 55); the three copy rows are seen red with a Flatpak broken on purpose. One row, the sub-sandbox of an app x11 was taken from, has not been seen red yet.
- 2026-12-29T23:53Z The sub-sandbox rows are explained and green: the test sent the portal other bytes than it meant to, the portal and our Flatpak do their part. The whole trial is green on x86_64 (55 checks). Accepted for image 31. Not tried: aarch64, a computer with a graphics card.
- 2026-12-30T01:33Z The base's half is finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:13Z Nothing left to build: it is in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:53Z assigned: os-coordinator
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:39Z checked: Our Flatpak gives an app that may use X11 its own server's socket and no other; an app that may not gets none
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). Seen on the test PC: Affinity, which needs X11, opens and is drawn; Minecraft, whose package does not ask for X11, gets no X11 server.
