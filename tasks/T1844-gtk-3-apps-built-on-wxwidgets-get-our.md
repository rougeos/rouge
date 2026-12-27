---
id: T1844
title: GTK 3 apps built on wxWidgets get our larger text, but not the smaller window
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-26
updated: 2026-12-27T14:11Z
parent: T482
preview: page Lists in GTK apps
---

## Goal

Apps of other makers built on GTK 3 get a larger text from us and are then shown at three quarters of their size, so that both come out like our own (T761, D235, D243).

Seen on a real machine: a sound recorder from Flathub gets the larger text and is not shown smaller. Its text is a third too large, and its drop-down lists cut theirs off at the bottom.

Most likely cause, read in the sources: the desktop tells such an app by the libraries it has loaded, and leaves out one that also loads SDL, since SDL draws windows of its own. The toolkit wxWidgets loads SDL to play sounds. Then it holds for many apps built on wxWidgets.

The cut lists may stay after that: the app gives them a fixed height that our font may not fit. If so, it comes back as a question with pictures.

## Choice

Some GTK 3 apps, such as the audio editor Tenacity, give their drop-down lists a fixed height. Our larger letters do not fit in it, so the text is cut off at the bottom.

One more line in the style file we give to GTK 3 apps cures it. It also makes ordinary lists in all GTK 3 apps 2 points lower, which puts them level with the buttons beside them.

Open Preview shows both, before and after.

Shall we add the line?

1. Yes, add it
2. No, leave GTK's lists as they are

Lean: 1

## Answer

- 2026-12-27T13:58Z option 1: Yes, add it

## Done when

- [x] The cause is seen and not argued: which libraries such an app has mapped at its first window, on a hosted machine with the package from Flathub
- [x] An app built on wxWidgets with GTK 3 is recognized as GTK 3, also when it has SDL loaded; an app that draws its own windows with SDL is still left alone. Seen red
- [x] Pictures of two such apps before and after, their drop-down lists included
- [x] desktop/portal/docs/gtk-style.md says what is true today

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
- 2026-12-27T00:14Z The second trial (gh-52028164706): a rule of one line cures the cut lists, and the other apps' pictures stay the same but for the mouse pointer.
  - The rule lets the text use 3 px of the empty space above and below it in a list. It is a proposal and is not on the branch: how these apps look is the owner's.
  - A fault seen beside this one: apps on GTK 3 that scroll by themselves drop the parts of a finger's distance that are smaller than one unit. After the division a very slow finger does not move them at all, a slow one a third less. FileZilla and the like have it today; the recorder and Aegisub get it with this change, where they went 5 to 12 times too far before.
  - Running: the desktop workflow on the branch (unit tests, linter, all steps), and gh-52030078749, which looks whether the one line changes a list that has room.
- 2026-12-27T00:20Z - An ordinary GTK 3 window, five times (none, lower, box, cell, none again; hosted job gh-52030078749, arm64, scale 2):
  - today a plain drop-down list is 36 high beside buttons, entries and file buttons of 34; lists that an app holds at 25 or 27 are cut
  - with 'cell' (one line, 3 off above and below the list's text) the plain list is 34 like its neighbors, and the lists at 25 and 27 show their text whole
  - 'box' gives the same picture; 'lower' takes the plain list down to 28, so it is not proposed
  - none and none again are the same picture to the pixel
  - Correction to an earlier line: the fault was in wxWidgets apps that are built with SDL (Tenacity, Aegisub), not in every one; FileZilla and Poedit were recognized before the change.
  - Waiting for the desktop run on d41237424.
- 2026-12-27T00:20Z checked: Pictures of two such apps before and after, their drop-down lists included
- 2026-12-27T00:20Z checked: desktop/portal/docs/gtk-style.md says what is true today
- 2026-12-27T00:38Z - The desktop run on d41237424 is green (52030069117, arm64: the four parts of the compositor, portal, touchpad, scan-out; x86_64 does not run on a branch): app_scaled has the new case with both renderers, 463 unit tests and clippy pass, no line is failed or unjudged. Nothing under kit/ changed, so there is no kit run.
  - Ready to be read: kit/t1844-wxwidgets at d41237424. The trial branch kit/t1844-trial never lands.
  - Not seen: a real screen, the image, x86_64.
- 2026-12-27T00:38Z blocked: the coordinator's reading of the branch, and the owner's answer on the line that cures the cut lists
- 2026-12-27T00:54Z preview: page Lists in GTK apps
- 2026-12-27T00:54Z Both commits are read and joined into the thirty-fifth build's tree: an app built on wxWidgets counts as GTK 3, and the portal's page says where text and size are decided.
  - The line that would cure the cut-off lists is not in it. It changes how every GTK 3 app looks, so it is the owner's choice.
- 2026-12-27T00:54Z asked: Some GTK 3 apps, such as the audio editor Tenacity, give their drop-down lists a fixed height. Our larger letters do not fit in it, so the text is cut off at the bottom. One more line in the style file we give to GTK 3 apps cures it. It also makes ordinary lists in all GTK 3 apps 2 points lower, which puts them level with the buttons beside them. Open Preview shows both, before and after. Shall we add the line? (1: Yes, add it; 2: No, leave GTK's lists as they are)
- 2026-12-27T01:31Z On main (bdbc2b254). What is left is the question in the inbox, one line of style for drop-down lists.
- 2026-12-27T13:58Z answered: option 1 (Yes, add it)
- 2026-12-27T14:00Z started
- 2026-12-27T14:00Z The owner's answer of 13:58Z is option 1, "Yes, add it": the line that keeps drop-down lists uncut goes into the style file of GTK 3 apps.
  - Begun on kit/t1844-list-line, from main.
  - Its check is to fail without the line, on a list held at a fixed height and on an ordinary list beside a button.
  - Looked at as well: lists with pictures in them and lists with two lines. If one looks worse, the work stops there and the coordinator is told.
- 2026-12-27T14:02Z Read in GTK 3's source: an opened list hangs below the closed one in the style tree (gtk_window_set_attached_to, 3.24.51). So the line as it was worded, 'combobox cellview', also reaches the rows of the opened list.
  - The pictures of opened lists were taken without the line, so nobody has seen that yet.
  - The next job measures it, beside a wording that reaches the closed list alone: 'combobox button cellview'.
- 2026-12-27T14:03Z The rule and its check are on kit/t1844-list-line (7b1b426c6), not run yet.
  - Two hosted jobs run a trial of them: gh-52119849824 on arm64 and gh-52119820615 on x86_64, from kit/t1844-list-trial, which never lands.
  - They run the check with the rule, without it and with the wider wording, then draw lists with words, pictures of three sizes, two lines, an app's own tight look, and lists held low.
  - On arm64 also Tenacity, GIMP and Inkscape, without the rule and with it.
- 2026-12-27T14:11Z The check ran for the first time, on arm64 (gh-52119849824) and x86_64 (gh-52119820615), with the same result. It is not green yet, and shows two things that the pictures did not:
  - The line as it was worded also lowers the rows of opened lists, from 34 to 28. With 'combobox button cellview' they stay at 34, and the closed list gets the same. That wording is used.
  - In a list held at 25, letters that go below the line (g, p, y) are still partly cut: 'Hxgpy' shows 9 of its 18 rows of pixels without the line and 15 with it. The words in the earlier pictures have no such letters, so 'whole' was said too early.
  - The pictures of many kinds of lists were not taken: the trial's script stopped at a wrong path. The next one takes them, and compares larger values.
