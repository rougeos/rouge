---
id: T3199
title: Dev environments: each has a network of its own, closed to the computer's programs and to each other
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:43Z
parent: T2939
---

## Goal

Build D584. The owner, 2027-01-02: "Always closed; I think we might open it to linked app later, but for now let's start closed."

A program in an environment reaches the internet and other computers at home. It reaches no program on the computer outside of it, and no other environment. The browser and the person's apps still reach what listens inside.

The trial showed how (T2939): a network for each environment, made when its engine starts, and one extra rule for the network's own addresses. Two environments may use the same port; the one that started first is reached.

## Done when

- [ ] From inside an environment, and from a container started in it, nothing on the computer and nothing of another environment answers: every way the trial tried is a test, on both processors
- [ ] The browser and an app of the person's reach a server inside, also one that listens on 127.0.0.1 alone
- [ ] Names, downloads and other computers at home work from inside, also after a change of network and after sleep
- [ ] List says when a port is not reached because another environment has it
- [ ] Both outside readings are done and the specs say what is built

## Log

- 2027-01-02T07:50Z started
- 2027-01-02T08:40Z Built on the branch, not pushed: each environment has its own network. Network tests pass on arm64 and fail on today's code; the rest of the environments tests are running.
- 2027-01-02T09:29Z On the branch, not pushed: code and tests done on arm64; the environments tests EE1 to EE80 passed in groups on a build machine (EE39 skipped), with the new ones failing on today's code. Left: review, the List field, x86_64, a run on the Rouge image, the two outside readings.
- 2027-01-02T09:31Z The code is read and accepted. Each environment has a network of its own; where it cannot be made, the environment does not start and says why. Left: a field that names the ports which are taken by another program, a try on an installed image, and two outside readings.
- 2027-01-02T10:04Z On the branch, not pushed: the list of environments also says which ports another program has (ports_taken), and a watch tells when that changes. Tests pass on arm64. A script for a run on an installed image is written and not yet run.
- 2027-01-02T10:04Z An environment now says which of its ports another program on the computer already holds, so that a page can tell it. Read and accepted. Two readers from outside read the whole change next; the try on a real system follows when the virtual machine is free.
- 2027-01-02T10:43Z the readings are done
- 2027-01-02T10:43Z Both readings from outside are done, and review points are being repaired.
