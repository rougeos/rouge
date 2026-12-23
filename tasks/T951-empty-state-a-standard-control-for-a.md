---
id: T951
title: Empty state: a standard control for a pane with nothing in it (T282)
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T18:10Z
waiting: the owner
preview: canvas kit/t951-empty-state: Empty state (compare); Empty state: narrow, long words (compare); Empty state: while loading
---

## Goal

A pane with nothing in it says so in one standard way: a title, one sentence, an optional icon and at most one action.

The owner said yes to such a control (D201); T282 lists it among the missing controls. Notes, Files and Messages each need it, and none should draw its own.

A design round comes first.

## Thread

- 2026-12-23T18:10Z agent, iteration 1: what a pane shows when it has nothing in it, in two looks: 1. Quiet, with a small title and icon; 2. Titled, with a large title and icon
  - used for: an empty folder in Files, no notes yet in Notes, no conversation chosen in Messages
  - my pick is Quiet: it says enough, and it still has room around it in a narrow pane, where Titled fills the pane
  - three entries: wide panes, narrow ones with long German words, and a pane while it loads
  - your turn: Quiet or Titled, and what to change in it

## Done when

- [ ] A design round shows it in a wide and a narrow pane, in light and dark, with a long translated sentence that wraps; the owner has said it is right.
- [ ] The control is in the library, its texts localized, with a check that a screen reader reads its title and sentence.
- [ ] What a pane shows while it is still loading is settled in the same round: nothing, or a busy sign after a delay.

## Log

- 2026-12-23T17:56Z started: Reading first: the design tokens, the empty states drawn today, and how other rounds show two looks beside each other. The branch comes from main once tree A has landed.
- 2026-12-23T17:59Z Iteration 1 is written (00101980c on kit/t951-empty-state), as a prototype beside the others; nothing is in the library yet. A hosted job takes its pictures (gh-51400881985).
  - Two looks. Quiet: a 14 pt title and a 32 pt icon. Titled: a 20 pt title and a 48 pt icon, near what Notes and App Store draw on their branches.
  - In both, the sentence is in the secondary text color. The Tasks app has it in the tertiary one, black at 30%, about 2 to 1 on white, which is too faint to read.
  - Three entries: wide panes (Files, Notes, Messages), narrow ones with long German words, and a pane while it is loading.
  - Loading: nothing for 0.3 s, then a small busy sign, and never the empty state before the answer is known (the coordinator's lean).
  - It goes to the coordinator first, with pictures; to the owner in the morning. The branch started before tonight's tree A; main is merged in once that has landed.
- 2026-12-23T18:05Z Iteration 1 is with the coordinator, not yet with the owner: a53c812e0, main merged in.
  - I recommend Quiet: it is the only one of the two that is comfortable in a narrow pane.
  - Loading, measured in a small app (gh-51401634763, three times each): an answer after 0.2 s shows no sign; after 1.5 s the sign starts at 0.3 s, is fully there at 0.5 s, and the empty state takes its place at once.
  - Seen in the pictures: a word longer than the line breaks with no hyphen. No hyphenation was found in the renderer's source, so it is any text in a narrow pane.
  - Left for the second phase: a pane lower than its content; a pane that loads in a window's first frame, where an entrance has no delay; the sentence as the accessible description, once T544 is on main.
- 2026-12-23T18:10Z preview: canvas kit/t951-empty-state: Empty state (compare); Empty state: narrow, long words (compare); Empty state: while loading
- 2026-12-23T18:10Z Iteration 1 is in the owner's inbox: a80ee4b16 on kit/t951-empty-state, with main merged in. The coordinator saw the pictures first and sent both looks on as they are.
  - The Mac module that main's workflow keeps fits this branch, so opening the preview should need no build. The window itself has not been opened on a Mac: the pictures were drawn on Linux.
  - A word longer than its line, cut with no hyphen, is a task of its own now (T958).
