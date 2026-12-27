---
id: T1844
title: GTK 3 apps built on wxWidgets get our larger text, but not the smaller window
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-26
updated: 2026-12-26T23:57Z
parent: T482
---

## Goal

Apps of other makers built on GTK 3 get a larger text from us and are then shown at three quarters of their size, so that both come out like our own (T761, D235, D243).

Seen on a real machine: a sound recorder from Flathub gets the larger text and is not shown smaller. Its text is a third too large, and its drop-down lists cut theirs off at the bottom.

Most likely cause, read in the sources: the desktop tells such an app by the libraries it has loaded, and leaves out one that also loads SDL, since SDL draws windows of its own. The toolkit wxWidgets loads SDL to play sounds. Then it holds for many apps built on wxWidgets.

The cut lists may stay after that: the app gives them a fixed height that our font may not fit. If so, it comes back as a question with pictures.

## Done when

- [x] The cause is seen and not argued: which libraries such an app has mapped at its first window, on a hosted machine with the package from Flathub
- [x] An app built on wxWidgets with GTK 3 is recognized as GTK 3, also when it has SDL loaded; an app that draws its own windows with SDL is still left alone. Seen red
- [ ] Pictures of two such apps before and after, their drop-down lists included
- [ ] desktop/portal/docs/gtk-style.md says what is true today

## Log

- 2026-12-26T23:31Z started
- 2026-12-26T23:34Z Begun, on kit/t1844-wxwidgets. The rule and its tests are written; none of it has run yet.
  - One hosted job (gh-52025693809) looks first at what Flathub's packages have loaded at their first window: the sound recorder, and three more apps built on wxWidgets (FileZilla, Aegisub, Poedit).
  - The same job runs the compositor's step for it without the rule and with it, takes pictures before and after, and measures scrolling: being known as GTK 3 also divides a finger's distance, and wxWidgets rounds that by itself.
- 2026-12-26T23:41Z The first hosted job ended at once: its container has no Flatpak. It runs again as gh-52026393218 from a trial branch, kit/t1844-trial, whose container has it. That branch never lands.
- 2026-12-26T23:57Z checked: The cause is seen and not argued: which libraries such an app has mapped at its first window, on a hosted machine with the package from Flathub
- 2026-12-26T23:57Z checked: An app built on wxWidgets with GTK 3 is recognized as GTK 3, also when it has SDL loaded; an app that draws its own windows with SDL is still left alone. Seen red
- 2026-12-26T23:57Z The cause is seen (hosted job gh-52026393218, arm64): at its first window the sound recorder has SDL and libdecor loaded beside GTK 3 and wxWidgets, and so has Aegisub, a subtitle editor. FileZilla and Poedit are built on wxWidgets without SDL and were always recognized. So it is not every such app, but those built with SDL.
  - The compositor's step fails without the rule (drawn at full size) and passes with it, 375 of 375 with both renderers.
  - Pictures before and after are taken: both apps are now three quarters of their size, with text like ours.
  - The recorder's lists are still cut after that. With the text size GNOME uses they are whole, so our larger text is what cuts them.
  - Being known as GTK 3 also brings the scrolling nearer to the finger: 100 points moved a list 840 points before and 147 now, a plain page 300 and 52.
  - The next job (gh-52028164706) tries two gentle rules for the lists, and looks whether they change anything where a list has the room it asks for.
