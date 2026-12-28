---
id: T1790
title: Desktop: the menu bar is reached from the keyboard
status: in-progress
owner: t2200-system-menu
area: kit
created: 2026-12-26
updated: 2026-12-28T15:56Z
---

## Goal

Whoever uses the keyboard alone, or a screen reader, cannot reach the menu bar today: not the system's menu, not the clock with the Control Center behind it, not the status items.

A menu opened by a key has its first item chosen since T1756. What is missing is the way into the bar.

On a Mac it is Control-F2 for the menus and Control-F8 for the status items. Which key it is here is a small question of its own, asked with a proposal, and it goes on the list of the system's keys.

## Done when

- [ ] A key brings the keyboard to the bar from any app, and Escape or the same key gives it back to the window that had it
- [ ] The arrows go along the bar and open its menus with their first item chosen; a screen reader hears each by its name
- [ ] No app can take that key, and it does nothing while the screen is locked

## Log

- 2026-12-27T13:32Z The owner, 2026-12-27, on T1639: "That key can also work outside of fullscreen mode, to maybe open the first menu to the left, so that left right up down keyboard nav is easy from there, and ESC closes the menu and restores focus where it was."
  - So it is one key everywhere:
  - Over an app in full screen, and in a game that has taken the pointer, it brings the bar with the first menu open.
  - Anywhere else it opens the first menu at the left.
  - Escape closes the menu, and the window that had the keyboard has it again.
  - It can be tried in T1639's next preview with a stand-in key. Which key it really is, is asked here.
- 2026-12-27T14:23Z From T1639: a kit menu closed with Escape leaves the focus on its title in the bar, not where it was before (kit/crates/backend-rune/src/overlay.rs: the overlay returns focus to its anchor, focus_return(key)). The preview puts it back itself; the real key needs this from the bar or the compositor.
- 2026-12-27T21:24Z The bar has no menu of its own to open yet: the mark at the far left opens nothing. So this goes on together with the system menu, in one design round; which key it is, is asked there.
- 2026-12-27T21:25Z assigned: t2200-system-menu
- 2026-12-28T01:02Z The library's half is on main with 1df86d3c0: a menu opens with its first item chosen by a request, and closes by the same key. The key itself waits for the owner's answer to T2200's round.
- 2026-12-28T12:48Z The key is on main since 58f22078d: Control-Escape opens the system menu from any app, Escape gives the keyboard back, no app can take it, and it does nothing while the screen is locked. Item 2, the arrows along the whole bar and what a screen reader says there, is still to be checked.
- 2026-12-28T15:44Z Item 2, the arrows along the whole bar, begins now that the system's, the network's, the sound's and Bluetooth's menus stand.
- 2026-12-28T15:44Z started
- 2026-12-28T15:47Z Began on kit/t1790-bar-keys, from kit/joint-63c. What stands today: the key opens the system menu; Left and Right do nothing in it, as each item of the bar is a menu by itself.
  - The plan is with the coordinator, since the library's Menu has to change: a row that menus join by themselves, with the next one found by where it is seen.
  - Where an arrow has two meanings: a menu whose first row is a slider opens with no row chosen, so the arrows go on along the bar; Down chooses the slider, and then they move it. In the Control Center they go along the bar until Down or Tab goes in.
- 2026-12-28T15:56Z The plan is approved, and the first whole state is e106136ab on kit/t1790-bar-keys, on top of T2389's branch.
  - A row that the bar's menus join by themselves; the clock takes a place in it.
  - Plain tests pass: the order as seen, mirrored too (5), the arrows in a row's menus and in a menu alone (6), the edge given back once the keyboard has gone, or after one second at the latest (5).
  - Two hosted jobs are running: ten parts on the real programs, and the new check with ten faults, plus one for a menu alone.
