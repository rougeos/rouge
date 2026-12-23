---
id: T571
title: Image: the framework's system-values helper as an element
status: done
owner: os coordinator
area: os
created: 2026-12-22
updated: 2026-12-23T02:26Z
---

## Goal

The framework's system values (battery and power now, sound next) come to an app through a small helper process of ours (D228, T570). The menu bar's battery moves to it once the helper is in the image; until then the bar reads the battery as it does today.

Asked by the kit coordinator, 2026-12-22. The helper's code lands on main with T570's first part; this element can be written then.

What is built:

- One binary, `kit-system`, from `kit/system`: a Cargo workspace of its own, with its own lock and toolchain file (`cargo build --release --locked -p kit-system`).
- About 1.7 MB on aarch64, linked against glibc only: no libdbus and no other system library.
- 58 crates are compiled, the same on both architectures, each under MIT or a choice that includes MIT or Apache-2.0; the list of record is in `kit/system/README.md`. The lock names 81: the other 23 serve other systems and are never compiled for Linux. Whether the source fetches all 81 or only the 58 is the OS side's call.

Where it sits:

- Beside the native module, in the folder the launcher's `KIT_ADDON` names, as `kit-system`, mode 0755, owned by root, no setuid and no file capabilities.

What it does at run time:

- A child of the app on a pipe, started at the app's first watch and ended when the app closes its input.
- It holds no privilege, opens no socket and takes no bus name: it reads the system bus as the app's user (UPower, already in the image).
- So it is not a service under the outside-review rule, unless it one day gains a socket or a bus name.

## Done when

- [x] An element builds kit-system from kit/system with its crates vendored, on both architectures, and the image holds it beside the native module.
- [x] A check on the image: `kit-system power` prints its protocol line and then a battery line (or its no-battery line) within a second.
- [x] The kit coordinator is told the pin that holds it, so the bar's move can land.

## Log

