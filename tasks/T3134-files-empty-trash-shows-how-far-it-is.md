---
id: T3134
title: Files: Empty Trash shows how far it is and can be stopped
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T22:24Z
parent: T2885
---

## Goal

Deleting 5,000 items takes about eight seconds, and a large folder longer. Trash shows only “Deleting…”, and only in its own view. Nothing but closing the window stops it, and Move to Trash and Undo wait in every window.

It should show how far it is and have a Stop. What is not deleted yet then stays in Trash. Copy and Paste has a window for this (T3072); whether deleting belongs there too is a design for the owner.

It waits until the Trash view and Copy and Paste are on main.

## Done when

- [ ] The owner has seen it in a preview and said that the design is right
- [ ] A long removal shows its progress and can be stopped, and what stays is said truly
