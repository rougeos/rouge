---
id: T3054
title: Sidebar and buttons: Alt and an arrow are not taken as the arrow alone
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T12:17Z
parent: T3035
---

## Goal

Where the shortcut key is Control, Alt-Left is the usual key for Back. In Software it did nothing while the sidebar, or a button of the page, had the keyboard. Seen in a real window on a hosted runner, 2027-01-01.

Read in the code, not proved: the sidebar claims the arrow whatever Alt says (claims_key in kit/crates/core/src/props.rs), so the key never reaches the window’s commands.

An arrow with Alt, Control or Command held is a shortcut, and belongs to the window unless the control has a use for that very combination, as a text field has.

## Done when

- [ ] Alt-Left goes Back in Software from the sidebar, from a button and from the page, with real keys
- [ ] Plain arrows still move in the sidebar, and a text field keeps its word steps
