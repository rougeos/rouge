---
id: T1618
title: Lock and login screen: larger displays, with the prompt centered or at the bottom
status: in-progress
owner: t1618-login-large
area: kit
created: 2026-12-26
updated: 2026-12-26T12:02Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T310
preview: canvas kit/t1618-login-large: Login screen: larger displays (compare)
---

## Goal

The owner, 2026-12-26, in the chat with the Kit coordinator:

"One thing: I'd like to have a task to preview the login screen on larger displays. I might want to align the password prompt to the bottom rather than centered."

Today the picture, the name and the password field stand in the middle of the space under the time, as the owner asked on T310 (2026-12-21). That was judged at 1440 by 900 only. On a larger display the same rule leaves the prompt alone in a large empty space.

A design round: the same screen at the sizes of real displays, with the prompt centered as today and at the bottom, to flip between. The lock screen and the sign-in screen are one design, so the answer holds for both.

## Choice

Where should the password prompt stand on the login screen? Open the preview to compare.

1. At the bottom, on every display (my pick)
2. At the bottom on larger displays, centered on a laptop
3. Keep it centered

Lean: 1

## Thread

- 2026-12-26T12:02Z agent, iteration 1: the login screen at five display sizes, in one window; Prompt: Centered (today) or At the bottom; Fitted or Full size
  - compare on 27 inch first, then ultrawide, then the laptop; the password is letmein (press the field to type)
  - My pick: at the bottom at every size, laptop too, so that there is one rule and the middle stays free for the picture.
  - The time and the prompt keep the laptop's size on a large display; say so if you want them larger there.
  - your turn: centered or bottom, and on the laptop too?

## Done when

- [ ] The owner can see the login screen at the sizes of a laptop, a 24 inch, a 27 inch, a 32 inch and an ultrawide display, in one preview, and type the password in it
- [ ] The prompt is shown centered as today and at the bottom, and the owner has said which one, and whether it holds on a laptop too
- [ ] What the owner chose is in the prototype, in kit/design/lock-screen.md and in the page of the real lock screen

## Log

- 2026-12-26T11:44Z started
- 2026-12-26T11:44Z Plan sent to the Kit coordinator: a bottom place for the prompt as a prop on the lock screen, and one preview entry that fits the whole screen in the window at five display sizes.
- 2026-12-26T11:54Z Built on kit/t1618-login-large: the prompt can stand at the bottom (a tenth of the height), and a new preview entry shows the whole screen at five display sizes, fitted or at full size.
  - Looked at off screen: five sizes both ways, wrong password, Caps Lock, too many tries, one and eight people, sign-in and lock moves. Presses were sent as accessibility actions, not with a real pointer.
- 2026-12-26T12:02Z preview: canvas kit/t1618-login-large: Login screen: larger displays (compare)
- 2026-12-26T12:02Z asked: Where should the password prompt stand on the login screen? Open the preview to compare. (1: At the bottom, on every display (my pick); 2: At the bottom on larger displays, centered on a laptop; 3: Keep it centered)
