---
id: T2867
title: Dev environments: the first one is made for the person, and Settings can make others
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T13:29Z
parent: T2353
---

## Goal

A person makes a development environment without a command line: turning on development mode makes a first one, with the folder Projects, and Settings can make, rename, change, stop and remove others. Spec 43, sections 1 and 5, says so; it is not built.

Today an environment is made only with the command rouge-env, from a program outside every sandbox. The interface has the calls for Terminal and for links, and none for this. No app offers the switch of development mode either, though the account service has it (T2352).

Without it a person who opens Terminal on the M1 laptop finds nothing to open. It is on the way to working there.

## Thread

- 2026-12-31T11:17Z agent, state: question withdrawn: Withdrawn: people will now choose the Linux when they make an environment, so the question is smaller and is asked again.
- 2026-12-31T11:36Z agent, state: question withdrawn: Withdrawn: the owner leans to an Ubuntu base with Homebrew and Podman (T2939). That research ends with one question about the whole environment, so this one is not needed.

## Done when

- [x] The interface has Create, Rename, SetFolders, Stop and Remove, for Settings and for the person's own programs outside a sandbox; every other app is refused, Terminal too
- [x] Turning on development mode makes the first environment, once: turned off and on again, or removed by the person, it does not come back by itself
- [x] What a person sees with no network, a full disk or a slow download of the image is a state that the interface names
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
- 2026-12-31T11:17Z question withdrawn: Withdrawn: people will now choose the Linux when they make an environment, so the question is smaller and is asked again.
- 2026-12-31T11:17Z asked: Which Linux should be already selected when someone makes a development environment? A development environment is a container with a small Linux of its own. Terminal opens in it, and people install their programming tools there. You asked that people pick this Linux when they make an environment in Settings, and we are building that list now. One choice is left. The first environment is made by itself when someone turns on development mode, so nobody picks anything there. That one, and the choice already selected in Settings, needs a default. I lean to Debian, because most projects write their setup steps for Debian or Ubuntu, which share the same commands. People can then paste them as they are. - **If you do not answer:** the test image goes on with Debian. - **Changing it later** is easy, but reaches only new environments. Project folders are outside the environment and are never touched. - **The download** is about 380 MB with either, once, at the first use. (1: Debian: tools are installed with `apt`. Git and a C compiler are already there. Some tools are older versions. This version for developers is made by Microsoft and comes from its server.; 2: Fedora: tools are installed with `dnf`, in newer versions. Git is there, a C compiler has to be installed first. It is made and hosted by the Fedora project. Setup steps written for Debian have to be adapted.)
- 2026-12-31T11:36Z question withdrawn: Withdrawn: the owner leans to an Ubuntu base with Homebrew and Podman (T2939). That research ends with one question about the whole environment, so this one is not needed.
- 2026-12-31T11:36Z The default Linux is now part of T2939, on the owner's word of 2026-12-31. Image 36 goes on with Debian as the proposal in the test image.
- 2026-12-31T13:16Z assigned: os-coordinator
- 2026-12-31T13:16Z Built, read and merged into the branch of image 36. Nobody works on it now: it waits for the change of base (T1693) to reach main, and then for that image's full run.
- 2027-01-01T01:35Z Tried by hand on the test PC with image 36 from main, as a person meets it (x86_64).
  - Development mode on: 'Development', of the folder Projects, was there after 1.1 s. Nothing was downloaded yet, and the watching service had ended.
  - Terminal lists it as stopped. The press on Start and Open Shell began the download, 388 MB in 5 s on this line, with the bytes told by the system all the way.
  - A shell then opens in Projects with the person's files in it.
  - Removed, then the mode switched off and on: it did not come back.
  - Known and repaired in desktop 88 (T2872): during the download Terminal says that it couldn't start a shell, and it needs a second press.
- 2027-01-01T01:35Z checked: Turning on development mode makes the first environment, once: turned off and on again, or removed by the person, it does not come back by itself
- 2027-01-01T01:35Z The states by name are green in main's run of the environments test (53044526399): no network, a download that breaks off and a full disk each give a reason of their own, and a slow download tells its bytes. Left: Settings' page against these calls, and the same walk by hand on arm64.
- 2027-01-01T01:35Z checked: What a person sees with no network, a full disk or a slow download of the image is a state that the interface names
- 2027-01-01T11:46Z i40-settings: looking at environments in the new Home on installed image 40 (x86_64, run 53133960197).
- 2027-01-01T13:08Z i40-settings, installed image 40, x86_64 (hosted): Developer Mode on makes Development with ~/files/Projects and its image download starts by itself (seen in the journal, no Terminal open). A new environment's shell opens in its chosen folder and holds nothing else of the person's. The folder dialog starts in Files and offers neither config nor apps; a link that leads out of Files is greyed.
- 2027-01-01T13:29Z i40-settings, installed image 40: a linked VS Code sees only the chosen folder and its terminal runs in the environment. Fault: with Settings already running, an editor installed by command is not offered on an environment's page (the page says no installed app asks) until Settings is started again.
