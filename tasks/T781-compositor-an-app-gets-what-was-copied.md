---
id: T781
title: Compositor: an app gets what was copied only when the person pastes
status: in-progress
owner: t448-resize-corners
area: kit
created: 2026-12-23
updated: 2026-12-23T23:48Z
---

## Goal

An app gets what the person copied when they paste, and not before.

The owner, 2026-12-23, answering T609: "Is that always how paste works? Is there no standard paste API in linux so that the app doesn't have to know what's in it before a paste is initiated?"

There is none. An app whose window is in front may ask for the contents at any moment. But the compositor sees both the person's presses and the app's request, so it can tie one to the other by itself, with no change in any app.

The idea: the contents are handed over only right after the person pressed a key or clicked in that app. The click that only brings a window to the front does not count.

## Choice

Should an app get what you copied only when you paste?

You asked if Linux has a standard way for this. It does not. When you switch to an app, it is told what kind of thing you copied, such as text or a picture. It can then ask for the contents whenever it likes while its window is in front, pasted or not.

We can do better without changing any app, because our desktop sees both your key presses and the app's request. It would hand over the contents only right after you press a key or click in that app. The click that just brings a window to the front would not count. An app that looks at the clipboard by itself, for example at a password you just copied, would get nothing.

What it does not stop: an app that asks right after you type any letter in it. We could count only the paste shortcut and clicks, which is stricter, but an app with its own paste shortcut would then break.

Some apps may read the clipboard at odd moments and misbehave. So first I would measure when about eight real apps ask, and show you which ones would break.

1. Yes, build it that way, after measuring real apps
2. Let apps read it as today, but show a small notice when one does so without a paste
3. Leave it as it is

Lean: 1

## Answer

- 2026-12-23T23:46Z option 1: Yes, build it that way, after measuring real apps

## Done when

- [ ] Measured with real apps (GTK, Qt, Firefox, Chromium, Electron, a terminal, an office suite, an X11 app): when each asks for the contents, and which would break
- [ ] The owner has chosen, with those findings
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