- 2026-12-22T19:48Z OS coordinator: taken, placed after Files in the image (T519). The one call asked of me: the source fetches all 81 crates of the lock. Our crate source runs Cargo's own vendoring with the lock, and Cargo resolves a lock for every platform, so a folder without the other 23 fails an offline build; only the 58 are compiled and shipped. Waits for T570's first part on main
- 2026-12-22T19:53Z OS coordinator: the desktop's helper will start pw-dump and wpctl for its sound family instead of linking the sound library. Both are in the image (read on the lab PC, 2026-12-22). When sound lands, the image's check gains a line that both are present
- 2026-12-22T22:24Z OS coordinator: the helper's code is on main as f18dc3d3 (kit T570's first part: the battery; it needs UPower on the system bus). The element can be written now. Planned with the next pin of the desktop's elements, after Files lands: that pin also takes the desktop's ids under com.rougeos (kit T533, my T534), the launch unit's bus name (kit T579) and the bar's keys, so that the helper, the bar that uses it and the tests move together in one branch and one run
- 2026-12-22T23:38Z OS coordinator: the helper's second family is on main as 32af5281 (kit T570, sound): the same binary 'kit-system', which runs the sound server's own 'pw-dump --monitor --no-colors' and 'wpctl set-volume|set-mute' from /usr/bin and links nothing of theirs. Both tools are in the image today; the element's work adds a check that they stay. Started now as a branch on top of the Files branch, with the desktop's ids (T534), so that it is written and read by the time main's cache allows a run
- 2026-12-22T23:38Z started
- 2026-12-22T23:39Z Delegated agent: started on base/desktop-next, after the pin commit (T534): an element for kit-system at the same pin, its image checks, then docs. Nothing pushed
- 2026-12-22T23:47Z Element os/elements/kit/system.bst written (git_repo at 6f556c14 + cargo-vendor of kit/system/Cargo.toml). bst source track vendored all 81 crates of the lock: digest 5f501f5b. Next: by-hand offline build of kit-system on rouge-base against that vendored tree, and the licence step against README's 58
- 2026-12-22T23:48Z By-hand build of kit-system on rouge-base (cargo 1.100.0, offline, against the element's staged sources and its 81 vendored crates) under build/locks/heavy; waiting on it now
- 2026-12-22T23:54Z Commit b8f7471da on base/desktop-next (signed, not pushed): kit/system.bst, the launcher clearing KIT_SYSTEM_HELPER/KIT_SYSTEM_TOOLS, stack/product-absent/own-elements lines, and G9 in t_play.
  - By hand on rouge-base (aarch64, cargo 1.100.0, offline against the element's staged sources): built, 1,776,968 bytes; ldd: linux-vdso, libgcc_s, libm, libc, ld-linux; licence step: 81 vendored, 58 compiled = README's list. cargo tree gives the same 58 for x86_64 and aarch64.
  - G9's guest script and judges run on rouge-base against that binary (power and sound noService there, as no UPower and no pw-dump); judges tested on 13 lines. bst show of kit/system.bst and oci/test/stack.bst on both arches; product-absent check of oci/image.bst passes (12 listed)
- 2026-12-22T23:55Z Delegated agent, finished (nothing pushed, nothing on main). base/desktop-next = 48cd6eef (pin 6f556c14 + ids, T534), b8f7471d (kit/system.bst, launcher clears KIT_SYSTEM_HELPER/KIT_SYSTEM_TOOLS, G9), 75d20900 (docs: os/docs/apps.md, os/README.md, os/docs/ci.md, spec 34 section 4). All signed.
  - Not verified: no BuildStream build of kit/system.bst (or any of the seven) and no image started, so G9 has never run on an image; the by-hand build used rouge-base's Fedora cargo 1.100.0, not freedesktop-sdk's sandbox.
  - Left for the coordinator: push and a full run; telling the kit coordinator the pin once it lands. Scratch removed; the worktree stays
- 2026-12-22T23:56Z Coordinator: read the branch base/desktop-next (local, on top of the Files branch; four signed commits, head after my comment fix): the seven elements pinned to 6f556c14, the desktop's ids under com.rougeos in the elements and the image's tests (36 lines), the new element os/elements/kit/system.bst (81 crates vendored, 58 compiled, the build refusing a compiled set that is not the README's list; installed as /usr/lib/rouge/kit/kit-system beside the module), and the image check G9 (the file's owner, mode, no capabilities, what it links, the two sound tools present, and the power and sound answers within a second as the signed-in user).
  - The launcher now clears KIT_SYSTEM_HELPER and KIT_SYSTEM_TOOLS, so that nothing in a person's environment picks which helper or sound tools run. Accepted: it is the launcher's own rule.
  - The binary links libgcc_s besides glibc (1,776,968 bytes on aarch64, built by hand); the task's text said glibc only. G9 allows exactly that list. Told the desktop coordinator.
  - Not built by BuildStream, G9 never run on an image: both wait for main's x86_64 cache, after Files' run
- 2026-12-22T23:59Z Coordinator: two judgments of G9 tightened after the apps coordinator's reading (de01772e): the protocol must be the integer 1, the mute a boolean or null. The desktop coordinator confirmed what the helper promises; the 1 s bound is the image's own target, to be measured in the first run
- 2026-12-23T00:22Z Delegated agent: next step started from 6a34c2ab: the seven elements 6f556c14 -> a26397bb (kit T558). No Cargo.lock or Cargo.toml dependency changed in the range (only test-hooks features, off in our builds); kit/system unchanged. Tracking the three Cargo sources on rouge-base now
- 2026-12-23T00:26Z Commit 8b88b015b on base/desktop-next (signed, not pushed): the seven elements at a26397bb. Track: digests unchanged (f981c87e, f917fd48, 5f501f5b); bst show of the seven and oci/test/stack.bst on both arches; local checks pass.
  - Files' unit at a26397bb (its generator run by hand with Node on the Mac): Type=dbus, BusName=com.rougeos.Files, ExecStart ends --windowless --from-bus; no After=/PartOf= from the generator, so the drop-in neither duplicates nor contradicts it.
  - By the code (bus.rs first_call, node-host claim_instance): a --from-bus start with no call waits 250 ms, then goes on with no launch (windowless): Files stays at sign-in; QUIET_FOR 60 s only follows a refused call. No app of the image declares kit.opens, and no check of ours sends an open
- 2026-12-23T00:27Z Coordinator: read 8b88b015 (the seven elements pinned to a26397bb, the desktop's launch serving; signed, local). The branch's head for its run. By the agent's reading of the code, not seen on an image: a start by the session at sign-in with --from-bus owns the name, waits 250 ms for a call, and with none goes on as a plain start with no window, so Files stays running and G8's timings hold; the generator still writes no After= or PartOf=, so our drop-in stays; no app in the image declares what it opens yet; the helper and its lock did not change in the range
- 2026-12-23T00:53Z Delegated agent: next step started from 8b88b015: the seven elements a26397bb -> 0b640296 (apps T557: Files declares kit.opens inode/directory). In the range only apps/files and kit/docs/ci.md changed under kit, desktop and apps; no Cargo or npm lock changed
- 2026-12-23T00:56Z Commit f6f15ff13 on base/desktop-next (signed, not pushed): the seven elements at 0b640296; digests unchanged by track; files.bst checks the entry's MimeType (inode/directory alone) and Exec (ending --files %F) by parts. The step run by hand over the generator's output at 0b640296 passes, and fails on an Exec with a word after %F and on a second kind. bst show on both arches; local checks pass. Next: G8's gio checks (T576)
- 2026-12-23T01:04Z G8 gains Files' opens for T576 on base/desktop-next; local checks next, then the commit.
- 2026-12-23T01:04Z Commit e1b7157f on base/desktop-next: G8 opens folders in Files (T576). Local checks pass; scratch removed.
- 2026-12-23T01:55Z Coordinator: from the desktop coordinator, for a later pin: the helper's sound family is hardened on main as ed7230fc (a session-manager tool that does not answer in 2 s is ended; at most 256 output nodes), and a later pin should prefer that commit. The crate counts are unchanged (58 built, 23 not). The next family (what is playing) will need only a session bus the app can reach: our launcher clears NODE_*, LD_* and the two helper variables and keeps DBUS_SESSION_BUS_ADDRESS and XDG_RUNTIME_DIR, so nothing to change
- 2026-12-23T02:22Z Coordinator: the combined branch's full run 51215608652 (base/next 44ab366e) is green on every job: both images, the product images, lint on both architectures, the five account jobs, the five update jobs, the six integrity jobs and the two product ones; read job by job, and the graphics job's log for G7, G8 and G9. G9 passed all nine checks: the helper beside the native module, root's and 0755, no capabilities, linking glibc and libgcc_s only, pw-dump and wpctl there, the power and sound families each answering their protocol line and a value within a second and ending when their input closes. Merged to main with the pin's merge
- 2026-12-23T02:26Z checked: An element builds kit-system from kit/system with its crates vendored, on both architectures, and the image holds it beside the native module.
- 2026-12-23T02:26Z checked: A check on the image: `kit-system power` prints its protocol line and then a battery line (or its no-battery line) within a second.
- 2026-12-23T02:26Z checked: The kit coordinator is told the pin that holds it, so the bar's move can land.
- 2026-12-23T02:26Z done
