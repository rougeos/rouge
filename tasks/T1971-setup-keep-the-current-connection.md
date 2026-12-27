---
id: T1971
title: Setup — Keep the current connection separate from a join attempt
status: done
owner: Setup network agent
area: apps
created: 2026-12-27
updated: 2026-12-27T06:08Z
parent: T497
---

## Goal

Use the network interface that landed with Kit 37 to show which parts of setup can already use it. Keep a join in progress, the current connection and Internet access separate. The user can still choose to continue offline.

Work only in a private sample with invented state. Keep every real network, service, password and setting untouched. Revisit the T1919 results with the Kit types.

## Done when

- [x] Exercise a stale reply, a lost reply, a new visit and offline continuation using the current Kit types. Report which answers can be recovered and which remain unknown.
- [x] Review the sample and give Kit or OS a small example for any gap that still blocks the page.

## Log

- 2026-12-27T06:03Z started: Try the Kit 37 network results with a private setup model and generated replies.
- 2026-12-27T06:04Z Read the Setup requirements, T1919 and Kit 37. A join of an open network reports whether the reply contained a profile ID. A join using a stored profile supplies no new password.
  - The model will keep that result separate from the current link, Internet status, whether the store survives a restart and the decision to continue offline.
- 2026-12-27T06:06Z The first four cases passed with Kit’s real state and join decoders and a fake transport. Two matching display names sent different bytes. A late reply changed neither the newer attempt nor the current link.
  - After a lost reply the next visit saw a saved profile but could not recover the earlier outcome. Four requests were sent to the fake, with no automatic repeat.
- 2026-12-27T06:08Z Two repeats of bash build/t1971/replay passed the scoped type check and eleven comparisons. Ten exercised visits with nine fake requests. One compared the T1919 reply fields directly.
  - A profile saved with isKept false expires at the next start even when isSaved is true. The future native field still needs the separate password_saved result.
  - Continuing offline retired both subscriptions. A fresh visit recovered only the explicit choice and read the current link independently. Both protected cases sent nothing.
  - Review notes and repeatable examples are in build/t1971. Live networking, disk progress, sign-in and UI remain untested.
- 2026-12-27T06:08Z I read the model and repeated the type check and all eleven comparisons. Nine simulated calls matched the chosen networks. A stale reply could not replace the latest attempt. A new visit kept the offline choice even when the machine came online.
  - I sent Kit the T1919 case for T1897 and T1825. Current calls accept no new password. When the native field supplies one, two replies with the same network ID can give different password_saved answers. No additional OS field needed.
- 2026-12-27T06:08Z checked: Exercise a stale reply, a lost reply, a new visit and offline continuation using the current Kit types. Report which answers can be recovered and which remain unknown.
- 2026-12-27T06:08Z checked: Review the sample and give Kit or OS a small example for any gap that still blocks the page.
- 2026-12-27T06:08Z done

## Result

Kit’s current connection reading and open or saved network joins worked with simulated replies. After a lost reply, read the link again and keep the earlier outcome unknown. A saved profile may expire at restart. Only the explicit choice to continue offline carried over in the sample. Live networking, setup persistence and sign-in remain separate work.
