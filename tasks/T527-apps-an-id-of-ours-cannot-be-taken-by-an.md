---
id: T527
title: Apps: an id of ours cannot be taken by an app from another source (bus name and permission grants)
status: in-progress
owner: our-apps agent
area: os
created: 2026-12-22
updated: 2026-12-23T16:44Z
---

## Goal

Raised by the desktop's outside review of the app-launch code (T486, D225): a Flatpak app owns its own id on the session bus by default. So an app installed from any remote under an id that one of OUR apps has (the Files app's id, say, or any id in our namespace) would own that name, and a launch meant for ours would reach it, or ours could not be reached.

Flatpak has no rule that ties an id to where an app came from. The same gap lets such an app take the grants the image's permission ceiling writes for that id (D190): the ceiling is keyed by id.

To design and build, with the delivery work (T245, T515) because 'our source' must exist first:

- a reserved namespace of ids (ours) and the image's list of system app ids;
- the rule: an app under a reserved id runs only when it comes from the image's read-only installation or from our own signed source; from anywhere else it is not installed, and if it is there anyway it does not start;
- where the rule is enforced: at install by the store, and at start by the patched Flatpak's ceiling, which is the one place every start passes.

## Done when

- [ ] The reserved namespace and where the list lives, written into spec 03
- [ ] An app under a reserved id from another source: refused at start by the ceiling, shown by a test on the image
- [ ] The same app cannot take the ceiling's grants of the real one, shown by a test
- [ ] The apps and desktop coordinators told what the store and the launcher may rely on

## Log

- 2026-12-22T15:18Z Coordinator: the namespace of our ids is not decided: 'io.rouge' in the prototypes is a placeholder, and the desktop coordinator has put the question to the owner as T528 (it should be a domain the project holds; changing it after a release is a migration). So here the reserved namespace is a value the image carries, read by the ceiling and the store, never a constant in code
- 2026-12-22T15:45Z Coordinator: the namespace is answered (the owner, T528, D227): 'For now: com.rougeos'. Read in T528 itself. It stays a value the image carries, since 'for now' means it is asked again before a first release
- 2026-12-23T03:43Z Coordinator: the desktop's task T609 (the compositor telling a sandboxed client apart, and which protocols each kind is offered) needs this task's start-time rule: once no app from another source can start under a reserved id, the id the sandbox hands the compositor can be trusted, and the compositor needs no second mark. The half that needs no signed source (an app under a reserved id that is not from the image's read-only installation is refused at start) can be built before the delivery work, and is moved up to go with T609 when its design is read
- 2026-12-23T14:44Z assigned: our-apps agent
- 2026-12-23T14:44Z started: designed together with T515, one page for both
- 2026-12-23T15:16Z The first half is designed, on one page with T515. No code yet.
  - The list of our namespaces is a file in the image. Our Flatpak reads it at every start, and at every install.
  - An app under one of our ids starts only from the image's installation, with its platform and extensions from there too.
  - It needs no signed source and not the image's installation either, so it can be built first, after T782. The desktop's T609 waits for it.
  - A developer's packaged build of one of our apps will need an id outside our namespace: a task for Kit, once the page is accepted.
- 2026-12-23T15:17Z The design is accepted by the coordinator. Building the first half on base/reserved-ids: a Flatpak patch of its own (0007), its lint and its tests.
- 2026-12-23T15:17Z OS coordinator: the first half is in work on base/reserved-ids. The list of our ids is a file in the image; a wrong copy under one of them does not start, and the next sign-in removes it. Both outside readings before it lands.
- 2026-12-23T15:43Z Patch 0007 (ids kept for the image's own apps) is written; it is being compiled for the first time.
  - Test F14 is written: installs, starts by command, library and portal, a stand-in for the image's installation, lists that cannot be read.
  - The delivery tests (DL) put a list of their own over the image's.
  - The pages for services, apps and the ceiling are written.
  - Next: the Flatpak suite in a VM on the Mac with the patched build.
- 2026-12-23T16:31Z The whole Flatpak part passes in a VM on the Mac, with the patched build put over the image's own: 14 results, none failed.
  - F14 is new: a wrong copy under one of our ids starts by no way (command, library, portal, with a grant), and none is installed or updated. A stand-in for the image's installation starts, with its own platform and extensions only.
  - With a list that cannot be read, the image's app starts and no other.
  - Committed on base/reserved-ids, not pushed. The delivery tests (DL) are running with the new build now.
- 2026-12-23T16:35Z The delivery run waited 6 minutes for a slot that my own finished run still held.
  - os/tools/mac-vm lets go of a slot by removing a file on the Mac, and the Linux machine went on seeing that file. Removed from inside the machine, the slot was free at once. My scripts now do both; the tool itself should too.
- 2026-12-23T16:41Z The delivery tests (DL1 to DL3) pass with the new build too, on the Mac's VM (aarch64).
  - The branch base/reserved-ids is ready to push: two commits, one conflict to expect with T704 (one line of flatpak-config.bst). Waiting for the coordinator's word, since three image jobs are in line.
  - Not tried yet: x86_64, and Flatpak built by the image's own element.
- 2026-12-23T16:44Z The coordinator accepts the first half. Three small changes before the one push:
  - What an app would get no longer tells an app's own names as refused (T782's part).
  - The two messages lose their last sentence until the step at sign-in exists.
  - A correction in flatpak-ceiling.md on remote-info with two installations.
