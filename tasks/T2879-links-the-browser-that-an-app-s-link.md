---
id: T2879
title: Links: the browser that an app's link opens comes to the front
status: in-progress
owner: t2879-link-front
area: kit
created: 2026-12-31
updated: 2026-12-31T07:14Z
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
