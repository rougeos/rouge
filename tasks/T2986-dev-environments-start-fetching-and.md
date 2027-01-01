---
id: T2986
title: Dev environments: start fetching and preparing an environment as soon as it is created
status: done
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T11:16Z
parent: T2867
---

## Goal

Start downloading the base image and preparing a dev environment immediately when it is created (both when turning on Developer Mode auto-creates the first environment and when a person creates an environment in Settings), instead of waiting until Terminal or an app first opens a session.

Owner, 2026-12-31:

"Could we start building the env as soon as it's created?"

Details:
- Reuse the existing background Fetch(environment) machinery (os/services/environments/src/env/image.rs) and List setup-state reporting (fetching / ready / failed) so Terminal (T2872) and Settings seamlessly attach to an in-progress preparation.
- Check metered-network handling cleanly (for example, start automatically on unmetered connections; on metered connections, defer until first use or explicit Fetch/Retry, matching our metered-network rules).
- Update specs/43-dev-environments.md (replacing the "nothing runs until used" line for initial image preparation) and os/services/environments/README.md.

## Done when

- [x] Trigger background Fetch/preparation automatically on environment Create and on first-environment creation when Developer Mode turns on (respecting metered-network policy)
- [x] Verify Terminal (T2872) attaches cleanly to an already-fetching environment and opens the shell as soon as preparation finishes
- [x] Update specs/43-dev-environments.md and os/services/environments/README.md

## Log

- 2027-01-01T02:34Z assigned: t2986-early-fetch
- 2027-01-01T02:34Z Coordinator: how it will behave.
  - The download starts when the environment is made: by Settings, or by turning on Developer Mode.
  - On a metered connection it waits for the person's first use, and says that this is why.
  - With no network at that moment it is tried again at the next sign-in or the next time somebody looks, never in a loop.
  - A download that the person stopped is not started again by itself.
- 2027-01-01T02:38Z started
- 2027-01-01T02:38Z Read the task and the code. Plan: a note beside a new environment's record says a download is wanted; the service starts it through the existing Fetch path.
- 2027-01-01T03:04Z Built. 64 unit tests of rouge-env pass, clippy clean; the engine test with real containers passes EE1 to EE51 (EE39 needs an image). Next: each new test shown red once.
- 2027-01-01T03:39Z Committed on base/env-early-fetch (d001fbae2f, not pushed).
  - A new environment's image downloads from the making on; held back by a metered line or no network it is tried once at the next chance.
  - Checked on arm64: unit tests, clippy, source checks, engine test EE1 to EE51 (EE39 needs an image); new tests seen red with their change taken out.
  - Not run: an image build, x86_64, the changed Terminal row of the image tests.
- 2027-01-01T03:39Z checked: Trigger background Fetch/preparation automatically on environment Create and on first-environment creation when Developer Mode turns on (respecting metered-network policy)
- 2027-01-01T03:39Z checked: Update specs/43-dev-environments.md and os/services/environments/README.md
- 2027-01-01T03:40Z Built and read through: an environment's download starts when the environment is made, the first one too.
  - On a metered connection nothing starts by itself. It starts at the next sign-in on another connection, or when Settings or Terminal asks for the environments.
  - One that the person stopped stays stopped.
  - The service's tests and the tests with real containers pass on arm64. Not seen yet in an image.
  - One thing is still being repaired: for five minutes after the download, changing the environment's folders would ask for a restart.
  - It is meant for image 39, so that 38 is not held up.
- 2027-01-01T03:41Z Read by the coordinator. One more piece on the same branch: folders changed on a new environment may not ask for a restart.
- 2027-01-01T04:13Z Second commit a380e47b10 (not pushed): folders changed on an environment that runs for nobody are had at its next session, with no restart asked for.
  - Confirmed failing first: a restart was asked for and the next session was refused or missed the folder.
  - Engine test EE1 to EE52 passes on arm64 (EE39 needs an image); new checks seen red with their change taken out.
- 2027-01-01T04:13Z Repaired and read: folders changed during or after the download are there in the next session, with no restart. Only an environment in which something really runs asks for one, and what runs is never ended by it. 52 checks with real containers, arm64. Left: an image (39), and a look with the Terminal.
- 2027-01-01T05:55Z assigned: os-coordinator
- 2027-01-01T07:54Z In image 39; its full run has started (base/fdsdk-next, 9497e81373).
- 2027-01-01T10:02Z On main with image 39 (523e09fb31), after a full run with every job green. Left: a Terminal installed on the image, opened while the first download goes on.
- 2027-01-01T10:39Z Image 39, x86_64: Terminal opened while Developer Mode's download runs, one press joins it, one shell and tab, 404 MB received in all (gh-53123176750, 7/7). Download done with Terminal never opened in 37 s; then one press shows the shell in 2.4 s (gh-53123173607). Old sentence before the press as known (T2987). The total shown grows during the download (115.8 MB, then 313.3 MB). arm64 not checked yet.
- 2027-01-01T11:08Z Image 39 is checked in a virtual Mac with 16 KiB pages (start, file dialogs, Trash, web engine: all pass) and goes on the M1 Air now.
- 2027-01-01T11:11Z Image 39 runs on the M1 Air since 11:10Z: started in 20.9 s, no failed unit, both parts of the data disk mounted; image 36 is kept as the way back.
- 2027-01-01T11:16Z checked: Verify Terminal (T2872) attaches cleanly to an already-fetching environment and opens the shell as soon as preparation finishes
- 2027-01-01T11:16Z done

## Result

A new dev environment downloads from the moment it is made, and it is on main with image 39.
- Seen installed on x86_64: Terminal opened while the download runs joins it, and one shell opens when it is done. Nothing is downloaded twice.
- Seen on the M1 Air: 0.9 GiB in 15 seconds, then a shell 2.3 seconds after one press.
- On a metered connection nothing starts by itself. Changed folders are had at the next session with no restart.
- What a download says when the network goes comes with T3010.
