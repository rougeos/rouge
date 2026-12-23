---
id: D407
title: A new account has Documents, Downloads and Projects, with capitalized English names on disk
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/04-state-model.md
  - specs/03-app-model.md
---

# D407: The standard folders of a person

A new account's Home holds three folders: Documents, Downloads and Projects. Their names on disk are these, in English and capitalized, whatever the person's language. The desktop shows them translated.

**Status:** decided on 2026-12-23 by the owner, answering task T493 (the second of four options). Built the same day (T493).

## Context

Until now a new account's Home was empty, and nothing told an app where documents or downloads go. The Files app needs the list, and so does every app that asks the system for "the documents folder".

The spec of the home layout wrote the names in lowercase, from the owner's first sketch of it, and the coordinator first proposed them so. The owner questioned it:

> "Why are you proposing lowercased? Wouldn't that result in some confusion from English speakers to have just a capitalization diff between what they see and what's on disk?"

On which folders, the owner had said while Files was being designed (task T484):

> "Also, no need for Pictures/Music folders for now. It's getting rarer that people manage these by hand."

## The options

1. Documents and Downloads, capitalized.
2. Those two, plus Projects for code.
3. Those two, plus Videos.
4. Lowercase names on disk: documents, downloads.

## Why

**Capitalized.** With lowercase names an English speaker would see "Documents" in Files and find that `cd Documents` fails in a terminal. The disk tells the two apart. Capitalized names are also what macOS, Windows and other Linux desktops use. The coordinator had no strong reason for lowercase and changed its proposal.

**Projects as well.** The coordinator had recommended the first option. The owner chose the second and gave no reason beyond the option's text, "for code".

**One name on disk for every language.** Paths then mean the same thing on every machine, in scripts and in guides, and changing the language renames nothing.

## What it means

- The account service makes the three folders when it creates the account, and writes the file that apps read them from (`user-dirs.dirs`).
- Pictures, Music, Videos, Desktop, Templates and Public are not made. An app that asks for one of the first four is given Home itself.
- Templates and Public are disabled in the file (`"$HOME/"`, the format's way to say so). With Home in their place, a file manager would offer every file there as a template, and a sharing service would share all of Home.
- xdg-user-dirs 0.20 has an entry for a projects folder, so the file sets `XDG_PROJECTS_DIR`. GLib 2.88.3 ignores it: to an app that asks GLib, Projects is an ordinary folder, known by its name.
- An account that already exists is not changed: a folder is not created behind a person's back, and nothing is renamed.

## What it costs, and what is accepted

- Home itself stays the folder `user` on disk, shown as Home. That difference between the name shown and the name on disk remains, for people who use a terminal.
- A person who wants another name for one of the three can rename it; apps then need the file updated. That is not designed yet.

## Links

- [specs/04-state-model.md](../specs/04-state-model.md), the home layout.
- Task T493 (the question), T484 (the Files design where the owner removed Pictures and Music).
