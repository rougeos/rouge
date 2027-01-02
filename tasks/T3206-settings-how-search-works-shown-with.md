---
id: T3206
title: Settings: how search works, shown with examples
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T08:23Z
waiting: the owner
parent: T372
preview: canvas kit/t3206-settings-search: Settings: search, try it; Settings: search, what pressing a result does; Settings: search, the states
---

## Goal

Typing a few letters in Settings leads to the right setting at once, and the owner has seen on examples how that works.

The owner, in the thread of T372, 2027-01-02: "We also need examples of how the search will work, but I think we'll do that in a different task." And earlier, in T372: "Also: great, fast search."

To show, in the real Settings window of T372's design:

- What is found: a setting, a page, a word that people use for something we name otherwise, a device or an app by its name
- How the results look while typing, and how they are ordered
- What pressing one does: go to the row and mark it, or turn a switch right there
- No result, a typing error, another language
- All of it with the keyboard alone

The prototype has a first search already; the examples start from it.

## Thread

- 2027-01-02T08:23Z agent, iteration 1: How search could work in Settings, in three entries. The first is the one to try.
  - "Settings: search, try it": a live window, with words to press beside it. Or type your own, anywhere in the window.
  - It finds settings, pages, devices and apps, also by words we do not use ourselves: "resolution" finds the size of the screen, and the result says why it is there.
  - A typing error is forgiven when nothing else matches ("blutooth").
  - The arrows move between results, Return opens the marked one, Escape clears.
  - "What pressing a result does", two ways next to each other:
  - A: every result takes you to its page and marks the setting.
  - B: a switch or a choice can be changed right in the result. Pressing anywhere else on the row takes you there. (my pick, and what the first entry does)
  - "The states": while typing, nothing found, a German word on an English computer, a typing error.
  - It is fast: the search itself takes well under a thousandth of a second.
  - Looked at in pictures, light and dark. Not tried in a real window yet: the keyboard while the cursor is in the field, and the word buttons.
  - Your turn: A or B? And should a word in another language find the setting too?

## Done when

- [ ] The owner has tried examples of searching in Settings, and has said how it works and looks
- [ ] The rules are written down for Apps, who build Settings: what is found, in which order, what a result shows and what pressing it does

## Log

- 2027-01-02T08:14Z started
- 2027-01-02T08:18Z Search rules, results list with arrows and a marked row brought into view, and the three canvas entries written (types clean); the branch's native module is building on this Mac for the stills.
- 2027-01-02T08:21Z Commit 954a186274 on kit/t3206-settings-search: the three entries 'Settings: search, try it', '…what pressing a result does', '…the states', and the rules in AREAS.md, 'Search'.
  - Search measured over 201 entries: 0.015 ms a query in the middle case, 0.16 ms at worst (Node, Apple M5).
  - Types clean; stills looked at in light and dark. Keyboard tried on the component only, not in a live window.
  - Ready for the coordinator to look; nothing posted in the thread.
- 2027-01-02T08:23Z preview: canvas kit/t3206-settings-search: Settings: search, try it; Settings: search, what pressing a result does; Settings: search, the states
- 2027-01-02T08:23Z Examples looked at by the coordinator in stills, light and dark (954a186274), and posted: one window to try, two ways a result can be pressed, and the states. The rules are in the prototype's AREAS.md, section Search.
  - Missing in the library, for the real Settings: the search field cannot be focused from code and cannot name the marked result to a screen reader, and a row cannot be scrolled to or focused.
  - Not checked: the live keyboard, a screen reader, and where the page stands after Escape.
