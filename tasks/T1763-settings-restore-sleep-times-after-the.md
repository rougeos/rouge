---
id: T1763
title: Settings — Restore sleep times after the service restarts
status: done
owner: Settings integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:41Z
parent: T1751
---

## Goal

T1751 keeps the settings visible through a quiet subscription. After the service restarts the reader can stay disconnected until the person asks again. Restore a previously working subscription for open windows and reread both times without repeating a save.

OS T090 clarifies that, if the saved setting cannot be used, a one-time change resets the other duration to the default in the image. Use the effective pair after a save. Keep the visible T372 design unchanged.

## Done when

- [x] Use a private stand-in to disconnect and restore a shared reader. Show both windows receive the new pair and current edit permission. Verify quiet reads, recovery delays and cleanup on the final close.
- [x] Keep refusal or uncertainty about a save separate from connection errors. Check the fallback case and count changes sent. Verify explicit retries cannot create a second live subscription.

## Log

- 2026-12-26T19:34Z started
- 2026-12-26T19:35Z Read D430 and the 03de2965c interface and service. If the saved pair is malformed the service can replace it, applying the image default to the untouched duration. Other failures to read the file can refuse the save. Settings must use the effective pair.
  - The private T1751 model already shares a Watch and treats its silence correctly, but has no schedule for recovering a disconnected stream. Checking the new behavior in a separate copy with generated data.
- 2026-12-26T19:38Z Replayed the unchanged T1751 controller against the pinned Kit helper. Strict types and 50 cases passed. The private socket received 87 calls and all 87 closed. Adding an actual shutdown and restart of the stand-in and a controlled clock for longer outages.
- 2026-12-26T19:39Z Before the change the restarted stand-in received no second Watch. The expanded checks passed 52 of 60 cases. Both single-field fallback examples already passed. A battery-only change yielded 711 and 1,800 seconds, and a mains-only change yielded 600 and 915 seconds, each from an initial effective pair of zeroes.
- 2026-12-26T19:40Z First corrected run passed strict types and 60 checks. The generated service came back on its own private socket. The second Watch arrived 1,004 ms after shutdown, and both readers received 700 and 1,800 seconds with editing disabled. One stayed current after the other closed.
  - The controlled clock exercised 1, 2, 4, 8, 16, 30 and 30 second waits. A short connection did not reset the sequence. After a stable minute the next pause returned to one second. The final close cleared both scheduled and in-flight recovery in separate cases.
- 2026-12-26T19:40Z checked: Use a private stand-in to disconnect and restore a shared reader. Show both windows receive the new pair and current edit permission. Verify quiet reads, recovery delays and cleanup on the final close.
- 2026-12-26T19:40Z Two repeats passed strict types and all 60 cases. Each run delivered 66 Watch, eight GetTimes and 21 single-duration SetTimes calls over a private socket. All 95 connections closed. Reconnection took 1,004 and 1,003 ms.
  - With a controlled clock, an explicit retry racing the automatic one in either order made a single new subscription. A refused, failed or uncertain save survived two separate observation failures through the first fresh reading, with one attempted change each. No save replayed.
- 2026-12-26T19:40Z checked: Keep refusal or uncertainty about a save separate from connection errors. Check the fallback case and count changes sent. Verify explicit retries cannot create a second live subscription.
- 2026-12-26T19:41Z Replayed in a separate folder with the same Kit and OS definitions. The prior controller failed eight of the 60 cases, including the service restart. The changed controller passed all 60, including both retry orders. The recorded restart had exactly two Watch requests across the whole session and no write. All 95 private connections closed.
- 2026-12-26T19:41Z done
- 2026-12-26T19:41Z Private replay and both controller-only and full review patches are in build/t1763. Run bash build/t1763/retry after. The socket is a generated stand-in using Kit’s client. Rust service behavior, actual permissions, physical sleep and Settings integration remain unverified. T372 and the original trial are unchanged.

## Result

Two Settings windows recovered the sleep times and current edit permission together about one second after the test service restarted. The reader backed off during longer outages and stopped when the last window closed. A lost reply never repeated a save.

The 60 cases used a private service. T1751 still needs the installed service, real account permissions and the Settings design review.
