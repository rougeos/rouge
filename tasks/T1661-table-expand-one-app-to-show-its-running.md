---
id: T1661
title: Table — Expand one app to show its running copies
status: queued
owner: unassigned
area: kit
created: 2026-12-26
updated: 2026-12-27T04:04Z
parent: T506
---

## Goal

Task Manager needs an accessible disclosure in the first column of a Table row (D541, T1148). A single row can represent two launches of the same app. A person needs to see that it expands and choose one copy without losing the column alignment, selection or keyboard focus.

For example, a row with two copies expands into two indented rows with their own CPU and memory values. A neighboring app with one copy has no disclosure. Table.onOpen alone leaves the choice undiscoverable. T1151 covers the launch data and the actions.

## Done when

- [ ] A pointer can expand and collapse a group in Table with a visible disclosure. The children align under the group's first column and the remaining columns line up.
- [ ] Keyboard and assistive technology can identify and change expansion. Collapsing a selected child keeps focus in the table. Cover the two-copy and single-copy example and document the public interface.

## Log

- 2026-12-27T04:04Z The owner confirmed in T506 that double-click was hard to discover. A click on the row selects it. Only the chevron toggles the group with a pointer. Indent the children and keep their numerical columns aligned.
