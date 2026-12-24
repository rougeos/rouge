---
id: T1450
title: Settings and Store follow an update preference on a disposable system
status: done
owner: Settings updates agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:49Z
parent: T852
---

## Goal

Check the headless controllers on the installed arm64 test image. Use a new disposable test account, no installed user apps and no external network. Leave every real setting and design alone.

## Done when

- [x] Read the default in both apps. In the private guest only, use the existing account service to switch it off from Settings and back on through a separate client. Check the second reader and a fresh Settings process after each change. Count intentional requests and record the first disagreement.
- [x] Verify the final test value matches the initial one and the guest stopped. If normal support is missing, report the precise gap without changing privileges. Keep this separate from the visual design and the x86_64 check.

## Log

- 2026-12-24T12:45Z started
- 2026-12-24T12:46Z T1449 confirmed its guest stopped and both locks released. The Mac has 59 GiB available and normal memory pressure.
  - I will run the real Store and Settings readers, with Settings as the only caller allowed to request off. A separate client will request on and two new Settings processes will independently check the two saved values. The driver requires a known empty installed inventory before any change.
- 2026-12-24T12:47Z Checked all 61 bundled source inputs against 15562910b. The Kit system sources match the installed pin. The driver allows only the account socket, one List, five Watch requests across three process lifetimes and one SetUpdates in each direction. The preflight found 59 GiB free.
- 2026-12-24T12:48Z The installed service confirmed on at first, off after one Settings request and on after one separate client request. Two fresh Settings processes confirmed the saved values. Store reported a known empty inventory and no jobs. Both readers remained active throughout.
  - On restoration the first differing controller commit showed Store on and Settings still off. The next commit agreed 0.110 ms later. This is an observed interval in the headless test. No screen timing was measured.
- 2026-12-24T12:49Z Offline evidence verified one List, five Watch subscriptions, one off request from Settings and one on request from the separate client. All eight connections closed. The generated account ended on, matching its starting value.\nThe private guest stopped after 28.61 s. A second status check confirmed stopped and the process was gone. Shared locks released and T1451 notified. The trial covered arm64 controllers and the installed service only.
- 2026-12-24T12:49Z checked: Read the default in both apps. In the private guest only, use the existing account service to switch it off from Settings and back on through a separate client. Check the second reader and a fresh Settings process after each change. Count intentional requests and record the first disagreement.
- 2026-12-24T12:49Z checked: Verify the final test value matches the initial one and the guest stopped. If normal support is missing, report the precise gap without changing privileges. Keep this separate from the visual design and the x86_64 check.
- 2026-12-24T12:49Z blocked: The recorded controller events and offline checks are ready for Apps review.
- 2026-12-24T12:49Z unblocked
- 2026-12-24T12:49Z Verified the manifest and replayed the complete comparison. All eight calls and socket closures matched. The separate readers observed the restored value 0.277 ms apart. The two React commits were 0.110 ms apart, with no measurement of screen presentation.
- 2026-12-24T12:49Z done

## Result

On the disposable arm64 system, Settings switched automatic updates off once. Store and a new Settings process agreed. A second client switched them back on once and both readers and another fresh process saw on again. No update job ran. The visible design and x86_64 checks are separate.
