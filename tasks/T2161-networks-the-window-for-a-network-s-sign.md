---
id: T2161
title: Networks: the window for a network's sign-in page
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-30T02:14Z
blocked: T2686: the window needs a page that keeps nothing (a private profile), and the page object of T2685
parent: T751
---

## Goal

A hotel's or an airport's network often wants a page filled in before it lets anything through. The page opens in a window of the desktop's own, never in the person's browser.

The owner on T607: "Yes, like macOS".

The base notices such a network and says so in the network service's file (T751). The desktop's part is the window and the menu's words: "Connected" where the base does not know whether the internet is there, never "Online".

It waits for the web view in a program of its own (T2054) and for the Wi-Fi menu's round (T1897).

## Done when

- [ ] The window opens by itself once for each join, and is closed when the network no longer asks for a sign-in
- [ ] It shows the network's name and the page's address outside the page's reach, and does not look like a dialog of the system
- [ ] It keeps nothing, knows no saved sign-ins, and never goes full screen
- [ ] Its way out is only the base's own, seen with a network of the test's own
- [ ] The look is settled with the owner in a design round

## Log

- 2026-12-27T19:39Z The base takes the field with the page's address out before it was ever filled: the address is a stranger's text and may hold the computer's own. The window always opens the one fixed address, and the network sends it on to its page. So the window is told no address at all.
- 2026-12-28T08:28Z Agreed with the base and Apps on 2026-12-28, before the window is built:
  - The network service will say what the window opens (`sign_in_open`), always http and an address in numbers. Absent, or anything else: `http://192.0.2.1/`.
  - The setup of a new computer opens the same window, after its network choice (D453). So the window must also work where no menu bar runs.
- 2026-12-29T10:36Z assigned: t2161-signin-window
- 2026-12-29T10:39Z started
- 2026-12-29T10:39Z Begun on kit/t2161-signin-window: the window's life, its frame, the address to open and a canvas entry, all left switched off until the page's half exists.
- 2026-12-29T10:48Z Written and pushed (8a91cb2453), not mounted anywhere: the window's life, its frame, the address to open, a canvas entry. Hosted arm64 jobs gh-52503915070 (types, 59 and 604 tests, 12 faults seen) and gh-52503929447 (6 pictures) pass. Needs both outside reviews before a merge; not tried in a running window.
- 2026-12-29T10:49Z The first piece is written on kit/t2161-signin-window (8a91cb2453): when the window opens and closes, its frame, the address it opens, the name it shows. Twelve faults put back were each seen red (gh-52503915070).
  - Nothing opens it yet, so nobody sees an empty window. The page itself waits for the web view in a program of its own (T2054).
  - Next, by a new agent: a real window opened by the desktop's program, and a way to open it again from the menu. Then both outside reviews.
- 2026-12-29T10:49Z assigned: t2161-signin-second
- 2026-12-29T11:00Z Second piece on kit/t2161-signin-window (e8a2c4bc6b): the desktop's program cannot open an ordinary window (a program declared without one has no window handling), so the window part stops at a proposal. Added, still switched off: only a remote numeric address is opened; a row in the Wi-Fi menu opens the window again and opening the list has the network asked again; one 'not known' no longer closes the window. Hosted checks running.
- 2026-12-29T11:07Z Checked at e8a2c4bc6b: types clean, shell-controls 64, menubar 38, shell 35, system 604 pass (2 skipped), arm64 gh-52506274838 and x86_64 gh-52506288266; 9 faults put back each seen red (gh-52506303309 for 8, gh-52507074582 for the ninth). A probe shows the desktop's program opens no window while a normal app's window is listed (gh-52506319954). Not mounted, no page loaded.
- 2026-12-29T11:07Z The second piece is on the same branch (e8a2c4bc6b), read by the coordinator, still switched off.
  - The desktop's own program cannot open an ordinary window (gh-52506319954). Decided: the sign-in window becomes a small program of its own, with none of the desktop's rights. A page from an unknown network then never runs inside the desktop, and closing it cannot end the desktop.
  - Built: a row in the Wi-Fi menu that opens the window again, a fresh look at the network as the list opens, and one answer of 'not known' no longer closes the window.
  - Tests are green on both processors, and nine faults put back were each seen red (gh-52506274838, gh-52506288266, gh-52506303309, gh-52507074582). None of it has run in a real desktop.
  - Left: the small program with the page (after T2054), a row for a network by cable, never full screen, both outside reviews.
- 2026-12-29T11:07Z assigned: kit-coordinator
- 2026-12-29T11:07Z blocked: T2054: the page is drawn by a program of its own, and this window goes into the same kind of program
- 2026-12-30T02:14Z blocked: T2686: the window needs a page that keeps nothing (a private profile), and the page object of T2685
