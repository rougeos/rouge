---
id: T2318
title: Text fields: an app can know the word that a typing method has not finished
status: queued
owner: kit coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T06:49Z
---

## Goal

Our own text fields do not know that a word is still being put together with a typing method. Until it is finished it is drawn, but it is no part of what the app reads.

T1922's trial found it: finished text arrives, unfinished text is not told to the app. A search field that filters while one types shows nothing until the word is finished.

An app should be able to read both: the field's value, and that the word at the caret is unfinished. What an app gets as its value while a word is unfinished is decided from how others do it, before it is built. It belongs together with T2303, the same for a page's fields.

## Done when

- [ ] What an app reads while a word is unfinished is written down, with its reasons
- [ ] A check types an unfinished word in a field and a text area and reads what the app was told; seen red once
- [ ] On main, with a note for the apps
