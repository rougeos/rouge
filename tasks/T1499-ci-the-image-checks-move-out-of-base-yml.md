---
id: T1499
title: CI: the image checks move out of base.yml
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T20:27Z
parent: T1389
---

## Goal

The shell of the step "Lint and measure" becomes os/tools/lint-images, so that a new image check is no edit of base.yml and can be run by hand against a loaded image.

When: on a day with no other branch editing base.yml.

## Done when

- [ ] The step calls the tool and holds no check of its own; the shell moved unchanged.
- [ ] A run with the lint word gives the same out/image-*.txt and out/lint-*.txt as the run before it, apart from hashes and sizes.
- [ ] A planted fault in a scratch commit fails the step.
- [ ] os/README.md says where a new image check goes.
