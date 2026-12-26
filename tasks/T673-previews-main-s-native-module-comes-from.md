---
id: T673
title: Previews: main's native module comes from main's own run, not from a compile on the development Mac
status: done
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T08:23Z
---

## Goal

The owner's design rounds are meant to show a change in seconds. On the evening of 2026-12-22 they waited on the development Mac instead.

Measured at 07:03 UTC on 2026-12-23: one native build running for over 20 minutes at the lowest priority on a machine at load 93, and seven worktrees behind it. Three of the seven had exactly main's Rust code, and two an older main's.

A module is already shared between worktrees whose Rust is the same, but the first one still compiles it on that Mac, each time main's Rust or the renderer's pin moves. The macOS job of main's own run compiles the same module on a hosted machine.

## Done when

- [x] It is known whether the hosted macOS job's module can be used on the development Mac as it is (features, SDK, signature), with what differs written down; A worktree whose Rust is main's gets its module without a compile on that Mac, checked by the same stamp of inputs as today; A branch with Rust of its own says how long its build will take, and what it waits for

## Log

- 2026-12-23T07:31Z started
- 2026-12-23T07:36Z Step 1, read only: main's hosted module can be used on the development Mac as it is, by everything that could be read. It has not been loaded there: no run keeps the module today.
  - Read: the macOS job, its scripts, the log of main's run 51269673389 (e2b84dd2b), and the modules and stamps already on that Mac.
  - The same on both: the script (build-addon.sh), the release profile, Rust 1.99.1 (58cf8f9c3), Cargo.lock and the renderer's pin.
  - SDK: 15.5 with Xcode 16.4 on the hosted machine (inferred from the Xcode), 27.3 with the command line tools here. No C or Objective-C is compiled into the module and no build script reads the SDK, so only the link differs. What AppKit decides by SDK it reads from the program, which is Node.
  - Deployment target: neither side sets one; the module here says 11.0, Rust's default. The hosted one is to be printed by the first run that keeps it.
  - Signature: ad hoc, made by the linker; Node runs without library validation here, so another machine's ad hoc module loads. Quarantine: files fetched with gh here carry none.
  - Paths of the building machine are in the module only as text for panics; nothing found reads them at run time.
  - Size: 34.6 MB, about 16 MB compressed. The hosted job already loads its own module in Node and opens windows with it (os.mac, on macOS 15.8).
- 2026-12-23T07:36Z What differs, and must be fixed first: the stamp does not see Cargo features.
  - It lists kit/Cargo.toml but no crate's own Cargo.toml, and not the features asked on the command line.
  - 436e26dc8 changed only the crates' default features: the module of the commit before it passes the stamp of that commit, today, between worktrees.
  - The hosted run read here built with overlay-surfaces added by hand, where a build on the Mac at the same commit had it off: the same stamp, two different modules. Since 436e26dc8 both use the defaults.
- 2026-12-23T07:36Z What limits it: main's run does not exist for half of main's Rust.
  - From 2026-12-22 06:58 UTC to 2026-12-23 07:30 UTC the module's inputs changed 38 times on main; 19 of those states have no kit run, most landed with [skip ci], which stops every workflow a push would start.
  - None ran between 23:38 and 06:49 UTC, the evening the queue formed. The 11 modules made on the Mac from main's Rust between 03:29 and 07:08 UTC are of three such states.
  - Main's runs also wait for one another: 7 of the last 24 waited, up to 23.5 minutes.
  - A hosted build takes 8m09s when the renderer's pin has moved (this run), and 3 to 4.5 minutes otherwise (kit/docs/ci.md, 2026-12-17).
