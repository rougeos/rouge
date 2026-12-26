---
id: T1747
title: The file dialogs' two halves are checked together in every run
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T17:59Z
parent: T1718
---

## Goal

The portal service's check has two steps that speak to the framework's real half of the file dialogs. They run only when they are given a program for it, and the workflow gives none. The check then passes without a word about them.

So a change on one side can break the other and every run stays green. It was seen as the choice between reading and saving came in (T1718): the portal's part had as many checks as before.

They were run by hand on that build's last tree: 35 of 35, six times on each processor type (gh-51985492543, gh-51985498249).

Example: the framework renames the word that says "reading only". The portal then hears nothing it knows and gives the file for reading alone, and nobody can save from another app any more.

## Done when

- [ ] The two steps that join the portal service and the framework's half of the file dialogs run in a workflow on both processor types, with the framework's module of the same tree
- [ ] Where they cannot run, the check says so as not judged, and never passes in silence; seen once
