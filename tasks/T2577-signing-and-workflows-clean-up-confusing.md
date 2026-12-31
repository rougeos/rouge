---
id: T2577
title: Signing and workflows: clean up confusing lab vs dev channel naming
status: in-progress
owner: os coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T15:19Z
parent: T2294
---

## Goal

The owner (2026-12-29), after seeing `lab-signing` hold `DEV_DB_KEY`/`DEV_MODULE_KEY` and `lab.yml` produce the `rouge-dev` x86_64 image: "Ok. Naming is a problem here clearly. Please clean that up."

Right now "lab" (the hardware test bench) and "dev" (`rouge-dev` development OS channel) are tangled across workflows, GitHub Actions environments, secret names, and key paths:

- `lab-signing` holds `DEV_DB_KEY` and `DEV_MODULE_KEY` alongside legacy `LAB_DB_KEY` and `LAB_MODULE_KEY`.
- `lab.yml` seals the x86_64 `rouge-dev` channel image (which `dev-x86_64` then copies), while `dev-image-signing` holds `DEV_SIGN_KEY`.
- Public dev channel keys are split across `lab/keys/` and `os/files/image-policy/TEST-dev-*`.

Clean up the naming consistently across workflows, environments, scripts (`os/tools/dev-keys`), paths, and docs right after T2294 finishes moving the test PC onto the new keys (note: if renaming the GitHub Actions environment requires re-uploading `DEV_DB_KEY`/`DEV_MODULE_KEY`, coordinate with the owner or align it cleanly with the T2576 key rotation drill so the owner only touches keys once).

## Done when

- [ ] Clear, consistent naming separates the development release channel (rouge-dev: boot/module/image signing, workflows, and key paths) from bench-specific lab tooling (lab disk / LAB_SSH_AUTHORIZED_KEYS)
- [ ] GitHub Actions environments and workflows no longer use 'lab' / 'lab-signing' for the rouge-dev x86_64 channel's boot and module signing (for example, dev-boot-signing beside dev-image-signing, and clear workflow job names)
- [ ] Legacy LAB_DB_KEY, LAB_MODULE_KEY, DEV_IMAGE_KEY, and DEV_IMAGE_KEY_PASSPHRASE secrets and outdated references in os/docs/ and workflows are removed after T2294 completes
- [ ] os/tools/dev-keys, workflows, and docs all match the cleaned-up names and pass CI

## Log

- 2026-12-29T09:49Z Looked through; placed in the plan behind T2294. The names proposed: "dev" for all that makes and signs the development version, "lab" only for the bench (its scripts, its disk's SSH keys).
  - (1) The environment lab-signing becomes dev-boot-signing, beside dev-image-signing.
  - (2) The workflow lab.yml and its tools lab-keys, lab-seal and lab-tag get names with dev.
  - (3) The public boot and module certificates move out of lab/keys to one folder with the image's.
  - In what order, so that the owner has no step of their own for it:
  - (1) After T2294: files, workflows, tools and pages, with the environment as it is. One image, with its full run.
  - (2) With the drill (T2576): os/tools/dev-keys next writes the second generation into the new environment. GitHub does not give a stored secret back, so a new one is the way to move it.
  - (3) Then the old environment goes, with the four secrets from before T2294.
  - Needed first: next renews the boot key and the image key today; it must renew the module key too. An image carries the certificate for its own modules, so that key can change with any image.
- 2026-12-29T09:50Z The order and the two changes of settings at GitHub (the new environment with the same branch rule; the old one deleted once the second generation is in use) are approved by the lead coordinator, after the owner's request in this task.
- 2026-12-29T10:32Z started
- 2026-12-29T10:59Z Renamed on a local branch: dev-seal (workflow, job, tools), dev-tag, and the public certificates now beside the image's. What GitHub, the registry or an installed computer knows by name keeps it. Waiting on the coordinator's reading.
- 2026-12-29T10:59Z dev-keys next now renews the module key too; the rehearsal checks it, and the full signing check passed with throwaway keys.
- 2026-12-29T11:06Z Renamed on a local branch, and read next. It lands after the new keys (T2294).
- 2026-12-30T11:47Z The owner, 2026-12-30, on T2676: "Let me know when we've proceeded with the rename. Don't let it wait too long." It goes on main as soon as the test PC runs with the new keys (T2294), and does not wait for the whole rotation drill.
- 2026-12-30T11:48Z State corrected by the coordinator: the rename of the workflow, its job, the tools and the certificates is on main since image 29, and the four old secrets are gone from GitHub. What is left is the environment's name, lab-signing. It changes with the second generation of keys (T2576), so that the keys are put in once. That step is being prepared now.
- 2026-12-30T13:45Z The last rename (lab-signing to dev-boot-signing) is ready on the same local branch; it lands with the second generation of keys.
- 2026-12-30T13:46Z The new environment dev-boot-signing is made at GitHub, empty, with the same rule as the old one (runs of main and base/ branches only). Nothing on main names it yet.
- 2026-12-30T15:19Z The last rename is on the pushed branch; its rehearsal run is green. It lands after the next keys are in.
