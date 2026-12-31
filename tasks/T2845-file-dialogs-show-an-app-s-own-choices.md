---
id: T2845
title: File dialogs: show an app's own choices, such as Encoding, and return them
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T02:05Z
parent: T625
---

## Goal

An app can add its own choices to a file dialog: a text editor's Encoding, for example, as a menu or a check mark. The dialog shows them and gives the app what the person chose.

Today the first version leaves them out, as decided: the app gets the value it wanted to begin with, and the person does not see that there was a choice.

## Done when

- [ ] The request and the answer carry the app's choices, with limits, through the portal's service and the framework
- [ ] The apps coordinator has the interface; Files draws the menus and check marks
- [ ] Checks: the first value, a changed one, a check mark, a list too long
- [ ] Landed on main
