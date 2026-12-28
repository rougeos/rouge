---
id: D251
title: The text of a large control is 13 points, as a regular one's
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D278]
refines: [D62]
specs:
  - specs/13-app-framework.md
---

# D251: The text of a large control is 13 points, as a regular one's

A large control (28 points high) has text of 13 points on a line of 16, the same as a regular one (24 high). Before, it was 14 on 17. The sentence under a dialog's title is 13 too. Small controls (20 high) keep their 12.

**Status:** decided on 2026-12-26 by the owner, in the design round of task T1601. It is being built.

## Context

A window's toolbar has large controls, and the sidebar beside it has rows of the same height. The toolbar's text was 14 points and the sidebar's 13, one above the other in the same window. The owner noticed it: "Hmm... Yeah I don't love the text size difference."

## What was considered

Four versions were shown side by side in whole windows, light and dark, and in German:

- **Today:** 14 in the toolbar, 13 in the sidebar.
- **A:** 13 in the toolbar. The title, the toolbar, the sidebar and the table are then one size. Dialogs keep 14. The agent and the coordinator leaned to this one.
- **B:** 14 in the sidebar and the title. The sidebar is then larger than the table beside it.
- **C:** 13 in every large control, in dialogs too. Chosen.

## Decision and reasons

The owner: "Let's standardize on 13. Including everywhere for large controls I suppose. Does macOS have inputs/buttons at 14 anywhere?"

To the question: as far as we know it does not. Apple's documented sizes are 13 points for regular and large controls and 11 for small ones. This was not measured again for this decision.

The sentence under a dialog's title is not a control, and C as drawn left it at 14. Asked about it, the owner answered: "Yes. ok. Go for 13 everywhere then."

With one size for both heights, a longer word also fits in the same width, which helps the languages with long words.

## What it costs

- A large control is now larger only by its height, its corners and its icon. In a dialog the buttons look a little quieter than before.
- Every picture with a large control changes once.

## Open

- The size of a window's own title, and its distance from the line under it, is a question of its own (T1611). It is 13 today.

## Refinement, 2026-12-28: a roomier line in dialogs

The sentence under a dialog's title stays at 13 points, on a line of 19 instead of 16 ([D278](D278-one-set-of-spaces.md)).

## Links

- [D62](D062-design-language-first-choices.md): the control scale of 20, 24 and 28
- [D98](D098-text-lines-as-tall-as-macos.md): the height of a line for each size of text
- [specs/13-app-framework.md](../specs/13-app-framework.md)
