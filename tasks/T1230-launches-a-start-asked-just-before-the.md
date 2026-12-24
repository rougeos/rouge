---
id: T1230
title: Launches: a start asked just before the app ends is lost
status: in-progress
owner: t1191-launch-token
area: kit
created: 2026-12-24
updated: 2026-12-24T05:28Z
---

## Goal

An app that asks for another app to be started and quits in the same turn starts nothing: the request has not left the ending app.

It can happen to a person: an app that opens something elsewhere and closes its last window right after. Found in T1191, by a probe in gh-51508769508. It is older than T1191.

Until it is repaired, the docs of startApp say to wait for its answer before quitting.

## Done when

- [ ] Where the ending app drops the request is known, and said in the log
- [ ] A start asked just before the app ends goes out, with a bound on how long the end waits; a check that fails without the repair
- [ ] On main

## Log

- 2026-12-24T05:28Z started
