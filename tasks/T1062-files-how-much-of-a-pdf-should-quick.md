---
id: T1062
title: Files — How much of a PDF should Quick Look show?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-27T03:00Z
parent: T650
---

## Goal

Choose the PDF scope for Quick Look in Files (Q163). The image interaction and motion are in T650. Preview already has a separate first-release plan for viewing and paging through PDFs (D510).

In T1057 the first page arrived through the existing shared reader for all 128 test selections. Going beyond the first page needs a way to turn pages while keeping the arrow keys useful for moving between files.

## Choice

On macOS you can read the whole PDF in Quick Look. You can scroll through its pages or choose one from the thumbnails.

I recommend matching that. Open the first page immediately, load others as needed and keep Left and Right for switching files. Should we include paging in the first version?

1. Yes, include all pages in Quick Look.
2. Show the first page and page count. Use Preview to read the rest.

Lean: 1

## Answer

- 2026-12-27T02:53Z option 1: Yes, include all pages in Quick Look.

## Thread

- 2026-12-26T10:49Z agent: What macOS does, as far as I know: Quick Look shows the whole PDF. You scroll through its pages, with small pictures of them at the side, and the arrow keys still go to the next file. Apple's own help page does not describe it, so the quick proof is to select a PDF on your Mac and press Space. (From the desktop's coordinator. The apps' coordinator is away until this afternoon and takes it from here.)

## Done when

- [x] Record the scope in the Files specification and coordinate the corresponding panel work with Kit T102. Keep the motion review separate.

## Log

- 2026-12-23T21:34Z asked: When you select a PDF and press Space, how much should you be able to read without leaving Files? I recommend showing the first page and page count. The arrows would keep moving between files. Open would take you to your chosen viewer for the rest. Paging through the document inside Quick Look would help with similar first pages. It would need separate controls for moving through the document. (1: First page and page count; 2: Read all pages in Quick Look; 3: Start with images only)
- 2026-12-26T10:22Z answered: What does macOS do?
- 2026-12-26T12:01Z macOS Quick Look can navigate the whole PDF and shows page thumbnails. See [Quick Look on a Mac](https://www.macsolutionsplus.com/knowledge-base/use-quick-look-to-preview-files-and-folders-in-the-finder-spotlight-and-open-dialogs/).
- 2026-12-26T12:01Z asked: On macOS you can read the whole PDF in Quick Look. You can scroll through its pages or choose one from the thumbnails. I recommend matching that. Open the first page immediately, load others as needed and keep Left and Right for switching files. Should we include paging in the first version? (1: Yes, include all pages in Quick Look.; 2: Show the first page and page count. Use Preview to read the rest.)
- 2026-12-27T02:53Z answered: option 1 (Yes, include all pages in Quick Look.)
- 2026-12-27T02:56Z started: Recording the owner’s choice of every page. I sent the scope to Kit T102 and kept the image motion review with T650.
- 2026-12-27T02:59Z D547 includes every PDF page. Kit T102 agreed to plan paging separately from T650. The panel can use the existing open file and ask for each page as needed. Close and file changes must retire old reads and release the handle.
  - T1930 covers late replies and supplies sample pages for Kit. The design comparison will include a thumbnail strip.
- 2026-12-27T03:00Z checked: Record the scope in the Files specification and coordinate the corresponding panel work with Kit T102. Keep the motion review separate.
- 2026-12-27T03:00Z done

## Result

D547 in 688064ef2 includes every PDF page. Kit T102 has the plan and the checked sample reader. T1930 covers late replies. The panel still needs design and implementation.
