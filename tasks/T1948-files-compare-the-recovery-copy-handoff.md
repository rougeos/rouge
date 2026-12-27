---
id: T1948
title: Files — Compare the recovery copy handoff with Kit’s open file reader
status: done
owner: Files recovery agent
area: apps
created: 2026-12-27
updated: 2026-12-27T04:27Z
parent: T1155
---

## Goal

T1872 kept an original file open in a simulation. Kit T1865 now accepts that open file. Compare the simulated handoff with the current Files queue and Kit call.

Use generated local files only. Separate a replacement before the decision from one after it. Real account and installation changes still depend on T770 and T1331.

## Done when

- [x] Check the new call against the previous simulation. Identify where to recheck the current installation and how long each side owns the open file.
- [x] Use the cached reader if available to compare an original and a replacement with distinct contents. Check an existing destination survives. Record the limits of the check and leave the live app alone.

## Log

- 2026-12-27T04:24Z started
- 2026-12-27T04:25Z Files still passes the source name to Kit after checking both parent folders. For a recovery copy, open the selected file there and start a fresh account and app check only after it opens. Compare installed or kept status, installation and data evidence, including the current root for a built-in. Repeat for each attempt.
  - T1865 duplicates the open file and destination before returning the promise. Files can close the file then, or on any refusal, and keep its folder pins for the existing destination check. Kit checks the bound item on its own file and releases the duplicate after copying.
- 2026-12-27T04:25Z checked: Check the new call against the previous simulation. Identify where to recheck the current installation and how long each side owns the open file.
- 2026-12-27T04:26Z The real Files queue and producer ran with a local replacement for the copy call at the point it receives the two entries. Kit opened and copied generated files with a matching cached module.
  - A same-ID change from installed to kept before the simulated reading canceled with no copy. After it the destination contained original while the name read replaced. A collision kept sentinel. Passing the name instead returned otherItem. Each caller file closed once.
- 2026-12-27T04:27Z I repeated all four checks with the same results. The open file and the exclusive destination check came from Kit. The copy used shared storage on this machine. The trial did not observe streaming, a real removal or a service reply.
- 2026-12-27T04:27Z Both local replays passed all four cases. Repeat with bash build/t1948/replay. Notes and output are in build/t1948/README.md and result.log. The matching cached T634 worktree had the same transfer and file sources as main.
  - This exercised generated files on macOS. Installation status was simulated. Real removal, reinstall, reset and account evidence remain for T770 and T1331. No live app, service, Linux or in-place edit was exercised.
- 2026-12-27T04:27Z checked: Use the cached reader if available to compare an original and a replacement with distinct contents. Check an existing destination survives. Record the limits of the check and leave the live app alone.
- 2026-12-27T04:27Z done

## Result

The original file copied after a replacement at the same name. A changed status before the simulated check canceled the copy, a new lookup refused the replacement, and an existing destination survived.

The test used generated files, a simulated installation reading and the native open file reader. The app still needs the real service reading and integration in T1155.
