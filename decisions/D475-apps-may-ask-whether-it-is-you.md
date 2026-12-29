---
id: D475
title: Every app may ask the computer whether it is really you, as one of its permissions
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D143]
specs:
  - specs/03-app-model.md
---

# D475: Every app may ask the computer whether it is really you, as one of its permissions

An app may ask the computer to check that the person at the keyboard is the one who is signed in. The computer shows its own prompt, the person types their account's password there, and the app is told yes or no. It is a permission like the others: it stands in the dialog at the app's first start, its switch is on, and it can be changed later in Settings.

**Status:** decided on 2026-12-29 by the owner (task T2530). It refines [D143](D143-one-permission-dialog-at-first-launch.md) by one more permission. The base's half is built and on `main`: the permission, and the names under which an app may ask. The window that asks the person is not built yet, so no app gets an answer today.

## Context

Some apps want to be sure who is at the keyboard before they show something secret: a password manager before it opens, a browser before it shows a saved password. A sandboxed app cannot do that by itself here, so a password manager has to ask for its own long password every time.

On Linux an app asks for this through polkit, the system's service for such questions. A sandboxed app has to declare in its package that it talks to polkit. So the system knows before the first start which apps want it, and can put it among the permissions.

## What holds in any case

- The app never sees the password.
- A yes counts once, and gives the app no right to change anything on the computer.
- The prompt says which app asked. The name comes from the computer. Where the computer does not know the app, the name is marked as the app's own word.
- After a no the app waits 5 seconds before it can ask again, and a minute after three.

## The options

1. **Every app, without asking.** It works at once. But any app could bring up the prompt as it likes, and people may get used to typing their password when an app wants it.
2. **Only apps on a list that we keep.** The prompt is seen seldom. But in every other app the feature is missing until an update of the system adds it.
3. **Every app, and the person can say no at its first start** (chosen).

The base system's coordinator had leaned to the first.

## Why

The owner chose the third and asked that it be "part of standard permissions", with the switch on by default. No further reason was given. It fits the way in which apps ask for everything else here: once, in one dialog, before the app runs. If it proves too annoying in use, the owner would go to the first option later.

## Costs and consequences accepted

- One line more in the first dialog of each app that declares it, before the person has seen what the app wants it for. An app can give its reason there ([D204](D204-an-app-may-give-a-reason-for-each-permission.md)).
- The switch is on also where nobody has confirmed who publishes the app. Most other permissions start off there. A yes to this one is worth little to a bad app, since it counts once and opens nothing.
- An app that somebody said no to has to go on with its own password.

## Not decided here

A fingerprint in place of the password: it comes once the computer can read one.
