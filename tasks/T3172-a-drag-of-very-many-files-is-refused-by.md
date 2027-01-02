---
id: T3172
title: A drag of very many files is refused by every window of ours, also by one that takes text
status: done
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T03:45Z
parent: T3142
---

## Goal

Found by Apps while files were made to leave Files by a drag (T3143).

A window of ours reads at most 1 MiB of file addresses from a drag, some 8,000 files. Above that it is to take none of them.

A window that takes text as well as files still lights up, and gets the whole list of paths as text: about 570,000 characters for 2,000 files with long names.

It is repaired before files can be dragged out of Files, so for Desktop 97.

## Done when

- [x] A drag of files whose list is over the limit lights up no window of ours and drops nothing, a window that takes text included; a check is red without the change
- [x] kit/docs/drags.md says so, and that a drag begun on a selected row without a file starts nothing, even if other selected rows have one

## Log

- 2027-01-02T01:03Z assigned: t3157-text-size
- 2027-01-02T01:03Z started
- 2027-01-02T01:04Z Read the code. Where the rule breaks is not in the kit: the renderer's own code, on finding the file list over 1 MiB, goes on with the text beside it, both as the drag comes over and at the drop. The kit is only ever given that text and cannot know files came with it. So it needs a change on the renderer's fork; nothing changed, told the coordinator.
- 2027-01-02T01:04Z blocked: Waiting on kit-coordinator: the repair is on the renderer's fork, whose pin another task is moving.
- 2027-01-02T01:05Z started
- 2027-01-02T01:05Z started
- 2027-01-02T01:07Z Fork commit on rougeos/rune, branch kit-t3172-too-many: d28a03ddf864d689c79b1bd9a58711303858ab99 (on today's pin). Too large coming over refuses the offer, too large at the drop ends it with no text. Next: kit's check red without and green with it, on both processors.
- 2027-01-02T01:29Z Proved on hosted arm64 and x86_64: without the fork commit 8 of the new checks fail (the window lights up and is given the paths as text, and so is a text field); with it all pass. Renderer pin moved to pin-2027-01-01e, checked to compile with the lock as it is. Head 88d9178966 on kit/t3172-too-many, ready for the coordinator.
- 2027-01-02T01:29Z checked: A drag of files whose list is over the limit lights up no window of ours and drops nothing, a window that takes text included; a check is red without the change
- 2027-01-02T01:29Z checked: kit/docs/drags.md says so, and that a drag begun on a selected row without a file starts nothing, even if other selected rows have one
- 2027-01-02T01:29Z assigned: kit-coordinator
- 2027-01-02T01:41Z started
- 2027-01-02T01:41Z Read by the coordinator and in the branch for Desktop 97 (kit/joint-97)
- 2027-01-02T01:41Z unblocked
- 2027-01-02T03:45Z done

## Result

On main with desktop 97 (6dded88ba7). A drag of more files than can be handed over is refused, its text too. Both processors green.
