---
id: T539
title: Sidebar: the scroll fade in every sidebar
status: in-progress
owner: scroll bar agent
area: kit
created: 2026-12-22
updated: 2026-12-23T06:35Z
waiting: the owner
preview: canvas kit/t539-fade-default: Tasks: the sidebar's scroll fade (compare); Files: the sidebar's scroll fade (compare)
---

## Goal

The owner, 2026-12-22, in T298's thread:

"Let the app coordinator know that we should scrollfade in all sidebars."

The library's part: the scroll fade (the list fading out at the top and bottom of its scroll area, with the two values settled in T298) becomes the Sidebar's own behaviour, with no prop to ask for it, so that every app gets it by updating.

What it meets, from the agent's reading: today the fade is a prop, off by default, on in no real app. Turning it on moves the list onto the panel's lines and assumes the caller gives no padding above the list, so the Sidebar must take that padding over. About 30 entries draw a Sidebar, roughly 120 pictures.

One thing is the owner's own: in the Tasks app the sidebar's first row is aligned with the first row of the task list (T150, at the owner's request). That alignment is kept; if the fade cannot keep it, the two are shown to the owner before anything lands.

The canvas's own list and the Messages prototype do not use the Sidebar; a fade there is said, not built here.

## Thread

- 2026-12-22T17:37Z agent, iteration 1: Every sidebar now has the scroll fade, with the T298 values. Two entries: Tasks and Files, each with a switch against today and a shorter window below so the sidebar scrolls.
  - Look at:
  - Tasks: at rest its sidebar is unchanged; the first row stays level with the task list's.
  - Files: every row is 4 pt higher, and the Favorites title sits on the panel's top line (the 0 you chose).
  - Tasks' switch shows the one catch. On the line, the 4 pt of fade at rest softens the top edge of a selected first row's highlight (Inbox here; also the code examples and the launcher's list). First row clear puts that row 4 pt down, under the fade. Files doesn't show it, because Favorites has its title above it.
  - Not decided: in the library's Sidebar cards (Components / Sidebar), the bar's top end meets the card's rounded corner while scrolling. The apps' own Files is checked after this lands.
  - your turn: for Tasks, level with the list, on the line, or first row clear; for the other apps, clear or on the line; or what to change

## Done when

- [ ] The fade is the Sidebar's behaviour; the prop is gone; a caller's own top padding is taken over by the Sidebar
- [ ] The Tasks app's first-row alignment (T150) holds, shown by its check
- [ ] A design round with the owner on the Tasks app and the Files prototype with the fade, before the checks
- [ ] Pictures and the behaviour checks that read sidebar positions brought to the new values, each argued; changes.md; the apps coordinator told

## Log

- 2026-12-22T17:23Z started
- 2026-12-22T17:23Z Started on branch kit/t539-fade-default from main at 1574610a. First step: counting which entries and apps draw a Sidebar and how far each one's first row moves, for the coordinator before any picture changes.
- 2026-12-22T17:35Z The count (off-screen pictures at scale 2, main against the change, byte for byte; first rows read from the trees):
  - 336 pictures, 92 changed in 46 entries; none without a sidebar.
  - Files prototype and the entries that show its window (36 entries): first row 4 pt up, the pane's padding taken over with no room (T298's value).
  - Tasks app (15 entries): no move and no picture changed; its first row kept level with the task list's (T150) by a room of 7 pt inside the list.
  - Code examples, the launcher's list, the Sidebar entries (11): no move; the fade itself shows (the 4 pt rest fade over a selected first row, the bottom fade where rows overflow).
  - Sent to the coordinator with two points for its call. Branch at 97a31572 ([skip ci]), compare entries for the round added.
- 2026-12-22T17:36Z The agent's count before any picture changes (off-screen, scale 2, light and dark; 336 pictures on main and with the change): 92 change, in 46 entries, none outside a sidebar.
  - The Files prototype's first row moves up 4 points (its pane's padding taken over, inset 0 as settled in T298), alone and inside 30 desktop entries. The Tasks app does not change at rest: a top inset of 7 keeps its first row level with the task list's (T150). In the code examples and the launcher the rest fade lies over the top 4 points of a selected first row's highlight.
  - The coordinator's calls: the bar's end in a rounded card is left and named as not decided; the top inset prop stays for the Tasks app; the faded highlight of a selected first row is shown to the owner with a second choice beside it.
- 2026-12-22T17:37Z preview: canvas kit/t539-fade-default: Tasks: the sidebar's scroll fade (compare); Files: the sidebar's scroll fade (compare)
- 2026-12-22T17:37Z Iteration 1 posted; preview set on the two compare entries (branch at 0efa98ee). The coordinator's calls: rounded-card bar ends left open and named; topInset stays, scrollFade goes after the round; the faded highlight of a selected first row shown, with a 'first row clear' position.
- 2026-12-22T17:37Z Iteration 1 is with the owner: two compare entries, Files (Scroll fade / Today) and Tasks (Fade, level with the list / on the line / first row clear / Today), each with a shorter second window so the sidebar scrolls. The coordinator looked at the off-screen pictures of both, light and dark: in Files the first section's title sits on the card's top line and the selected Home row is clear of the fade; in Tasks the default keeps the first row level with the task list's.
- 2026-12-22T18:37Z No answer yet in the thread an hour after iteration 1 (posted about 17:45Z); the task is in the owner's inbox. Still waiting, nothing else in progress.
- 2026-12-23T06:35Z The session restarted. Thread and file read first at 06:35Z on 2026-12-23: no word from the owner since iteration 1, which was posted at 17:37Z (the entry above says about 17:45Z, wrongly). The waits are running again; the branch is unchanged at 0efa98ee.
