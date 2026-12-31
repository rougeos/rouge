---
id: T2535
title: Compositor: Rouge window decorations and rounded corners for Chromium and CSD apps
status: in-progress
owner: t2535-lights
area: kit
created: 2026-12-29
updated: 2026-12-31T04:32Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Chrome window doesn't have our window decorations, nor our rounded corners.'

Investigate why Chromium on Station01 renders without Rouge's server-side window decorations and without our rounded window corners (e.g. Chromium choosing CSD over xdg-decoration SSD, or compositor not applying rounded-corner clipping to CSD/third-party windows).

Fix in compositor (and coordinate with os-coordinator if any Chromium/browser default flag or policy is needed) so Chromium windows show Rouge window decorations and rounded corners cleanly on Station01.

## Choice

Should Chrome and Firefox get our title bar above their tabs, or keep their tabs at the very top of the window?

You said on December 28: "Chrome window doesn't have our window decorations, nor our rounded corners." And: "Same for Firefox: not showing our standard window controls."

Settled in any case: both browsers get our rounded corners and our shadow, and the close, minimize and maximize buttons are on the left, as in every other window.

Today both browsers draw the top of their window themselves. The tabs are in the first row, and the three buttons beside them are the browser's own gray ones. We tried, and neither browser lets us change how those buttons look. So our buttons come only together with our title bar.

With our title bar, the three buttons are the same as in our own apps, in your accent color, and you can drag the window by the bar or double-click it, as with every other window. It is one more row above the tabs: in both browsers the page loses 32 points of height, about 4% on a small laptop screen.

With the tabs at the very top, the page keeps that room, and the browsers look as people know them from other computers. The buttons stay gray and look different from those of every other window.

One answer holds for both browsers. It is only how they start out: a person can switch to the other one in the browser's own settings. Until you answer, we build the first.

1. Our title bar above the tabs, with our own buttons. The page is 32 points shorter.
2. Tabs at the very top, with the browser's own gray buttons. The page keeps its full height.

Lean: 1

## Answer

- 2026-12-31T04:24Z option 2: Tabs at the very top, with the browser's own gray buttons. The page keeps its full height.; Tabs at the very top, but I'd like to do something like macOS where we draw the traffic lights on top of their window, and they just leave white space there. Is that possible?

## Thread

- 2026-12-31T04:25Z agent, state: Tabs at the very top it is. Your buttons over theirs: I think it can be done, but not yet proven. No browser offers it as a setting, so we either make their buttons invisible while they keep their room, or cover them exactly. Trying both with the real Chrome and Firefox now; I come back with pictures, or with what stops it

## Done when

- [ ] Chromium on Station01 renders with Rouge's window decorations (or agreed chrome policy) and continuous rounded corners
- [ ] Verified on both software/headless compositor checks and real GPU rendering (Station01)

## Log

- 2026-12-29T04:43Z assigned: t2535-own-frames
- 2026-12-29T04:43Z Found: Chromium tells the desktop that it draws its own frame, and does. The desktop rounds and shades only windows that ask for it or that it frames itself, so Chrome keeps its own look.
  - Two parts: our corners and shadow around every window that draws its own frame, and our title bar on Chrome by default if Chrome can be told so.
- 2026-12-29T04:47Z A built (46c9d50047): our corners and shadow around a window that says it draws its own frame or draws outside its geometry; neither: left square. The whole compositor suite (arm64, 3 parts) and the neighbors with unit tests, clippy and a frame-cost trial (x86_64) are running.
- 2026-12-29T05:02Z Owner feedback from Station01 (2026-12-28): 'Same for Firefox: not showing our standard window controls.' Check both Chromium and Firefox so standard Rouge window decorations/controls and rounded corners are handled cleanly.
- 2026-12-29T05:02Z The owner on the same day: 'Same for Firefox: not showing our standard window controls.' A second agent looks at Firefox: what it takes for our title bar and buttons, and what it looks like with its own.
  - Both browsers come to the owner in one question, with pictures.
