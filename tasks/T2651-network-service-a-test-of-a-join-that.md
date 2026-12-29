---
id: T2651
title: Network service: a test of a join that never ends fails now and then on a busy machine
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T20:05Z
---

## Goal

The service's own tests run while the image is built. On main's run 52582834591 one of 117 failed on x86_64, so that no image was published: `a_join_that_comes_to_no_end_is_ended` (`os/services/network/src/network/tests.rs`).

- It waited 30 s for the state to say that a network is being joined, and never saw it. The computer was on "Home" the whole time.
- The same code had passed in the branch's runs.

What is to be found out first: whether only the test misses a short moment, or the service answers a wish to join a saved network without saying that it is joining, just after another join ran out of time.

## Done when

- [ ] It is known which of the two it is, from a run that shows it
- [ ] Repaired in the service or in the test, and seen red before
- [ ] 200 runs of the service's tests under load, all green

## Log

- 2026-12-29T20:01Z started
- 2026-12-29T20:04Z The test is at fault, not the service: it could ask to join Home once the computer was already back on it, and is then answered at once. Test changed (branch base/join-test); a run that shows both and 200 loaded runs is under way.
- 2026-12-29T20:05Z started
- 2026-12-29T20:05Z An agent looks for the cause, before anything else of the wave.
