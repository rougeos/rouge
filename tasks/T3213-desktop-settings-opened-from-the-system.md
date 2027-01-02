---
id: T3213
title: Desktop: Settings opened from the system menu, or again at sign-in, is without the keyboard
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T08:38Z
---

## Goal

A window that the person opens has the keyboard when it is shown, so that typing goes to it.

Seen once, in the base system's test of the system menu (G43, x86_64, main's run 53263018745, desktop 97). The runner was not slow: its fixed work took 0.9 times the usual time.

- By the keys, Settings was chosen in the system menu. It opened, and had not the keyboard for the 40 seconds that the test waits
- The menu opened and closed afterwards gave the keyboard to no window either
- After signing out and in, Settings came back with the session, and again had not the keyboard within 10 seconds
- Chosen with the pointer in that second session, it had the keyboard after 0.6 seconds

It is not T3191: there the menu did not open, and here it opens each time.

## Done when

- [ ] The cause is known and shown by a check that fails without the repair
- [ ] An app opened from the system menu by the keys, and one opened again at sign-in, has the keyboard when it is shown

## Log

- 2027-01-02T08:35Z started
- 2027-01-02T08:38Z From the failed run's log: before Settings was opened no window existed; the pointer pass in the second session did not open it anew (it was already there), so that it worked by the pointer says nothing. The restore case follows from the first: nobody had the keyboard at sign-out. Trying to reproduce: a probe on hosted runners, no window open, Settings chosen by the keys.
