---
id: T2584
title: Tests: the ones that nothing runs are run, and two pages match the workflows
status: in-progress
owner: unrun-tests
area: os
created: 2026-12-29
updated: 2026-12-29T10:39Z
---

## Goal

Three tests of our own tools are run by nothing: that of the tool which removes old folders, that of the watch over outside readers, and that of our source plugin for Rust packages. The weekly review (T1389) found them.

Two sentences of os/docs/ci.md do not match the workflows, and os/README.md lacks six tests and two pages.

This takes over what is left of T428.

## Done when

- [ ] Each of the three runs when its code changes, and was seen red once
- [ ] The two sentences and the rows of os/README.md are right; the number of jobs is taken from a real full run
- [ ] T428's other leftover, the preparation of a test machine written three times, has a task or is done

## Log

- 2026-12-29T10:39Z started
