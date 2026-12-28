---
id: T276
title: Nothing runs outside the sandbox but the system's own programs (D413): measure, then propose how
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-28T04:08Z
blocked: On main; it only writes down. Next: what it writes on the test PC over real use, then a question to the owner before anything is refused.
---

## Goal

Make sure no unauthorized program can run outside a sandbox (the owner, 2026-12-21, with D183: 'We will need to ensure that no unauthorized programs can run unsandboxed though. Maybe only allow signed programs outside of the flatpak/podman sandboxes or something?').

D183 makes every unsandboxed program of a person equal to the person, so what may run unsandboxed is now where the security of services rests.

First a measurement, then a proposal for the owner (Q170).

## Choice

How should we keep downloaded programs from running?

You asked for other ways than a patch to the kernel. My question was badly put: none of these ways patches the kernel. We have now tried your two ideas and one more.

- Your first idea, folders that nothing can be started from: it works. Its price is that it also holds for apps: an app can no longer start a program it fetched itself. Steam works that way, and we expect the same of other game launchers and some editor add-ons. We have not tried those apps.
- Your second idea, nobody may mark a file as a program: it does not stop a downloaded program, and it breaks installing apps and building software.
- The rule we wrote: it works, and apps and dev environments go on as today. The unchanged kernel loads it at each start, as it loads the rules of a firewall. About 220 lines of ours then run inside the kernel. Linux takes such rules only if they are also under the GPL, so that one file would carry our license and the GPL.

Whichever you choose, the first version only writes down what it would have stopped. I come back to you before anything is refused.

1. The rule we wrote, with that one file under both licenses (Recommended)
2. Folders that nothing can be started from, and apps may only run what was installed with them
3. Try Steam and a few others with such folders first, then ask me again

Lean: 1

## Answer

- 2026-12-27T02:58Z option 1: The rule we wrote, with that one file under both licenses (Recommended)

## Done when

