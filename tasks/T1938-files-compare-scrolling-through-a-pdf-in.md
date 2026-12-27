---
id: T1938
title: Files — Compare scrolling through a PDF in Quick Look with a thumbnail strip
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T03:28Z
blocked: Waiting for the owner’s review of page width, thumbnails and page keys in iteration 1.
waiting: the owner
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

## Done when

- [x] Review the panel and its sample entries in both appearances. Make a separate focused preview available without changing T650.
- [ ] Record the owner’s choice of width, thumbnail treatment and page controls, then send the result to T102. Keep the arrow keys available to change files.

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
