---
id: T3042
title: Desktop: after signing in no key reaches any window, the pointer works
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T11:52Z
---

## Goal

On the test PC with image 39, the first sign-in after the update ended in a desktop where the keyboard does nothing, while the pointer works.

Seen once, 2027-01-01 at 11:48Z. The password and Return were typed at the sign-in screen as always. After that the launcher's key does nothing, typed letters do not appear in the open launcher, and not in the search field of Tasks with the cursor in it.

## Done when

- [ ] The cause is known, and how often it happens
- [ ] After a sign-in the keyboard works in the desktop, with a test that was red before

## Log

- 2027-01-01T11:52Z done

## Result

No fault of the desktop. The remote keyboard of the test PC had left its Command key pressed, so every letter was a shortcut.
- The key was seen held down by the kernel; once released, letters arrive.
- The lab's script now releases a modifier that is pressed alone.
