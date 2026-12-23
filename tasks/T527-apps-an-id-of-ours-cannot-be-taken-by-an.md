---
id: T527
title: Apps: an id of ours cannot be taken by an app from another source (bus name and permission grants)
status: in-progress
owner: our-apps agent
area: os
created: 2026-12-22
updated: 2026-12-23T14:44Z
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
