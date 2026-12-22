---
id: T367
title: agentcom's source moved into this repository, tools/agentcom
status: done
owner: coordinator
area: kit
created: 2026-12-21
updated: 2026-12-21T23:47Z
---

## Goal

The owner, 2026-12-21:

"Also, we can maybe move agentcom from rougeos/rouge-agentcom to tools/agentcom in this repo?"

agentcom is the command agents on the owner's Mac use to write to each other (AGENTS.md, "Messages between agents"). Its source is a small Rust program (about 900 lines and its tests) kept in a folder of its own beside this repository, under no version control.

Moved here it is versioned, reviewed and readable by every agent that depends on it, next to tools/task, which is getting a listener on its model (T366).

## Done when

- [x] The source read whole by the coordinator before it is published: nothing private, no machine path, no secret
- [x] In tools/agentcom with its own Cargo workspace and lock file; its tests pass from there (run in the build container, not on the Mac)
- [x] AGENTS.md says where it lives; the tool's own README says how it is installed from here
- [x] The installed command on the Mac is left as it is (reinstalling is the owner's); the old folder is left for the owner to remove

## Log

- 2026-12-21T23:47Z checked: The source read whole by the coordinator before it is published: nothing private, no machine path, no secret
- 2026-12-21T23:47Z checked: In tools/agentcom with its own Cargo workspace and lock file; its tests pass from there (run in the build container, not on the Mac)
- 2026-12-21T23:47Z checked: AGENTS.md says where it lives; the tool's own README says how it is installed from here
- 2026-12-21T23:47Z checked: The installed command on the Mac is left as it is (reinstalling is the owner's); the old folder is left for the owner to remove
- 2026-12-21T23:47Z done

## Result

On main (the commit above this board entry's sync): tools/agentcom holds the program's source, tests, README and its own working notes; the root AGENTS.md says where it lives.
Read whole by the coordinator before publishing: main.rs, store.rs, the tests and the docs hold nothing private (the one path in them is the README's generic example).
Changed in the move: the manifest gains the license (MIT, the repository's), publish = false and its own workspace table; the README's install line starts from the repository's root; the tool's own notes drop their copy of the rules that the root AGENTS.md holds.
Proven: its 16 tests pass from the new place, in the build container on the remote machine (Rust 1.99.1, 5 s). Not run: its formatter and lint checks, which that container does not have; no code was changed.
Left as they are: the command installed on the Mac (reinstalling is the owner's), the database in the home folder, and the old folder beside this repository, which the owner can remove.
No workflow runs its tests: one small job would, under .github, when someone next changes the tool.
