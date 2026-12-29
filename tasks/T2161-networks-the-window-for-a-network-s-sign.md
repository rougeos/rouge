---
id: T2161
title: Networks: the window for a network's sign-in page
status: in-progress
owner: t2161-signin-second
area: kit
created: 2026-12-27
updated: 2026-12-29T11:00Z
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
