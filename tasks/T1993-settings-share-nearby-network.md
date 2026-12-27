---
id: T1993
title: Settings — Share nearby network observations with setup
status: done
owner: Settings reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T07:20Z
parent: T498
---

## Goal

Use Kit’s fake network service to check what two visible readers cost and what remains after each closes. Compare the current connection with nearby results when a reader returns.

Keep the comparison private. Use generated data only. Do not open a real network, send credentials or log network names.

## Done when

- [x] Check the two close orders, retaining a reader for the current connection alone and reopening after a change. Count observations and remaining work.
- [x] Repeat the comparison, check which behavior the public interface guarantees and report any missing capability to Kit.

## Log

- 2026-12-27T07:16Z started: Measure how two readers share the public Kit fake with generated data, then close in either order and reopen with new state.
- 2026-12-27T07:18Z Kit exposes a state observer and a separate nearby subscription. Count state starts and disposals on one shared client, and count requests and active subscriptions at the public fake.
- 2026-12-27T07:18Z Both close orders passed with the real Kit hooks and one fake client. Two list readers shared one Look and one state observer.
  - The survivor received the next list and connection. Hiding its list ended Look while state changes still arrived. Reopening kept that changed connection and waited for fresh rows.
- 2026-12-27T07:19Z checked: Check the two close orders, retaining a reader for the current connection alone and reopening after a change. Count observations and remaining work.
- 2026-12-27T07:19Z The repeated trial also checked state updates to both readers. Per close order, 2 state observations and 5 list subscriptions all ended. Three Look calls served the initial lists and two returns, with none active after final close.
  - Run bash build/t1993/replay. The counts cover one client and the public fake in one process. They say nothing about physical scans or sharing across processes.
- 2026-12-27T07:20Z I repeated both close orders and compared the counts with Kit’s NearbySource contract and implementation. Both matched. With only the connection visible, there was one state observer and no nearby request. Closing all readers released the observer too.
- 2026-12-27T07:20Z checked: Repeat the comparison, check which behavior the public interface guarantees and report any missing capability to Kit.
- 2026-12-27T07:20Z done

## Result

Two readers of one client shared one nearby request until the last list closed. Returning to a list waited for fresh rows. No extra Kit capability is needed for that case.
The comparison used real hooks and a local fake. Separate processes and physical scans remain unmeasured.
