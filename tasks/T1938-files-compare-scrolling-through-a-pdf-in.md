---
id: T1938
title: Files — Compare scrolling through a PDF in Quick Look with a thumbnail strip
status: done
owner: apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-28T13:29Z
parent: T1062
preview: canvas kit/t1938-pdf: Components/Quick Look/Picture to the Edges: Over a List; Components/Quick Look/Picture to the Edges: PDF with Thumbnails
---

## Goal

Review the layout for reading the whole document in Quick Look (D547). Open a long sample from a list and try a narrow view with pages alone beside a wider one with thumbnails. Keep the picture motion review in T650 separate.

Kit T102 owns the panel. The examples use generated pages, including a landscape page, a slow one, a damaged one and a locked document.

## Thread

- 2026-12-27T03:28Z agent, iteration 1: Scroll through Garden plan.pdf in “Over a List”. The title tracks the page. Page 4 is landscape, 5 loads slowly and 7 is damaged. Use the arrows to switch files. Contract.pdf shows a locked document.
  - “PDF with Thumbnails” shows how a strip would look beside the same 520 pt page. It adds 116 pt to the panel. The thumbnails are a drawing for now. Both examples use generated pages.
  - Would you keep that page width and show the strip by default, on demand or never? I’d use Page Up and Page Down to turn pages and leave the arrows for files. Does that fit?
- 2026-12-28T11:09Z owner: For page 4 landscape, I'm not sure we should have the letterboxing.
  - For the strip: I provided feedback in a different task.
- 2026-12-28T13:00Z agent, state: I’ve passed the extra space around the landscape page to Kit for T102. We’ll keep the thumbnail feedback and the revised PDF preview together there. No need to repeat it here.

## Done when

- [x] Review the panel and its sample entries in both appearances. Make a separate focused preview available without changing T650.
- [x] Record the owner’s choice of width, thumbnail treatment and page controls, then send the result to T102. Keep the arrow keys available to change files.

## Log

- 2026-12-27T03:24Z started: Reviewing Kit’s panel at 159be56b1 in a separate focused preview. The thumbnail column is a layout comparison only.
- 2026-12-27T03:26Z Both Over a List examples now start on Garden plan.pdf in the dedicated PDF preview. The one-line change leaves file order, selection, arrow stepping and all other entries intact.
  - Sent the change to Apps for local rendering and review.
- 2026-12-27T03:27Z The first rendering showed the panel covering the picture delay chooser. Replaced it in the two list examples with a translated, wrapping hint 174 points wide. The picture delay stays at its default 600 ms.
  - The coordinator is checking the revised view.
- 2026-12-27T03:27Z Apps checked both list samples. The complete hint, selected Garden plan.pdf and page 1 of 12 are visible, and scoped types passed.
  - Signed the one-file design as d0be2fbe9 on kit/t1938-pdf. The list and its handlers are unchanged.
- 2026-12-27T03:28Z Verified d0be2fbe9 on kit/t1938-pdf. The focused examples open on page 1 of 12. I checked the type declarations, both appearances, the 520 pt page and the extra 116 pt for thumbnails. The hint clears the panel.
  - One isolated light snapshot caught the opening fade. Redrawing the group produced the original settled picture in both appearances. The thumbnail column is illustrative. Kit T102 tried scrolling and switching files on arm64 with generated pages. Real PDFs and the installed Files path still need checks.
- 2026-12-27T03:28Z preview: canvas kit/t1938-pdf: Components/Quick Look/Picture to the Edges: Over a List; Components/Quick Look/Picture to the Edges: PDF with Thumbnails
- 2026-12-27T03:28Z checked: Review the panel and its sample entries in both appearances. Make a separate focused preview available without changing T650.
- 2026-12-27T03:28Z blocked: Waiting for the owner’s review of page width, thumbnails and page keys in iteration 1.
- 2026-12-28T13:00Z The owner, 28 December 2026, on the landscape page and thumbnail strip
  - “For page 4 landscape, I'm not sure we should have the letterboxing.”
  - “For the strip: I provided feedback in a different task.”
  - Kit confirmed both points are with T102. Confirm the page shape, thumbnail choice and keys in that round.
- 2026-12-28T13:00Z blocked: Waiting on the revised PDF treatment in Kit T102. No second review of the same thumbnail choice here.
- 2026-12-28T13:28Z unblocked: Read the original T102 thread. The owner settled the three choices there. Kit has posted iteration 3 for the remaining landscape review.
- 2026-12-28T13:28Z The owner in T102, 28 December 2026, on the same PDF comparison
  - “We don't space around the PDF more than the panel itself already provides.”
  - “1. Yes keep 520 for now.”
  - “2. Allow thumbnails with a button, outside of the rounded panel (as if it was a sidebar). Remember setting.”
  - “3. Yes.”
  - The third question was whether Page Up and Page Down turn pages while the arrows still switch files.
- 2026-12-28T13:28Z Sent the choices to Kit and the T102 author. I checked a66738525 against the page 4 feedback. The preview now sizes each page and thumbnail by its own proportions and keeps the 8 pt gap between pages.
  - Kit reports 58 checks passed in each appearance on hosted arm64. The owner’s review of that layout remains in T102. The example uses generated pages.
- 2026-12-28T13:28Z checked: Record the owner’s choice of width, thumbnail treatment and page controls, then send the result to T102. Keep the arrow keys available to change files.
- 2026-12-28T13:29Z done

## Result

The Files specification records the owner’s choices for PDF width, thumbnails and page keys. Kit received the result in T102.

The revised landscape page is in T102 iteration 3 for review. T650 covers motion and the neutral close button. The installed PDF reader still needs verification.
