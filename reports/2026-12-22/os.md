---
date: 2026-12-22
area: os
coordinator: os-coordinator
---

# OS, 2026-12-22

## In short

A day of decisions and of one fault that cost most of the afternoon.

The owner settled containers, app delivery, the app-id namespace and how a core app replaces an older copy. The resume freeze found yesterday is fixed in the image, and the Mac variant is on Linux 7.4 with its firmware reader and Touch ID service.

The fault: the Actions cache fell back to 10 GB, every x86_64 entry was evicted, and each x86_64 build went cold (over four hours). `main` is warm again since 16:38. Everything written since noon waits on one combined run, in progress at the time of writing (17:40).

What most needs the owner: four questions in the inbox, oldest first below. One new finding to know of: the speaker protection service must not be switched on for a machine before a boundary of its own exists (T595).

## Landed on main

- **The session's return no longer freezes the compositor (T443).** The desktop's elements at the pin with the fix; the graphics test now switches console and back in every build. Read on the branch's full run and `main`'s.
- **The desktop's elements at two more pins (T244, T449):** the npm workspace at the repository's root, a framed window's corners at the design's radius, the hold gesture's framework side. Each on a run read by the coordinator.
- **Root's Podman socket is no longer enabled (D400).**
- **The Mac variant on Linux 7.4 (mac T328), then its firmware reader and Touch ID service (mac T324).** Both services had both outside readings and the fixes they asked for. The Touch ID service is reachable by root only and nothing uses it yet.
- **A hardware variant may carry a service's user:** the register of service users, the variant's bound, and the variant job's check.
- **CI: a hung test job is ended in about an hour, not six (T472).**
- **CI: an image job that is cut or fails keeps what it built, and the x86_64 job may run 360 minutes (T567).** The cut path was tested on a branch (both architectures saved what they had). Not yet read: its ordinary path, on `main`'s next run.
- **CI: the cache's rules while it was 10 GB, then lifted (T538),** and the Enterprise plan's limits recorded (D401).

## In progress

- **One combined run for everything waiting** (branch `base/next`): versions from the commit (T325), the desktop entries' MIME cache (T564), the menu bar's pin, Files as the first app of ours in the image with its start at sign-in (T519, T518), then one pin with the ids under `com.rougeos` (T534), the system-values helper as an element (T571) and folders opened in Files (T576's first check). If green, the pieces land on `main` one by one.
  - The earlier combined run failed on one test only: a typing check that expected a misspelled word to be marked, where the new autocorrect now fixes it. The test is rewritten; this run says whether that reading is right.
- **The sound protection service, reduced form (T316, Mac coordinator).** Third outside reading: both harnesses block on correctness, and both find the central rule true (no value above the safe ceiling is written). The coordinator's ruling: no fourth full round; the lease loop changes shape once (three states, one lapse rule), seven small fixes with a test each, then one reading of the fix.
- **Going back, second stage (T265)** waits for versions to land.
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
- **A wrong forecast of mine.** I told the owner and the coordinators twice that `main`'s second attempt would be cut near 17:05; it had already finished its build. I had extrapolated from another run and not read this one again. Corrected the same hour. T567 was landed on that urgency; the change itself is tested on the cut path.
- **A stalled agent unnoticed for two and a half hours (T519).** My watch's quiet limit for that task was three hours. New agents get one hour and log every ten minutes.
- **An earlier estimate of the cold build (197 minutes) was stale:** it predated the kernel move and the desktop's elements.

## Next

- Read the combined run, land its pieces in order, tell each coordinator what changed for them.
- Read `main`'s run with T567, close T538 and T567 if a second run is warm, update the lab PC and look at the running desktop there.
- The sound service's fix commit: read it, repeat the removal test, one outside reading of the fix.
- Then, in the plan's order: going back's second stage (T265), the lint and portal parts of default apps (T576), the base's own names (T534).
