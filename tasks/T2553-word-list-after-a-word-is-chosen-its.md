---
id: T2553
title: Word list: after a word is chosen, its program now and then keeps the old words
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T09:52Z
---

## Goal

The list of words (pinyin) goes from the screen when a word is chosen, and its program then draws an empty list. Now and then it does not: seconds later the program still has the old words.

Seen twice in the check `typing-item.word`: once on x86_64 on 2026-12-29 and once on arm64 in the early run of the 70th joint branch (52462755230, behaviour-1). The desktop had told the list's state number 7, with no words; the program had said "drawn" for number 6 only, 5 seconds later.

What it may mean for a person: the next letter's list comes late or not at all, as the desktop waits for the program to have drawn it.

## Done when

- [x] The cause is found and shown by a check that fails without the repair
- [x] After a word is chosen, the program draws the empty list, in 200 rounds on both processors

## Log

- 2026-12-29T06:49Z assigned: t2553-word-list
- 2026-12-29T06:49Z started
- 2026-12-29T06:52Z Cause by reading: kept_hide takes the panel off the layer map while a frame callback of its last commit may wait; no pass sends it then, and only the next commit would, which the program never makes. Repair 95ea0dbf3d (kept_hide calls kept_call) with a new check line in step word_list. Hosted jobs gh-52467935447 (arm64), gh-52467948405 (x86_64): fault and repair, step and real program.
- 2026-12-29T07:38Z Result at 95ea0dbf3d (branch kit/t2553-word-list).
  - gh-52467935447 arm64, gh-52467948405 x86_64: new check red without the repair (3 of 5 callbacks) and green with it (5 of 5); compositor steps word_list, kept_panels, switcher_row, launcher 112 pass 0 fail (pixman); 711 unit tests and clippy green.
  - Real program without the repair, 60 Hz: the first 5 choices of 5 kept the old words; the next letter's list came after 21-23 ms. With it: 200 of 200 and 60 of 60 (10 Hz) clean on both processors.
  - 'drawn' staying one behind after a choice is normal, with the repair too: the fault shows in the words the program keeps.
  - Parts launcher and switcher: gh-52471734774, gh-52471758805, 77 pass 0 fail. (In the first pair launcher.system-helper failed: the job had not built the helper.)
- 2026-12-29T07:40Z assigned: kit-coordinator
- 2026-12-29T07:40Z Joined into the 70th build. The list left the screen while it still waited for its turn to draw, and that turn never came, so it kept the old words. The new check is red without the repair on both processors, and with it 260 of 260 choices were right.
- 2026-12-29T09:52Z checked: The cause is found and shown by a check that fails without the repair
- 2026-12-29T09:52Z checked: After a word is chosen, the program draws the empty list, in 200 rounds on both processors
- 2026-12-29T09:52Z done

## Result

On main with the 70th build. The word list no longer keeps old words after a choice: 260 of 260 right, and the check is red without the repair.
