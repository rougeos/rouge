---
id: D257
title: The key for shortcuts is Command or Control, as the person chooses
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D264, D277]
refines: [D63]
specs:
  - specs/02-desktop-environment.md
---

# D257: The key for shortcuts is Command or Control, as the person chooses

A person can use the desktop with Command as the key for shortcuts, as on a Mac, or with Control, as on Windows. It is one choice for the whole desktop. Who chooses Command on a PC's keyboard uses the Windows key for it.

**Status:** decided by the owner on 2026-12-27, in task T1796, repeating what they had said on 2026-12-21. Command is built in our own apps on our desktop. The choice of Control there is not built yet.

## Context

Our design follows the Mac's guidelines ([D63](D063-the-classic-macos-guidelines-are-the-ux-reference.md)), where Command is the key for shortcuts. That was built for our own apps, and on our desktop Control no longer copied in them. A question then went to the owner about which key should be Command on a PC's keyboard. It treated Command as the only way, though the owner had already asked for both.

## The options

The question offered, for the key on a PC's keyboard:

1. **The key next to the space bar,** where the thumb is on a Mac. It says Alt, and would change places with the Windows key. This was recommended.
2. **The Windows key,** which macOS takes for Command on such a keyboard.

## The owner's answer

On 2026-12-21, while using our apps on an Apple Silicon laptop:

> Also, on mac, we'll need to use mac-like shortcuts. Let the kit agent know that we should support both CMD-based shortcuts and CTRL-based shortcuts and that we can change mode based on what keyboard we detect, or what base machine we're running, or maybe a setting.

On 2026-12-27, to the question:

> We've already discussed this before: it will be offered whether the Meta key is CMD or CTRL so that people coming from windows can use CTRL like they're used to. But if they choose Command on a PC, it should use the Windows keu.

## Why

- **Both,** so that people who come from Windows can use Control as they are used to.
- **The Windows key for Command on a PC:** the owner gave no reason. It is what macOS does with such a keyboard, and no two keys have to change places.

## What it costs, and what follows

- **Everything that names a shortcut follows the choice:** menus, buttons, the list of shortcuts, and what our apps listen to.
- **Text fields follow it too.** With Command, Control-A goes to the start of a line, as on a Mac. With Control it selects everything.
- **A Mac's user on a PC's keyboard finds Command one key further out** than their thumb expects.
- **Two ways to check and to document.** Our apps already run with Control on other Linux systems, so both exist in the framework. New is that the choice can change on our desktop.

## Open

- Which of the two a new computer starts with, and where it is chosen.
- What Command does in apps of other makers, which know only Control.
- Which key the desktop's own shortcuts use for a person who chose Control.

## Refinement, 2026-12-28: the start, and apps of other makers

A new computer starts by its keyboard, and apps of other makers get Command by translation ([D277](D277-command-works-in-other-makers-apps.md)). This answers the first two points under "Open". Since the decision, the choice has been built for our own apps.

## Links

- [command-key.md](../kit/docs/proposals/command-key.md): how it is built, and what was tried
- [commands.md](../kit/docs/commands.md): how an app declares its shortcuts
- [D220](D220-the-command-system-shortcuts-apart-conflicts-throw-in-development-camelcase-ids.md): the command system
