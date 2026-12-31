---
id: T2867
title: Dev environments: the first one is made for the person, and Settings can make others
status: in-progress
owner: t-first-environment
area: os
created: 2026-12-31
updated: 2026-12-31T08:15Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2353
---

## Goal

A person makes a development environment without a command line: turning on development mode makes a first one, with the folder Projects, and Settings can make, rename, change, stop and remove others. Spec 43, sections 1 and 5, says so; it is not built.

Today an environment is made only with the command rouge-env, from a program outside every sandbox. The interface has the calls for Terminal and for links, and none for this. No app offers the switch of development mode either, though the account service has it (T2352).

Without it a person who opens Terminal on the M1 laptop finds nothing to open. It is on the way to working there.

## Choice

Which Linux should a new development environment start with?

When someone turns on development mode, Rouge makes their first environment: a container with a small Linux of its own, where Terminal opens and where they install their tools. It is downloaded once, when they first use it, about 380 MB with either choice. Both work on Intel and ARM computers.

The choice decides how they install things, and which instructions they can paste as they are. Environments made later in Settings start with the same Linux.

I lean to Debian, because most projects write their setup steps for Debian or Ubuntu, which share the same commands.

- **If you do not answer:** the test image goes on with Debian. No product image has environments yet.
- **Changing it later** is easy for us, but reaches only new environments. Somebody who already has one keeps its Linux until they make another. Their project folders are outside it and stay.
- **After the download** the person updates the tools inside, as on any Linux.
- **Our own later:** with either choice we can put together and host our own version one day, so that nobody depends on another company's server. That is work to keep up, and I would not start with it.

1. Debian: tools are installed with `apt`. Git and a C compiler are already there. It is the current stable Debian, so some tools are older versions. This ready-made version for developers is made by Microsoft and comes from its server; if that server is down, a first environment has to wait. It was last renewed about six weeks ago.
2. Fedora: tools are installed with `dnf`, in newer versions. Git is already there, a C compiler has to be installed first. It is made and hosted by the Fedora project itself, and was renewed yesterday. Setup steps written for Debian have to be adapted: another command, and sometimes other package names.

Lean: 1

## Done when

- [x] The interface has Create, Rename, SetFolders, Stop and Remove, for Settings and for the person's own programs outside a sandbox; every other app is refused, Terminal too
- [ ] Turning on development mode makes the first environment, once: turned off and on again, or removed by the person, it does not come back by itself
- [ ] What a person sees with no network, a full disk or a slow download of the image is a state that the interface names
- [ ] Settings and Terminal have the calls and a stand-in to try against
- [ ] Shown on an image: development mode on, a first environment, a session in it, on x86_64 and arm64

## Log

- 2026-12-31T05:15Z started
- 2026-12-31T05:15Z Reading the helper and how Settings runs; the interface comes first.
- 2026-12-31T05:17Z Coordinator: Apps builds the switch of development mode in Settings now (T2868). The page that makes and changes environments follows it.
- 2026-12-31T05:17Z The interface is written and passes varlinkctl validate-idl (local commit 674a6b645f); building it next.
- 2026-12-31T05:24Z Built: the calls, the first environment (made at the switch, with a mark), the download at first use. Unit tests and clippy pass; trying the environments test with real containers.
- 2026-12-31T05:46Z Built and tried with real containers on a Linux machine (arm64): all rows of the environments test pass, the one that needs an image skipped. Local commits for the coordinator to read; no image run yet.
- 2026-12-31T05:50Z Coordinator: the calls and the first environment are read. Two readings by outside harnesses are under way. It runs on an image for the first time together with Terminal (T2866) and Notes (T2853), and a row of the test looks in the person's files whether the switch itself made the environment.
- 2026-12-31T05:50Z checked: The interface has Create, Rename, SetFolders, Stop and Remove, for Settings and for the person's own programs outside a sandbox; every other app is refused, Terminal too
- 2026-12-31T05:50Z asked: Which Linux should a new development environment start with? When someone turns on development mode, Rouge makes their first environment: a container with a small Linux of its own, where Terminal opens and where they install their tools. It is downloaded once, when they first use it, about 380 MB with either choice. Both work on Intel and ARM computers. The choice decides how they install things, and which instructions they can paste as they are. Environments made later in Settings start with the same Linux. I lean to Debian, because most projects write their setup steps for Debian or Ubuntu, which share the same commands. - **If you do not answer:** the test image goes on with Debian. No product image has environments yet. - **Changing it later** is easy for us, but reaches only new environments. Somebody who already has one keeps its Linux until they make another. Their project folders are outside it and stay. - **After the download** the person updates the tools inside, as on any Linux. - **Our own later:** with either choice we can put together and host our own version one day, so that nobody depends on another company's server. That is work to keep up, and I would not start with it. (1: Debian: tools are installed with `apt`. Git and a C compiler are already there. It is the current stable Debian, so some tools are older versions. This ready-made version for developers is made by Microsoft and comes from its server; if that server is down, a first environment has to wait. It was last renewed about six weeks ago.; 2: Fedora: tools are installed with `dnf`, in newer versions. Git is already there, a C compiler has to be installed first. It is made and hosted by the Fedora project itself, and was renewed yesterday. Setup steps written for Debian have to be adapted: another command, and sometimes other package names.)
- 2026-12-31T05:50Z Coordinator: asked the owner which Linux a new environment starts with. The work goes on meanwhile with Debian, which is named in one file.
- 2026-12-31T05:51Z Coordinator: the first of the two outside readings is there; review points are being repaired. The interface stays as it is.
- 2026-12-31T05:56Z Coordinator: the second outside reading is there too. Its review points are being repaired together with the first one's, with a simpler way to keep track of a download.
- 2026-12-31T06:58Z Review findings on the first environment and its download repaired and committed locally; unit tests and the engine test pass on a build machine.
- 2026-12-31T07:06Z The review points are repaired, read and accepted; the unit tests and the engine's tests pass. One place now decides on a download, without lock files. A second, shorter reading of the repair is going, and the trial image is being built again with it (52920740012).
- 2026-12-31T08:13Z A further small repair committed locally; unit tests and the whole engine test pass on a build machine.
- 2026-12-31T08:15Z Coordinator: the last repairs are read. The service's part is ready for image 36.
  - One change of mine: an environment can be removed on a full disk too, when the small mark beside it cannot be written.
  - Its unit tests pass; the whole engine test passed before that change. The image run of 36 shows the rest.
