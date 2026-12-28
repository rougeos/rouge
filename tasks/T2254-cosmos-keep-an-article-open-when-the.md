---
id: T2254
title: Cosmos — Keep an article open when the controls move
status: done
owner: apps-cosmos-layout
area: apps
created: 2026-12-28
updated: 2026-12-28T00:23Z
parent: T503
---

## Goal

Try the same two local articles as T2253 with the public Kit component on Linux. Change the space around one mounted page the way Cosmos will when tabs move or the address field gives way to the palette. Test whether a link and its history survive.

Keep this independent of the open design round. Use a temporary technical fixture on a hosted runner. Leave both app previews and their checks alone.

## Done when

- [x] Exercise all four arrangements. Record the view dimensions and the current title, address and history while the page moves or resizes.
- [x] Follow the link and use Back and Forward across those changes. Compare the requests to the unchanged view. Record any reload, lost state or limitation with Kit.

## Log

- 2026-12-28T00:12Z started
- 2026-12-28T00:13Z T2253 logged one request per article, with no further article request on Back. The follow-up will count requests around each move separately from navigation and keep the first-frame count in the parent.
- 2026-12-28T00:14Z Prepared four spacer arrangements around a single fixed-source WebView. The test reads eleven settled positions and checks six moves for new requests. The link is clicked in its new location, followed by Back, Forward and Back across further moves.
  - Shell, TSX and Python syntax, both article inputs and the source paths on f3d466dcd passed the local checks. The hosted result is still needed.
- 2026-12-28T00:14Z I checked the six layout changes, the actual page dimensions to expect and the link after relocation. Started hosted arm64 run 52193434581 on f3d466dcd0, with the same native module from 52191132108 as T2253. The fixture changes only the room around the live page.
- 2026-12-28T00:14Z blocked: Waiting for hosted Linux run 52193434581. Compare the six moves, the three deliberate history traversals and the two article requests with T2253.
- 2026-12-28T00:19Z Still waiting for the hosted result after four minutes. T2253 used 46 seconds for setup and 317 seconds for the command. The first run gives a comparison of two article requests and none for Back.
- 2026-12-28T00:23Z unblocked
- 2026-12-28T00:23Z Hosted Linux arm64 run 52193434581 passed. All eleven readings reported one first frame. The article stayed open at 608 × 224, 424 × 320, 608 × 272 and 424 × 272. All six moves kept the same address and history with no requests.
  - The link worked after relocation. Back, Forward and Back returned the correct title, address and history each time. The server saw exactly the two initial article requests. Preparation took 58 seconds and the command 344 seconds. The same permission warnings appeared during session cleanup as in T2253.
- 2026-12-28T00:23Z checked: Exercise all four arrangements. Record the view dimensions and the current title, address and history while the page moves or resizes.
- 2026-12-28T00:23Z checked: Follow the link and use Back and Forward across those changes. Compare the requests to the unchanged view. Record any reload, lost state or limitation with Kit.
- 2026-12-28T00:23Z done

## Result

One live page on Linux arm64 retained its history through all four arrangements. The link worked after the view moved. Back, Forward and Back needed no further requests. T503 tracks the actual browser and its platform checks.
