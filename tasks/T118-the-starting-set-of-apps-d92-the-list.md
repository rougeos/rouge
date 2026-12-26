---
id: T118
title: The starting set of apps (D92): the list, for the apps coordinator
status: done
owner: apps coordinator
area: apps
created: 2026-12-18
updated: 2026-12-24T05:07Z
---

## Goal

For when the owner starts the apps coordinator, once the UI framework is more fleshed out; nothing to start now.

The owner's list of 2026-12-17 is recorded in D92 and specs/17-first-party-apps.md:
- Files (with Quick Look and Preview),
- Settings (with an accounts section that populates several apps),
- a web browser on the Chromium web view with an Arc-style or a Chrome-style layout,
- Mail and Calendar,
- Messages,
- Photos,
- Notes,
- a video player for local files,
- a simple passwords manager with access for agents;
- music undecided.

Mail/Calendar, Messages, Photos and Notes use adapters (providers, backends, sync) and, ideally, one shared architecture; some apps are also released for other platforms.

The apps coordinator starts from that spec: an order of building, what the framework still lacks for each, and the shared architecture (Q209) before the second such app is begun.

Existing tasks: T117 (Files requirements), T102 (Quick Look), T103 (Preview).

## Choice

After Files, Quick Look and Preview, which outcome should guide the next group of apps?

I recommend starting with Notes. It gives us a real text editor where each edit should appear in the next render and survive an app update. Then Settings and Onboarding can share live system settings. Task Manager and the store can follow as the OS interfaces become available.

We can instead focus on the experience from first sign-in, or on finding and installing apps. Work on Files, Quick Look and Preview continues in parallel.

1. Notes first, then Settings and Onboarding
2. First sign-in first, with Settings and Onboarding
3. App installation and management first, with the store and Task Manager

Lean: 1

## Answer

- 2026-12-23T11:57Z option 3: App installation and management first, with the store and Task Manager; No need to restrict yourself to some apps. Let's do App Store, Task Manager, Notes, Settings and Onboarding all in parallel.

## Done when

- [x] An order of building and a task per app, agreed with the owner.
- [x] The shared architecture for apps with libraries and adapters proposed to the owner (Q209).

## Log

- 2026-12-18T02:23Z The owner added an app to the list (2026-12-18): "Other app to add to the list: app store."
  - Recorded as a refinement of D92 and a row in spec 17; the catalog behind it is decided elsewhere (Flatpak, D21; all of Flathub, D124).
- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
- 2026-12-22T03:16Z The owner started the Apps coordinator on 2026-12-21. Both listeners are running under apps-coordinator.
  - The handoff covers T065, T082, T103, T117 and this planning task. The Settings design round (T372) and Quick Look (T102) remain with Kit.
- 2026-12-22T03:17Z started: Taking over the Apps queue. First map the existing work and what the framework can support. App order and the shared data design are open.
- 2026-12-22T03:18Z Kit's template and app generator are on main (T244). The generator still creates apps in kit/apps until the workspace move. The Files and Messages windows in T304 are prototypes.
  - T102 covers Quick Look, which shares rendering with Preview. The capture tool needs a compositor interface for windows with shadows.
- 2026-12-22T03:19Z The Apps coordinator took the board and listener from Kit. Kit keeps the Settings design round, Quick Look and framework work. Asked the OS coordinator about listing and watching Home.
  - The owner, 2026-12-21, on scope and packaging
  - “Each app will be a folder in apps/”
  - “Most apps will be shipped as their own flatpak, in our own registry, signed.”
- 2026-12-22T03:21Z The owner, 2026-12-21, on the division of work
  - “You'll work together with the os-coordinator and kit-coordinator as you need more OS features and kit features.”
  - “Also remember you are only the coordinator. You will schedule astra sub agents to do the actual work. You're also allowed to spawn claude/agy agents for reviews/opinions/2nd opinions on plans.”
  - The app list, design work and delivery dependencies will be checked in parallel.
