---
id: T918
title: Runs: every waiting loop reads one shared answer, so that GitHub's budget lasts
status: in-progress
owner: short hosted jobs agent
area: kit
created: 2026-12-23
updated: 2026-12-23T16:51Z
---

## Goal

Every loop that waits for a workflow run asks GitHub for itself. On 2026-12-23 some thirty of them spent the hour's 5,000 calls, and every call failed for everyone for about ten minutes.

One answer is shared instead: the first that needs the state of the runs asks once for the last hundred and writes it to a file under the main checkout's `build/`; the others read that file while it is less than a minute old.

## Done when

- [x] `kit/tests/tools/ci wait`, `remote wait gh-…` and `remote status` read the shared answer, and ask for a run's jobs only when the run's state changed or it ended
- [ ] Thirty waiters at once make no more than 60 calls an hour together, measured
- [x] Two that ask at the same moment make one call; a writer that dies leaves no lock behind; a refused call is "not known" and waits for the time GitHub names
- [ ] `os/tools/ci-wait` reads the same file, agreed with the OS coordinator
- [x] The rule is in `agents/ci.md`

## Log

- 2026-12-23T16:42Z started
- 2026-12-23T16:51Z Built on kit/t918-shared-runs, head 6eb7a2b9a6, sent for landing: one module, kit/tests/tools/github_runs.py, which kit's ci and remote both use.
  - The last answer about the hundred newest runs is kept in build/github-runs.json of the main checkout and asked for again when it is a minute old, under a lock that ends with its process.
  - A refused call writes until when nobody asks, from the header of the refused call itself. A going run whose last answer is over three minutes old is 'not known'.
  - Checked with a stand-in for GitHub, real file and lock: thirty waits of ten minutes make at most 10 calls, so 60 an hour; two at once make one; a killed writer blocks nobody; after a refusal nobody asks before the named time.
  - 13 checks, and 20 different faults put into the module and the two tools, each caught. Also tried against GitHub: list, status and wait.
  - Found: with today's traffic the hundred newest runs reach back 40 minutes, so a longer run is asked for by itself, one call in two minutes for all who wait on it.
  - Not done here: os/tools/ci-wait is the OS coordinator's, who has the module's use. A worktree has the new tools only after merging main.
- 2026-12-23T16:51Z checked: `kit/tests/tools/ci wait`, `remote wait gh-…` and `remote status` read the shared answer, and ask for a run's jobs only when the run's state changed or it ended
- 2026-12-23T16:51Z checked: Two that ask at the same moment make one call; a writer that dies leaves no lock behind; a refused call is "not known" and waits for the time GitHub names
- 2026-12-23T16:51Z checked: The rule is in `agents/ci.md`
