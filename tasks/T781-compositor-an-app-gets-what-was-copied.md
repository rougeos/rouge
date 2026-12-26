---
id: T781
title: Compositor: an app gets what was copied only when the person pastes
status: in-progress
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-26T12:32Z
---

## Goal

An app gets what the person copied when they paste, and not before.

The owner, 2026-12-23, answering T609: "Is that always how paste works? Is there no standard paste API in linux so that the app doesn't have to know what's in it before a paste is initiated?"

There is none. An app whose window is in front may ask for the contents at any moment. But the compositor sees both the person's presses and the app's request, so it can tie one to the other by itself, with no change in any app.

The idea: the contents are handed over only right after the person pressed a key or clicked in that app. The click that only brings a window to the front does not count.

## Choice

The measuring you asked for is done, and the rule works: an app gets what you copied only right after you press a key or click in it. One detail is left for you: does the click that brings a window to the front count?

We tried 26 apps, among them Firefox, Chromium, Electron, LibreOffice, GIMP, Emacs, terminals and remote desktops. 22 of them ask only when you paste, nearly always within 50 thousandths of a second. In the 17 apps we ran again with the rule on, every paste by the keys was answered.

What the rule stops: a web page or an Electron app that reads the clipboard by itself, on a timer or when it comes to the front. Today nobody is told when that happens.

What changes for a few apps: the download app uGet opens its window for a copied link only once you press something in it. Remote desktops get the text at the paste, 3 to 7 thousandths of a second after the key.

I told you before that the click that only brings a window to the front would not count. That turns out to cost real pastes. With LibreOffice behind another window, a click on its Paste button gives an error window. In apps made with Qt, such as KDE's, a right click shows Paste grayed out.

I recommend counting it like any other click. You nearly always press again in that window within seconds, so leaving it out protects little. The price: an app that looks each time it comes to the front gets the copy when a click brought it there, but not when the keyboard or the dock did.

"Right after" is five seconds, as a very busy computer can take that long to answer a real paste. Dragging is not touched by the rule.

1. Build it, and that click counts
2. Build it, and only a right click that brings the window to the front counts
3. Build it, and that click never counts
4. Leave the clipboard as it is

Lean: 1

## Answer

- 2026-12-26T12:04Z option 1: Build it, and that click counts
- 2026-12-26T12:05Z option 1: Build it, and that click counts; But also: let's do another round of review later on with the actual system implemented to make sure some apps don't suffer from it.

## Done when

- [x] Measured with real apps (GTK, Qt, Firefox, Chromium, Electron, a terminal, an office suite, an X11 app): when each asks for the contents, and which would break
- [x] The owner has chosen, with those findings
- [ ] Built and checked: a paste by keyboard, by a menu and by drag works at once; an app that asks at any other time gets nothing, or what the owner chose
- [ ] Our own clipboard history (T743) and an app the person allows are provided for

## Log

- 2026-12-23T12:01Z asked: Should an app get what you copied only when you paste? You asked if Linux has a standard way for this. It does not. When you switch to an app, it is told what kind of thing you copied, such as text or a picture. It can then ask for the contents whenever it likes while its window is in front, pasted or not. We can do better without changing any app, because our desktop sees both your key presses and the app's request. It would hand over the contents only right after you press a key or click in that app. The click that just brings a window to the front would not count. An app that looks at the clipboard by itself, for example at a password you just copied, would get nothing. What it does not stop: an app that asks right after you type any letter in it. We could count only the paste shortcut and clicks, which is stricter, but an app with its own paste shortcut would then break. Some apps may read the clipboard at odd moments and misbehave. So first I would measure when about eight real apps ask, and show you which ones would break. (1: Yes, build it that way, after measuring real apps; 2: Let apps read it as today, but show a small notice when one does so without a paste; 3: Leave it as it is)
- 2026-12-23T23:46Z answered: option 1 (Yes, build it that way, after measuring real apps)
- 2026-12-23T23:47Z assigned: t448-resize-corners
- 2026-12-23T23:47Z started
- 2026-12-23T23:47Z The owner chose option 1. First the measuring with real apps, then the findings go back to the owner before anything is built, as the question promised.
- 2026-12-23T23:48Z The measuring starts, in the Linux machine, with nothing built.
  - A trial program holds the copy, so it sees each time an app asks for the contents, and what was pressed before.
  - It can also refuse whoever asks with no press before it. That shows what would break, before the rule exists.
