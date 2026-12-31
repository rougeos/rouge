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
- Files dropped on an app or pasted into it. (A whole folder the person picks: see the refinement of 2026-12-26.)

## Refinement, 2026-12-26: a picked folder, and a choice in the dialog

Asked on task T935 whether an app may read and save everything in a folder that a person picks for it, the owner said yes, and went further:

"Yes, but could we offer both readonly and read-write dialogs? And maybe even provide a choice to the user within the dialog? (With the default being what the app requested)."

- **A picked folder** may be read and saved into, with all that is in it. The whole home folder cannot be picked this way.
- **The person may choose reading only in the dialog,** for files and for folders. This takes up what option 2 above had turned down. The coordinator had argued then that few people would ever want it.
- **The dialog begins with what the app asked for.** The standard dialog request of the Linux desktop has no way to ask for reading only (read in its source, not tried). So it begins with what the app's entry says, else with reading and saving.
- **An app that says it only shows files** still gets reading only, and its dialog has no choice: it never saves.
- **An app outside a sandbox** gets no choice either. Nothing could hold it to one.
- **An app that may already read and save in the person's folder** gets no choice either: it could save to the file without the dialog, and a choice that nothing keeps is not shown. Many apps are given that folder as they are installed, so few of them have the choice until a person can refuse it to an app ([D190](D190-app-permissions-first-rulings.md)).

A dialog's answer had one right for all that was chosen: with one file among them that the person could not save themselves, the app could read them all and save none. The refinement of 2026-12-30 changes that.

## Refinement, 2026-12-30: each chosen file keeps its own rights

Shown the Open dialog on task T659, with a warning that one read-only file makes the whole choice read-only, the owner said:

"But then the mixed case makes no sense to me... if one file is readonly, you open all of them as readonly? [...] I would just maybe show it in the list: add a readonly column when at least one file is readonly (only in this dialog) this way the user knowns, and the app can display an error when it tries to save."

And on the design that followed: "Ship it."

- **The box "Allow changes to the original file"** stays in the dialog and is checked at first, where the app may save at all.
- **Checked,** each chosen file keeps its own right: the app may save those that the person can save, and reads the others. Saving over one of the others fails in the app, which says so.
- **Not checked,** the app reads them all and saves none.
- **A Read Only column** is in the list where the folder has an item that the person cannot save, and only in this dialog. There is no message about it.
- **What it costs:** the choice of several files may now give an app two kinds of files at once, so an app finds out file by file. The standard request has one word for the whole answer, and it is "may save" as soon as one chosen file may be saved. For the others the file system refuses the save, not the portal: tried with the portal of the base as it is, no chosen file is left out, and nothing in it had to change (T2782).

How it is built: [desktop/portal/docs/file-dialogs.md](../desktop/portal/docs/file-dialogs.md).
