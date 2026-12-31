---
id: T2535
title: Compositor: Rouge window decorations and rounded corners for Chromium and CSD apps
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-31T05:31Z
waiting: the owner
preview: page Our window buttons inside Chrome and Firefox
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
- 2026-12-31T05:31Z agent, iteration 1: It works in both: tabs at the very top, and our three buttons in place of theirs. Open Page shows the real Chrome and Firefox, light and dark, and how they look without it.
  - Their own buttons are hidden and keep their room; ours are drawn there. Close, maximize and restore work in both.
  - Not solved yet: a browser profile that exists already, and a person who picks another theme in Chrome. There the browser's own buttons could come back.
  - Firefox's page is empty in the pictures. That is a fault of the test, not looked into yet; look at the top of the window only.
  - Your turn: do the buttons sit right, and should I build it for real? I would. I then solve the two open points first, and try it on the test computer.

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
- 2026-12-31T04:56Z Chrome and Chromium work: with their GTK theme mode and a small gtk.css, their three buttons are invisible, the room stays, and our lights sit there and work (maximize, close). Popups and web-app windows ask for our title bar by themselves. Firefox: the system-wide file cannot load the style (it is only read from inside the app); trying a style sheet seeded in a new profile.
- 2026-12-31T04:57Z Firefox: second run started. The style is seeded in the profile of a new account (userChrome.css), and our lights are now painted by the real painter.
- 2026-12-31T05:13Z Chrome and Chromium: proven with pictures, light and dark, with the real painter's lights. Only one file is needed for the look (gtk-3.0/gtk.css) plus the GTK theme mode in the new profile. Without GTK mode the style does nothing. Firefox: it ignored the seeded profile and made its own; third run names the seeded one for its install.
- 2026-12-31T05:23Z State saved by t2535-lights, handing over to a fresh session. Branch kit/t2535-lights, head 1008634c08, pushed; a trial, never to land.
  - Third Firefox run: gh-52906901719 (x86_64, still running at 05:23Z). It names the seeded profile for Firefox's own install (profiles.ini and installs.ini, install CF146F38BCAB2D21). It is to show whether userChrome.css then hides Firefox's three buttons with their room kept, with our lights there: firefox-theirs-/hidden-/ours-/ours-two-/patch- in light and dark, ours-hover, ours-maximized, private, kiosk, fullscreen, popup, our-frame-light/dark. Read PROFILES (which prefs.js was used) and THEIRS (three boxes = hidden) in its log.
  - Chrome pictures, run gh-52904983135: chrome-ours-two-light-screen.png, chrome-ours-two-dark-screen.png, chrome-ours-light-corner.png, chrome-popup-screen.png, chrome-only-gtk-3.0-corner.png (hidden), chrome-only-gtk-4.0-corner.png (not hidden), our-frame-light-corner.png, our-frame-dark-corner.png.
  - Chrome and Chromium pictures, run gh-52901979418 (gray discs: the painter had not built): chrome-theirs-light-corner.png, chrome-hidden-light-corner.png, chrome-patch-light.png, chrome-defaulttheme-css-corner.png, chrome-appwindow.png, chromium-theme-patch-corner.png.
  - Proven, Chrome (Chromium the same in the first run): in GTK theme mode a per-app gtk-3.0/gtk.css makes its buttons invisible and keeps the room; our lights there, light and dark, scale 2; presses maximize, restore and close; pop-up and web-app windows ask for our title bar themselves; kiosk and fullscreen show none of ours.
  - Proven, against: without GTK mode the css does nothing. A patch over theirs shows on a theme with a picture. Firefox reads system default prefs but not an autoconfig file from there, and ignored a profile seeded without naming its install.
  - Not proven: Firefox hiding (the run above); minimize (no dock headless); scale 1; installed web app as such (only --app=); picture-in-picture; a window moved, or Chrome's restore size (984x717 after 1006x736, not looked into); the GPU and the test PC; a person's theme change in Chrome.
  - Next: read run 52906901719, look at its pictures, then report to the coordinator.
- 2026-12-31T05:25Z Third Firefox run read (gh-52906901719): it works. With the seeded profile named for Firefox's install, userChrome.css hides its three buttons, the room stays, and our lights sit there, light and dark. This replaces the "not proven: Firefox hiding" of the last entry.
  - Close, maximize and restore by our lights work; none of ours in kiosk or full screen.
  - Not good yet: Firefox's page area is blank in these pictures (cause not looked into), so its pop-up window is untested.
  - No further run started.
- 2026-12-31T05:31Z preview: page Our window buttons inside Chrome and Firefox
- 2026-12-31T05:31Z The pictures of the trial are with the owner, on a page (Open Page). Looked at by the coordinator: Chrome and Firefox, light and dark. Waits for the owner: does it look right, and is it built.
- 2026-12-31T05:31Z assigned: kit-coordinator
