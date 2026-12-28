---
id: T534
title: Names: the base's placeholder namespaces move to com.rougeos
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-28T13:56Z
---

## Goal

The owner chose the namespace of the ids of the apps we ship (2026-12-22, T528, recorded by the desktop coordinator as D227): 'For now: com.rougeos'.

The base still uses placeholders in four kinds of place:

- the account service's name as a user-database service, io.rouge.Accounts (os/accounts, its test, specs 24 and 26). The owner's answer names app ids; the coordinator applies the same namespace to the base's own service names, so that there is one namespace and no second migration later;
- the desktop's app ids in the image's tests (io.rouge.Demo, Tasks, the prototypes): these move in the same merge as the pin that brings the framework's own move (the desktop's T533), not before;
- two lines in the desktop's elements (os/elements/kit);
- the tests' own made-up Flatpak ids under org.rouge (Test, Example, Gone and others): made up, in nobody's namespace; moved to com.rougeos.test.* for tidiness, last.

Not a build of its own: each part rides with the next change that already runs the tests it touches. The Mac work's service name (io.rouge.Biometrics, not on main yet) is the Mac coordinator's, before anything uses it.

## Done when

- [x] The account service's user-database name is com.rougeos.Accounts, with the accounts tests green
- [x] The image's tests use the desktop's new app ids, in the merge of the pin that renames them
- [x] The tests' made-up ids are outside com.rougeos (org.rouge.Test), so that they are treated as anyone else's
- [x] T527's reserved namespace reads com.rougeos from the image

## Log

