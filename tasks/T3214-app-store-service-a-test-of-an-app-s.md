---
id: T3214
title: App Store service: a test of an app's page failed once by itself
status: queued
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T08:51Z
---

## Goal

The tests of the App Store's service pass each time the image is built.

One of them, one_page_at_a_time in os/services/apps/src/page.rs, failed once in a build on 2027-01-02 and passed in the builds after it. It was told that a page of the app is open, where it expected that it was closed.

Not known: whether only the test is too quick, or the service can say "open" of a page that was closed.

## Done when

- [ ] The cause is known and the test passes 200 times in a row under load
