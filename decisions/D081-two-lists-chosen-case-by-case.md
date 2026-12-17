---
id: D81
title: Both lists stay, the React list and the template list, and an app chooses between them case by case from documented trade-offs
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/13-app-framework.md
  - kit/docs/lists.md
---

# D81: Both lists stay, the React list and the template list, and an app chooses between them case by case from documented trade-offs

The framework keeps its two long-list components as equals: the React list (`<VirtualList>`), whose rows are React components, and the template list (`<TemplateList>`), whose rows the core builds from a template. Neither is the default; the trade-offs are documented so that a developer picks the one that fits each list.

**Status:** decided on 2026-12-17 by the owner.

## Context

Both lists follow the rule that a frame never shows an empty row slot (D70, D76), in different ways. A React list's frame waits for JavaScript to render the rows it lacks, so it stalls while the app is busy: in the `no-async-load` check, a fling during a 500 ms handler stalled it for about 350 ms. A template list builds its rows in the core while drawing, with no JavaScript, so it keeps scrolling (longest gap 47 ms in the same fling); the price is what a row may contain (bound text, styles and elements chosen by a field, press handlers; no hooks, no other events, no structure that depends on the data).

The question put to the owner (Q88, task T033): keep both as equals, or make the template list the default for plain rows and the React list the exception.

## Options considered

- **Keep both as equals and state the trade where they are chosen** (chosen).
- **Plain rows default to the template list; the React list is for rows that need full components.** The orchestrator's recommendation, for the reason that most lists in a desktop app are plain rows and the template list is the one that scrolls whatever the app is doing.

## Why this option

The owner: "Yeah let's keep both. Let's make sure we document the pros/cons so that we can reach for one or the other depending on the situation. For example: a simple dropdown should probably use the react list, while a list of emails should use the TemplateList. We might also improve the template list over time to support variable size rows and such. But for now that's good."

So the choice depends on the situation, not on a default: a short or rich list is simplest in React, a long list of records belongs in a template list.

## Costs and consequences accepted

- A developer has to choose, and can choose wrongly: a long list written as a React list scrolls only as fast as the app answers. The documentation carries the weight a default would have carried, so it must stay current (`kit/docs/lists.md`, "Choosing a list").
- Two list implementations are kept, tested and documented.
- The template list is expected to grow (rows of different heights, and other things designed but not built); nothing is scheduled by this decision.

## Links

- [kit/docs/lists.md](../kit/docs/lists.md): how each list works, the comparison and when to reach for which.
- [specs/13-app-framework.md](../specs/13-app-framework.md): the framework's design.
- [D70](D070-consistency-before-responsiveness.md) and [D76](D076-app-javascript-on-a-worker-updates-in-one-pass.md): the rule both lists follow.
