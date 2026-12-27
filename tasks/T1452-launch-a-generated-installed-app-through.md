---
id: T1452
title: Launch a generated installed app through the Files controller
status: done
owner: Files installed apps agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:54Z
parent: T771
---

## Goal

Follow T968 through the ordinary app list and launch route on a private arm64 test image. The launcher already exercises its own path in G7. Check the Files controller with a harmless local test app that writes a generated version marker and exits normally. Keep the design separate.

## Done when

- [x] Record whether a fresh Files reader sees the generated entry and whether its normal Start request reaches that exact app once. Compare the reply with the actual marker. Distinguish accepting a request from starting a process.
- [x] Use the supported test account, existing interfaces and a bounded private guest only. No new permissions, windows, real apps or real data. If a desktop dependency is absent, record the first missing link. Verify guest shutdown.

## Log

- 2026-12-24T12:49Z started
- 2026-12-24T12:51Z T1451 confirmed shutdown and released both locks. The installed Kit helper reads desktop entries and the native startApp path can ask the user manager to start a command with no window or press. Kit already works with this account’s user manager in T1443.
  - I will test one ordinary launch of the generated desktop entry and check the app’s own version marker separately. No direct launch fallback.
- 2026-12-24T12:52Z The 75 bundled source inputs match 4592227d3. The installed Kit pin agrees on the helper, native launch and relevant service paths. The reader will only start the generated row, and only once. The default command only appends its own app ID and version in the app data directory and exits.
  - Preflight found 58 GiB free, normal memory pressure and an available private port.
- 2026-12-24T12:53Z The private arm64 guest ran for 34.34 s. A fresh Files reader first saw an unknown list, then a list without the generated app, then one matching account row. The controller sent that ID synchronously once. Kit answered started after 16.818 ms. There was still no marker at the reply or when the controller settled.
  - The app’s own build 1 marker appeared in the observer 92.486 ms after the Kit answer. The file still held just that one line after closing Files and again after the final exit check.
- 2026-12-24T12:54Z The installed list helper closed with code zero. All 12 exit checks had no live matching process, open build or running flag. The last stale instance was present at 2.828 s and absent at 3.123 s. The managed app’s own exit code was not reported by the launch API.
  - The offline check matched. The guest was verified stopped, its process gone and both locks released. T1454 was notified. No application windows or changes to permissions.
- 2026-12-24T12:54Z checked: Record whether a fresh Files reader sees the generated entry and whether its normal Start request reaches that exact app once. Compare the reply with the actual marker. Distinguish accepting a request from starting a process.
- 2026-12-24T12:54Z checked: Use the supported test account, existing interfaces and a bounded private guest only. No new permissions, windows, real apps or real data. If a desktop dependency is absent, record the first missing link. Verify guest shutdown.
- 2026-12-24T12:54Z blocked: The recorded native launch, independent marker and offline verification are ready for Apps review.
- 2026-12-24T12:54Z unblocked
- 2026-12-24T12:54Z I verified the evidence manifest, source list and replay. The fresh reader found one matching app and accepted one launch. The matching version marker appeared after the launch reply and was still one line in the final reading. All twelve later samples agreed that the process was gone.
- 2026-12-24T12:54Z done

## Result

The Files controller started the generated app once on the private arm64 image. Kit answered after 16.8 ms and the app’s marker appeared about 92 ms later. A successful reply alone does not confirm app startup or its exit status. The browser window remains separate.
