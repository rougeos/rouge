---
id: T3024
title: Settings: say that an open app keeps its linked folders until it is reopened
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:21Z
parent: T2726
---

## Goal

Turning off Developer Mode says: “Linked apps will lose access to your environments.” Seen on image 38, that is true for the environments: a new command is refused, the app’s terminal fails, what ran there ends, and nothing of the environment is left running.

But an app that is open goes on reading and writing the folders it got through the link, until it is closed and opened again. The dialog does not say so.

The dialog should say it in one short sentence, only when a linked app is open if Settings can know that. It is shown to the owner together with T3016, which has the same kind of sentence.

## Done when

- [ ] The owner has seen the sentence
- [ ] The dialog says it where it is true

## Log

- 2027-01-01T11:37Z From image 41 the system says for each environment whether something runs there with other folders than are set (T3015, being built). So Settings can show the note about reopening from that alone, and it goes away by itself. Apps uses it once Kit’s reader has the field.
- 2027-01-01T17:28Z No change for this sentence is on T3016's branch: the Developer Mode dialog is still as it was.
- 2027-01-01T18:21Z Checked kit/t3016-restart again: no change for this task is on it.
