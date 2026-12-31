---
id: T2838
title: Apps that record or watch the screen without asking each time: a permission of their own
status: queued
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T01:04Z
parent: T1733
---

## Goal

Some apps have to see the screen without asking each time what to show: an app that records the screen, and an AI app that helps with what is on it.

The owner, 2026-12-30, on T2057, where a video call asks every time: "For apps like ScreenStudio, we might need another permission/option. Same for AI apps that are going to want to see the screen without asking every time."

What makes it hard: such an app could watch while nobody is looking. The rules of T2057 stay for everything else.

- A recorder starts when the person presses its button. An AI app may want to look at any time. They may need two different answers.
- macOS has one permission for both, given in its settings. Since macOS 15 it reminds the person about once a month, and only makers of remote control apps can ask Apple for an exception.
- To think about: the whole screen or only chosen apps, for how long a yes holds, passwords and private windows (T1139), the lock screen, other people on the same computer.

First a page. Nothing is built before the owner has chosen, and it comes after the work for the first Mac.

## Done when

- [ ] It is known how macOS, Windows and Android let such apps work, and what went wrong there
- [ ] A page agreed with Kit says what a person is asked, what they always see while an app watches, how they stop it, and what is never in the picture
- [ ] The owner has chosen, from a question with examples
