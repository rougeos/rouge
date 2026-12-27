---
id: D220
title: "The command system's three choices: shortcuts in a table apart, two handlers throw in development, ids are dotted with camelCase parts"
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - kit/docs/commands.md
  - specs/13-app-framework.md
---

# D220: The command system's three choices

A command is declared once, and its shortcuts are written in one table apart from the
declarations. Two enabled handlers for one command at the same depth throw in a development
build. A command's id is lower case and dotted, with camelCase inside a part: `file.newFolder`.

**Status:** decided on 2026-12-22 by the owner, answering task T094.

## Context

The owner asked on 2026-12-17 for "a command system similar to what was built for [the
reference app] so that we can easily declare shortcut mappings and populate menus based on
that." It was designed and built in task T094 and is on main: a command has an id, a title and
optionally a typed input; handlers register in scopes that follow the component tree; the menu
bar, context menus and command buttons are built from the same declarations
([kit/docs/commands.md](../kit/docs/commands.md)).

Three points of what a developer writes were left to the owner.

## Options considered

1. **Where a shortcut is written.**
   - (a) In one table apart from the declarations, keyed by command id, one column a platform.
     The type checker names a command that has no entry. As built.
   - (b) Beside each declaration, with the completeness check moved to a test.
2. **Two enabled handlers for one command at the same depth.**
   - (a) Throw in a development build; in a release build log it, run nothing and show the
     command disabled. The coordinator's recommendation.
   - (b) Log it everywhere. As built.
   - (c) Throw everywhere.
3. **The form of an id.**
   - (a) Lower case, dotted, hyphens inside a part: `file.new-folder`. As built.
   - (b) The app's id in front, so that commands of several apps share one namespace in the
     shell.
   - (c) camelCase parts: `file.newFolder`.

## The decision

The owner's answer, in the Tasks app on 2026-12-22:

"1. Shortcuts separate from declarations: yes. 2. Yes let's throw in dev. Do we have a scope
system to help with that? (Same multi panel each with possible focus that [the reference app]
has). 3. lower case dotted is fine, but let's use camelCase for the other parts
file.newFolder."

So: 1 (a); 2 (a); 3 is dotted as in (a) with the parts written as in (c).

## Why

The owner gave no reasons beyond the choices themselves, and none is invented here.

The reasons the design gave for what it recommended, which are the coordinator's and the
agent's and not the owner's:

- A table apart keeps every key of an app in one place to read and to change per platform, and
  lets the type checker, rather than a test, find a command with no entry.
- A conflict between two handlers is a mistake in the app. Throwing in development shows it
  where it is made; never throwing in a release keeps a person from being stopped by it.

## What it costs, and what is accepted

- Every id written so far changes its spelling once (`file.new-folder` becomes
  `file.newFolder`), in the framework, its prototypes, the Tasks app, the checks that name ids,
  and the apps built on the framework. It is done in one change, with an entry in
  [kit/docs/changes.md](../kit/docs/changes.md).
- The owner's question under point 2 names what is not built yet: a scope that is in play only
  while its panel has the focus, so that two panels of one window can each handle the same
  command without that being a conflict. Today an app has to enable such a scope from focus by
  hand. Building it is part of task T094 and comes with this decision's change, since throwing
  on a conflict is only right once the ordinary two-panel case is not one.

## Links

- [kit/docs/commands.md](../kit/docs/commands.md): the whole design.
- [specs/13-app-framework.md](../specs/13-app-framework.md), section 4.
- Task T094.