- [x] Measured on our image, as a signed-in person:
  - every place a file can be written and then executed (the person's folder, /tmp, /run, /dev/shm, the runtime folder),
  - and every way to run code without executing a new file (the image's shells and interpreters on a script, a library preloaded, and the four planted configurations T255 found: a D-Bus activation file, a PipeWire configuration, a unit drop-in, a per-user Flatpak override)
- [x] Read and tried: what the kernel offers to allow execution only from the verified image (an execution policy bound to fs-verity or dm-verity, mounts without the right to execute), whether our kernel is built for it, and what each breaks (developers, containers, Flatpak, the dev image)
- [x] A proposal with options put to the owner: what 'authorized' means (in the signed image; signed by us; signed by anyone we list), how a developer still builds and runs code (in a container), and what is closed first

## Log

- 2026-12-24T02:29Z The owner made this a rule on 2026-12-23 (D413): no program runs outside the sandbox except the system's own.
  - In the owner's words, answering T346: "We won't allow any executable to run that isn't sandboxed, so this doesn't apply." And later: "Like if a user downloads an appimage or a binary, they can't run it pretty much."
  - So what "authorized" means is settled. What is open is how it is enforced.
  - A first look at main's image on the x86_64 test machine: a program copied to a place where a person can write starts, in all five places tried. The kernel's execution policy (IPE) is not built in; fs-verity is.
- 2026-12-24T02:29Z reworded the title; it was: Nothing unauthorized runs outside a sandbox: measure, then propose
- 2026-12-24T02:30Z started
- 2026-12-24T02:30Z Measurement started: reading the image's config and booting a VM of a recent green base run.
- 2026-12-24T02:31Z VM disk being built from main run 51476171720 (aarch64 TEST image, Secure Boot off in this VM). Plan: places and ways in; noexec trial; BPF LSM trial for telling the system's files and sandboxes apart.
- 2026-12-24T02:38Z Read: the upstream execution policy (IPE) judges a file by dm-verity volume or fs-verity file, and for our composefs root that means the data file under the overlay; it has no notion of who is running or of a sandbox. It is not built into our kernel.
- 2026-12-24T02:54Z Tried in the VM: a copied program starts in every folder the person can write; noexec there also stops the dynamic loader and preload, but breaks Flatpak and a container's mounted project folder, and is passed by the person's own tmpfs or overlay in a user namespace, or a memfd. A trial BPF LSM gate (file must be on the root's filesystem) passes none of those, breaks Flatpak and Podman, and can let one root-made cgroup through.
- 2026-12-24T02:56Z Measurement done in the VM (aarch64 TEST image) and the page for the owner drafted in build/t276/page.md: it recommends a small kernel rule of our own (BPF), with sandboxes marked by system services. VM stopped. Not done: IPE and IMA were not tried (IPE is not in the kernel); x86_64 and Secure Boot not checked. Waiting for the coordinator.
- 2026-12-24T02:59Z Further trial: a sandbox marked by process group admits a container started by root, but not Flatpak, which moves itself to a new scope and loses the mark. The mark has to follow the process. Page updated. VM stopped.
- 2026-12-24T03:01Z For the study, clang, bpftool, libbpf-devel and glibc-static were installed in the build machine rouge-base. Coordinator accepted the study: stage one is refuse (outside the system's mount namespace nothing changes), log only first. Building on base/system-programs.
- 2026-12-24T03:01Z The study is read by the coordinator and accepted. The way is a small rule of our own in the kernel's BPF hooks, in two stages.
  - Stage 1, now: outside a sandbox only files of the verified system run. Inside any sandbox everything runs as today, so Flatpak apps and containers are not touched. It stops an AppImage, a downloaded program and one that a pasted install script fetches.
  - What stage 1 does not stop: somebody who builds a sandbox by hand at a terminal, and a script given to the system's own shell or Python. The product image has no terminal outside a dev environment (D400).
  - Stage 2, later: the system marks the sandboxes it starts itself, when it starts apps and environments itself.
  - First it only writes down what it would refuse, on every image. Refusing is switched on after readings on real computers, one with an Nvidia card among them.
- 2026-12-24T03:16Z Stage one: the six questions are answered in build/t276/stage1.md, none blocks. The rule and its guest test ran in the VM from a trial build: outside a sandbox refused every file-based way, Flatpak and Podman worked, project folder included. Checking the element builds; nothing pushed.
- 2026-12-24T03:27Z Stage one is written on base/system-programs and waits for the coordinator to read the difference; nothing is pushed.
  - The six tests passed in the VM from trial builds, the rule and its guest test included; the program built with freedesktop-sdk's clang and bpftool loads.
  - Not checked: the element with the image's own kernel, the rule in place from the start of a boot, x86_64, the accounts run. The 7 GB test VM in build/t276/vm is kept until the review is over.
- 2026-12-24T03:29Z asked: May one small file of ours be offered under the GPL as well as MIT? It is the rule that keeps downloaded programs from running outside a sandbox (your D413). It is about 190 lines, written by us, and runs inside the Linux kernel. The kernel only loads such a rule if the file declares a license it accepts. MIT alone is not on its list; "MIT or GPL, as you like" is. Nothing else changes: the file stays MIT, we take no GPL code in, and everything else of ours stays MIT only (your D122). Someone could also use this one file under the GPL's terms, which ask more of them than MIT does. I recommend yes. The rule is written and is being reviewed; it is not pushed anywhere before your answer. For now it only writes down what it would refuse. I come back to you before it refuses anything. (1: Yes, this one file under both (Recommended); 2: No, MIT only: look for another way to enforce the rule)
- 2026-12-24T03:58Z The first reading's two faults and six small points are fixed in a local commit on base/system-programs; nothing pushed.
  - Built into the VM image and run from the root: all six tests pass in one run, and nothing was written since the start.
  - The old code did write the system's own files made into code; the fixed one does not.
  - The loader took 96 to 262 ms in three starts, so it is off sysinit's path and only holds back sign-in.
  - The test VM (7 GB, build/t276/vm) and the trial files are kept until the review is over.
- 2026-12-24T04:02Z OS coordinator: the repaired first stage is read whole and accepted: in the state "log" it writes what it would refuse and refuses nothing. It was tried on the image in a virtual machine, loaded from the system's own disk; loading takes about 0.1 to 0.3 s and the start does not wait for it.
  - Both outside reviews run now. Nothing is pushed before the owner's answer on the license.
- 2026-12-24T04:11Z OS coordinator: both outside reviews of the first stage are in. While it only logs, neither found a way for it to refuse anything.
  - Thirteen repairs go in together, among them: the loading gets a time limit, since the sign-in waits for it; the rule is taken out when the machine shuts down; a load that was cut short is not taken for a whole one; a test that could hide a failure is split.
- 2026-12-24T04:44Z The outside reviews' thirteen repairs and the page changes are in a second local commit; nothing pushed.
  - On a rebuilt VM image all six tests pass in one run, anonymous huge pages included, and nothing was written since the start.
  - The loader took 130, 113 and 71 ms in three starts.
  - ProtectKernelTunables= is left off the loader: with it nothing could be pinned.
- 2026-12-24T04:45Z The repairs after both outside readings are read by the coordinator and accepted (local head 3081c431a). SP1 to SP6 pass in one run on a rebuilt image (aarch64 VM).
  - A stop of the unit now takes the rule away and a start brings it back in the unit's own state; a load that fails halfway refuses nothing; sign-in waits for it 15 seconds at most.
  - At a start it takes 70 to 130 ms.
  - Not tried yet: x86_64, Nvidia's libraries, the stop at a real shut-down. The first and the last come with the full run, Nvidia with the test machine.
  - It waits for the owner's answer on the licence of the one rule file. Nothing is pushed before.
- 2026-12-24T05:03Z For the merge: its units need the line SystemCallFilter=~@aio (T1228), or the checker refuses them.
- 2026-12-26T11:47Z answered: Why do we need to patch the kernel to achieve this? Couldn't we just prevent any run permissions at the FS level in user folders or something? Or prevent our users from having permission to mark something as executable? Let's explore other avenues before we decide to patch the kernel.
- 2026-12-26T11:48Z The owner's question, "Why do we need to patch the kernel to achieve this? Couldn't we just prevent any run permissions at the FS level in user folders or something? Or prevent our users from having permission to mark something as executable? Let's explore other avenues before we decide to patch the kernel.":
  - The kernel is not patched. The rule is a small program that the unchanged kernel loads at start-up, as it loads a firewall's rules. The question about the license did not say so clearly.
  - Run permissions off in the person's folders: tried on 2026-12-24. A downloaded program does not start. But Flatpak's apps do not start either, because they live in the person's folder, and an environment cannot run what it built in a project folder. A line typed at a terminal gets around it.
  - What has changed since: the product has no terminal outside an environment (D400), and the system starts the environments itself (D420). Both make the file system's way better than it looked.
  - No permission to mark a file as executable: not tried.
  - So the ways without a rule in the kernel are explored now, as the owner asks: what each stops, what it breaks, and what would have to move. Then the owner gets the ways side by side.
  - The written rule stays as it is, not pushed.
- 2026-12-26T11:49Z Other ways, by trial, in the kept VM image: noexec (with the two things given back), a filter on marking files executable, Landlock, and the written rule for comparison. No image code, the branch stays as it is.
- 2026-12-26T12:02Z The other ways are tried and the one-page comparison is written: build/t276/page-2.md.
  - Running nothing from folders the person can write stops a downloaded program. It needs app files the person cannot write, and one special mount for an environment's project folder; both worked in a trial.
  - Its cost: an app can no longer run what it downloaded itself.
  - Forbidding the executable mark does not stop it and breaks installs and builds.
  - Landlock does not stop it and Flatpak and environments do not start inside it.
  - The test VM's disk is deleted; the branch is as it was, nothing pushed.
- 2026-12-26T12:05Z asked: How should we keep downloaded programs from running? You asked for other ways than a patch to the kernel. My question was badly put: none of these ways patches the kernel. We have now tried your two ideas and one more. - Your first idea, folders that nothing can be started from: it works. Its price is that it also holds for apps: an app can no longer start a program it fetched itself. Steam works that way, and we expect the same of other game launchers and some editor add-ons. We have not tried those apps. - Your second idea, nobody may mark a file as a program: it does not stop a downloaded program, and it breaks installing apps and building software. - The rule we wrote: it works, and apps and dev environments go on as today. The unchanged kernel loads it at each start, as it loads the rules of a firewall. About 220 lines of ours then run inside the kernel. Linux takes such rules only if they are also under the GPL, so that one file would carry our license and the GPL. Whichever you choose, the first version only writes down what it would have stopped. I come back to you before anything is refused. (1: The rule we wrote, with that one file under both licenses (Recommended); 2: Folders that nothing can be started from, and apps may only run what was installed with them; 3: Try Steam and a few others with such folders first, then ask me again)
- 2026-12-27T02:58Z answered: option 1 (The rule we wrote, with that one file under both licenses (Recommended))
- 2026-12-27T02:59Z checked: Measured on our image, as a signed-in person:
- 2026-12-27T02:59Z checked: Read and tried: what the kernel offers to allow execution only from the verified image (an execution policy bound to fs-verity or dm-verity, mounts without the right to execute), whether our kernel is built for it, and what each breaks (developers, containers, Flatpak, the dev image)
- 2026-12-27T02:59Z checked: A proposal with options put to the owner: what 'authorized' means (in the signed image; signed by us; signed by anyone we list), how a developer still builds and runs code (in a container), and what is closed first
- 2026-12-27T02:59Z The owner's choice is recorded as D438: the rule we wrote, its one file under the MIT license and the GPL.
  - Next: the branch is brought up to date with the eighth joint branch, the file says both licenses, and it goes through a full run in the state that only writes down.
  - Refusing for real comes back to the owner first, after readings on real computers.
- 2026-12-27T03:00Z Merging the eighth joint branch into base/system-programs, then the two licenses, the units' filter and one image run.
- 2026-12-27T03:03Z base/system-programs has the eighth joint branch merged, the two licenses (MIT or GPL-2.0 for the one file), the units' filters and a desktop session with apps in SP1. Pushed once; run 52048071483 (image and accounts).
- 2026-12-27T04:40Z Run 52048071483 on base/system-programs: success (image, image products, every accounts part; 31 results of short-7 all pass, SP1 to SP6 among them).
  - Log only, through a sign-in and a desktop session with five apps: 0 lines.
  - The loader took 222 ms (99 ms of processor) and ended 2.5 s before sign-in was allowed, so it delayed nothing at that start.
  - Lines elsewhere in the run: 8, all on programs the tests put there themselves (a stand-in for btrfs in part GB, copies of cp and mv in part SV). No file of ours.
  - Limit: only SP1 reads a whole boot. The other parts keep the journal from the test's shell on, and the update and integrity suites did not run.
- 2026-12-27T04:42Z Read by the coordinator in the raw results of run 52048071483: 194 results, none red.
  - Only writing down: nothing was written from the start of the computer through a sign-in and a desktop with our apps open.
  - Set to refuse, in the test: every way tried to run a program from outside the system was stopped, and a Flatpak app and a container worked as before.
  - It is in the ninth joint branch, whose full run also covers updates and the rest of the tests. After that it only writes down on the test PC too, over days of real use.
- 2026-12-27T05:17Z In the ninth joint branch, pushed; full run 52061671260 is under way.
- 2026-12-27T06:26Z unchecked: Measured on our image, as a signed-in person:
- 2026-12-27T06:26Z One repair before it lands: in the ninth joint branch's full run, the check that compares a unit's locks with its process found the journal's writer without three of the locks it asks for.
  - Most likely it starts before the places it is locked out of are mounted. It has no need to start that early.
  - Its agent proves the cause and moves the start. The joint branch then runs in full again, with the pieces of the tenth that are ready.
- 2026-12-27T06:26Z checked: Measured on our image, as a signed-in person:
- 2026-12-27T06:54Z The journal's writer starts once the places it is locked out of are there (after multi-user.target). Committed on base/system-programs, not pushed. In a VM on the joint run's image, with the change given at start: the locks check has no difference, SP1, SP5 and SP6 pass, and a line made while the writer was stopped is written when it starts.
- 2026-12-27T07:02Z In the tenth joint branch (1b3937a52), whose full run 52072405472 has begun. It lands on main when that run is read and green.
- 2026-12-27T07:02Z The journal's writer now starts at the end of the start, once the places it is locked out of are there. Tried in a VM before and after: the three differences are gone.
- 2026-12-27T08:42Z The full run of the tenth joint branch has ended with SP1 to SP6 green. It lands as soon as five installer parts, cancelled by mistake, have run again.
- 2026-12-27T08:42Z blocked: Lands on main with the tenth joint branch, which waits for run 52081250835. Then it only writes down on the test PC, over real use, before anything is refused.
- 2026-12-27T08:56Z blocked: On main; it only writes down. Next: what it writes on the test PC over real use, then a question to the owner before anything is refused.
- 2026-12-27T13:02Z First reading on a real computer: the test PC with its Nvidia card, image 1.20261227.6703, half an hour of use with the desktop, Files, Chromium and LibreOffice.
  - The rule wrote nine lines, all of one kind: the Nvidia graphics driver makes a piece of code in memory and loads it, in the compositor and in our own apps.
  - Nothing else: no program of the system was written down by mistake, and the apps in their sandbox do not appear.
  - So refusing would stop the desktop on an Nvidia card. The driver's case needs an answer before the rule refuses anything, beside the readings on the other computers.
- 2026-12-28T04:08Z Second reading on the test PC, image 1.20261228.7514: 75 lines in 35 minutes, with many apps started and ended for other trials. All of the same kind as before: the Nvidia driver's code made in memory, in the desktop and in our own apps. No program of the system and no app from the store was written down.
