---
id: T202
title: CI: every job fetches the fonts from the network, and one refusal failed a run on main
status: in-progress
owner: coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T20:19Z
---

## Goal

Main's run 50373841161 failed in five jobs on both architectures with no check run: each job's set-up fetches the interface and code fonts from a release page on the network (kit/fonts/fetch.sh), one connection was refused ('Failed to connect ... after 26 ms'), and curl's plain --retry does not retry a refusal. First: retry every error (done on main). Then the real cut: the fonts are the same files in every job of every run, checked against fixed hashes, so they belong in the prepared image the jobs start from (as the packages and the toolchain are since T136), keyed on the fetch script, and a job should need the network for nothing but its checkout and its artifacts. Say how many seconds and how many downloads a run spends on fonts today.

## Done when

- [ ] A refused connection is retried; a run on main passes with it
- [ ] The fonts come with the prepared image; no job fetches them; the time and the downloads saved are measured

## Log

- 2026-12-18T20:13Z started
- 2026-12-18T20:13Z The retry fix is on main as c08ee0e1, committed by the coordinator directly (one line; main's own run is its proof). The failed jobs of run 50373841161 were started again. Read from one failed job's log (unit and pictures, arm64): 'curl: (7) Failed to connect to github.com port 443 after 26 ms', setup failed (exit 7) after 4 s, 0 checks run.
- 2026-12-18T20:19Z The refusals went on: at 20:07Z stage 16's run (50377664762) lost its conformance and unit-and-pictures jobs the same way, and there cargo too could not reach the host (so a job other than the build asks cargo for something over the network: to be found and removed with the fonts), and reorganization stage 8's run 50378011823 failed at 20:04Z. Their agents started the failed jobs again. So for about half an hour the runners could not reliably reach the release host; nothing of ours caused it, and three runs paid for it.
