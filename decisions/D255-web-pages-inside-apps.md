---
id: D255
title: A web page inside an app does less than one in the browser
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D473]
refines: [D69, D234, D240]
specs:
  - specs/13-app-framework.md
---

# D255: A web page inside an app does less than one in the browser

An app can show web pages with the framework's web view. People sign in with Google, Apple and others in their browser, never in a page inside an app. Every app may open a web link in the browser, only right after a press in that app. Only the browser fills in saved passwords and passkeys. Each app with a page open runs an engine of its own.

The camera, the microphone, the location, notifications and the screen: our browser has them from its first release. A page inside any other app does not have them at first; how it could get them is designed later.

**Status:** decided by the owner on 2026-12-27, in task T1656. None of it is built. A first proof draws pages on macOS and on Linux.

## Context

The framework ships a web view built on Chromium, and our browser is built on the same one ([D69](D069-a-chromium-web-view-in-the-framework-and-a-browser-built-on-it.md)). Before it is built, five things about ordinary apps had to be settled, since they decide what the interface offers and how the engine is delivered. The research behind them is in three pages, linked below.

## The five choices

1. **Signing in with an outside provider.** In the person's browser, which leads back to the app; or in a page inside the app. Google refuses the second.
2. **Opening a web link in the browser.** Any app, right after a press; or an app asks first; or not at all.
3. **Camera, microphone, location, notifications and the screen.** Recommended: not in the first version for a page inside an app. The browser was to get its own choices later.
4. **Saved passwords and passkeys.** Filled in by the browser alone, or by the page in any app too.
5. **Memory.** An engine for each app, at 220 to 310 MB for each app with a page open; or one engine that all apps share, which saves about 1 GB with five such apps open.

## The owner's answer

The question recommended yes to all five. The owner answered "Yes, except the ones I name in my answer", and wrote:

> Cam, mic, etc. will be needed for our own Browser on launch. For other apps, we can figure out the API later if complicated.

So 1, 2, 4 and 5 are as recommended. The third is changed: the browser has all of it at its first release, and for other apps it is a matter of time and not of principle.

## Why

The owner gave no reasons for the four. What the question and the three pages said for them:

- **Sign-in in the browser** is the standard way, Google requires it, and the app never sees what the person types there.
- **A link after a press,** as an app may already open a page of Settings ([D234](D234-an-app-invites-to-a-page-of-settings.md)). Without one, an app could put a page in front of the person at any moment.
- **Passwords in the browser alone:** an app and its engine share one sandbox, so a password filled into a page there is within the app's reach.
- **An engine for each app:** a shared one would stop the pages of all apps in one crash, would hold every app's sign-ins in one program, and would have permissions that are no longer each app's own.

For the third, the owner's reason is that a browser without them is not ready to launch.

## What it costs, and what follows

- **The interface has these requests from the start,** as a question that names the site, since the browser is built on the same web view. In any other app it is refused at first, without a question.
- **A video call in a page inside an app does not work yet.** The app can open the call in the browser.
- **The system's part comes before the browser's first release:** an app in a sandbox reaches the camera, the microphone, the location and the screen only through the system, which asks the person and shows when they are in use ([D87](D087-camera-and-microphone-use-is-always-shown.md)).
- **Signing in is a short trip out of the app,** needs a browser to be there, and a way back to the app that we build.
- **The link:** an app can put anything into the address it opens, and the person sees the address only as the page loads. This is about web links alone. Links to other programs, such as a mail address, are not covered.
- **In an app's own sign-in form, the person types the password.**
- **About 1 GB more memory** than a shared engine with five such apps open. The engine ends soon after an app's last page closes.

## Open

- What a page inside an ordinary app may use of the camera and the rest, and how it asks.
- The later questions of the engine: where it is built, how repairs go out, video formats, and which of the person's files the browser sees. Each is asked when it is due.

## Links

- [web-view-component.md](../kit/docs/proposals/web-view-component.md): what a developer writes
- [web-view-engine.md](../kit/docs/proposals/web-view-engine.md): the engine, its sandbox and its delivery
- [web-view-frames.md](../kit/docs/proposals/web-view-frames.md): how a page's pictures reach the screen
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 14
