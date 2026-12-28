---
id: T1656
title: Web view: the research before the browser work
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-27T12:51Z
---

## Goal

The framework's web view becomes a standard component that an app can use and that our browser is built on.

The owner, 2026-12-26: "I think we'll need to soon start the browser work. Let's make sure to start research into the standard webview component work (since that's what we'll use for the browser)."

What is settled (D69, and section 14 of specs/13-app-framework.md):

- The engine is Chromium on every platform. Its picture is a texture in our own scene, so that corners, menus above it and motion work as everywhere else.
- The browser is built on our own embedding of Chromium. Extensions, the developer tools and the download itself come from the engine. Profiles, sync and the interface are ours.
- A first proof draws pages on macOS with prebuilt binaries (kit/docs/web-view.md). Linux has never been tried.

What is open is split in three: the component itself, the embedding, and the way of a frame on our system. Each is a task under this one.

## Choice

Web pages inside apps: five choices before we build the web view. I suggest yes to all five.

- **Signing in with Google, Apple and others:** the app sends people to their browser, and they come back signed in. Google requires this. It costs a short trip out of the app.
- **Links:** any app may open a web link in the browser, but only right after a press in that app.
- **Camera, microphone, location, notifications and screen:** a page inside an app cannot use them at first. A video call inside such a page will not work yet.
- **Saved passwords and passkeys:** only the browser fills them in. In an app you type the password yourself.
- **Memory:** each app with a page open uses 220 to 310 MB more, and gives it back soon after its last page closes. One engine shared by all apps would save about 1 GB with five such apps open. But one crash would then stop the pages in all of them, and one program would hold the sign-ins of every app.

These are about ordinary apps. The browser itself gets its own choices later.

Not needed yet: where we build the engine and what that costs. I will ask before anything is rented or bought.

1. Yes to all five
2. Yes, except the ones I name in my answer
3. Explain more before I choose

Lean: 1

## Answer

- 2026-12-27T12:48Z option 2: Yes, except the ones I name in my answer; Cam, mic, etc. will be needed for our own Browser on launch. For other apps, we can figure out the API later if complicated.

## Done when

- [x] Three pages are read by the coordinator and on main: what a developer writes, how the engine is embedded and built, and the way of a frame on our own system
- [x] The plan is in order in specs/kit-plan.md: what is built first, by whom, and what it needs from the base system and the apps
- [x] The questions that are the owner's are in their inbox, in plain words, each with a recommendation

## Log

- 2026-12-26T13:14Z The owner, 2026-12-26, on how it is delivered: "We'll probably want the webview component to be it's own flatpak base package that kit can then depend on for webview, and the browser through its kit package pick up the latest version."
  - The system's part of it is T1662.
- 2026-12-26T13:15Z The owner, 2026-12-26, on where the engine is built:
  - “If we need to at some point fork Chromium, we'll need a different machine to do it. We won't be doing full Chromium builds from scratch on this machine.”
  - The research uses ready-made binaries only. What a separate build machine must be and costs is part of T1659.
- 2026-12-26T13:15Z started
- 2026-12-26T13:15Z The owner to the OS coordinator, 2026-12-26, on how it is delivered:
  - “We'll probably want the webview component to be it's own flatpak base package that kit can then depend on for webview, and the browser through its kit package pick up the latest version.”
  - This is the direction for the three pages. OS's part is T1662.
- 2026-12-26T13:22Z The first page is written (T1658): what a developer writes. Read by the coordinator, with five changes asked. Its four questions for the owner wait for the other two pages.
- 2026-12-26T14:05Z asked: Web pages inside apps: five choices before we build the web view. I suggest yes to all five. - **Signing in with Google, Apple and others:** the app sends people to their browser, and they come back signed in. Google requires this. It costs a short trip out of the app. - **Links:** any app may open a web link in the browser, but only right after a press in that app. - **Camera, microphone, location, notifications and screen:** a page inside an app cannot use them at first. A video call inside such a page will not work yet. - **Saved passwords and passkeys:** only the browser fills them in. In an app you type the password yourself. - **Memory:** each app with a page open uses 220 to 310 MB more, and gives it back soon after its last page closes. One engine shared by all apps would save about 1 GB with five such apps open. But one crash would then stop the pages in all of them, and one program would hold the sign-ins of every app. These are about ordinary apps. The browser itself gets its own choices later. Not needed yet: where we build the engine and what that costs. I will ask before anything is rented or bought. (1: Yes to all five; 2: Yes, except the ones I name in my answer; 3: Explain more before I choose)
- 2026-12-26T14:08Z The sandbox trial (T1674, T1676) is answered on x86_64: all six steps pass on our image with no permission added, and the stricter way held in 14 of 14 tries of our probe. Left: the image with 16 KiB memory pages, and Chromium's own page processes in the stricter way, which needs a change to Chromium.
  - The three pages are read and accepted; they go on main together today.
  - The five choices for ordinary apps are in the owner's inbox. The later ones (where the engine is built, the channel, repairs, restarts, codecs, Google's services, the browser and the person's files) are asked when each is due.
- 2026-12-26T14:32Z checked: Three pages are read by the coordinator and on main: what a developer writes, how the engine is embedded and built, and the way of a frame on our own system
- 2026-12-26T14:32Z checked: The plan is in order in specs/kit-plan.md: what is built first, by whom, and what it needs from the base system and the apps
- 2026-12-26T14:32Z checked: The questions that are the owner's are in their inbox, in plain words, each with a recommendation
- 2026-12-26T14:32Z The three pages and the sandbox's trial program are on main (fd232c3db). The plan is in specs/kit-plan.md.
  - Open here: the owner's answer to the five choices. The decision record on how the engine is delivered follows it.
- 2026-12-27T12:48Z answered: option 2 (Yes, except the ones I name in my answer); Cam, mic, etc. will be needed for our own Browser on launch. For other apps, we can figure out the API later if complicated.
- 2026-12-27T12:51Z done

## Result

The five choices are answered and recorded (D255, on main as 5a3669ffa).

- Yes to four: outside sign-ins in the browser, web links after a press, saved passwords in the browser alone, an engine for each app.
- The camera, the microphone, the location, notifications and the screen: our browser has them from its first release. For other apps that is designed later.

The research is done with that. The next step is the engine in a program of its own.
