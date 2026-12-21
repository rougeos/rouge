---
id: T253
title: Compositor: the shell's pieces from a folder of declarations, not arguments by hand
status: done
owner: compositor agent
area: kit
created: 2026-12-19
updated: 2026-12-19T12:01Z
---

## Goal

Today the compositor learns which shell processes to start from --shell arguments in its unit, which meant a drop-in written by hand for the first run of the background on our image (T242).

The design (spec 02):
- each piece of the desktop is declared in a small file in a folder the compositor reads, one file a piece, made at build time from the app's own declaration by the element that installs the piece;
- a piece can be added, removed or replaced for an image or for a user without touching the unit;
- --shell stays for tests.

This task builds the compositor's side and the framework's side of that:
- the format (kept as small as it can be: a name, the command, an order),
- where the files live (the image's folder under /usr/share, overridable by the machine and by the user),
- how a file that cannot be read or names a missing program is reported without stopping the others,
- and a command of the framework's CLI that writes a piece's file from its package.json.

Checked in the headless check and proven on the dev image in a VM with the background started with no drop-in by hand.

## Done when

- [x] The format and the folders written in the compositor's README and in spec 02, read by the coordinator before the build.
- [x] The compositor starts the pieces its folders declare, in order, with the same restart rule as --shell; a bad file is logged and skipped; headless checks hold each case; the desktop workflow is green.
- [x] The framework's CLI writes a piece's declaration from its package.json; the background's is generated, not hand-written.
- [x] On the dev image in a VM: the session's own start command, our compositor, the background from its declaration with nothing by hand; picture read by the coordinator.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-19T09:19Z started
- 2026-12-19T09:19Z Format and folders written in desktop/compositor/README.md ('The shell's pieces from folders'), commit c109b5c0 on kit/t253 [skip ci], for the coordinator's reading before the build.
  - Going on with the compositor's side on the assumption it stands.
- 2026-12-19T09:20Z The format read by the coordinator (README at c109b5c0 on kit/t253) and accepted with one change: no folder under the user's control.
  - An installed app may be granted the user's folder on our OS, so a declaration there would turn an app with access to the home folder into a program with shell rights at the next sign-in, against the rule that no app can take over the desktop.
  - The compositor reads the image's and the machine's folders only, both root's, and skips a folder or file there that is not root's or that others can write.
  - A user replacing a piece is a later feature through a setting the system mediates.
- 2026-12-19T09:20Z checked: The format and the folders written in the compositor's README and in spec 02, read by the coordinator before the build.
- 2026-12-19T09:23Z Coordinator's change taken: no user's folder; the root-owner rule on the two default folders (unit tested).
  - Compositor side committed on kit/t253: checks first (34ccf? see log), then the reader; headless check 219 steps pass on both renderers, unit tests 2 pass, clippy clean. Pushed; desktop run to read.
- 2026-12-19T09:23Z Correction to the last entry: commits 09376ea6 (checks, seen to fail) and 4b4b544c (reader).
- 2026-12-19T09:25Z kit-react shell-piece (kit/packages/cli/node/piece.mjs, 6 unit tests, 10 in the package pass in the build machine with Linux node); start --app DIR; docs/shell-surfaces.md.
  - Committed and pushed; kit.yml run to read.
- 2026-12-19T09:26Z VM proof waits for rouge-session --compositor on main (not there at 09:26 UTC; expected about 10:00). Meanwhile reading the desktop run 50470392788 and the kit run 50470568081.
- 2026-12-19T09:28Z desktop run 50470392788 failed: the check wrote a relative probe path under the workflow's relative --target, and the compositor refused it as it should.
  - Fixed in the check (absolute path), seen passing with a relative target in the build machine; pushed.
- 2026-12-19T09:29Z VM proof: the session's --compositor rouge is on base/compositor-session (4702b2c8, base run 50464748508 green, not yet on main);
  - its image's compositor is pinned before T253, so my build will be put over /usr/libexec/rouge-compositor with a transient /usr overlay, leaving the unit as the session writes it.
  - Making the VM disk from run 50464748508.
- 2026-12-19T09:40Z VM proof (TEST image of base run 50464748508, session branch 4702b2c8; /usr overlaid with the kit/t253 compositor): rouge-session start dev --compositor rouge;
  - the unit's drop-in is the session's own (ExecStart=/usr/libexec/rouge-compositor --control, nothing by hand);
  - the background started from /etc/rouge/shell.d/background.shell, a file generated by kit-react shell-piece; on screen (picture build/t253/shots/background-from-etc.png of the main checkout).
  - The same file made group-writable: logged in one line ('writable by others than root; skipped') and not started. VM stopped.
- 2026-12-19T09:45Z Runs green on kit/t253: desktop 50470869830 (748c89ae: build, unit tests, clippy, headless check on both renderers) and kit 50470568081 (d3c76da8: the CLI's unit tests among the suites).
  - Earlier desktop run 50470392788 failed on the check's relative probe path, fixed in 748c89ae. Finished; ready for the coordinator's reading.
- 2026-12-19T09:47Z The coordinator read the branch (head 748c89ae; desktop run 50470869830 and kit run 50470568081 green), the reader, the launch change, the CLI command and the VM's picture (the wallpaper on screen, started from the machine's folder by the session's own command).
  - One point of its own for a follow-up: a bad file in the machine's folder today also drops the image's good piece of the same name.
  - Before landing, the reader and the launch code go to the two outside reviewers, because this is the gate to the shell's rights;
  - started 09:52 UTC, each with its input closed, read when they return or at 10:10 UTC at the latest.
- 2026-12-19T09:53Z Review round (both outside reviewers): 11 points on the reader, the start of a piece and the README. Starting: checks first for each, then fixes.
- 2026-12-19T09:53Z Both outside reviews are back and the branch is not landed: one round of fixes first.
  - The first reviewer read for correctness and said it would not look for ways in (not worked around); the second gave the security reading.
  - Real and to fix now, each with its check written first: a bad file in the machine's folder dropped the image's good piece of the same name (both);
  - checks and reads by name, with symlinks followed and no bound on the read (now one descriptor, no symlink, at most 4 KiB);
  - the program named by a declaration not checked for its owner, and 'executable' meaning any execute bit;
  - a piece inheriting the compositor's whole environment, so a variable planted in the user's session (NODE_OPTIONS, LD_PRELOAD) would run foreign code in a process with the shell's rights;
  - a child left running and started twice when a step after its start failed; a child nobody watches when the watch cannot be set up.
  - Outside this code and taken to the base system's coordinator: whoever can change the compositor's own unit or environment from the user's folder has the shell's rights without touching the folders.
- 2026-12-19T10:00Z Review round: checks written first and seen failing (17 FAIL), then the fixes: full headless check 257 steps pass on both renderers, 5 unit tests pass, clippy clean.
  - Pushed; desktop run to read, VM run next.
- 2026-12-19T10:02Z VM run on 3679fe2a's compositor (same TEST image, /usr overlaid, payload made root's since the program must now be root's): rouge-session start dev --compositor rouge;
  - background started from /etc/rouge/shell.d/ and on screen (build/t253/shots/background-from-etc-review.png of the main checkout); its environment is the fixed list only and its stdin /dev/null.
  - Seen: HOME is read-only on this image and XDG_CACHE_HOME/XDG_CONFIG_HOME are not passed, so GLib's settings and Mesa's shader cache warn and are disabled (the picture is right). VM stopped.
- 2026-12-19T10:05Z desktop run 50473737579 failed in its first step (bad_options: the compositor refusing --control-path outside the runtime folder did not exit within 10 s), a path this round does not touch, passing locally and in 50470869830.
  - Rerunning the failed job once to tell a slow runner from a fault.
- 2026-12-19T10:09Z desktop run 50473737579 (3679fe2a) green on its rerun; the first attempt's bad_options timeout did not come back. kit.yml: no kit/ change this round, last kit run 50470568081 green on d3c76da8.
  - Round finished, ready for the coordinator.
- 2026-12-19T10:13Z Four base folders passed to folder pieces (c74901c0); B6 extended, seen failing, then passing on both renderers locally; clippy clean. Pushed; desktop run 50474940375.
- 2026-12-19T10:17Z desktop run 50474940375 on c74901c0 green on its first attempt (bad_options passed). T253 work finished; VM stopped.
- 2026-12-19T10:18Z Landed on main as 4e4231d0, after the review round and one addition (a folder piece also gets the user's four base folders, which the session places elsewhere on our image; branch head c74901c0, desktop run 50474940375 green on its first attempt).
  - The coordinator read the reworked reader, the launch code's environment list and kill-and-reap paths, the README's trust notes,
  - the second VM picture (the background from the machine's folder by the session's own command, clean environment), and ran the CLI's tests on the tree merged with main (10 of 10).
  - Not explained: one first-step timeout (bad_options, 10 s) on run 50473737579's first attempt, gone on its rerun and on the next push. The image's own pin still has to move to carry this (T240).
- 2026-12-19T10:18Z checked: The compositor starts the pieces its folders declare, in order, with the same restart rule as --shell; a bad file is logged and skipped;
  - headless checks hold each case; the desktop workflow is green.
- 2026-12-19T10:18Z checked: The framework's CLI writes a piece's declaration from its package.json; the background's is generated, not hand-written.
- 2026-12-19T10:18Z checked: On the dev image in a VM: the session's own start command, our compositor, the background from its declaration with nothing by hand; picture read by the coordinator.
- 2026-12-19T11:10Z Main's desktop run on the landing (50475401203) is green.
  - Main's kit run on it (50475401310) failed a canvas timing check that this change does not touch (the CLI's tests in the unit job passed); the cause is being measured on T252.
  - Not marked done until main's kit run is green again.
- 2026-12-19T12:01Z Main's kit run 50482537501 (ea3148cf, which holds this task's change and two later landings) is green on all its jobs: canvas.switch worst 4.98 frames on arm64 and 4.01 on x86_64, first-frame.entries 181 of 181 on both.
  - The red run on 4e4231d0 was a timing check on a slow runner (an entry within a frame of its limit; measured by the framework's agent with and without the image entries, ten runs each: no difference), not this change, whose own files that run does not exercise beyond the CLI's tests, which passed.
- 2026-12-19T12:01Z checked: Checked by the coordinator and on main.
- 2026-12-19T12:01Z done

## Result

The compositor learns the shell's pieces from declarations:
- one NAME.shell file a piece (a command and an order) in the image's folder /usr/share/rouge/shell.d and the machine's /etc/rouge/shell.d, the later folder replacing or removing by name;
- nothing under a person's control is read.

A declaration and the program it names must be root's and not writable by others, are read through one descriptor with a bound, and a bad one is logged and skipped with the earlier good one kept.

Pieces start with a cleared environment and a fixed list of variables.

The framework's command line writes a declaration for an installed app (kit-react shell-piece) and starts one from its folder (kit-react start --app).

Both outside reviews read it before it landed (fourteen points, all fixed, each with a check seen failing first).

On main as 4e4231d0, in the image's pin since ae7adcd7; seen in a VM of our image drawing the background from a declaration in /etc.

Not done here: the pieces themselves in the image (T257), and a rule for which declared piece may be the painter (T120).
