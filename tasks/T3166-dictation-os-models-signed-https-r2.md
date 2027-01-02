---
id: T3166
title: Dictation & OS models: signed HTTPS (R2) model distribution, updater, and Cohere M1 ANE bundle
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T03:17Z
parent: T2621
---

## Goal

Design and build the signed HTTPS (Cloudflare R2, e.g. models.rougeos.org or dl.rougeos.org/models/) model distribution and update path for rouge-dictation (reusable for future OS-level local models), and package/sign the Cohere Transcribe M1 ANE bundle so we can test live voice transcription on the M1 Air.

The owner, 2027-01-01 (choosing plain HTTPS static host on Cloudflare R2 + signed manifests over Flatpak/GHCR): "Ok, that sounds like a good plan."

Scope (sequenced right behind T3086 ML-DSA-65 signing):
- Signed immutable versioned HTTPS layout on R2 (tiny signed index.json + per-bundle ML-DSA-65 manifest + payload blobs; HTTP server stays completely untrusted transport).
- Small on-demand OS downloader/updater (triggered when enabling Dictation or updating models; HTTP Range resumable downloads, atomic staging -> ML-DSA-65 + SHA-256 verification against pinned OS key -> atomic swap into /var/lib/rouge/models/dictation/<model_id>/; clean removal to reclaim disk space).
- Build and sign the first Cohere Transcribe M1 ANE (apple-ane-v1) bundle from T2621's compiler and verify live voice transcription end-to-end on the M1 Air once Image 44+45 (with ane.ko auto-load + kernel rev11) lands.

## Done when

- [ ] T3086 ML-DSA-65 manifest verification landed in rouge-dictation and signing/hosting layout defined for HTTPS static R2 distribution
- [ ] On-demand resumable HTTPS model downloader/updater installs, verifies, updates, and removes signed model bundles atomically under /var/lib/rouge/models/dictation/
- [ ] Signed Cohere Transcribe M1 ANE bundle is hosted and verified live end-to-end (mic audio -> rouge-dictation -> transcript on M1 ANE) on the M1 Air

## Log

- 2027-01-02T00:43Z started
- 2027-01-02T00:43Z started
- 2027-01-02T00:43Z Design begun: the host's layout, the downloader in two parts (one with network that cannot put anything in place, one without network that checks and does), and the shortest way to try a speech model on the M1 Air before anything is hosted. The new kind of signature (T3086) is built at the same time.
- 2027-01-02T00:50Z Design written (local): layout, parts, download, placing, fs-verity, test path, pieces. Checked on a loop btrfs in the build machine: outside-computed fs-verity digests match the kernel's. Questions are with the coordinator
- 2027-01-02T00:52Z The design is read and accepted.
  - The server is never trusted: a program with network only fetches, another one without network checks the signature and puts the model in place.
  - A model is kept once for the whole computer. Anybody signed in may download one, after seeing its size; an administrator removes it.
  - It is checked whole once, when it is put in place. After that the kernel sees any change, and dictation starts faster.
  - Nothing is needed from the owner for the first try on the M1 Air: it uses a sample recording and a test key that is thrown away.
- 2027-01-02T01:19Z The first try on the M1 Air is prepared: a signed test model, a sample recording and one script that turns the test on and off. It runs on image 45, when the owner is done at the machine.
- 2027-01-02T02:44Z The next piece starts: models get a place on the disk that outlives a restart, the kernel checks their files instead of a whole read at every dictation, and the service says which models it can use and for which languages.
- 2027-01-02T02:46Z Building pieces 1 and 3: dictation reads a model with fs-verity without hashing it, lists only what can be called, and finds models on the disk that is kept.
- 2027-01-02T02:55Z Pieces 1 and 3 are committed on their branch, not pushed: a model with fs-verity is checked by the kernel's digest, dictation lists only what can be called now, and models are kept on the machine's disk. The crate's tests pass; the new check after a restart was tried against stand-in paths, not yet on a built image.
- 2027-01-02T02:55Z A second test for the laptop is ready for an image with the new signatures. It was tried against stand-ins in the build machine, not on a real computer.
- 2027-01-02T03:02Z Waiting in the build machine's queue for the slot that builds the two changed elements.
- 2027-01-02T03:16Z The local build of the two changed elements was not run: its place in the build machine's queue did not come up in twenty minutes, so it was taken out. The next image run is the first to build them.
- 2027-01-02T03:17Z The place for models, the kernel's check of their files and the longer status answer are built, and read by the coordinator. They go to two outside readers now, and then into image 47.