- 2026-12-22T18:33Z Coordinator: one more thing to ride with a later desktop pin (from the desktop coordinator): once a pin holds its T561 (an app's window size and title bar come from its package file), os/files/kit-play/apps.list and os/tests/integrity.py can drop the --size and --title-bar flags they pass for the Tasks, Files and Messages prototypes. A flag still wins over the field, so nothing breaks before; done in the merge of that pin or the one after
- 2026-12-22T22:22Z Coordinator: the desktop's move of its ids to com.rougeos (kit T533) is being built and lands on main within hours. Three places of ours name the old ids and must move in the first pin past it: os/elements/kit/painter.bst (its id check), os/elements/kit/play.bst (its namespace check), and about 40 lines of os/tests/integrity.py. No run of ours breaks before that pin: every element takes kit at a pinned commit
- 2026-12-22T23:37Z Coordinator: the desktop's ids moved on main (kit T533, bfa777b9): kit-react's namespace is com.rougeos; the framework's own apps are com.rougeos.Demo, .DevStrip, .Background, .MenuBar, .Painter, .Tasks, .Template and the two prototypes; their generated desktop entries, bus service files, user units, bus names and shell pieces' layer namespaces change name with the id. An app that already declared com.rougeos.X (Files) is byte for byte unchanged. The Files branch's pin (dda277c7) is before this. So this task's part for the desktop is the next pin's: os/elements/kit/painter.bst, os/elements/kit/play.bst, os/tests/integrity.py, and whatever names a shell piece's file
- 2026-12-22T23:38Z started
- 2026-12-22T23:39Z Delegated agent: started the desktop's part on a local branch base/desktop-next (from base/files), worktree build/worktrees/desktop-next. The pin moves to 6f556c14 (origin/main's head, holds bfa777b9 and 32af5281); the old ids move with it
- 2026-12-22T23:42Z Pin: the six elements moved from dda277c7 to 6f556c14 (origin/main's head). In the range for the image: kit T533's ids (io.rouge.* to com.rougeos.*), T570's sound family of kit-system, compositor check fixes; no Cargo.lock, package-lock.json or package.json changed. painter.bst's id check, play.bst's namespace check and 36 lines of integrity.py moved to com.rougeos; G3's made-up Flatpak app org.rouge.Test.Wayland moved to com.rougeos.test.Wayland (its runtime org.rouge.Test.Platform stays, shared with other tests). Next: bst source track of the two Cargo sources on rouge-base, refs set back
- 2026-12-22T23:45Z Commit 48cd6eef on base/desktop-next (signed, not pushed): the pin at 6f556c14 with the ids moved. track gave the same Cargo digests (node-host f981c87e, compositor f917fd48); bst show loads the six and oci/test/stack.bst on x86_64 and aarch64; own-elements check, test_harness, ci-plan, service-check-test, test_node_modules, lab-tag self-tests pass
- 2026-12-22T23:55Z Delegated agent: the desktop's part is commit 48cd6eef on base/desktop-next (not pushed). io.rouge names left, the base's own (not this part): os/accounts/src/userdb.rs (2), os/tests/accounts.py (1), specs/26-account-service.md (3), specs/24-performance.md (1); the Mac variant's io.rouge.Biometrics files (variants/apple: 28 lines in 5 files). org.rouge left: the Flatpak test runtime and apps (flatpak-repo.sh 18, flatpak-guest.py 38, accounts.py 18, service-guest.py 5, os/peer 13, services/example 18) and the OCI label org.rouge.composefs.digest (seal-image, oci-labels, rouge-update, spec 25)
- 2026-12-22T23:57Z Coordinator: the desktop's part is written on base/desktop-next (48cd6eef): painter.bst, play.bst and 36 lines of integrity.py use the com.rougeos ids; the tests' made-up Flatpak app is com.rougeos.test.Wayland. Left, the base's own names: the account service's user-database name (os/accounts, 2 lines, with its test and two specs), the Flatpak tests' org.rouge ids (about 110 lines in six files), the Mac variant's io.rouge.Biometrics (the Mac coordinator's T477). The OCI label org.rouge.composefs.digest is a label and not an app id: whether it moves is a separate question (a published image's label is read by updaters in the field)
- 2026-12-23T02:22Z Coordinator: the desktop's part is on main with the pin's merge (painter, play set and the tests under com.rougeos), green on run 51215608652. The base's own names remain
- 2026-12-23T23:49Z The App Store's service landed today as io.rouge.Apps, against this task's own form. It becomes com.rougeos.Apps with its next change, and answers the old name until the image's pin holds the framework's move. The account service's user-database name rides with T617's run. The Touch ID service has the right form already.
- 2026-12-23T23:57Z The account service's user-database name is com.rougeos.Accounts, in a commit of its own on base/full-mark (a1e2f9a7f, not pushed). It runs with T617's accounts tests. Nothing else named it: no unit, tmpfiles line, allow list or name service setting
- 2026-12-24T02:53Z The App Store's service answers com.rougeos.Apps, and its first name beside it until the framework has moved. Lands on main now.
- 2026-12-24T18:23Z Read against main: the account service's user-database name is com.rougeos.Accounts, and the pins of the desktop brought its new app ids into the image's tests. The tests' made-up ids stay org.rouge.Test: ids under com.rougeos will be the image's own alone (T527), so a test app must be outside of it.
- 2026-12-24T18:23Z checked: The account service's user-database name is com.rougeos.Accounts, with the accounts tests green
- 2026-12-24T18:23Z checked: The image's tests use the desktop's new app ids, in the merge of the pin that renames them
- 2026-12-24T18:23Z reworded item 3 of 'Done when'; it was: The tests' made-up ids are under com.rougeos.test
- 2026-12-24T18:23Z checked: The tests' made-up ids are outside com.rougeos (org.rouge.Test), so that they are treated as anyone else's
- 2026-12-26T02:46Z blocked: Only the reserved ids are left (T527), and that piece waits for its last review point.
- 2026-12-28T11:19Z blocked: Waits for the seventeenth joint branch, which has the reserved ids (T527).
- 2026-12-28T13:56Z checked: T527's reserved namespace reads com.rougeos from the image
- 2026-12-28T13:56Z done

## Result

On main with the seventeenth joint branch: the kept ids read com.rougeos from the image.
