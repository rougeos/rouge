---
date: 2026-12-22
area: os
coordinator: os-coordinator
---

# OS, 2026-12-22

## In short

A day of decisions and of one fault that cost most of the afternoon.

The owner settled containers, app delivery, the app-id namespace and how a core app replaces an older copy. The resume freeze found yesterday is fixed in the image, and the Mac variant is on Linux 7.4 with its firmware reader and Touch ID service.

The fault: the Actions cache fell back to 10 GB, every x86_64 entry was evicted, and each x86_64 build went cold (over four hours). `main` is warm again since 16:38, and in the evening one combined run, green on every job, let everything written since noon land: Files is the first app of ours in the image, builds carry a version, and folders open in Files. The dev image with all of it is published by `main`'s own run, queued at the time of writing (18:30).

In the evening (to 21:15): `main` is warm and published a versioned image for the first time, `1.20261223.3262`; the lab PC runs it, and the desktop with Files was looked at there. The sound service's code is on `main`, enabled nowhere. Two faults of the publishing end were found and fixed, both in our own tests and tools and neither in the image. The next desktop pin and going back's second stage are read and wait on one combined run.

Late in the evening (to 22:10): the next desktop pin, going back's second stage and the Mac VM tool landed on `main`, each as its own merge, after the combined run was green on every job. `main` published `1.20261223.3346`, the first build whose Release carries the version and fresh installer files, with the aarch64 start fixed. The owner settled account storage (D404): the resizing stays and is made cheap, and giving space back must not hold up the sign-out. The Mac's disk went from 69 to about 385 GiB free.

The last two hours (to 22:55): the owner answered three of the four questions in the inbox. Speakers start muted and only the protection service can unlock them (D405); our apps are served in Flatpak's native format as plain files, with the keys in the image only (D406); a new account has Documents, Downloads and Projects (D407). The work each one unblocks has started. A ruling of mine on the sign-out was corrected before anything was built on it (below, under problems).

What most needs the owner: one question in the inbox, T475, on how apps and dev environments meet.

## Landed on main

- **The session's return no longer freezes the compositor (T443).** The desktop's elements at the pin with the fix; the graphics test now switches console and back in every build. Read on the branch's full run and `main`'s.
- **The desktop's elements at two more pins (T244, T449):** the npm workspace at the repository's root, a framed window's corners at the design's radius, the hold gesture's framework side. Each on a run read by the coordinator.
- **Root's Podman socket is no longer enabled (D400).**
- **The Mac variant on Linux 7.4 (mac T328), then its firmware reader and Touch ID service (mac T324).** Both services had both outside readings and the fixes they asked for. The Touch ID service is reachable by root only and nothing uses it yet.
- **A hardware variant may carry a service's user:** the register of service users, the variant's bound, and the variant job's check.
- **Files is the first app of ours in the image (T519, T518, D225).** Started at sign-in with no window; a launch reaches the running app and opens one window. Checked by a new graphics test in the combined run.
- **Published builds carry a version, `1.<UTC date>.<N>` from the built commit (T325, D194).** In the labels, the tags and the update command's answers. Not yet seen: the dev image's tags, which only a run of `main` publishes.
- **Folders open in Files (T564, T576's first check).** The image has the desktop entries' MIME cache; a folder of the person's Home opens one window in the running Files. A folder outside Home is declined without a window for now (the apps' T594).
- **The desktop's elements at the pin with our apps' ids under `com.rougeos`, the menu bar, and the system-values helper as an element (T534, T571).** The helper runs with no privilege and answers for power and sound.
- All five on one combined full run read by the coordinator, job by job; the base's tree on `main` is the tested one but for the trigger line.
- **CI: a hung test job is ended in about an hour, not six (T472).**
- **CI: an image job that is cut or fails keeps what it built, and the x86_64 job may run 360 minutes (T567).** The cut path was tested on a branch (both architectures saved what they had). Its ordinary path is read on `main`'s warm run: closed.
- **CI: the cache's rules while it was 10 GB, then lifted (T538, closed),** and the Enterprise plan's limits recorded (D401). `main`'s next run was warm: an x86_64 image job of 18 minutes, 32 GB held of the 100 allowed.
- **The speaker protection service's code (T316, Mac coordinator's work, merged by me).** In the test image only, with no profile for any machine and a unit that nothing enables. Three rounds of outside readings; the last blocking findings fixed and checked by reverting each fix.
- **The tag tool reads a tag again after a copy,** and **the aarch64 disk's start under emulation runs on a fixed processor model** (both below, under problems).

