---
id: T2553
title: Word list: after a word is chosen, its program now and then keeps the old words
status: in-progress
owner: t2553-word-list
area: kit
created: 2026-12-29
updated: 2026-12-29T06:52Z
---

## Goal

The list of words (pinyin) goes from the screen when a word is chosen, and its program then draws an empty list. Now and then it does not: seconds later the program still has the old words.

Seen twice in the check `typing-item.word`: once on x86_64 on 2026-12-29 and once on arm64 in the early run of the 70th joint branch (52462755230, behaviour-1). The desktop had told the list's state number 7, with no words; the program had said "drawn" for number 6 only, 5 seconds later.

What it may mean for a person: the next letter's list comes late or not at all, as the desktop waits for the program to have drawn it.

## Done when

- [ ] The cause is found and shown by a check that fails without the repair
- [ ] After a word is chosen, the program draws the empty list, in 200 rounds on both processors

## Log

- 2026-12-29T06:49Z assigned: t2553-word-list
- 2026-12-29T06:49Z started
- 2026-12-29T06:52Z Cause by reading: kept_hide takes the panel off the layer map while a frame callback of its last commit may wait; no pass sends it then, and only the next commit would, which the program never makes. Repair 95ea0dbf3d (kept_hide calls kept_call) with a new check line in step word_list. Hosted jobs gh-52467935447 (arm64), gh-52467948405 (x86_64): fault and repair, step and real program.
