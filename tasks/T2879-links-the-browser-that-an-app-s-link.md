---
id: T2879
title: Links: the browser that an app's link opens comes to the front
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:22Z
parent: T2812
---

## Goal

On the test PC with image 34 (desktop 83), Log in in Affinity opens the maker's page in Chromium. The browser's window comes up behind Affinity, beside which it can be seen, and Affinity keeps the keyboard. It is the same with the browser closed before and with it already open.

On macOS the browser comes to the front with the keyboard, since the person asked for the page by a press.

Chromium runs there as an X11 program, and Affinity is a Windows program. Whether a Wayland browser behaves the same was not tried. The link went the way of T2812: the app's xdg-open asks and ends at once.

## Done when

- [ ] A press on a link in an app brings the browser's window to the front with the keyboard, for a browser that was closed and for one that was open
- [ ] Without a press nothing comes to the front
- [ ] Checked with Affinity on the test PC

## Log

- 2026-12-31T07:09Z assigned: t2879-link-front
- 2026-12-31T07:14Z started
- 2026-12-31T07:14Z Where the press is lost, from the sources: the X11 bridge reads the token only from the browser's /proc environment, which its unit's own PID numbers hide, never reads the start-up id, and asks for a running window with an old press of its own. Written: the portal tells the compositor which app the link goes to, and that app's window comes forward. Next: hosted builds and checks.
- 2026-12-31T08:12Z Repair on kit/t2879-link-front (d444103e6e), in the compositor and the portal only: the portal says which app the link goes to, and that app's window comes forward by the press's own rules.
  - Cause, shown with the image's bridge: in PID numbers of its own it cannot read the browser's token, and the browser stays behind.
  - Checks: desktop run 52927413766 green (arm64); the compositor step also on hosted x86_64, green with the repair and red without it. The portal's whole-way step run by hand on arm64, green.
  - Left: land, then Log in with Affinity on the test PC. Not tried with a real Chromium.
- 2026-12-31T08:54Z A browser that puts the link in a window other than the one we brought forward: the window it names with the press's token, or its new one, now wins, once. Head 794057bfc6. Desktop run 52933464607 green; the new cases also on hosted x86_64. Next: the two outside readings.
- 2026-12-31T09:00Z The first of two outside readings is in. It found cases where the browser's window still stays behind after a link is pressed; the coordinator checked them against the code and they go to the agent, each as a check that fails first.
  - Among them: a browser that still runs with no window open, a browser started from the dock and closed before, and a browser that shows a startup window before the page's own.
  - The second reading is still running. The change is read again after the repairs, and does not land before that.
- 2026-12-31T09:04Z The second outside reading is in. It confirms the first one's main faults and adds some, all in which window comes forward; the agent repairs them. The three notes that the desktop kept about one link become one, since most of the faults came from their not agreeing. A second round of reading follows.
- 2026-12-31T09:38Z Second round after the outside readings, at ed2e7535c8: the compositor keeps one note of the last link; its app's window now comes forward also after an earlier start from the desktop, while it is not yet known who started it, after a late answer of the portal, and after the guessed window closed; a later window of the app opens where the person is; a second screen is left as it is; the portal takes the app's id from the entry. New cases in test/steps/link_front.py, red before. Full runs still going.
- 2026-12-31T09:43Z Full runs green on kit/t2879-link-front: compositor unit tests (812), link_front with the older press, minimizing and desktop-start checks and the portal's unit tests on arm64 and x86_64; the desktop workflow on arm64; the portal's whole way and the X11 check in a build machine. A new outside-reading prompt is ready for the coordinator.
- 2026-12-31T09:44Z The repairs after the first outside readings are in (ed2e7535c8) and green. The second outside reading runs now, by three readers.
- 2026-12-31T09:44Z An open point settled: Flatpak always writes the app's own id into its entry itself, over whatever the app put there, so an app cannot pass for another one that way.
- 2026-12-31T09:57Z The second outside reading is in, by three readers. None found a way for another app to use this by itself. Seven repairs, most of them for rare cases in which the wrong window comes, or none: they are being made, with a check for each. It joins the 86th build after that.
- 2026-12-31T10:28Z Second outside round: seven repairs are in on kit/t2879-link-front, merged with kit/joint-85.
  - The window that the app names now comes also after a minimized guess of another desktop, with a token that names the app, and after a first try that failed.
  - A first window that has the keyboard by itself moves a waiting link on; a window of the last session takes it only where the link was pressed.
  - The portal reads the entry that is started and believes it only where Flatpak or the image wrote it.
  - The new checks were red on the head before and pass now locally. Hosted builds on both processors and the desktop run with x86_64 are going.
- 2026-12-31T11:11Z Seven repairs done on kit/t2879-link-front at 5a02fa75bd.
  - The desktop run with x86_64 passed (52952472044); hosted builds and tests passed on both processors.
  - The text for one more outside reading is ready in the worktree. Not tried on the test PC. Waiting for the coordinator.
- 2026-12-31T11:21Z The third outside reading is in. It found no broken rule in what it was shown.
  - One gap to repair: a browser's window that comes back on another desktop neither comes forward nor asks for attention after a click on a link.
  - The smaller points, and three that OS wants confirmed, are with the agent. It joins the 86th build after that.
- 2026-12-31T11:51Z OS's three points are being confirmed. Hosted builds on both processors are going.
- 2026-12-31T12:21Z OS's three points are being confirmed. The desktop run with x86_64 passed at the branch head (52961652696). Waiting for the coordinator.
- 2026-12-31T12:22Z Read and joined into the desktop's 86th build. After a click on a link, the window of the app that gets it comes in front with the keyboard, once, also when the app has to start first. Green on both processors.
  - Not tried yet: a real browser on the test PC. That comes with the image that has build 86.
- 2026-12-31T12:22Z assigned: kit-coordinator
