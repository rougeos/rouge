---
id: T3244
title: Hosted jobs: one that judged nothing must not end green
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T10:42Z
---

## Goal

A short job on a hosted runner can end green although its check looked at nothing. Then work is taken for checked that is not.

Seen three times on 2027-01-02: gh-53284297856 (arm64), gh-53284303961 (x86_64) and gh-53277948968 (x86_64). No compositor was there, so each check said UNJUDGED, and the job ended with "passed".

kit/docs/remote.md says that such a job ends red. Either the rule or the tool (kit/tests/tools/remote) is wrong.

## Done when

- [ ] A hosted job with an UNJUDGED line ends red, or the page says what really happens and the tool prints a warning as its last line
- [ ] The rule has a test that fails without the repair
