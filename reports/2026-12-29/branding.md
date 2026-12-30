---
date: 2026-12-29
area: branding
coordinator: branding-coordinator
---

# Branding, 2026-12-29

## In short

The homepage thread has two openings to compare. One shows how you can give an assistant a job and keep working. The other follows your setup from one computer to another. The Cosmos thread has a factual rewrite that separates what you can try from what is planned.

All five web previews opened from their task routes in off-screen checks. Their designs are unchanged.

## Landed on main

- The website footer and preview tool now reflect the licensing decision in D477 (T2567). The footer links to the exceptions for Kit and the service interfaces.
- The site and preview runtime now use their own Yarn lockfiles. CI rejects installation warnings and checks formatting, lint and types. Vitest runs the six recovery-code tests (T2697).
- Updated Inter and Node type declarations (T2705). A clean build passed on the Mac. I checked six rendered views of the home, recovery help, search and D567 at widths from 390 to 1280 pixels. No public deployment took place.

## In progress

The Flatport coordinator reported the catalog, pricing details and wordmark alignment live (T2372, T2579, T2582). The redesign is in review. Share images wait until it lands (T2590).

## Decided

The owner chose vendored Yarn 4.19.0 with exact versions and a 24-hour minimum release age, plus Vite+ for Node management, checks and TypeScript tests (D567).

## Waiting on the owner

- T1956 covers whether and when to approach Epic. No message has gone out.
- T1675 covers feature name translation and the name for focused agent work.
- The decision archive (T1669), guide (T1649), audience pages (T1665) and feature icons (T2374) remain open.
- The homepage story (T1645) and Cosmos wording (T1663) come before more layout work.
- The Flatport coordinator has the trailer selection (T2581) and storefront review (T2677).

## Problems and bottlenecks

On a clean checkout, installing the website took 25 seconds. Vite took another 64 seconds to serve its first page. The existing two-minute allowance covered it. The five design previews took 31 to 39 seconds each for their first Vite response.

A separate 60-second limit in the test cut off the second launch. I gave both test launches the full window deadline plus time to install dependencies. The rerun passed on main, including cleanup after a forced exit.

Cloudflare’s new plugin dropped support for the current Wrangler configuration. I kept 1.72.4, the latest compatible release. Electron 45.8.3 was less than a day old, so the preview stays on 45.8.2.

## Next

Once the owner approves a story, use it to revise the homepage. Keep the whole desktop visible, give the opening text more room and show why someone would choose the system. Adapt the approved Cosmos text to the preferred layout.
