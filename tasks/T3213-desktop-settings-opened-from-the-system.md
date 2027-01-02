---
id: T3213
title: Desktop: Settings opened from the system menu, or again at sign-in, is without the keyboard
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T11:13Z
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
- 2027-01-02T09:15Z Image 48, with the next desktop: Settings had the keyboard, but the system menu's key then did nothing, twice in a row. Later in the same session it worked. Kit has the details; the test runs again on image 48.
- 2027-01-02T09:26Z Ruled out by reading: a late menu without a grab cannot hold the keyboard (only a granted popup grab or a surface that takes it exclusively keeps a new window both without the keyboard and waiting). A first probe on hosted runners did not run (no built compositor for them); now running it on the build machine, run 20270102-092611-698c.
- 2027-01-02T09:28Z The run of image 47 was made again: this time Settings had the keyboard after 0.6 seconds and all of the test passed. So the fault comes now and then: once in two runs.
- 2027-01-02T09:29Z From the base system: main's job run again on the same image (desktop 97, same kind of runner) is green. Settings had the keyboard after 0.6 s, and the menu opened and gave it back. So the fault was seen in one of two runs on hosted runners, and not in the one run with desktop 98. More repeats are going.
- 2027-01-02T09:50Z Image 48, virtual Mac: idle, 24 of 24 rounds right (menu in 70-410 ms), and 23 openings plus 4 restored windows had the keyboard. Under load on a busy host, 3 rounds where the menu took about 1 s and Settings was then not opened by Return; details being checked.
- 2027-01-02T09:55Z Not reproduced: 165 fresh sessions in G43's order on the build machine (92 as it is, 73 on 4 processors with 10 busy loops), Settings by the keys with no window open, random delays before it starts; each time it had the keyboard and the menu opened right after (one round where Settings never started was the probe's own stand-in). Desktop 97 to 98 changed nothing in who gets the keyboard (compositor the same; only the menu's wait and helper, T3191). Added 557106dcaa: the journal will name what holds the keyboard; being checked.
- 2027-01-02T10:37Z The journal lines are in (557106dcaa): a window shown while a menu is open is logged as on a popup, with the grabs; the system menu's part passes (0 failures), 37 activation unit tests pass (hosted run 53284686245, trial). Cause not found; nothing repaired. For the base's test: its journal excerpt is the last 40 lines, so print the compositor's lines too.
- 2027-01-02T10:37Z Not found and not repaired: 165 fresh sessions in the test's order, half of them on a busy computer, and Settings had the keyboard each time.
  - Desktop 100 writes to the journal what holds the keyboard when a window is shown without it (557106dcaa, read by the coordinator; windows by number only).
  - The base system's test is asked to print the compositor's lines when it fails. The task waits for the next time it is seen.
- 2027-01-02T11:13Z Image 48/keys image also checked: drag Files to Text Editor opens the file; Software's Update All updated a changed app (with under 2 GB free it says there is not enough space, as designed).