- 2026-12-24T01:24Z Measured with 26 apps and toolkits, nothing built: the rule works, and pastes keep working, if it gets five adjustments (next entry). One part of it costs a failed paste (the entry after).
  - How: a trial program held the copy, so it saw each request and what had been pressed before it. Then it played the rule: whoever asked with no press before got nothing.
  - Which: GTK 4, GTK 3, Qt 6, our own text field, Firefox, Chromium, Electron, Writer, Calc, GIMP, Inkscape, Text Editor, Kate, Emacs; the terminals foot, Ptyxis, Konsole and xterm; GTK 3 and Chromium as X11 apps; the download apps uGet, Persepolis and qBittorrent; the remote desktops Connections, Remmina and TigerVNC. xterm and TigerVNC are X11 apps too.
  - 22 of the 26 ask only when the person pastes: by a key, by Paste in a menu, by a button that pastes. None of them asks at its start, when it comes to the front, at a new copy, at a plain click, at a typed letter or on a timer.
  - They ask at once: mostly 1 to 50 ms after the key, and 0.9 s at the latest on a machine at rest.
  - Four ask at other moments:
  - uGet asks at its start, when it comes to the front and at each new copy, and opens a window by itself for each link copied. With the rule it does that only once the person presses something in it.
  - Connections and Remmina ask when they come to the front and at each new copy, send the text to the far machine, and never ask at the paste itself. With the plain rule a paste in the far machine gives nothing.
  - TigerVNC asks when a program on the far machine pastes, a few ms after the key here. It works as long as the network is quicker than the rule's time.
  - Qt asks a little early: as its right-click menu opens, to know whether Paste can be chosen. That is after a press, so it works.
  - A web page may try at any time. Firefox gives it nothing until the person presses the small Paste button Firefox itself shows. Chromium asks the person once for each site, and from then on the site can read whenever its window is in front. An app made with Electron can read on a timer and nobody is told. The rule stops both.
  - Not judged: KRDC did not connect in the trial, and Kleopatra ended by itself. Transmission and KeePassXC never asked.
- 2026-12-24T01:24Z What the rule needs so that no paste breaks: five adjustments. With the first three played together, every paste landed in the 17 apps run again and in both remote desktops.
  - 1. Offer the same copy again at the next press. GTK 3 and Qt keep the nothing they were given: a small app on each that had asked too early then pasted nothing, even at a real Ctrl+V.
  - When the app was told of the copy again just before the key reached it, the paste landed in both. The far machine had the text 3 to 7 ms after the V.
  - 2. A key held down counts as pressed. GTK 4, Chromium, Electron, foot, Ptyxis, xterm and our own field ask again at each repeat, 13 to 50 times in 1.5 s.
  - 3. "Right after" is five seconds, not one. With an app starved of its processor on purpose, real pastes were asked for up to 8.2 s after the key: Electron 8.2, Firefox and our field 7.3, Writer 4.8, GTK 4 4.4, GTK 3 3.4.
  - Counting from when the app took the key would not help: Electron still asked 7.5 s after that. A paste that misses the time works at the next try, by the first adjustment.
  - 4. What the desktop does for the person counts as a press in the app: Paste chosen in the menu bar, once it shows apps' menus (T1094 is the app's side), and Paste chosen through an assistive tool. Reasoned, not measured: the bar shows no app's menus yet.
  - 5. A drag is left out of the rule. Qt, Firefox and Chromium read what is dragged while it is still over them. GTK 4, GTK 3 and our apps read at the drop.
  - Outside the rule too: wl-paste, which has no press of its own. With T1008 it reads by another way that only programs that are not apps have, and our clipboard history (T743) can take the same way. Without T1008 it opens a small window of its own, and the rule would give it nothing: so T1008 lands first.
- 2026-12-24T01:24Z What costs a failed paste: the click that brings a window to the front. The question told the owner that it would not count.
  - Played that way, with the window behind and that first click in it:
  - A right click in a Qt app shows its menu with Paste greyed out.
  - A click on Writer's Paste button gives an error window: "Requested clipboard format is not available."
  - A right click in GTK 4, GTK 3, Firefox, Chromium and Writer, then Paste, works: they ask only once Paste is chosen, which is a press of its own.
  - Advice: count that click like any other.
  - Whoever clicks a window nearly always presses again in it within seconds, and then the app can read anyway. So leaving the click out protects little.
  - What it gives away: an app that reads each time it comes to the front gets the copy when a click brought it there. When the keyboard, the dock or another window's closing did, it still gets nothing.
  - The middle way is to count only a right click. Then Qt's menu works, and a Paste button in a window behind still fails the first time.
  - Two limits of any such rule:
  - To the desktop all X11 apps are one app, so a press in one lets another read.
  - A press in any window of an app counts for all its windows.
  - A middle click: Firefox pastes the copy with it, right after the press, so the rule lets it through. In most others it does nothing today.
  - The emoji picker's copy form reads nothing: it copies, and the paste that follows is the person's own.