## In progress

- **`main`'s run on the three merges** (51262368424) is building; it publishes the dev image with the pin and going back's second stage. Then the lab's update script and the new status wording are tried on the lab PC.
- **The next pin, 96c35739 (T633),** is with an agent on its own branch: Files named in the bar, and the two launch trace lines printed by the image test, for the desktop's measure of a cold first frame.
- **The sign-out (T617, from D404):** the experiments are done on the build machine and the lab PC. Cutting a folder's empty end takes 0.03 s and was never refused. What to do for a folder that was mostly emptied is being tried; nothing is built.
- **App delivery, stage 2 (T245):** the framework's extension, a test app, a source with no key in the account, and its image test, with throwaway keys. The desktop's packaging command (T656) hands over a folder in Flatpak's own layout; agreed tonight.
- **Temporary folders for each app (T657, the owner's question in T636):** sandboxed apps already have one of their own; image apps get one with a settings file of the base. Being built with the standard folders (T493).
- **Pictures decoded in confinement (T640):** Quick Look first, then thumbnails.
- **Default apps (T576):** the desktop's design is on `main` and the base's part has started: the refusing entry, the list derived from the image's own database, and its lint. Three readings are done. An installed Flatpak can make itself the default for programs and scripts through its own MIME package; a system-wide list of defaults closes that for the kinds it names, without a patch to Flatpak. The desktop's design brings the entry and the kinds; the base ships the list.
- **The Mac's disk (T626):** each area has cleaned its own. A command that lists the build folder by owner, and a rule for what a finished task may leave, remain.
- **Names (T534):** the base's own placeholder names (the account service's database name, the Flatpak tests' ids) remain.

## Decided

- **Containers (D400).** The owner took six of seven leans; no terminal of the desktop is assumed: a terminal is scoped to a dev environment.
- **First-party apps on the stock Flatpak platform, hosted by us, double-signed (D402).** Point B (the signing format on our registry) is still open.
- **An account's older copy of a core app is deleted at sign-in (D403),** which closed T288.
- **Enterprise plan (D401),** and the cache limit raised to 100 GB by the owner (T538).
- **Only the sound protection service, and root, may unlock the speakers (D405, T595):** a small check in our kernel fork. The kernel commit is read; a refinement of it is to be read again before its push.
- **Our apps' source (D406, T245):** the native format on Cloudflare, the trusted keys in the image only, never in an account. Who makes the real keys, and where the second one lives, is asked when a first publication is near.
- **A new account's folders (D407, T493):** Documents, Downloads and Projects, capitalized and in English on disk, shown translated.
- **App ids under `com.rougeos` for now (D227, the desktop's record).** Applying it to the base's service names is the coordinator's reading.
- **An app may outlive its last window (D225, the desktop's record):** the base's part is T518 and T519.
- The coordinator's own: the sound service is not switched on for any machine before only that service can unlock the speakers. How that is done is the owner's choice, in the inbox (T595).

## Waiting on the owner

- **T475:** containers for apps and dev environments: asked again after the owner's question on how an editor meets an environment, with a trial of Docker inside a container.
- **Disk:** Docker's unused cache and images on the Mac (up to 118 GB) and three old comparison machines (66 GB) are the owner's to prune or keep.

## Problems and bottlenecks

- **A ruling of mine on the sign-out was wrong for one case (T617).** From used folders I ruled that the sign-out only cuts a folder's empty end, and wrote it in D404. A folder that is filled and then mostly emptied keeps nearly all its space that way: 20.6 GiB held for 2.3 GiB of files. Found by testing that case before the build. D404 and spec 31 say so; how the last blocks are moved down in the background is being measured.
- **The Mac's three build slots are short.** Between 22:35 and 22:50 two agents waited 4 to 10 minutes for one, partly behind an experiment of mine, which I stopped. Short jobs now go through the slot made for them.

- **The cache eviction (T538).** A cold x86_64 build measured: 310 minutes in one run, 253 in another, one element at a time; 155 minutes go to parts of freedesktop-sdk its public cache does not serve, 89 to the kernel. The first cold run on `main` was cut at its limit and lost everything, which is what T567 now prevents. Making a cold build fit one run with room is T592.
- **`main`'s second attempt lost its last job.** The job that makes the dev image and the installer waited four and a half hours inside itself for the image build, then built cold and met the six-hour limit. So that commit has no dev image. On a cold run that job cannot succeed as built (noted for T592).
- **A wrong forecast of mine.** I told the owner and the coordinators twice that `main`'s second attempt would be cut near 17:05; it had already finished its build. I had extrapolated from another run and not read this one again. Corrected the same hour. T567 was landed on that urgency; the change itself is tested on the cut path.
- **A stalled agent unnoticed for two and a half hours (T519).** My watch's quiet limit for that task was three hours. New agents get one hour and log every ten minutes.
- **An earlier estimate of the cold build (197 minutes) was stale:** it predated the kernel move and the desktop's elements.
- **The dev image's tag job failed on a stale reading (`main`'s run on the five merges).** The copy to `latest` succeeded and the registry's immediate answer was the old digest; minutes later all three tags held the new one. The job's later steps were skipped, so the Release kept an older installer file. The tool now reads the tag again for up to a minute.
- **The aarch64 disk did not start under emulation (`main`'s run on the sound merge).** The kernel died twice on one disk in its memory-set instructions, which the emulator's widest processor model offers; the same kernel had started on the runs before, and the same image started and passed its graphics tests under the Mac's hypervisor. The start now runs on a fixed processor model, and its failure line names a dead kernel. `latest` did not move for that commit.
- **I overstepped on T595.** I told the Mac coordinator that the kernel-fork check was my ruling; the task's own text makes it the owner's choice. Corrected within the hour: the question is in the inbox and the commit stays unpushed.
- **A memory figure of mine was misleading.** I first gave 2.1 GB for the session on the lab PC, counting shared pages once per process. Measured properly: 1,090 MB for the whole account, about 110 MB private for each further app.
- **The Mac's disk was 97% full (T626).** An agent's checkout failed twice for lack of room. Free space went from 69 to about 385 GiB once each area removed its own leftovers.
- **My first disk figures were wrong.** I gave 480 GB for the desktop's Mac build outputs and 846 GB for the build folder; those folders are copy-on-write copies that `du` counts in full. Removing ten of them freed 22 GB, not 225. The measure is free space before and after.
- **Two statements of mine on app delivery were wrong, and corrected to the owner.** That an OCI source downloads a whole app at each update (Flatpak can apply deltas there), and that key rotation is a cost of the native format only (it is the same or worse for OCI). A trial on the lab PC then showed the key can live in the image alone in the native format.

## Next

- Read `main`'s run on the three merges; try the lab's update script and the new status wording on the lab PC (T265, T325).
- Read the next pin's run (T633) and land it; read Files' cold first frame on the lab PC for the desktop coordinator.
- Settle the background step for an emptied folder (T617) and have the sign-out built.
- When the owner answers T475: record it and build.
- Then, in the plan's order: the system list of defaults and the portal part of default apps (T576), the base's own names (T534), the start-time half of reserved app ids (T527).

## Corrections

- 18:30: written first at 17:40, when the combined run was in progress. Its result, the five landings, the sound service's fix and the loss of `main`'s last job were added.
- 21:15: the evening added (the warm run, the first versioned image, the lab PC, the sound service's merge, two faults of the publishing end, T595's question, the combined run).
- 22:10: the late evening added (the three landings, the published build with its Release, D404 and the sign-out's design, default apps' readings, the disk and my wrong figures for it, two corrections on app delivery).
- 22:55: the last hours added (three answers and what they started, the sign-out's correction, the build slots).
