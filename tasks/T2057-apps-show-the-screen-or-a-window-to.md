---
id: T2057
title: Apps: show the screen or a window to others, picked by the person
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T12:51Z
parent: T1733
---

## Goal

An app in a sandbox can show the screen or one window to others, in a video call for example. The person picks what is shown, each time. Our browser needs this at its first release (D255, the owner on 2026-12-27).

No app can do it today. The screenshot tool (T065) belongs to the desktop and does not cover it.

- The desktop draws the choice and the sign that something is being shown, with a way to stop it. The compositor gives the picture. Both are Kit's.
- The base's part is the request, the way the picture reaches the app, and that no app gets one without the choice.
- First a page, agreed with Kit.

## Done when

- [ ] A page agreed with Kit says who draws the choice, who gives the picture and how it reaches the app
- [ ] A sandboxed app shows one window to another computer after the person picked it, and nothing without that
