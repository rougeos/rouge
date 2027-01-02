---
id: T3144
title: Software: a press on Remove does nothing while the system updates apps by itself
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T04:04Z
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
- 2027-01-01T23:40Z To look at in the same piece, read from the code and not seen on a system: in Files, the question before an app is removed may close by itself (apps/files/src/appRemoval.ts, sameTarget).
  - While the apps service puts an app in place, it answers for a moment that it does not know whether an app has data. Files takes that as a changed app.
  - OS says to take “not known” as “ask again”, never as a “no”.
- 2027-01-01T23:57Z Image 43, x86_64 VM: one press on Remove on Blender's page did nothing (no question, no job) as the service started its own update of all apps; 1 of 2 tries with Blender (gh-53213410331).
- 2027-01-02T03:29Z On the build of 53219419430, x86_64 VM (gh-53240505219): with update all called over and over (a job about every 0.4 s), a press on Remove opened no question, 5 of 5; pictures show the button under the pointer in some, gone at other moments. Without updates it asks. By reading, the page takes Remove away while any job runs (useStoreActions canStart), so a press that meets an update is lost.
- 2027-01-02T04:04Z Looked at by the coordinator: no data is at risk, and a second press a moment later works. It stays queued for the owner’s rethink of Software, with the cause as read: the page takes Remove away while any job runs (`canStart` in useStoreActions.ts).
