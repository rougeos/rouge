---
id: T1889
title: Notices: a title that runs from right to left begins on the other side than its body
status: done
owner: t2382-name-edit
area: kit
created: 2026-12-27
updated: 2026-12-28T22:49Z
---

## Goal

A notice in Hebrew or Arabic has its title at the left and its body at the right, in an interface that runs from left to right. The two should stand on one side.

Seen in the pictures of the check for apps' notifications (T1832).

## Done when

- [x] A notice whose words run from right to left has its title and its body on the same side, in the banner and in the column, and the side is the one that Settings, menus and lists use for such words in an interface that runs from left to right.
- [x] A picture of a notice in Hebrew or Arabic beside one in English stands in the canvas.

## Log

- 2026-12-28T19:19Z assigned: t2382-name-edit
- 2026-12-28T19:19Z started
- 2026-12-28T19:21Z Cause, from the renderer's rule (T1363): one line of right-to-left words stands at the left, as in a list; wrapped lines stand by their own letters, so a wrapped body is at the right. The card now places both at the interface's start (a mark and an isolate, letters and punctuation run as before). No renderer change. Check notice-side and a canvas entry; trial run gh-52367558761.
- 2026-12-28T20:06Z Done, for the 66th: one commit on main, kit/t1889-final 32f0949b6a. The title and the body of words from right to left begin where the app's name does, in the banner and the column; the side is that of one line in a list.
  - Run gh-52374643009 on that head: notice-side, notices and text-edge 79 passed, 0 failed; types clean; 320 package tests passed.
  - Faults put back (gh-52372039663), each red: the placing off (12 lines), a mark with no embedding (the full stop moves), a fade in place of the ellipsis.
  - A body from right to left that is cut now ends in an ellipsis, not a fade: the renderer faded the start of its last line.
  - The canvas has a new entry, Words from right to left, beside English.
  - Not proven: an interface that runs from right to left (not built, Q86); a screen reader reading the marked words; macOS; x86_64 only.
- 2026-12-28T20:06Z Correction: the runs were arm64, not x86_64. x86_64 is what is not proven.
- 2026-12-28T20:06Z checked: A notice whose words run from right to left has its title and its body on the same side, in the banner and in the column, and the side is the one that Settings, menus and lists use for such words in an interface that runs from left to right.
- 2026-12-28T20:06Z checked: A picture of a notice in Hebrew or Arabic beside one in English stands in the canvas.
- 2026-12-28T20:07Z Read and joined to the tree of the 66th build (32f0949b6a).
- 2026-12-28T20:07Z Joined to the 66th by the coordinator.
  - Offered and not done: the same look at other places where an app's words stand beside ours (dock names, the menu bar's song, the question at an app's first start), after the 66th, one canvas entry each in Hebrew, no change before the coordinator has read it.
- 2026-12-28T21:47Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:49Z unblocked
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

Words that run from right to left begin where a notice's other words do, title and body alike.
