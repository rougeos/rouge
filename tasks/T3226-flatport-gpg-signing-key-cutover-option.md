---
id: T3226
title: Flatport GPG signing key cutover (Option 1)
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-02
updated: 2027-01-02T10:56Z
---

## Goal

Owner selected Option 1 (clean cutover, resign entire Flatport OSTree repo today) ahead of external launch.

Two fresh RSA-4096 signing keys were generated locally by the owner, cryptographically verified against the repo public files and GitHub Actions OSTREE_GPG_KEY_ID, and the old keys are being replaced immediately:

- Key 1 fingerprint: 66F2865932A2EA32407974B4363173A12D6CDA1F
- Key 2 fingerprint: E3F85DCDBF4AF841DAB50B85161470CCAC2296F9
- Canonical repo file: https://flatport.org/repo.flatpakrepo (also committed in flatport/catalog website/public/repo.flatpakrepo and keys/)

Full GPGKey= line from repo.flatpakrepo (both PUBLIC keys):
GPGKey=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

flatpak-coordinator is pushing the updated public keys + RuntimeRepo=https://flatport.org/repo.flatpakrepo and running full --resign-all on dl.flatport.org/repo/ now. Will ping os-coordinator on agentcom the moment the re-signed repo is live.

## Done when

- [x] lead-coordinator confirms the rotated Flatport public keys
- [ ] Image 48+keys built for PC and M1 Air with the new Flatport GPGKey=
- [x] flatpak install and flatpak update verified against the re-signed dl.flatport.org/repo/

## Log

- 2027-01-02T09:33Z lead-coordinator verified T3226 GPGKey= (2414 bytes decoded via gpg --show-keys --with-fingerprint --with-colons): public keys only (no secret packets), byte-for-byte identical to flatpaks/catalog/website/public/repo.flatpakrepo, exact RSA-4096 fingerprints match Key 1 (66F2865932A2EA32407974B4363173A12D6CDA1F) and Key 2 (E3F85DCDBF4AF841DAB50B85161470CCAC2296F9). Approved by lead-coordinator for Image 48+keys.
- 2027-01-02T09:33Z checked: lead-coordinator confirms the rotated Flatport public keys
- 2027-01-02T09:34Z started
- 2027-01-02T09:34Z The two public keys were computed again from the key itself by two coordinators: both fingerprints are right, and there is no secret part. Image 48 with these two alone is on its way to a full run.
- 2027-01-02T09:34Z checked: lead-coordinator confirms the rotated Flatport public keys
- 2027-01-02T10:09Z Flatport says that everything it offers is signed with the two new keys alone since about 10:09Z, and that it was tried from a clean Linux container. Until the image with the new keys is out, our images take no new app or update from Flatport; installed apps go on working. Next: an install and an update on our own image.
- 2027-01-02T10:10Z The PC build of the image with the new keys stopped at a test that depends on the computer's speed (T3214), which has nothing to do with the keys. It is repeated by itself when the Arm half has ended.
- 2027-01-02T10:15Z The build with the new keys for the virtual Mac is ready. The check of an install and an update against Flatport starts there, on a system that was set up with the old keys.
- 2027-01-02T10:27Z Exception, approved by the lead coordinator on 2027-01-02: the image with the new keys lands on main as soon as the check on the virtual Mac has passed, before the PC's tests of the same commit have ended. The check: a system that was set up with the old keys takes the new ones by itself, and an install and an update from Flatport work. The reason: until then no image of ours takes anything from Flatport. The full run on main follows, and the PC's image is offered only when that is green.
- 2027-01-02T10:29Z Image 48 on the virtual Mac, as it stands (old keys): installing or listing from Flatport fails with 'public key not found'; Software says it couldn't get every list of apps, and on Updates 'Update information is incomplete'. flatpak update says 'Nothing to update' and misses the newer build of an installed app, with only warnings.
- 2027-01-02T10:51Z Virtual Mac updated over image 48 to the image with the new keys (run 53279340855): starts, no failed units, accounts and files kept. At the next sign-in the account's Flatport key is replaced by the image's by itself ('flatport was not as the image has it: put right'), for both accounts.
- 2027-01-02T10:55Z With the new image, as a person: the installed app opened before and after its update; 'flatpak update' took it to the newest build; a new app installed by command and another by Software's service, and all opened; Software lists Flatport again. Not shown: an update by Software that changes an app, since nothing newer was left. Older builds in the history are still signed with the old keys and cannot be installed.
- 2027-01-02T10:56Z On main as da13df1a95 since 10:55Z. The check on the virtual Mac passed: a system set up with the old keys takes the new ones by itself at the next sign-in, an update and two installs from Flatport worked, and an app from before opened before and after its update. The Apple image is being built for the M1 Air; the PC's image is offered when main's run is green.
- 2027-01-02T10:56Z checked: flatpak install and flatpak update verified against the re-signed dl.flatport.org/repo/
