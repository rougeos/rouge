---
id: D586
title: A folder that an app names and the person does not have is made when they say yes to it
status: decided
date: 2027-01-02
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D443]
specs:
  - specs/03-app-model.md
---

# D586: A folder that an app names is made after a yes

An app that names one of the person's folders is asked about that folder alone. If the person has no such folder, a yes at the app's first start makes it, and the app gets that one folder. A no makes nothing.

**Status:** decided on 2027-01-02 by the owner, on task T2882. Being built.

## The decision, in the owner's words

The owner chose the first of three options and added:

> "To be clear: since we control apps with Flatport, we'll switch most apps to request Folder/App, and not just Folder. But yeah, let's create the requested folder after first start dialog user approval."

## Context

A new account has three folders: Documents, Downloads and Projects. About one in seven of the 200 most used apps names another one: Pictures, Music, Videos or Desktop. A screen recorder, for example, wants to save its recordings in Videos. On macOS and Windows every account has these folders from the start.

## Options considered

1. **The folder is made at that moment, and the app gets it alone (chosen).** Recordings are where the person looks for them. Over time a few more folders can appear, each because the person allowed an app to use it.
2. **No folder is made.** The app saves in its own private storage, which Files does not show among the person's files. The folders stay as they are, but what was saved can be hard to find.
3. **The app is given all folders.** Nothing new appears, but the app can read and change everything in them.

## Why

The owner gave no reason beyond the words above. The question had recommended this option because what an app saves is then easy to find, and the app gets no more than it named.

## How it holds

- The dialog says that the folder will be made.
- It is an ordinary folder. Somebody who moves or deletes it does not get it back at each start.
- Apps of Flatport move to naming a folder of their own inside, such as `Videos/OBS`, where that suits the app. Both folders are then made, and the app sees the inner one only.
- A folder that an app may only read is not made, since there would be nothing in it to read. This point is the coordinator's reading.

## What it costs, and what is accepted

- More folders among the person's than they made themselves.
- An app that names a folder inside another sees nothing that the person keeps in the outer one. Apps that are for looking through a whole folder, such as a photo viewer, keep naming the whole one.

## Links

- [specs/03-app-model.md](../specs/03-app-model.md).
- [D443](D443-what-the-first-dialog-asks.md), what the first dialog asks.
