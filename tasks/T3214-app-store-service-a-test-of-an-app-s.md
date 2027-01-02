---
id: T3214
title: App Store service: a test of an app's page failed once by itself
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:46Z
---

## Goal

The tests of the App Store's service pass each time the image is built.

One of them, one_page_at_a_time in os/services/apps/src/page.rs, failed once in a build on 2027-01-02 and passed in the builds after it. It was told that a page of the app is open, where it expected that it was closed.

Not known: whether only the test is too quick, or the service can say "open" of a page that was closed.

## Done when

- [ ] The cause is known and the test passes 200 times in a row under load

## Log

- 2027-01-02T10:10Z A second test of the same service failed once by itself, in a build of 2027-01-02T09:52Z: a_slow_preferred_source_is_waited_for_and_a_silent_one_is_not (tests.rs). Cause seen in the code: it asks that the whole step for a source that answers with a fault takes less than five seconds, and a busy build computer needs longer. The service itself did the right thing. The repair: measure the wait for the source alone, or compare with the slow one's time.
- 2027-01-02T10:27Z started
- 2027-01-02T10:46Z Read: the page lock is taken by settings-page, a process of its own that starts one program at a time and waits, so the service does not hold it longer than the page. The test shares its process with tests that start programs; repairing the test, and timing only the wait for the source in the other.
