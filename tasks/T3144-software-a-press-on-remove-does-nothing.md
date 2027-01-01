---
id: T3144
title: Software: a press on Remove does nothing while the system updates apps by itself
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T23:40Z
---

## Goal

On image 43, one press on Remove… on Blender’s page did nothing: no question, no message, no job. At that moment the apps service had begun to update all apps by itself. In the second run the same press asked at once (runs 53213410331 and 53215674558).

Seen once in two runs, so the link with the update is likely and not proven.

A person who presses a button and sees nothing presses again or thinks that Software is stuck. The button either works or says what it waits for.

It is done after T3094, which changes the same part of Software.

## Done when

- [ ] The cause is known: where the press is lost, and whether Install and Update lose one the same way
- [ ] A press on Remove always asks its question, or the button says why it cannot be pressed now, with a test that is red without the change
- [ ] Seen on an installed image while an update of all apps runs

## Log

- 2027-01-01T23:40Z OS asks for the journal of those seconds if it comes again: a job that runs must not swallow a press.
