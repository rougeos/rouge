---
id: T1062
title: Files — How much of a PDF should Quick Look show?
status: queued
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T21:34Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T650
---

## Goal

Choose the PDF scope for Quick Look in Files (Q163). The image interaction and motion are in T650. Preview already has a separate first-release plan for viewing and paging through PDFs (D510).

In T1057 the first page arrived through the existing shared reader for all 128 test selections. Going beyond the first page needs a way to turn pages while keeping the arrow keys useful for moving between files.

## Choice

When you select a PDF and press Space, how much should you be able to read without leaving Files?

I recommend showing the first page and page count. The arrows would keep moving between files. Open would take you to your chosen viewer for the rest.

Paging through the document inside Quick Look would help with similar first pages. It would need separate controls for moving through the document.

1. First page and page count
2. Read all pages in Quick Look
3. Start with images only

Lean: 1

## Done when

- [ ] Record the scope in the Files specification and coordinate the corresponding panel work with Kit T102. Keep the motion review separate.

## Log

- 2026-12-23T21:34Z asked: When you select a PDF and press Space, how much should you be able to read without leaving Files? I recommend showing the first page and page count. The arrows would keep moving between files. Open would take you to your chosen viewer for the rest. Paging through the document inside Quick Look would help with similar first pages. It would need separate controls for moving through the document. (1: First page and page count; 2: Read all pages in Quick Look; 3: Start with images only)
