---
id: T2183
title: Cosmos — Keep a site question with its tab during a profile swipe
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:06Z
parent: T503
---

## Goal

The same site is open in two profiles. One tab asks a question as the person starts switching profiles. Work through which page and profile the person sees and which question remains relevant. Compare a cancelled swipe with a completed one, then return to the first profile.

Use the proposed WebView interface and D255 for a design walkthrough. Cover both tab positions and both address controls. Keep the current preview unchanged. No live requests or decisions on remembering answers.

## Done when

- [x] Describe the sequence for a cancelled swipe, a completed switch and returning to the original tab. Show what happens if the tab navigates, closes or is replaced while away.
- [x] Distinguish what the app can show using the current proposal from what needs Kit. Include a minimal example for each missing event or identity. Keep open product choices explicit.

## Log

- 2026-12-27T20:04Z started
- 2026-12-27T20:04Z I am tracing the sample tab and profile controls against the proposed WebView events, using one generated site open twice. The preview stays unchanged.
- 2026-12-27T20:05Z In c96a871e2, both profiles already contain Last light as tab 2. Personal pins it and Studio links it to a Favorite. The title, address and number can all match at once.
  - The proposal keeps a page with its own profile across layout changes. Its question still needs a lifetime when the same page loads another document or the site withdraws the request.
- 2026-12-27T20:06Z The walkthrough covers the four layout combinations. A cancelled swipe leaves Personal selected. Studio has its own question after a completed switch. On return, consult the live page and drop the old question on document replacement or closure.
  - An address draft can clear on blur. The palette closes before its profile command runs. Neither a draft nor a Favorite identifies the requesting site.
- 2026-12-27T20:06Z checked: Describe the sequence for a cancelled swipe, a completed switch and returning to the original tab. Show what happens if the tab navigates, closes or is replaced while away.
- 2026-12-27T20:06Z The WebView proposal already gives each page a fixed profile and supplies the question’s origin, committed visits and one close event. Kit still needs to specify how the old request expires on reload or withdrawal and how a late press is rejected if an identical request replaces it. T2061 covers swipe completion and cancellation.
  - This was a paper exercise only. Intervention on switching and remembering answers remain open. The preview is unchanged.
- 2026-12-27T20:06Z checked: Distinguish what the app can show using the current proposal from what needs Kit. Include a minimal example for each missing event or identity. Keep open product choices explicit.
- 2026-12-27T20:06Z I checked the two Last light entries in the sample and the question handling described in Kit’s 2217e52be branch. The engine protocol associates question numbers with pages. A title, tab number and address alone could describe either profile.
  - Asked Kit in T2184 how the component reports a withdrawn request or a new document at the same address. The design walkthrough leaves the current window unchanged.
- 2026-12-27T20:06Z done

## Result

A cancelled swipe leaves the original page selected. On returning after a completed switch, consult that page’s current question. A saved address or the text being edited does not identify the requester.
T2184 covers the component behavior needed when a question expires. No live request or gesture was exercised.
