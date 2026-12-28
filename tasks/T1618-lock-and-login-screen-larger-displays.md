---
id: T1618
title: Lock and login screen: larger displays, with the prompt centered or at the bottom
status: done
owner: t1618-login-large
area: kit
created: 2026-12-26
updated: 2026-12-27T05:42Z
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

## Answer

- 2026-12-27T02:57Z option 1: At the bottom, on every display (my pick)

## Thread

- 2026-12-26T12:02Z agent, iteration 1: the login screen at five display sizes, in one window; Prompt: Centered (today) or At the bottom; Fitted or Full size
  - compare on 27 inch first, then ultrawide, then the laptop; the password is letmein (press the field to type)
  - My pick: at the bottom at every size, laptop too, so that there is one rule and the middle stays free for the picture.
  - The time and the prompt keep the laptop's size on a large display; say so if you want them larger there.
  - your turn: centered or bottom, and on the laptop too?
- 2026-12-27T02:56Z owner: Let's do the bottom option.
  - Downside on large screen is that changing user is far away. But let's go with this for now. We'll tweak when it gets some use.
- 2026-12-27T02:56Z agent: The bottom it is, on every display, the laptop too (tell me if you meant to keep the laptop centered).
  - Noted that the other users are far away on a large screen, to revisit after some use.
  - I'm now making it the default and writing the checks.
- 2026-12-27T03:10Z agent: The bottom place is now the default, checked, and with the Kit coordinator to land. The preview no longer has the Prompt switch; Display and Fitted / Full size are still there.

## Done when

- [x] The owner can see the login screen at the sizes of a laptop, a 24 inch, a 27 inch, a 32 inch and an ultrawide display, in one preview, and type the password in it
- [x] The prompt is shown centered as today and at the bottom, and the owner has said which one, and whether it holds on a laptop too
- [x] What the owner chose is in the prototype, in kit/design/lock-screen.md and in the page of the real lock screen

## Log

- 2026-12-26T11:44Z started
- 2026-12-26T11:44Z Plan sent to the Kit coordinator: a bottom place for the prompt as a prop on the lock screen, and one preview entry that fits the whole screen in the window at five display sizes.
- 2026-12-26T11:54Z Built on kit/t1618-login-large: the prompt can stand at the bottom (a tenth of the height), and a new preview entry shows the whole screen at five display sizes, fitted or at full size.
  - Looked at off screen: five sizes both ways, wrong password, Caps Lock, too many tries, one and eight people, sign-in and lock moves. Presses were sent as accessibility actions, not with a real pointer.
- 2026-12-26T12:02Z preview: canvas kit/t1618-login-large: Login screen: larger displays (compare)
- 2026-12-26T12:02Z asked: Where should the password prompt stand on the login screen? Open the preview to compare. (1: At the bottom, on every display (my pick); 2: At the bottom on larger displays, centered on a laptop; 3: Keep it centered)
- 2026-12-27T02:56Z The owner, 2026-12-26, in the thread:
  - "Let's do the bottom option.
  - Downside on large screen is that changing user is far away. But let's go with this for now. We'll tweak when it gets some use."
  - Taken as option 1, at the bottom on every display, and told so in the thread. Design declared right: entry "Login screen: larger displays (compare)", kit/t1618-login-large at 8245d72eb, the line under the field a tenth of the screen's height above the lower edge.
- 2026-12-27T02:57Z answered: option 1 (At the bottom, on every display (my pick))
- 2026-12-27T02:59Z The bottom place is now the default of the lock screen prototype (0c5a012c3), written in kit/design/lock-screen.md, and as the number step 5 takes over in desktop/compositor/docs/proposals/lock-and-sign-in.md. The compositor's cover, which runs today, is left as it is (the Kit coordinator's word): it is a stand-in.
  - Checks running as hosted job gh-52047668460: clean, and three faults put back.
- 2026-12-27T03:10Z checked: The owner can see the login screen at the sizes of a laptop, a 24 inch, a 27 inch, a 32 inch and an ultrawide display, in one preview, and type the password in it
- 2026-12-27T03:10Z checked: The prompt is shown centered as today and at the bottom, and the owner has said which one, and whether it holds on a laptop too
- 2026-12-27T03:10Z Checks done, head 0c5a012c3, handed to the Kit coordinator.
  - Hosted job gh-52047668460: type check ok; lock-screen part clean 43 PASS, 0 FAIL; main's centered prompt, no give-way on a low display, and no on-screen limit each turned their expected line red. Its picture step did not run (a fault of the job script).
  - Hosted job gh-52048489605: 27 screen entries drawn, 0 failed, picture checks pass.
  - Both are trials, not the landing run.
- 2026-12-27T03:35Z Merged main (the thirty-sixth) into the branch: head fbf72b81a, no conflict. Hosted job gh-52050937977 on it: type check ok, lock-screen part 43 PASS 0 FAIL, 27 screen entries 0 failed, picture checks pass. Handed in for the thirty-seventh.
- 2026-12-27T05:42Z checked: What the owner chose is in the prototype, in kit/design/lock-screen.md and in the page of the real lock screen
- 2026-12-27T05:42Z done

## Result

On main with the thirty-seventh build (baca367e1).

The password stands at the bottom on every display, as the owner chose for now, in the prototype, in kit/design/lock-screen.md and in the page of the real lock screen.

The real lock screen with this look is step 5 of that page and is not built yet.
