---
id: T3141
title: An app of our framework with a file type of its own: declare it, and its open check takes it
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-02T00:02Z
parent: T3138
---

## Goal

An app built on our framework that has its own file type would be offered for such a file and then refuse it, as its own check of what it opens reads only the system's table. None of today's third-party apps with own types is built on the framework, and none of ours defines one.

The shape from the design: the app's declaration names its kinds with their endings, packaging writes the type file from it, and the check takes them only where the system has no type for the name.

## Done when

- [ ] A framework app declares a file type of its own and opens such a file
- [ ] The system's types still win

## Log

- 2027-01-02T00:02Z Made from T3138's design; queued.
