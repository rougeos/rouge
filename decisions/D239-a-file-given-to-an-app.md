---
id: D239
title: An app reads and saves the file a person gives it; one that only shows files gets reading only
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D184]
specs:
  - specs/13-app-framework.md
---

# D239: An app reads and saves the file a person gives it

When a person gives a file to an app, by picking it in an Open dialog or by opening it from Files, the app may read that file and save changes to it. An app that says it only shows files gets reading only.

**Status:** decided on 2026-12-23 by the owner, on task T625. Being built.

## Context

An app in a sandbox sees none of the person's files. It gets one when the person chooses it, in one of two ways: an Open dialog, or a double click and Open With in Files. What the app may then do with the file had not been ruled on.

The two ways were on their way to differ. The app format we use (Flatpak) always gives both rights to a file opened from outside the app, while a dialog can give reading alone.

## What was considered

1. **Read and save, both ways; an app that says it only shows files gets reading only.** Chosen.
2. Read and save, with a "read only" checkbox in the Open dialog, as the GTK dialog has. It is one more thing to look at in every dialog, for something few people ever want.
3. Reading only, both ways: the app asks again to save. No app then changes a file it was only meant to show. An editor cannot save over the file that was opened, and existing editors are not written for that.

## Why

This part is the reasoning the coordinator put to the owner, who chose that option.

- An editor works as a person expects: open, change, save.
- The person chose that file for that app.
- The file history we plan lets them go back.

On a Mac an app declares whether it only reads the files a person picks or saves them too; the exception for apps that only show files is the same idea.

## What it costs

- An app a person only meant to show a file to could change it. Where the app is not ours and says nothing, nothing stops that but the file history, which is not built yet.
- An app has to say that it only shows files, and only an app that says so is held to it. Preview will.

## Open

- How an app that is not ours could say it.
- When one app opens a file in another (a mail app opening its attachment): whether the first may decide that the second only reads it. Asked of the owner before that way is offered to sandboxed apps.
- Files dropped on an app or pasted into it, and a whole folder the person picks.
