---
id: T3111
title: Notes: before a second window, text that could not be saved passes to the editor that stays
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T20:24Z
parent: T3099
---

## Goal

When two editors show one note and the one that typed closes just as its write fails, the other falls back to the older saved text. What was typed is gone, and nothing asks about it.

Notes has one window today, so nobody can meet this. It has to be repaired before Notes gets a second one.

Found by the reader of T3099 (probe 7 on kit/t3099-review). The refused text should become the draft of the editor that stays. The test “text refused as its editor closes…” expects today that the text is gone, and changes with it.

## Done when

- [ ] With two editors on one note, text whose write fails as one of them closes stays in the other as its draft, with Retry and Save a Copy
- [ ] A write refused while the last editor is taken down is asked about, or it is shown that this cannot be reached