- 2026-12-22T03:21Z asked: Which app should we build first? I recommend Files. It has a window design and can show real folders on the current image. The first version would browse Home, show every entry and follow changes without modifying files. Notes would exercise local storage and the shared framework Flatpak. Messages already has a window design, but needs a choice of provider for a real conversation. You can also name another app or give the full order. (1: Files first; 2: Notes first; 3: Messages first)
- 2026-12-22T03:23Z Both delegated checks are in (T387, T388). Kit and the OS team confirmed the handoff. Home in Files means ~/user. The OS reports that ordinary directory watches work there, with no index service.
  - The owner confirmed that some apps also ship on other platforms. D69 names macOS and Windows for the browser. D92 includes Mail and Calendar for a wider release.
  - The next step depends on the owner’s first app choice.
- 2026-12-22T03:27Z The app plan, ownership and packaging clarification are on main in 528313cf. Checked the 35 local links in changed lines and the board format. AGENTS.md is 29,570 bytes.
  - Kit has started the workspace move in T244. The OS team has started the signed distribution proposal in T245. The development image can use its own framework while that work continues.
  - The app choice is still with the owner.
- 2026-12-22T13:18Z answered: option 1 (Files first); Yes for files. Remember the design goal: speed, speed, speed. We should have heuristics and other techniques to preload subfolders or other likely folders (maybe based on first click of double click, or cursor position) so that it feels instant in most cases. Same for new window open. We can even watch for directory changes so that our temporary cache is up to date.
- 2026-12-22T13:19Z Received the owner’s choice of Files first. The area listener recorded it one second after the task changed. The coordinator resumed only when the owner wrote in chat. T117 is starting with the folder cache and the existing Files design.
- 2026-12-22T13:19Z checked: The shared architecture for apps with libraries and adapters proposed to the owner (Q209).
- 2026-12-22T13:29Z The owner, 2026-12-22
  - “As much as possible, when asking for my feedback on a task, try to keep the work going on things that can still be advanced before you're fully blocked.”
  - “Don't just stop at the first hurdles.”
- 2026-12-22T13:29Z T484 awaits feedback. T483 continues checking watchers on Linux, and T489 and T491 can exercise the provider independently of the window design.
- 2026-12-22T13:37Z Queued first working versions in T496 to T508. Files and Preview already have T117 and T103. These are separate deliverables, with no assumed priority after Files. Music remains open under Q207.
- 2026-12-22T13:40Z App tasks are indexed in the plan. Updated delivery guidance in 49c196cd for the owner’s D402 decision on the shared framework extension. Registry format remains with OS.
- 2026-12-22T13:41Z asked: Files is first. Which app should follow it? I recommend Notes. It would exercise saved work, upgrades and delivery as a separate signed Flatpak without needing a live account. Preview would extend Files directly. Settings could start from the approved parts of the Kit design. You can also give a different order. Files and the provider trial continue while the next priority is open. (1: Notes next; 2: Preview next; 3: Settings next; 4: Decide after the first Files review)
- 2026-12-22T14:18Z answered: option 4 (Decide after the first Files review)
- 2026-12-22T14:45Z The owner chose to decide what comes next after the first Files review. All other app priorities remain open.
- 2026-12-22T16:12Z The owner, 2026-12-22 at 16:10 UTC, in T298
  - “Let the app coordinator know that we should scrollfade in all sidebars.”
  - Files uses the shared Sidebar directly. The Settings trial has none. Kit owns the common behavior. Check the result in Files when it lands.
- 2026-12-22T16:13Z The rule for every app sidebar is on main in spec 17 at 729a4fb7. Confirmed the current implementation uses Kit directly and reported the audit to Kit.
- 2026-12-22T16:14Z Kit T539 will make the fade the shared Sidebar default after a design check. T298 alone leaves it opt-in. Files will inherit the default when T539 lands.
- 2026-12-22T18:05Z asked: Which app should follow Files? The first read-only Files window passed its clean Linux checks. Work on instant reopening and desktop folder requests will continue. I recommend Notes to exercise durable editing, schema upgrades and separate signed delivery. Preview would extend Files directly. Settings can start with live battery data once its layout is approved. You can give a different order in the reply. (1: Notes; 2: Preview; 3: Settings; 4: Onboarding)
- 2026-12-23T06:09Z The owner, 2026-12-23 UTC
  - “Then no reason to stop, move on to next steps, expand the feature set. If you don’t have enough work, ask for more, but don’t sit around.”
  - Files continues with thumbnails, creating folders and renaming items. The choice of a second app can proceed separately.
