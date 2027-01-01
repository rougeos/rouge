---
id: T2866
title: Image: Terminal is an app of the image
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T11:09Z
parent: T507
---

## Goal

Terminal (com.rougeos.Terminal, apps/terminal) comes with the test and development images as a sandboxed app, on both processors, so that a person opens it from the launcher and works in a development environment.

It is on the way to working on an M1 laptop with this system. Its design is approved (T507), and Apps connects the real app now.

The base's parts are on main: the terminal engine in the framework (T2811) and the one socket to the sessions of the environments, for Terminal alone (T2722). The package itself is missing.

It is built like Notes (T2853) and Software: from the image's own pinned desktop, with its rights checked line by line. It gets a window, the graphics card and the sessions' socket. No shell of the host, no network, no folders of the person.

## Done when

- [ ] The test image builds Terminal from the same revision as its framework, and refuses a right that is not on its list, on arm64 and x86_64
- [ ] Opened from the launcher on an image, it attaches to a session of an environment: a typed command is answered, the window's size reaches the program, and the session goes on after the window is closed and is there when it is opened again
- [ ] Another app does not get the socket, with the real Terminal installed beside it (T2722)
- [ ] Seen on an arm64 image, and then on the M1

## Log

- 2026-12-31T05:14Z From Apps: no right beyond a window, the graphics card and the sessions' socket. Terminal opens environments that are there, and starts one that has no session when the person asks for it. The branch and the names for a test follow once the real app is checked.
- 2026-12-31T05:17Z Coordinator: the first package needs the shared tabs of the framework (T2814), which come with the desktop's 85th or 86th build. The package goes into the image that takes that build. An empty account is sent to Settings, where the switch of development mode is being built (T2868).
- 2026-12-31T05:26Z started
- 2026-12-31T05:29Z Coordinator: the app's own checks passed on x86_64 and arm64 at the commit that the package is tried with, against a stand-in for the sessions. The test on the image will be the first against the real service.
- 2026-12-31T05:30Z Package, rights list and the launcher test written on a branch; the rights check refuses each added right. The app's source waits for its commit on main, so the image is not built yet.
- 2026-12-31T05:32Z A trial commit on top moves the desktop's revision to Apps' branch; neither is pushed or built. The test opens Terminal with and without an environment and has not run on an image yet.
- 2026-12-31T05:32Z Coordinator: the package and its test are read. Terminal gets a window, the graphics card and the sessions' socket to read, and nothing else; the build stops at any other right. The test opens it with no environment, then types into a real shell, makes the window smaller, closes it, finds the same shell again, and shows that another app does not get the socket. Nothing has run on an image yet: the first run starts when image 35 is built, and covers Notes (T2853) too.
- 2026-12-31T05:50Z Coordinator: the first run on an image has started, together with the first environment (T2867) and Notes (T2853).
- 2026-12-31T07:01Z The trial image with Terminal did not build: two words of the temporary tab strip (Close Tab, New Tab) have no translations, and the build refuses that. Nothing about Terminal was judged. A new source commit is asked for.
- 2026-12-31T07:06Z The trial image is being built again, with the missing translations (52920740012).
- 2026-12-31T08:41Z Coordinator: the trial of image 36 is through, and only the row of the play set is red (run 52920740012).
  - The pictures show Terminal opening from the image, and a shell in a real development environment. Notes writes a note, closes and shows it again.
  - The red comes from two faults of the test: it counted one session as two screens, and it wrote its second app where a person may not write. Both are repaired.
  - The row runs again on the same image. Until it is green, a typed command, a resize, coming back to the same shell and the closed socket are not shown.
- 2026-12-31T09:15Z Coordinator: the repeat of the Terminal check (run 52933171931): a command typed into the shell is answered on the screen. Two more faults of the test itself stopped the rest, and are repaired; it runs a third time.
  - It pressed one point outside the rounded corner of the window, where nothing can be taken, by the rule for window edges.
  - The second app comes from nobody the system knows, so its start waited for the answer of the person. The test now says yes, and the app must not get the connection of Terminal even so.
- 2026-12-31T09:49Z Coordinator: Terminal in the image passes its whole check on x86_64 (run 52937945187, 21 of 21 rows green).
  - A typed command is answered on the screen; the shell learns the new size when the window is resized (30x110, then 22x87).
  - Closed and opened again, it is the same shell with its variable still there.
  - Seen in the picture and not checked by the test: after the resize some prompts stand far to the right, with a gap between the lines. Told to the apps coordinator.
  - Next: the same on arm64, then image 36.
- 2026-12-31T10:25Z Coordinator: the system half of image 36 is put together and passes the source checks. In it: Terminal, Notes, the first dev environment, dictation and the repairs of the last days.
  - It waits for the base move to land and for the desktop's commit with Terminal.
- 2026-12-31T11:09Z The trial image with Terminal and Notes checked on arm64 in a virtual machine: the play set and all 20 groups with it pass, 92 of 92 checks of the desktop part.
  - Seen in the pictures: both apps in the dock, Terminal with and without an environment, its session back after it is closed and opened, and a note kept after Notes is closed.
  - Still to come with image 37: lines of an older session come back in the wrong places after the window was resized (T2917, T2918).
