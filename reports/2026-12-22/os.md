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

What most needs the owner: four questions in the inbox, oldest first below. One new finding to know of: the speaker protection service must not be switched on for a machine before a boundary of its own exists (T595).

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
- **CI: an image job that is cut or fails keeps what it built, and the x86_64 job may run 360 minutes (T567).** The cut path was tested on a branch (both architectures saved what they had). Not yet read: its ordinary path, on `main`'s next run.
- **CI: the cache's rules while it was 10 GB, then lifted (T538),** and the Enterprise plan's limits recorded (D401).

## In progress

- **`main`'s run on the five merges** is queued behind the run that reads T567's ordinary path. The lab PC is updated and looked at when it has published.
- **The sound protection service, reduced form (T316, Mac coordinator).** Third outside reading: both harnesses block on correctness, and both find the central rule true (no value above the safe ceiling is written). The coordinator's ruling: no fourth full round; the lease loop changed shape once (three states, one lapse rule), with seven small fixes and a test each. The fix was read, the coordinator's removal test caught 45 of 48 changes (the 3 left are accepted), and one outside reading found each change right and one line to fix. Pushed; its full run is the merge's run.
- **Going back, second stage (T265)** can start: versions landed.
- **Names (T534):** the base's own placeholder names (the account service's database name, the Flatpak tests' ids) remain.

## Decided

- **Containers (D400).** The owner took six of seven leans; no terminal of the desktop is assumed: a terminal is scoped to a dev environment.
- **First-party apps on the stock Flatpak platform, hosted by us, double-signed (D402).** Point B (the signing format on our registry) is still open.
- **An account's older copy of a core app is deleted at sign-in (D403),** which closed T288.
- **Enterprise plan (D401),** and the cache limit raised to 100 GB by the owner (T538).
- **App ids under `com.rougeos` for now (D227, the desktop's record).** Applying it to the base's service names is the coordinator's reading.
- **An app may outlive its last window (D225, the desktop's record):** the base's part is T518 and T519.
- The coordinator's own: the sound service is not switched on for any machine before only that service can unlock the speakers (T595).

## Waiting on the owner

- **T050:** account storage, with the research back (T452): keep the resizing or move to a limit by number.
- **T493:** which standard folders a person gets.
- **T245:** app delivery, point B, and where the second key lives.
- **T475:** containers for a sandboxed app: an engine of its own for each app worked in the trial; whether to build it.

## Problems and bottlenecks

- **The cache eviction (T538).** A cold x86_64 build measured: 310 minutes in one run, 253 in another, one element at a time; 155 minutes go to parts of freedesktop-sdk its public cache does not serve, 89 to the kernel. The first cold run on `main` was cut at its limit and lost everything, which is what T567 now prevents. Making a cold build fit one run with room is T592.
- **`main`'s second attempt lost its last job.** The job that makes the dev image and the installer waited four and a half hours inside itself for the image build, then built cold and met the six-hour limit. So that commit has no dev image. On a cold run that job cannot succeed as built (noted for T592).
- **A wrong forecast of mine.** I told the owner and the coordinators twice that `main`'s second attempt would be cut near 17:05; it had already finished its build. I had extrapolated from another run and not read this one again. Corrected the same hour. T567 was landed on that urgency; the change itself is tested on the cut path.
- **A stalled agent unnoticed for two and a half hours (T519).** My watch's quiet limit for that task was three hours. New agents get one hour and log every ten minutes.
- **An earlier estimate of the cold build (197 minutes) was stale:** it predated the kernel move and the desktop's elements.

## Next

- Read `main`'s two runs (T567's ordinary path, then the five merges), close T538 and T567 if the second is warm, update the lab PC and look at the running desktop there, Files included.
- The sound service: read its full run and merge it, enabled on no machine; then the boundary it needs before it is switched on (T595).
- Then, in the plan's order: going back's second stage (T265), the lint and portal parts of default apps (T576), the base's own names (T534).

## Corrections

- 18:30: written first at 17:40, when the combined run was in progress. Its result, the five landings, the sound service's fix and the loss of `main`'s last job were added.
