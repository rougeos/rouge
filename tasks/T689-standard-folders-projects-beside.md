---
id: T689
title: Standard folders: Projects, beside Documents and Downloads
status: done
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T09:46Z
---

## Goal

An app learns where the person's Projects folder is, as it does for Documents and Downloads.

New accounts get a Projects folder (D407), and the base system now names it in the account's settings (XDG_PROJECTS_DIR). The standard folders' source (T660) reads two names only, and its page says there is no such entry.

A follow-up of its own: T660 is in a joint run and is not changed.

## Done when

- [x] folders.standard gives projects under the same rules: a directory there now, strictly inside Home, links followed, never guessed by its name; none for an account with no entry
- [x] The page in the system package says so, with its tests, and changes.md tells app authors
- [x] Landed on main; the apps and OS coordinators told

## Log

- 2026-12-23T08:08Z started
- 2026-12-23T08:08Z Started on kit/t660-projects, on top of kit/t660-folders.
  - One more line of the account's file is read (XDG_PROJECTS_DIR), under the rules the other two have.
- 2026-12-23T08:09Z Written and pushed: kit/t660-projects at 269facd0c, one commit on top of kit/t660-folders.
  - folders.standard gives projects from XDG_PROJECTS_DIR, under the same rules as the other two. The base writes $HOME/user/Projects for a new account (base/person-folders), which is inside Home.
  - Two new tests, and Projects added to the test that follows changes. The page and changes.md say what an account with no such line gives: none.
  - The type check is clean. The tests are not run yet: they need Linux, and wait behind this agent's artwork run (T677) on the remote machine.
- 2026-12-23T08:10Z The Files work (T658) has tried its binding against 269facd0c, by its agent's report: the types fit, no change asked for.
  - It drew three cases: a Projects entry, no line for it (no entry of its own), and one redirected to a folder inside Projects.
  - Still to run: the package's tests on Linux.
- 2026-12-23T08:30Z T660 is on main; main is merged into kit/t660-projects, head 2b9837cd2. Against main it is this change alone, five files; the type check is clean.
  - The package's files are the same as at 269facd0c, which the waiting job tests (second in the line at 08:31Z).
- 2026-12-23T08:32Z The coordinator has it in a full run with T635 (kit/joint-t635-t689), about 50 minutes from 08:32Z. This agent's own Linux job was stopped before it began: that run has the package's tests.
- 2026-12-23T09:39Z checked: folders.standard gives projects under the same rules: a directory there now, strictly inside Home, links followed, never guessed by its name; none for an account with no entry
- 2026-12-23T09:39Z checked: The page in the system package says so, with its tests, and changes.md tells app authors
- 2026-12-23T09:39Z checked: Landed on main; the apps and OS coordinators told
- 2026-12-23T09:39Z done
- 2026-12-23T09:46Z The at-rest test's fault, seen a second time in another task's job: there too the tests' output was written into the temporary folder the test's account is made in, which the source watches.
  - That fits the likely cause and does not prove it. The job that does is waiting in the line.

## Result

folders.standard also gives projects, under the same rules as Documents and Downloads. Landed at 62a80091b (run 51289442285).