- 2026-12-29T06:22Z Firefox (the Flathub build, 162.0.2), tried under our compositor on a hosted runner, scale 2, light and dark.
  - Today it draws its own frame with its own buttons, on our side; our corners and shadow (46c9d50047) cover it. A person's gtk.css cannot restyle the buttons.
  - With browser.tabs.inTitlebar 0 as a default it takes our bar: buttons, double press, full screen, menu. It costs 32 points of height.
  - Recommended: our bar, by a default file in Firefox's systemconfig extension; a person can switch back in Firefox. Exact image lines are in the report.
- 2026-12-29T06:23Z asked: Should Chrome and Firefox get our title bar above their tabs, or keep their tabs at the very top of the window? You said on December 28: "Chrome window doesn't have our window decorations, nor our rounded corners." And: "Same for Firefox: not showing our standard window controls." Settled in any case: both browsers get our rounded corners and our shadow, and the close, minimize and maximize buttons are on the left, as in every other window. Today both browsers draw the top of their window themselves. The tabs are in the first row, and the three buttons beside them are the browser's own gray ones. We tried, and neither browser lets us change how those buttons look. So our buttons come only together with our title bar. With our title bar, the three buttons are the same as in our own apps, in your accent color, and you can drag the window by the bar or double-click it, as with every other window. It is one more row above the tabs: in both browsers the page loses 32 points of height, about 4% on a small laptop screen. With the tabs at the very top, the page keeps that room, and the browsers look as people know them from other computers. The buttons stay gray and look different from those of every other window. One answer holds for both browsers. It is only how they start out: a person can switch to the other one in the browser's own settings. Until you answer, we build the first. (1: Our title bar above the tabs, with our own buttons. The page is 32 points shorter.; 2: Tabs at the very top, with the browser's own gray buttons. The page keeps its full height.)
- 2026-12-29T06:23Z The owner is asked, one question for both browsers. The work goes on with our title bar as the default meanwhile.
- 2026-12-29T07:43Z Compositor part done at 04ec1fc23b (kit/t2535-own-frames): whole suite green on arm64 in parts, neighbors and unit tests on x86_64, four faults seen red.
  - Chrome and Chromium take our title bar when a new profile's Default/Preferences holds browser.custom_chrome_frame false (tried with the real browsers, gh-52455999976).
  - Handed to kit-coordinator; not on main, not seen on the test PC.
- 2026-12-29T07:44Z assigned: kit-coordinator
- 2026-12-29T07:44Z Our corners and our shadow around a window that draws its own frame are joined into the 70th build.
  - Looked at in pictures of the real Chrome, light: round corners, one shadow, its buttons on the left. Seen the same with two GTK apps, an Electron app and a window without a frame.
  - Full screen and filled windows are not cut. A window that says nothing about its frame and draws nothing outside itself stays square.
  - Our own title bar on Chrome and Firefox waits for the owner's answer; both can be given it for a new profile, without changing anyone's settings.
- 2026-12-31T04:24Z answered: option 2 (Tabs at the very top, with the browser's own gray buttons. The page keeps its full height.); Tabs at the very top, but I'd like to do something like macOS where we draw the traffic lights on top of their window, and they just leave white space there. Is that possible?
- 2026-12-31T04:25Z started: The owner's word (31 December): "Tabs at the very top, but I'd like to do something like macOS where we draw the traffic lights on top of their window, and they just leave white space there. Is that possible?" So no title bar above the tabs. A trial with the real browsers comes first: which way leaves room for our three buttons, then pictures for the owner
- 2026-12-31T04:27Z t2535-lights: trial started on kit/t2535-lights. Compositor prototype written (our lights drawn and hit inside a browser's own window, by app id); looking at what Firefox and Chromium hold that could make their buttons invisible.
- 2026-12-31T04:32Z Found: Firefox draws its three buttons in its own interface (class .titlebar-button), so one style rule can hide them and keep their room. Chrome draws them from the GTK theme. Now trying both, with our lights in their place, on a hosted x86_64 runner.