- 2026-12-23T06:12Z The owner, 2026-12-23 UTC
  - “Make sure to ask me in tasks when you have big architecture choices. For example where to store thumbnails and view settings, and other such things.”
  - T636 covers thumbnail storage, T637 folder views and T638 native rename support.
- 2026-12-23T06:16Z answered: option 2 (Preview)
- 2026-12-23T06:16Z The owner, 2026-12-23 UTC, on which app follows Files
  - “Preview”
  - Starting Preview in T103. Files actions and thumbnails continue. The order after Preview remains open.
- 2026-12-23T06:19Z The owner selected the first two apps. Files is available as a read-only browser on the development image. Preview work continues in T643 while the scope beyond viewing is open in T103.
  - The remaining apps have tasks. The order after Preview is still open.
- 2026-12-23T06:19Z Added the owner’s direction on architecture questions to the coordinator guide. Storage choices stay in the Tasks inbox while independent work continues.
- 2026-12-23T06:32Z The owner, 2026-12-23 UTC
  - “Quick look is more important than preview by the way. Even though they will probably share some code.”
  - Prioritize Quick Look in Files (T650) with Kit (T102). Preview remains the next standalone app. Its editing scope does not block Quick Look.
- 2026-12-23T09:59Z The owner, 2026-12-23 UTC
  - “We have a full OS to build. There's going to be no stopping for months.”
  - Keep an independent assignment ready when a review or a dependency holds one change. The next Files work is the real Quick Look reader in T706 and independent dialog requests in T707.
- 2026-12-23T10:00Z The owner, 2026-12-23 UTC
  - “I can help if you have questions about the overarching goal, but don't depend on me for details. You can pile up decisions in my inbox, and advance other things in the meantime.”
  - Resolve routine implementation details within Apps. Bring major product and architecture choices to the owner in Tasks. Advance independent work across the queue.
- 2026-12-23T10:02Z asked: After Files, Quick Look and Preview, which outcome should guide the next group of apps? I recommend starting with Notes. It gives us a real text editor where each edit should appear in the next render and survive an app update. Then Settings and Onboarding can share live system settings. Task Manager and the store can follow as the OS interfaces become available. We can instead focus on the experience from first sign-in, or on finding and installing apps. Work on Files, Quick Look and Preview continues in parallel. (1: Notes first, then Settings and Onboarding; 2: First sign-in first, with Settings and Onboarding; 3: App installation and management first, with the store and Task Manager)
- 2026-12-23T10:04Z Added a backup check for a gap between assignments. It reads Apps status every two and a half minutes alongside the existing listeners. Five minutes without active implementation triggers one wake and new work rearms it.
  - It recognized T706 and T707 as active. Seventeen isolated checks passed, including recovery from a failed status read. No simulated owner messages were posted. A live idle gap has not occurred yet.
- 2026-12-23T11:57Z answered: option 3 (App installation and management first, with the store and Task Manager); No need to restrict yourself to some apps. Let's do App Store, Task Manager, Notes, Settings and Onboarding all in parallel.
- 2026-12-23T11:58Z The owner on 2026-12-23, “No need to restrict yourself to some apps. Let's do App Store, Task Manager, Notes, Settings and Onboarding all in parallel.”
  - App installation and management take priority. Start T508, T506, T496, T498 and T497 alongside ongoing Files work.
- 2026-12-23T11:58Z checked: An order of building and a task per app, agreed with the owner.
- 2026-12-23T12:07Z done
- 2026-12-24T05:07Z Checked the seventh combined build after Kit landed it. The Apps and Kit files on main at 3687a4105 matched tested 02425fd8d8. Closed 16 Apps tasks after reading all Linux results. T1239 follows the change to how Files represents an unknown system installation.

## Result

D515 records the order. App Store, Task Manager, Notes, Settings and Onboarding have started in parallel with Files. Shared library and adapter choices remain tracked in Q209.
