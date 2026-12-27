---
id: T2104
title: Bump variants/apple/biometrics.bst pin to pick up latest os/peer hardening
status: done
owner: mac-coordinator
area: mac
created: 2026-12-27
updated: 2026-12-27T19:28Z
---

## Goal

Found during T2101 weekly organization review: os/elements/variants/apple/biometrics.bst is pinned at 350a5d2469e70f, behind 9 newer commits in its path dependency os/peer on main (including 90eb1e44b sandboxed-caller mount check, 2ddb7ea53 locked memory for secrets, and 6ce282dd7 review repairs).

Track biometrics.bst forward via os/tools/bst source track, verify cargo tests and warm Apple variant CI, and land on main.

## Done when

- [x] Bump os/elements/variants/apple/biometrics.bst ref to pick up latest os/peer hardening commits and pass local + warm Apple variant CI
- [x] Verify rouge-apple-biometrics Varlink status and unit health on bare-metal M1

## Log

- 2026-12-27T16:41Z started
- 2026-12-27T16:41Z Pushed mac/t474-als-biometrics (971660255) bumping variants/apple/biometrics.bst and variants/apple/fwextract.bst to 62ed2c99d015ac6262c8ba17d8c9e853fe8c0c08 after passing local BuildStream sandbox build of config.bst, fwextract.bst (85/85 tests), and biometrics.bst (all 4 cargo test modes against updated os/peer). Warm Apple variant-only CI run 52139148199 is in progress.
- 2026-12-27T18:30Z Apple variant CI run 52139148199 on mac/t474-als-biometrics (971660255) passed all checks (including biometrics.bst bumped to 62ed2c99d with latest os/peer hardening); handed to os-coordinator for D186 merge onto main.
- 2026-12-27T18:37Z The pin's code is read by the OS coordinator; it lands beside the thirteenth joint branch.
- 2026-12-27T18:40Z checked: Bump os/elements/variants/apple/biometrics.bst ref to pick up latest os/peer hardening commits and pass local + warm Apple variant CI
- 2026-12-27T18:40Z Merged onto main at 831c39738 (os-coordinator #13992). Verified ancestry, deleted merged branch mac/t474-als-biometrics (local + remote) and its two Actions cache entries. Remaining: bare-metal M1 verification of rouge-apple-biometrics Varlink status and unit health on the updated image.
- 2026-12-27T19:28Z Verified live on bare-metal M1 booted from sealed run 52139148199 image (matching main 831c39738 Apple elements): 0 failed units; socket-activated rouge-apple-biometrics.service started cleanly ('rouge-apple-biometrics: ready', MemorySwapMax=0); varlinkctl call /run/rouge-apple-biometrics/socket com.rougeos.Biometrics.Status '{}' returned sensor_present=true, enrolled_count=0, busy=false, locked_out=false; non-root caller refused with Permission denied.
- 2026-12-27T19:28Z checked: Verify rouge-apple-biometrics Varlink status and unit health on bare-metal M1
- 2026-12-27T19:28Z done

## Result

Bumped variants/apple/biometrics.bst to 62ed2c99d015ac6262c8ba17d8c9e853fe8c0c08 (picking up all 9 newer os/peer hardening commits), passed local BuildStream sandbox and Apple CI run 52139148199, merged onto main at 831c39738, cleaned up merged branch and caches, and verified live com.rougeos.Biometrics.Status and unit health on bare-metal M1.
