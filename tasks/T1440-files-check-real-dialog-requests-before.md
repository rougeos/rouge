---
id: T1440
title: Files — Check real dialog requests before any window appears
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:28Z
parent: T659
---

## Goal

T935 exercised Kit’s native transport with a stand-in and T1333 exercised Files with a recording host. Check the real controller with the native transport before presentation. Use only the existing test fixture on a private test bus in an isolated Linux guest and generated folders.

Keep the dialog hidden. No access grant, selection confirmation, simulated approval, installation, or changes to the host or desktop services.

## Done when

- [x] Record how real requests reach the Files controller, which requests are waiting for presentation and how cancellation retires them. Include overlapping Open and Save if the fixture permits it.
- [x] Verify that closing one request keeps the other intact and the next request still arrives. Distinguish what required a stand-in. If the environment cannot run the fixture, give the first concrete gap and a runnable test handoff.

## Log

- 2026-12-24T12:23Z started
- 2026-12-24T12:24Z Using the direct Kit package fixture with its existing standIn.py service. It allows inspection of Alive, Close and Choose on a private bus without a presenter. The full desktop fixture also exercises grants, which are outside this check.
- 2026-12-24T12:26Z The first guest lacked dbus-daemon. The existing second arm64 guest has it. Both orders of overlapping Open and Save passed on a fresh isolated test bus there.
  - Alive and the Files controller agreed while both requests were preparing. Close removed just one. A new request reused its ID with a new window key. The other draft and listing survived.
- 2026-12-24T12:27Z Two arm64 runs agreed on 35 private bus calls. All 16 authorized Alive calls reached Files. Every live ID stayed in preparation. Nine choosers opened in memory and all nine retired.
  - Five Close calls and loss of the test service name aborted seven turns. Both local cancels returned canceled without descriptors. Duplicates were refused and a new Save arrived after the name returned.
  - The direct fixture supplies the portal caller. The older published native module matches the dialog code. Desktop routing, presentation, confirmation and grants remain outside this check. Replay with bash build/t1440/replay.
- 2026-12-24T12:27Z checked: Record how real requests reach the Files controller, which requests are waiting for presentation and how cancellation retires them. Include overlapping Open and Save if the fixture permits it.
- 2026-12-24T12:27Z checked: Verify that closing one request keeps the other intact and the next request still arrives. Distinguish what required a stand-in. If the environment cannot run the fixture, give the first concrete gap and a runnable test handoff.
- 2026-12-24T12:28Z I verified the frozen inputs and repeated the isolated Linux trial against c2f71e1e5 and the current candidate 9c03aea91. Both matched all 17 records with 35 calls, 16 status replies, nine accepted requests and no pending requests at the end.
  - The caller and session entry were fixtures. The transport, handler and folder cache were real. No chooser became visible.
- 2026-12-24T12:28Z done

## Result

Open and Save can overlap in either order. Cancel retired the intended request, preserved its neighbor and allowed another request with the same ID and a fresh window key. Recovery after the test caller left worked. A shown window, confirmation and the grant still need T659.