- 2026-12-23T07:36Z Proposed design, waiting for the coordinator's word (nothing is built).
  - Who makes it: one small workflow of its own, on main only, that builds the module as the macOS job does and keeps it. It starts on a push to main that touches the module's inputs, or by one command after a landing with [skip ci]. It ends in seconds when a module of the same inputs is kept already, and does not wait behind main's full runs.
  - What is kept: the module, its stamp, and a line of facts (commit, Rust, features, SDK, the module's sha256). About 16 MB each, for 3 days: about 600 MB a day if every state of a day like yesterday had one, under 2 GB in all.
  - How a worktree finds it: the artifact's name ends in a key, a hash of the inputs' paths and contents, which both sides compute the same way. One API call by name, before the compile lock.
  - What is taken: only an artifact of this repository's own main, whose commit is an ancestor of origin/main. The download is held to the digest GitHub gives, the module to its sha256, then the stamp is matched against the worktree file by file and the features to the defaults. It is kept under build/kit-mac/prebuilt/ (the newest five) and cloned into place.
  - Missing, refused, no network or no match: today's way, with the reason in one line. A miss is remembered for two minutes, so eight worktrees make one call.
  - The stamp gains the crates' Cargo.toml files, build-addon.sh and the features. Every module now on the Mac then fails it once, so this lands only with a hosted module ready for main.
  - The smaller way: a dozen lines in the macOS job of main's run, no new workflow and no runner time, but it covers half of main's states and none of last night's.
- 2026-12-23T07:39Z No module on the development Mac is wrong today, and neither of the two open previews (T131, T372) uses one.
  - Checked for all 42 modules: whether the code behind overlay-surfaces is in the module, against what the worktree's own crates ask for by default. The 22 that pass today's stamp all agree.
  - Four modules lack it where their checkout now asks for it (the main checkout's among them). All four already fail the stamp, so they are rebuilt, not reused.
  - Of main's commits since 2026-12-20 that touch a crate's Cargo.toml, only 436e26dc8 changed features with no Rust file and no lock beside it, and no module here was built from the state just before it.
- 2026-12-23T07:39Z The coordinator's decisions, with the OS coordinator's yes (artifacts, 3 days).
  - A workflow of its own, read-only permissions, pinned actions, no pull request trigger at all.
  - The coordinator starts it with a landing, by one command that does nothing when no input changed or the module exists.
  - Previews and pictures first; the main checkout's canvas after a day without a wrong module.
  - A worktree takes a module only from a run of that workflow on main, and checks with git that its commit is an ancestor of origin/main.
- 2026-12-23T07:41Z The lookup of earlier builds in CI now takes only what this repository's own runs made; on main. Next: the workflow that builds main's Mac module, read by the coordinator before its first run.
- 2026-12-23T07:47Z Steps 2 and 3 are written, on kit/t673-prebuilt-module; not run yet, and nothing is landed.
  - The workflow kit-mac-module, the stamp and its key (dev/addon-inputs), the fetch (dev/addon-prebuilt), build-mac in three steps so that only a compile waits for a compile, and the landing command (ci module).
  - A build says how long the last ones of its kind took and which worktrees it waits for (dev/addon-queue).
  - The main checkout takes no module the workflow made, neither from GitHub nor from a worktree that has one.
  - Found on the way: after another checkout's build, build-mac did not build the autocorrect crate again with the others, so it could have linked the other checkout's. Fixed there.
  - 57 checks with stand-ins for GitHub and for the Mac's commands wait in the remote machine's line (last of nine).
- 2026-12-23T07:47Z Correction: the checks are 49, not 57.
- 2026-12-23T07:49Z The workflow and the fetching code are read whole and accepted. 41 of the 49 checks pass on the development Mac; the eight that run the build script go to the build machine, since on a Mac they would find the real compiler.
- 2026-12-23T07:58Z Ready to land: kit/t673-prebuilt-module at 04ac3acfc. All 49 checks of the module and the 10 of the artifact lookup pass on the remote machine (run 20261223-075012-cbbf).
  - They use stand-ins for GitHub, cargo, npm and the Mac's own commands. build-mac's eight are judged on Linux only, since on a Mac the real cargo would be found.
  - Not run yet: the workflow itself (it can start only from main), the preview and picture scripts' own changes, and build-mac with macOS's real lock and clone.
- 2026-12-23T08:02Z Landed on main as 4d147b692, after 49 of 49 module checks and 10 of 10 artifact lookup checks on Linux.
  - The push started the first module run (51281469111) and main's full run (51281469243).
  - Not proven yet: that a hosted module loads on a Mac. No worktree is told to merge main before that.
- 2026-12-23T08:02Z Landed on main as 4d147b692 by the coordinator. The push started the workflow's first run by itself (51281469111); when it ends, the module is fetched with addon-prebuilt and loaded once in Node on the development Mac, with no window.
- 2026-12-23T08:05Z Main's hosted module works on the development Mac: fetched by addon-prebuilt in 7 s and loaded in Node 26.15.1, with no window.
  - The run (51281469111) took 4m21s from its start: the build 184 s, with the renderer carried from an earlier run of main. The artifact is 17.2 MB, kept 3 days.
  - All the checks of the fetch passed on the real answers of GitHub: origin, commit in origin/main, digest, hash, stamp.
  - What was inferred in step 1 is now read from the module: SDK 15.5, deployment target 11.0, ad hoc signature by the linker, valid here. It links the same frameworks as a module built on this Mac.
  - No quarantine mark. A second fetch takes 0.07 s and asks GitHub nothing.
  - Not shown yet: a picture or a window drawn with it here, and build-mac itself with macOS's own lock and clone.
- 2026-12-23T08:05Z The first hosted module was made in 4 min 21 s, fetched on the Mac in 7 s with every check passed, and loaded once in Node.
  - Not shown yet: that it draws. One worktree draws three entries with it and compares them with a module compiled on the Mac, before the others are told.
- 2026-12-23T08:08Z The hosted module draws the same as one compiled on the development Mac: 38 pictures of 38 are identical byte for byte.
  - A worktree at main (957720185), with no module and no packages of its own, ran snapshot-mac off-screen. build-mac took the hosted module and compiled nothing.
  - Time from the command to the first picture: 7.1 s the first time, npm ci included (about 4 s); 1.6 s the next time, for one entry in light and dark. The module had been fetched before; a fetch adds about 7 s.
  - Compared: 19 entries in light and dark at scale 2 (the sidebar, the materials, the images), each drawn twice with each module, in turn. All four runs agree, and three of the pictures were looked at.
  - The module it was compared with was compiled from 1d35177c5, whose key is not main's: paint.rs differs by the size from which what appears starts (8ed3e353b), which a settled picture does not show. No module compiled here has main's exact Rust.
  - Not shown yet: a preview window (focus-mac, preview-mac) with the hosted module.
- 2026-12-23T08:09Z The hosted module draws: 38 of 38 pictures (19 entries, light and dark, scale 2) are the same bytes as with a module compiled on the Mac. Command to first picture 7.1 s, nothing compiled.
  - The agents who draw on the Mac are told. Not looked at yet: a preview window with it; and main's run 51281469243.
- 2026-12-23T08:10Z One limit for the inspect socket's path on the Mac, 94 bytes, on kit/t673-socket-limit at f709dc96f; waiting to be landed.
  - macOS takes 103 bytes and the renderer's own socket beside it adds 9 to the name. The canvas's open-mac and the Tasks app's let 99 through.
  - Checked as a function with the Mac's own bash; no window was opened. Of today's worktrees the canvas is refused in none, the Tasks app in four with long names.
- 2026-12-23T08:16Z A worktree that has not merged main prints a Python traceback (ValueError in addon-inputs) for each module with a new stamp, then goes on. It is harmless: that module counts as no match.
  - It cannot reuse those modules, though, so the more worktrees merge, the fewer an unmerged one finds. Merging main ends both.
- 2026-12-23T08:23Z checked: It is known whether the hosted macOS job's module can be used on the development Mac as it is (features, SDK, signature), with what differs written down; A worktree whose Rust is main's gets its module without a compile on that Mac, checked by the same stamp of inputs as today; A branch with Rust of its own says how long its build will take, and what it waits for
- 2026-12-23T08:23Z done

## Result

A worktree whose Rust is main's gets its native module from main's own workflow, with no compile on the development Mac.

- From the command to the first picture: 7 s when the module is already on the Mac, about 7 s more when it has to be fetched. A compile takes many minutes.
- 38 of 38 pictures are the same bytes as with a module compiled there.
- A module is taken only from this repository's own workflow on main, for the same inputs, after its digest is checked.
- A branch with Rust of its own still compiles once. It now says how long that will take and what it waits for.
- One limit for a socket's path, 94 bytes, holds for the canvas, its previews and the Tasks app.

Main's run 51281469243 passed on every job, the 59 checks of this work included.

Not looked at yet: a preview window opened with such a module. The first agent to open one looks at it.
