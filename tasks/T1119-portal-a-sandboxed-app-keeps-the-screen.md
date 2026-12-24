---
id: T1119
title: Portal: a sandboxed app keeps the screen on through the portal's Inhibit
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-24T01:42Z
blocked: The coordinator reads the design page before any code is written
parent: T340
---

## Goal

A sandboxed app, or a browser, asks the desktop portal to keep the screen on (`Inhibit`, the flag "idle"), and the desktop treats it as it treats the compositor's own request.

The rule is the owner's (D241): "Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it."

- The portal's word reaches the compositor's own list, under the right app's id.
- It ends with the request, with the app's connection and with the app's last visible window.
- Sign-out and switching user belong to T858 and T859. Here they are answered as not held.
- A page comes first, then the code.

## Done when

- [ ] A page of one or two screens in desktop/portal/docs, read by the kit coordinator before the code
- [ ] The request holds only while a window of that app is seen, and ends with the request, the app's connection and its last visible window
- [ ] The menu bar's list names the right app, and stopping it there holds for the portal's request too
- [ ] The bounds: how many at once for one app, and a request that never closes
- [ ] Sign-out and switching user are answered as not held, and the page says so
- [ ] Measured: what browsers and a video player really send, the older screen saver name included
- [ ] Both outside readers on the code before it lands

## Log

- 2026-12-24T00:04Z - Read: how the portal's front end passes an app's Inhibit on (1.22.1 of the image and 1.22.2), and how Firefox, Chromium, WebKit, GTK, SDL and VLC choose their way to ask.
  - Seen in Firefox's source: it tries the portal before the window's own request, so naming the portal moves Firefox to it.
  - Started a trial on a hosted runner (branch kit/t1119-trial, never to land): seven store apps in their sandboxes, with every way they ask written down. Run gh-51469476095.
- 2026-12-24T00:26Z - First measurement (run gh-51470213974, arm64, each app in its real sandbox, a stand-in in the place of our service).
  - Firefox 162 and Chromium 159 ask the portal: 'idle' for a video with sound, 'suspend' beside it for the sound. Two requests at once at the most, and both are ended at a pause, when another tab covers the video, and when the app is ended by force.
  - No app names its window. Firefox writes its own name there, the others nothing: so the request can only be tied to the app, not to one of its windows.
  - mpv asks with its window only. Haruna knows the older screen saver name alone. VLC does not start: its package is made for X11 only.
  - Two answers of this run do not count: Epiphany asked nothing because my clip was a loop, and Chromium made no request with its window because my seat had no keyboard. Both repaired; runs gh-51472940017 and gh-51472954666.
- 2026-12-24T00:56Z Two more jobs read (gh-51472940017 and gh-51472954666): the same apps with no portal for it, with one that refuses, and with the older name beside it
  - Correction: Epiphany's rows say nothing, in all four modes. Its video never played (its page says NotSupportedError). My earlier word that the looping clip was why is wrong. What it asks for is known from its source only.
  - Firefox: with no Inhibit in the portal it uses its window's own request. As soon as the portal has it, it uses the portal alone, also when the portal refuses. So the portal's half must do all that the window's request does today.
  - Chromium: asks through the portal and on its window at once. A refused request is never closed by it: eight stood open until it ended.
  - Showtime: the first play goes through the portal, after a pause through its window.
  - Haruna: only the older screen saver name. With nobody there it keeps nothing.
  - Firefox and Chromium ask the same with and without the older name: for them it is not needed.
- 2026-12-24T01:01Z The design page is written and pushed: desktop/portal/docs/screen-on.md on kit/t1119-portal-awake (4919c6b85), for the coordinator to read before any code
  - Its first screen has the essence, the rest is for the readers of the code.
  - Proposed: only 'idle' is held; 64 requests an app; the older screen saver name left out for now (of the players tried, Haruna alone needs it).
  - Two questions for the owner are in its section 10: may music hold off sleep, and the older name.
  - Not known: what Epiphany sends (its player did not take the trial's clip) and VLC (its package is for X11 only).
- 2026-12-24T01:01Z blocked: The coordinator reads the design page before any code is written
- 2026-12-24T01:22Z The design page (desktop/portal/docs/screen-on.md on kit/t1119-portal-awake) is read and accepted by the coordinator, with one addition: what happens when the compositor restarts while requests are open. The older bus name stays out for now, the coordinator's decision. The question on music and sleep waits until something puts the machine to sleep by itself.
- 2026-12-24T01:23Z started: The coordinator read the design page (4919c6b85): build it as written. The older name stays out. To add: what happens when the compositor restarts while requests are open. T761 comes first.
- 2026-12-24T01:42Z The first cut of the code is written, on kit/t1119-portal-awake (154e14c12)
  - The compositor: a small protocol of ours, rouge_awake_v1, by which the portal's service names the apps that ask. It counts while any window of that app is seen, with the same list and the same stop as before. Not offered to apps in a sandbox.
  - The service: takes a request at once, follows the app's own connection to the bus, and ends the request with it. An app that is gone before its request arrives is found gone.
  - When the compositor goes, the requests stay: the service connects again while an app asks, and says its list again. Its name is asked of the person's service manager each time, for the service may be older than the session.
  - The service builds, its clippy is clean and its unit tests pass (first cut). The checks of both parts run now, for the first time. Not yet ready for the outside readers.
