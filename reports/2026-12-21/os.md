---
date: 2026-12-21
area: os
coordinator: os-coordinator
---

# OS, 2026-12-21

## In short

The delivery path now stands for someone who is not us: a public dev image, an installer, updates that always find their room, and the rules for going back.

The image is on Linux 7.4, runs rootless containers, and starts our own compositor with the desktop's newer pieces. The Mac variant builds in this repository.

One serious fault was found late in the day and is not fixed in the image yet: with our desktop running, any sleep or switch to the text console freezes the compositor until the session is restarted (T443). The fix has landed on the desktop's side and is on its way to the image.

What most needs the owner: the containers' seven design points (T215) and how first-party apps are delivered (T245).

## Landed on main

- **A public dev image and its installer disk (T254, T214).** Anyone can pull the image and download the installer from a Release. Checked: an install and an update on the lab PC, and the guide followed by an agent outside the OS part in a VM.
- **Our compositor is what the dev image starts (T301).** Seen on the lab PC's Nvidia card.
- **An update always finds its room (T262).** The update asks the account service for the space it needs instead of living inside the fixed reserve. Checked in VMs on a 16 GiB disk and on the lab PC with an account signed in.
- **After going back, the version left is set aside (T265, first stage; D185).** `rouge-update back`, `--again` and `status`. Checked by six tests in every build and two outside readings. At the time of writing its run on `main` had not started; the branch's full run was green. Not built: Settings' warning, the report, the error signature.
- **A power cut near an update no longer blocks later updates (T270),** and a hung check of the EFI partition no longer stops the start (T308).
- **App permissions: our Flatpak reads a ceiling from the image (T277, D184, D190).** The "block everything" default has its mechanism. The audit of each permission goes on.
- **Linux 7.4 (T363).** Green on both architectures and on the 16K-pages variant. On the lab PC: update, Nvidia graphics and sleep checked by the coordinator.
- **Containers, first part (T215, D198).** Each account gets its container IDs from a fixed rule, sign-out ends its containers, and rootless Podman is tested in every build. The branch's full run was green; `main`'s run on the merge was on its last job at the time of writing.
- **The desktop's elements at a newer pin,** several pin moves during the day: the play set and the painter, the strip reserving its space, our cursor theme. Each landed on a run read by the coordinator.
- **The Mac variant builds here (T305, T324):** its first stage, its keeper of the machine's secret, and its hardware test runner, each merged on a green build. What the hardware showed is in the Mac report.
- **Fonts (T373):** the image prefers Noto, with the Han variant chosen by language.
- **No core dump where the machine's secret is read (T362).**
- **CI:** a push to a work branch names the jobs it wants (T327); about ten minutes off every run of `main` (T320); a test that failed at random is fixed (T311).
- **The two weekly reviews.** Performance (T259): 13 cuts ranked for the build system and 9 for the product; the ones worth doing are tasks (T319 to T322). Organization (T411): the docs and the element list's check landed; its later stages are T428.

## In progress

- **The resume fault (T443, area kit).** The console-switch check was written by the desktop's image agent and seen failing on today's build. It is now on a full run with the pin that holds the fix (branch `base/kit-resume`). The coordinator merges on that run, then repeats a console switch and a real sleep on the lab PC.
- **The Mac variant on kernel 7.4 (T328).** The kernel fork is moved, read before its push. The variant's build is running; its kernel is built from nothing, about two hours.
- **Core apps as Flatpaks in the image (T288, D191).** The first trial worked: the image grows by about 50 MiB with a runtime of the base's own release. The owner's choice between three ways is asked.
- **Speaker protection service (T316).** Parked on its branch after its second review round; it waits on the Mac coordinator's question to the owner about the speakers' limit.

## Decided

- **D193:** the Mac work lives in this repository, under `hardware/apple/` (the owner).
- **D194:** versions are `1.<date>.<number>`, taken from the commit (the owner). Not built yet.
- **D195:** the Mac kernel lives in a fork of our own; no GPL file here (the owner).
- **D196:** second rulings on app permissions (the owner).
- **D197:** when memory runs out, nothing is ended without the person's answer (the owner).
- **D198, the coordinator's own:** container IDs come from a fixed rule, which limits a machine to 1,023 accounts. Not put to the owner as a question; it can be reversed.
- **In D185, the coordinator's own:** a version stays set aside until a later one runs, not until it is staged.

## Waiting on the owner

- T050: account storage, one call from an earlier round.
- T114: point N3, games' virtual devices, asked again.
- T215: containers, seven design points, each with a lean.
- T288: core apps in the image, which of three ways.
- T424: the limit of 60 jobs at once.
- T245: how first-party apps are delivered, and who holds the real signing key.
- T429: two old trial branches, delete or keep.

## Problems and bottlenecks

- **No check ever switched console or slept with our desktop running,** so the resume fault was on every image since the compositor became the default. It was found by hand on the lab PC. The check is now being added to every image build.
- **Runs on `main` queue behind each other.** Two merges 22 minutes apart: the second run waited over 45 minutes for the first before starting. A cold kernel costs 76 minutes on x86_64 and 90 on the 16K-pages variant. Batching merges into one run is the lever we have; the 60-jobs limit (T424) is the owner's.
- **The reproducibility check no longer finishes within a job's time limit (T264).** Queued, not fixed.
- **A unit test of the accounts service is ignored in the build sandbox** (no root line in its password file). Noted for the organization review (T428).

## Next

- Read `main`'s two runs; delete the merged branches and their caches.
- Merge the resume fix's branch on its green run, then the lab PC check: console switch and sleep.
- Merge the Mac variant on 7.4 when its build is green.
- Containers' next part and the apps' delivery, as soon as the owner's answers are in.
- Published builds carry a version (T325).

## Corrections

- 2026-12-21, an hour after it was written: the two weekly reviews added under Landed, after checking the report against `tools/task day`.
