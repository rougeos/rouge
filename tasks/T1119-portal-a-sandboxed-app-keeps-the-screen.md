---
id: T1119
title: Portal: a sandboxed app keeps the screen on through the portal's Inhibit
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-23
updated: 2026-12-24T00:26Z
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
