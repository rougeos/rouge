---
id: T1912
title: Menu: a section's heading reaches a screen reader
status: queued
owner: t430-menubar
area: kit
created: 2026-12-27
updated: 2026-12-27T02:15Z
---

## Goal

Somebody who can't see a menu hears which section a row belongs to.

Today the heading of a section is drawn and told to nobody. Two apps that don't answer share one menu, with a section for each and "Force Quit" in both. A screen reader says "Force Quit" twice and names no app. The wrong row ends the wrong app, with its unsaved work.

- Found by the press check of T662's third look. It holds for every menu of ours that has headings.
- The rows can't simply be put into a group: a press by VoiceOver then doesn't reach them (T535, T1058).
- To try: the heading with a role of its own, or each row carrying its heading as its description.

T662's item isn't shipped with two apps in it before this is done.

## Done when

- [ ] A section's heading in a menu we draw is told by assistive technology, with the rows it stands over; read on Linux in the accessibility tree, with a check seen red on main's code
- [ ] A press by assistive technology still reaches every row, on Linux and on macOS (T535, T1058)
- [ ] The system's own menus on macOS are looked at too: they say the heading, or it is written down that they do not
