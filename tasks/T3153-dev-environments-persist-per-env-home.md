---
id: T3153
title: Dev environments: persist per-env home and Homebrew across container resets
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T02:45Z
parent: T2937
---

## Goal

Persist each dev environment's home directory (and Homebrew installation/config) outside the container's disposable rootfs layer so a user can reset or refresh an environment's container image while keeping their shell dotfiles, tool configs, and Homebrew software intact.

The owner, 2027-01-01: "Also, we probably want to persist the user's home in the dev env, so that they can reset the env and still keep their brew software + config."

Scope (OS design + Apps Settings Reset action):
- Store each environment's persistent home (and Homebrew prefix — e.g. /home/linuxbrew/.linuxbrew or ~/.linuxbrew matching rouge-toolbox-* images) in a dedicated host directory under that environment's own storage folder, bind-mounted into the container on every start (separate from the host's ~/files; still 100% isolated from the host account).
- Add a Reset operation on com.rougeos.Environments (recreating the container from the latest/selected image while preserving the persistent home + Homebrew directory), distinct from Remove (which deletes everything including persistent home).
- Coordinate with Apps for the Reset action/confirmation in Settings once the service call is designed.

## Done when

- [ ] Each dev environment bind-mounts a persistent per-environment home (and Homebrew prefix) stored outside the container overlay, isolated from the host ~/files
- [ ] Reset recreates the container from the base image while preserving dotfiles, config, and Homebrew packages; Remove wipes everything
- [ ] Documented in specs/43-dev-environments.md, wired into Settings (Apps follow-up), and verified end-to-end on both architectures

## Log

- 2027-01-02T00:19Z UI requirement (owner, 2027-01-01): 'We also need a button in the settings to rebuild an env.' Settings' environment page needs a 'Rebuild' button (calling the OS Reset/Rebuild method to recreate the container from its base image while keeping the persistent per-env home + Homebrew intact, with a clear confirmation explaining what stays vs what resets).
- 2027-01-02T00:20Z The design is tried on real containers of our three images first: home and Homebrew in a lasting folder, the rest made anew. Intended: environments of today keep their home; the old one stays usable until the new one is ready; the button is called Rebuild.
- 2027-01-02T01:26Z started
- 2027-01-02T01:26Z Design tried and written (private draft, build/t3152/design-t3153.md): home and /home/linuxbrew in folders beside the record; with Homebrew installed and a package run, a container thrown away and made anew runs it again on all three images (arm64, plain Podman). None of the three images has Homebrew. Not built.
- 2027-01-02T02:29Z started
- 2027-01-02T02:29Z Designed, and building starts.
  - The home and Homebrew of an environment get a place of their own beside its record. A rebuild keeps them, with the folders and the links.
  - Rebuild downloads the newest build of the same image, starts it beside the old one, and only then changes over. The old one stays usable until then. If anything fails before, nothing has changed.
  - What was installed with apt or dnf goes at a rebuild. The button says so first.
  - Existing environments move by themselves at their next start, so nothing in them is lost.
  - Tried by hand with our three images on Arm: an installed Homebrew package still ran after the container was thrown away and made anew.
  - Two choices: Rebuild does not also offer to erase the home (removing the environment does), and it keeps the image that the person picked.
- 2027-01-02T02:33Z Started. Design read; building in four steps: kept folders, the move of existing environments, Rebuild, docs and tests.
- 2027-01-02T02:42Z Step A committed: a new environment keeps its home and Homebrew beside its record, and Remove renames the environment's folder aside and deletes it after, without following links, 100,000 folders deep included.
- 2027-01-02T02:45Z Step B committed: existing environments move at their next start. A move ended at each of eight steps, with the engine killed after, lost nothing; a copy that fails leaves the environment as it was.
