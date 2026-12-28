---
id: T2273
title: Cosmos — Follow the article link and go Back on Linux x86_64
status: done
owner: apps-cosmos-platforms
area: apps
created: 2026-12-28
updated: 2026-12-28T01:46Z
parent: T503
---

## Goal

Repeat the T2253 article visit on Linux x86_64 through the public WebView. Keep the same commit f3d466dcd, pinned engine and local pages for comparison with Linux arm64.

Use one focused hosted check. The coordinator handles the dispatch. Leave the design branches and the app unchanged.

## Done when

- [x] Confirm the architecture, checkout, public view and local server. Compare title, address and both history directions initially, after the link and after Back. Record any preparation failure separately.
- [x] Report the result and compare it with T2253. Identify what remains for a browser running on an installed system.

## Log

- 2026-12-28T01:39Z started: Reviewing the unchanged article fixture, its Linux platform assumptions and the arm64 evidence. Coordinator owns dispatch and supplies the local log.
- 2026-12-28T01:39Z Confirmed the branch still points to f3d466dcd and read the unchanged T2253 fixture. Hosted x86_64 job 52203748651 started with matching Kit run 52191132108 as the source of the modules. No app or preview changed.
- 2026-12-28T01:39Z The script checks the exact commit and prints the architecture. The pin selects linux64 for x86_64 and linuxarm64 for arm64. The matching module must be from the target architecture.
  - Arm64 job 52192225822 fetched each local article once, then returned to the islands with only Forward enabled. The first frame flag applies to the view as a whole.
  - The coordinator dispatched x86_64 job 52203748651 with the same module source run 52191132108.
- 2026-12-28T01:40Z Traced the Back button through WebViewHandle.back, the native host, Do::Back and the CEF call go_back(). The fixture compares both history flags and the complete address and title after loading.
  - The server records accepted article requests. Repeated requests would be visible but would not fail the fixture.
- 2026-12-28T01:40Z blocked: Awaiting the coordinator’s local x86_64 log for 52203748651. The arm64 comparison and source trace are ready.
- 2026-12-28T01:43Z Waiting four minutes for the hosted log. The original arm64 check took 46 seconds to prepare and 317 seconds for the command. Preparation time is separate from the three observed page states.
- 2026-12-28T01:45Z unblocked: The coordinator supplied the retained x86_64 log for independent review.
- 2026-12-28T01:45Z Read the x86_64 output and both saved job records. Both exited 0 on f3d466dcd with the matching module for each architecture from 52191132108. Setup took 72 seconds and the command 198 seconds on x86_64.
  - All accepted requests and all PASS lines match after substituting the loopback port. The outer islands had neither direction. A winter crossing had only Back. Back restored the first URL and title with only Forward.
  - Each local article was requested once. Both runs reported 12 permission warnings during session cleanup after the result.
- 2026-12-28T01:45Z checked: Confirm the architecture, checkout, public view and local server. Compare title, address and both history directions initially, after the link and after Back. Record any preparation failure separately.
- 2026-12-28T01:45Z Sent Apps the comparison for T503. The single mounted WebView now has real link and Back evidence on both Linux architectures. The layout, two-view and draft trials remain arm64 only.
  - Still needed after review are launch from a clean installation, the actual Cosmos controls, engine delivery and sandbox checks. No installed app, profile or page-lifetime result follows from this run.
- 2026-12-28T01:45Z checked: Report the result and compare it with T2253. Identify what remains for a browser running on an installed system.
- 2026-12-28T01:46Z Reviewed both logs and the hosted job records. All article requests and settled states match after allowing for the local port. Updated the platform evidence in spec 17 and the Apps plan.
- 2026-12-28T01:46Z done

## Result

The link and Back gave the same titles, addresses and available directions on x86_64 and arm64. Both jobs exited successfully. Cleanup warned about unreadable processes on both hosts.
