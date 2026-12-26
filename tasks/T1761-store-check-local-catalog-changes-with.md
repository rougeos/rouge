---
id: T1761
title: Store — Check local catalog changes with the installed service
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:38Z
parent: T1728
---

## Goal

Use a disposable TEST system and generated local sources to check what the Store can learn from T1707. A catalog refresh should be distinguishable from a source replacement, including after a reconnect. This is separate from the T508 preview.

Use only the test account and generated files. Prepare the observer offline first.

## Done when

- [x] Compare Watch and List through a refresh and source changes. Check a stable second source and reconnect. Record whether any saved listing or icon could be reused incorrectly.
- [x] Identify the system and reader versions, distinguish offline controls from installed results, capture read counts and timing, and leave a reproducible replay after shutdown.

## Log

- 2026-12-26T19:24Z Confirmed the published arm64 TEST artifact 17930097292 at 566507e5a in run 51989069045. The image job passed. OS identified four failures in desktop test expectations on x86_64. All app service checks passed there. Prepare the private disk without booting it.
- 2026-12-26T19:25Z started
- 2026-12-26T19:26Z The TEST service tree ec7e1e611 exposes source and catalog marks. Its source revision 566507e5a also contains the Kit reader, while the desktop image pins 4f3325d13. Preparing a standalone client from the former with List, Watch and Refresh only. No guest start yet.
- 2026-12-26T19:28Z Image download at 2.2 GiB after 222 seconds. OS confirmed the service inputs at 566507e5a. Wait for normal pressure and no other test VM before booting.
- 2026-12-26T19:29Z Preflight passed against the Kit reader from 566507e5a. A generated socket and catalog folders covered a stable source, an updated source, disable and enable, a changed address before refresh, and removal during disconnect. The simulated labels and both icon sizes matched through the final reconnect.
  - Waiting for release of the private disk. The generated run does not establish what the installed service returns.
- 2026-12-26T19:31Z At 19:30 UTC another QEMU guest was active and Mac memory pressure had risen. No lock held by this trial. The final launch guard checks both under the heavy lock and exits without booting if either condition persists.
- 2026-12-26T19:35Z First guest captured all 12 List and six Refresh answers with a continuous Watch and a reconnect. Replacing the address changed the source mark while the catalog, path, asked time and icons stayed old until refreshed.
  - All 20 sockets closed. The fixture then timed out at its child wait with stdin still open, before checking the final empty reference list. The guest stopped after 49.65 seconds and both PID files were absent. Preserving that failure and testing pipe closure separately.
- 2026-12-26T19:36Z The same terminal readline loop held open for 500 ms while stdin stayed open, then ended after EOF. Closing stdin immediately after the trace gave four zero exits in 1.5 to 3.1 ms on the Mac. The guest driver differs by that one close only. Repeating once on a separately released, fresh copy.
- 2026-12-26T19:38Z Second isolated arm64 run passed at 566507e5a with its Kit JS reader and installed service tree ec7e1e611. The desktop pin is 4f3325d13. All 12 List, six loopback Refresh and two Watch connections closed. The final account had no installed refs.
  - Source replacement retained the same old title, icon bytes, directory and asked time until refreshed. The changed source mark prevents reuse. An import must also avoid relabeling those bytes as the replacement.
  - After reconnect, Watch initially showed the earlier aggregate. List already reported removal. Watch matched 922 ms later. The second source stayed intact. Median List took 7.54 ms.
  - Driver exited zero, guest stopped at 43.25 s and locks released. Independent status and both PID file checks passed. Frozen offline replay reproduced the readings. T1760 covers controllers and the saved index independently.
- 2026-12-26T19:38Z checked: Compare Watch and List through a refresh and source changes. Check a stable second source and reconnect. Record whether any saved listing or icon could be reused incorrectly.
- 2026-12-26T19:38Z checked: Identify the system and reader versions, distinguish offline controls from installed results, capture read counts and timing, and leave a reproducible replay after shutdown.
- 2026-12-26T19:38Z Checked both recordings. The same address change preserved the old text and both icons twice. Replayed the successful run after removing both stopped disposable disks. No application was installed.
  - Preparing the first disk took 547 seconds. A new copy took one second. The guest test and shutdown took 43 seconds.
- 2026-12-26T19:38Z done

## Result

On arm64, changing a source address left the old catalog readable until refresh. The second source stayed usable. After reconnect, the first observation was stale for 922 ms. All 12 reads agreed with the live feed once it caught up.

OS T1765 will report which source supplied each catalog. Apps T1766 will check that answer before using a saved result or reading the folder. This trial covered the installed service and Kit client. The Store window remains in design review.
