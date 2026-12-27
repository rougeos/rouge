---
id: D69
title: The framework ships a Chromium-based web view, and our browser is built on it
status: decided
date: 2026-12-15
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D544, D255, D445]
specs:
  - specs/13-app-framework.md
  - specs/00-vision.md
---

# D69: The framework ships a Chromium-based web view, and our browser is built on it

The app framework includes a web view component backed by Chromium, on every platform the framework targets. We will build a browser with it, in the manner of the Arc browser, for our OS and for macOS and Windows.

**Status:** decided on 2026-12-15 by the owner, as a long-term direction. How Chromium is embedded is open (Q84).

## Context

The framework draws its own interface with a native renderer (D58) and does not use a web engine for apps. An operating system still needs a browser, and apps need to show web content (sign-in pages, documentation, embedded sites). The owner raised it while the first components were being built: "We'll need to build a browser, and I'll want it to be Chromium based. So I want to make sure we have a plan to embed Chromium views into an app if needed", and then: "I think we should ship a Chromium based webview as part of kit, which we'll use to build an Arc replacement browser for both the new OS and macOS/Windows."

What the renderer offers today, read from its source: no web view of its own. It can place a native view owned by the app inside its layout: an `NSView` on macOS and a child window on Windows (its documentation names the system web views as examples), and on Linux an X11 child window or a Wayland subsurface, the latter only for content drawn on the app's own Wayland connection, hidden whenever it is partly clipped or covered. It has no interface for showing frames produced by another process as a texture.

## Options considered

- **The system's web view on each platform** (WKWebView, WebView2, WebKitGTK). Three engines with three behaviours, and no engine of ours on our own OS. Not what the owner asked for.
- **A Chromium-based web view shipped with the framework (chosen).** One engine everywhere.
- **A browser that is a separate product on its own stack** (a Chromium fork with its own interface toolkit, as most Chromium-based browsers are). Not chosen: the owner wants the browser built with the framework, which also forces the web view to be good enough for the hardest app that will use it.

## Why

The owner's choice, for the reasons in their words above: the browser must be Chromium-based, and it should be built with our own framework on all three platforms. A reason the owner gave earlier the same day for looking at Chromium at all: "the web platform is extremely rich in terms of what it let's people do".

## Costs and accepted consequences

- A browser engine becomes something we build, ship and update: on our OS as a BuildStream element built from source (a build of many hours, and security updates every few weeks that must reach users quickly), on macOS and Windows inside the framework's distribution. Its size is counted once on our OS if apps share it.
- Windows becomes a real target of the framework for the browser (D50 named macOS and Windows as wanted, not yet scheduled).
- The renderer needs work for it: compositing web content inside our own interface with correct clipping, rounded corners, overlays above it and smooth resizing, plus input, text input methods, accessibility and drag and drop passed across. On our OS the compositor is ours and can help; on macOS and Windows it cannot.
- A browser needs far more than a view: tabs across processes, profiles, extensions, downloads, permissions, protected media, sync, developer tools. Which of those come from the embedding layer and which we write is part of Q84.
- This sits beside Q83 (whether a shared Chromium could also run apps): the same engine, shipped once, could serve both.

## Refinement, 2026-12-15: off-screen rendering into a texture, and what the browser needs from the engine

Shown four ways to embed Chromium (spec 13, section 14), the owner chose the first: "Yeah option 1 sounds like the only way." Chromium draws the page off screen and hands our renderer a texture, which is composited as an ordinary element of our interface on every platform. The other ways are not pursued for now; the compositor-stitched surface remains a possible fast path on our OS later.

The owner also set what the browser needs from the engine and what we write ourselves:

| Feature | Owner's requirement |
| --- | --- |
| Extensions | "we need Chromium support for that": the engine's own extension support |
| Profiles | "we'll implement ourselves" |
| Downloads | "we'll implement the UI, but browser support for the download itself would be nice" |
| Protected media | "yes, we need full Netflix compat" |
| Sync | "we'll implement ourselves" |
| Developer tools | "we need the Chrome dev tools" |

Not yet established, and the first things to verify (Q84): whether the Chromium Embedded Framework provides extensions, protected media and the Chrome developer tools together with off-screen rendering into a shared texture on all three platforms; what licensing protected media requires of a browser vendor; and what playback quality a Linux browser can get. If the Embedded Framework cannot provide these together, the same choice (a texture composited by our renderer) would need our own embedding of Chromium, which is the costliest path.

## Refinement, 2026-12-15: if the Embedded Framework falls short, our own embedding

The owner, before the desk study reported: "If CEF is not an option for what we want, we'll do option 4", and: "I want no compromise in user experience." So the requirements above are not traded against the cost of the embedding: if the Chromium Embedded Framework cannot provide them with off-screen rendering, we embed Chromium ourselves and still composite its output as a texture in our own scene.

The desk study then found that the stock Embedded Framework does not provide Chrome's extension support together with off-screen rendering (verified from its documentation; one workaround is untested). Unless a short proof finds otherwise, the browser is therefore built on our own embedding of Chromium's `chrome/` layer. Accepted with that: a patch set carried across every Chromium release, by a team whose size others put at one to two weeks of work per upgrade on the eight-week branch and far more to follow every release; and a commercial step for protected media on macOS and Windows (signing).

One limit is not ours to remove: the resolution streaming services grant. Netflix serves Linux browsers 1080p at most, and its 4K path on Windows cannot pass through a texture (spec 13, section 14; D145 and Q143).

## Refinement, 2026-12-15: the browser is built on our own embedding

Shown the desk study's finding, the owner: "I'm fine with option 4." The browser is built on our own embedding of Chromium, without first testing whether the Embedded Framework could be made to work. Protected-media signing and licensing are set aside for now ("Widevine: table for now"). The first thing to prove is the part every path shares: "let's make sure we can draw frames in Rune coming from Chromium."

## Refinement, 2026-12-15: no web apps as a kind of app, for now

Q83 asked whether a Chromium loaded once by the OS could also be a runtime for apps written in HTML and React. The owner's answer: "No Chromium apps for now. We just want a web view so that we can implement a browser or for some apps that may need a web view." The evaluation stays in spec 02 section 10.31 in case the question returns.

## Refinement, 2026-12-17: a choice of two layouts

The owner, listing the starting apps ([D92](D092-the-starting-set-of-first-party-apps.md)): "Web browser. Based on the Chromium webview. With a choice of Arc style layout of Chrome style layout." So the browser is not only "in the manner of Arc": the user chooses between a layout in Arc's style and one in Chrome's.

## Supersedes and superseded by

Nothing. Does not change D58: apps are still drawn by the native renderer.

## Where the detail lives

[D544](D544-standalone-apps.md) names the browser Cosmos and confirms standalone distribution.
[D255](D255-web-pages-inside-apps.md) says what a page inside an ordinary app may do, and what the browser has from its first release.

- [specs/13-app-framework.md](../specs/13-app-framework.md), section 14