- 2026-12-24T01:24Z checked: Measured with real apps (GTK, Qt, Firefox, Chromium, Electron, a terminal, an office suite, an X11 app): when each asks for the contents, and which would break
- 2026-12-24T01:25Z More exactly, on the 17 apps run again with the first three adjustments: every paste by the keys was given in all 17, and seen in the text itself in the 11 whose text could be read back. For the terminals, the two picture editors and qBittorrent only the request and its answer were seen. The two remote desktops were run with one second, not five.
- 2026-12-24T01:26Z asked: The measuring you asked for is done, and the rule works: an app gets what you copied only right after you press a key or click in it. One detail is left for you: does the click that brings a window to the front count? We tried 26 apps, among them Firefox, Chromium, Electron, LibreOffice, GIMP, Emacs, terminals and remote desktops. 22 of them ask only when you paste, nearly always within 50 thousandths of a second. In the 17 apps we ran again with the rule on, every paste by the keys was answered. What the rule stops: a web page or an Electron app that reads the clipboard by itself, on a timer or when it comes to the front. Today nobody is told when that happens. What changes for a few apps: the download app uGet opens its window for a copied link only once you press something in it. Remote desktops get the text at the paste, 3 to 7 thousandths of a second after the key. I told you before that the click that only brings a window to the front would not count. That turns out to cost real pastes. With LibreOffice behind another window, a click on its Paste button gives an error window. In apps made with Qt, such as KDE's, a right click shows Paste grayed out. I recommend counting it like any other click. You nearly always press again in that window within seconds, so leaving it out protects little. The price: an app that looks each time it comes to the front gets the copy when a click brought it there, but not when the keyboard or the dock did. "Right after" is five seconds, as a very busy computer can take that long to answer a real paste. Dragging is not touched by the rule. (1: Build it, and that click counts; 2: Build it, and only a right click that brings the window to the front counts; 3: Build it, and that click never counts; 4: Leave the clipboard as it is)
- 2026-12-26T12:04Z answered: option 1 (Build it, and that click counts)
- 2026-12-26T12:05Z checked: The owner has chosen, with those findings
- 2026-12-26T12:05Z started
- 2026-12-26T12:05Z The owner has chosen: build it, and the click that brings a window to the front counts (2026-12-26). Building starts from today's main.
- 2026-12-26T12:05Z answered: option 1 (Build it, and that click counts); But also: let's do another round of review later on with the actual system implemented to make sure some apps don't suffer from it.
- 2026-12-26T12:06Z The owner added, 2026-12-26: "But also: let's do another round of review later on with the actual system implemented to make sure some apps don't suffer from it."
  - So the apps of the measuring are tried again once the rule is built, with the real rule and not a trial program. The trial's apps are kept for that.
- 2026-12-26T12:06Z The owner's word on it (2026-12-26): "let's do another round of review later on with the actual system implemented to make sure some apps don't suffer from it." It is an item of its own now: once the rule is on an image, the apps of the trial and a few more are used there, and the owner sees what was found.
- 2026-12-26T12:10Z The plan of the build is with the coordinator. In short: the compositor holds the copy itself, and gives it to an app that asks right after a press in it.
  - An app that asks at another time gets an empty answer: no error, and it goes on.
  - It is offered the same copy again at its next press.
  - A headless step of its own, our own text fields on our compositor, and then the trial's apps again with the real compositor.
- 2026-12-26T12:24Z Built, and the first run is good: the new headless step passes on both renderers (arm64), with the unit tests and clippy. Not committed yet: the plan is with the coordinator.
  - An app gets what is copied right after a key or a click in it, while either is held, and for five seconds after.
  - At another time it gets an empty answer, and is offered the copy again just before its next press.
  - An app's press ends when another app gets the keyboard.
  - The older step on apps in a sandbox pasted with no press. It presses first now, and pastes a picture too; that has not run yet.
  - The build machine has no room for the second run (14 GB free, a run needs 15).
- 2026-12-26T12:30Z The coordinator has approved the plan. Next: a few checks more, then commit, push and one hosted run.
  - Each check asked for: the old copy is told once that it is replaced, a copy taken back is offered to nobody, the types keep their order, and a paste between two windows of one app.
  - Then the 17 apps by hand, in a table that can be shown.
- 2026-12-26T12:32Z Committed and pushed: 3ff322281b on kit/t781-paste. A hosted job (gh-51948229094) runs now.
  - It runs the steps the change touches on both renderers, the lints and the unit tests. It repeats the new step twelve times, then breaks the rule on purpose in ten ways.
  - New checks since the last entry: an app is told once that its copy was replaced; a copy taken back or emptied is offered to nobody; the types keep their order; copy and paste between two windows of one app.
  - A press ends when another app gets the keyboard or the screen is locked, and not while nobody has the keyboard.
