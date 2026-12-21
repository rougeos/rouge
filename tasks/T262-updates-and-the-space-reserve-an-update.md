---
id: T262
title: Updates and the space reserve: an update asks the account service for the room it needs
status: in-progress
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-21T09:46Z
---

## Goal

An update always finds the room it needs on the disk.

Found on 2026-12-19 (T214's measurement, after the update test went red on a branch that added 49 MB to the image):
- the account service gives a signed-in person's folder all the free space above the system reserve (D155),
- the reserve is the smaller of 4 GiB and an eighth of the partition,
- and bootc refuses to stage an update unless the whole compressed image's size is free (2.0 GB today, although an update of a few files fetches 45 MB).

So on a 16 GiB disk every update is refused once someone is signed in, and on any disk every update will be refused the day the compressed image passes 4 GB.

D155 already says a system update that needs more than the reserve gets it when the service takes space back; nothing asks the service to.

## Done when

- [ ] Before an update is staged, the room it needs is asked of the account service, which takes it back from open folders (D155), and the update goes on;
  - a test: a 16 GiB disk with a person signed in updates
- [ ] The reserve has a floor that follows what an update of the running image needs, so that a small update needs no taking back; the rule and its numbers are in spec 31
- [ ] What bootc requires against what it fetches is written down with the measurement, and whether asking only for what it will fetch is something to raise upstream is put to the owner (we do not file it ourselves)
- [ ] The update test's disk goes back to a size chosen for a reason, and each update case's free space before the update is in its evidence

## Log

- 2026-12-21T00:51Z Coordinator: measured in the desktop's run 50492398636 on the 24G disk: the TEST image is 1.87 GiB compressed;
  - the smallest free space right before an update is 2.87 GiB (the F cases, with the test account signed in), against 16.8 to 17.3 GiB in the cases with nobody signed in.
  - So about 1 GiB of image growth is left before updates are refused on that disk
- 2026-12-21T09:46Z started
- 2026-12-21T09:46Z Coordinator: started, with the delivery agent. Shape asked for: one update command of ours (the one T265 extends) whose first steps are to compute what the updater will refuse without and to ask the account service for that room; a root-only method on the account service that takes space back from open folders; the reserve's floor proposed with measurements. First thing to measure before anything is built on it: whether a mounted folder can be made smaller while its owner is signed in, at what cost, and what a power cut in the middle leaves. Branch base/update-room
