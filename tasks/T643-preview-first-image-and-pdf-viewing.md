---
id: T643
title: Preview — First image and PDF viewing window
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T06:34Z
waiting: the owner
parent: T103
preview: canvas kit/t643-preview-window: View an image; Read a PDF
---

## Goal

Show a local picture and a multipage PDF in the second first-party app. The initial design uses sample content and ordinary Kit controls for zoom, fit and page navigation.

Keep the viewing path useful whatever the editing decision in T103. Reuse the image work with Files and Quick Look. Take new storage, decoding and delivery choices to the owner.

## Thread

- 2026-12-23T06:28Z agent, iteration 1: Preview has two sample windows. View an image opens a coastal illustration. Read a PDF shows a three-page print proof.
  - Try Actual Size, zoom in and out, then use the corners button to fit the whole picture. The arrows beside the PDF title turn pages.
  - With the document focused, ⌘+ and ⌘− zoom, ⌘1 shows actual size, ⌘0 fits, and Page Up or Page Down turns pages.
  - These are sample pages only. Opening your files will come later.
  - your turn: How do the toolbar, page controls and space around the picture feel?

## Done when

- [x] Identify what Kit and OS can already display and what is missing for safe image and PDF viewing.
- [ ] Review a focused design with the owner using sample content.
- [ ] Verify opening real local images and PDFs from a clean install on both architectures, including an unreadable item.

## Log

- 2026-12-23T06:17Z Asked Kit and OS which image and PDF capabilities are already present. T103 covers editing scope. Viewing can proceed independently.
- 2026-12-23T06:18Z OS confirmed existing PDF tools and added page rendering to T640. The first window design can use a sample page. The shared decoder interface still needs review.
- 2026-12-23T06:19Z Kit Image can already draw a sample picture from bytes, preserve its aspect ratio and report size and load errors. A real document still needs the shared confined decoder.
  - Use a known sample for the design. Do not assume support for decoding arbitrary PDFs inside the viewer.
- 2026-12-23T06:20Z started: Draft the viewing window with trusted sample content while the shared decoder is under review.
- 2026-12-23T06:22Z Kit Image accepts bytes and reports size or a load failure. Kit can pan in both directions. The OS image has PDF rendering tools, with confinement still under review in T640.
  - The first round uses trusted canvas data only. The new Preview package installed offline using Kit’s existing workspace packages.
- 2026-12-23T06:22Z checked: Identify what Kit and OS can already display and what is missing for safe image and PDF viewing.
- 2026-12-23T06:25Z The window now has page navigation, zoom steps, actual size and fit. The focused document claims its shortcuts before the canvas handles them.
  - The sample PDF will be a three-page print proof. Both entries use the same Kit Image viewer.
- 2026-12-23T06:26Z The app type check passed. Both sample windows rendered in light and dark. Reviewing the page crops, print numbering and magnification before the first design round.
- 2026-12-23T06:26Z Kit confirmed a shared decoded picture for a whole view or a table row is being designed in T642. Real PDF parsing will stay out of the app process. T640 covers how to supply those pixels.
- 2026-12-23T06:28Z Adjusted the artwork crop and folio on each page. Zoom now keeps a panned area in view, with new PDF pages starting at the top.
  - The app type check and both offscreen appearances passed again. Sent the image and document renders to the Apps coordinator for review.
- 2026-12-23T06:28Z blocked: Waiting for the Apps coordinator to review the first two designs before registration.
- 2026-12-23T06:28Z unblocked: The Apps coordinator reviewed both designs, including page two at actual size and page three at fit.
- 2026-12-23T06:28Z preview: canvas kit/t643-preview-window: View an image; Read a PDF
- 2026-12-23T06:29Z Reviewed the light image window, the dark PDF window, page two at actual size and the final page fitted to the window. Both entries are in the first design round.
  - These samples use artwork supplied by the app. T640 and T642 still cover opening real documents.
- 2026-12-23T06:32Z T650 in Files and Kit T102 take priority over further viewer work. Keep the sample windows available for feedback and share useful artwork and page samples for Quick Look.
- 2026-12-23T06:34Z Shared the original canvas image and three pages with the Files actions agent for T650. Keep the standalone designs available and hold expansion while Quick Look takes priority.
