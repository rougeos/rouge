---
id: T511
title: Compositor: activation tokens, so that focus goes only where the person asked
status: in-progress
owner: t448-resize-corners
area: kit
created: 2026-12-22
updated: 2026-12-23T07:49Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Our compositor gives the keyboard to every new window when it opens, and has no activation protocol. So any program can take the keyboard and the clipboard by opening a window, and a launch cannot bring a running app's window forward with the person's consent.

The app-lifetime design (T486, kit/docs/proposals/app-lifetime.md, section 5) needs the activation protocol: a token minted by the compositor for the client that has the person's input, used once, a few seconds old at most, void when the person gives input elsewhere.

What a window does when it opens without a valid token is the owner's (T486's question, point 4): built behind a switch until answered, today's rule staying the default.

A new thing a client can learn or cause through the compositor: both outside readers before it merges.

## Choice

May every app, sandboxed ones included, ask for a window to come forward?

This is what makes pressing an open app's icon bring it to the front, and a link in one app open the browser on top. Today neither works.

The rule is that it only works off your own last key press or click: once, within 10 seconds, and not if you have pressed anything since. An app that asks without that gets nothing but a mark that says it wants attention. It learns nothing about other apps.

One effect you would notice: an app you start by typing a command in a terminal opens behind the terminal, with a mark, and the keyboard stays in the terminal. That follows from your earlier ruling that a window nobody asked for never takes the keyboard. We can't tell a program you just typed from one that started itself. Say so if you want terminals to be an exception.

1. Yes, every app may ask, under that rule
2. Yes, but look for a way to let apps started from a terminal open in front
3. Only our own apps for now

Lean: 1

## Done when

- [ ] The compositor implements the activation protocol with the token rules (issued for a recent key or button press of the client that has the keyboard, single use, short life, void on later input elsewhere); the launcher's and the dock's launches carry a token
- [ ] A window that opens without a valid token: the owner's rule, behind a switch until answered; popups and dialogs of the focused client unchanged
- [ ] Checks in the compositor's parts for each token rule and for a token that must be refused; read by both outside readers; on main

## Log

- 2026-12-23T07:37Z assigned: t448-resize-corners
- 2026-12-23T07:37Z started
- 2026-12-23T07:46Z Design note written, for the coordinator's word: desktop/compositor/docs/activation.md on kit/t511-activation (4e961ac43). No code yet.
  - The rule: a token stands for the person's last press, and is good while that press is still the last one, once, for at most 10 s.
  - Found while reading: our renderer asks for a token without naming a press, so its tokens would open nothing until a small patch to our fork.
  - Correction to this task's text: D225, point 4, settles what a window without a valid token does. The words 'behind a switch until answered' in the goal and in the second item no longer hold; no switch is built.
  - Not measured yet: whether GTK, Qt, Firefox and Chromium really hand in the token they are started with.
- 2026-12-23T07:48Z The design note is accepted (4e961ac43): a token stands for the person's last press, once, for at most 10 s. Return sets the typing count to zero.
  - It lands in two parts. First, tokens are honored and an open app comes forward. The rule for windows without a token comes second, once our own starts carry tokens and the other toolkits are measured.
- 2026-12-23T07:48Z The design is accepted by the coordinator (10 s; Return sets the typing count to zero; the mark's look is a design round of the owner's). Two landings:
  - First: tokens are given and honored, so an open app comes forward. A new window without a token still takes the keyboard, as today.
  - Second: the rule for windows without a token, once the strip, the launcher, the renderer and the image's opener pass tokens, and GTK, Qt, Firefox and Chromium are measured.
  - Started on the first.
- 2026-12-23T07:49Z asked: May every app, sandboxed ones included, ask for a window to come forward? This is what makes pressing an open app's icon bring it to the front, and a link in one app open the browser on top. Today neither works. The rule is that it only works off your own last key press or click: once, within 10 seconds, and not if you have pressed anything since. An app that asks without that gets nothing but a mark that says it wants attention. It learns nothing about other apps. One effect you would notice: an app you start by typing a command in a terminal opens behind the terminal, with a mark, and the keyboard stays in the terminal. That follows from your earlier ruling that a window nobody asked for never takes the keyboard. We can't tell a program you just typed from one that started itself. Say so if you want terminals to be an exception. (1: Yes, every app may ask, under that rule; 2: Yes, but look for a way to let apps started from a terminal open in front; 3: Only our own apps for now)
