---
id: T2049
title: Preview — Lose an external document while a picture is loading
status: done
owner: apps-disk-preview
area: apps
created: 2026-12-27
updated: 2026-12-27T12:27Z
parent: T2031
---

## Goal

Follow a picture from Files into Preview when the disk is removed during a read. A new connection can present a file with the same name.

Use generated data to check how the existing viewer treats a lost document and a late result. Keep another document open throughout.

## Done when

- [x] Trace the current document reference and read lifetime. Reproduce loss during a read and a retry or resize with a replacement at the same name.
- [x] Check whether an old read can update a newly opened picture, when the old reference is released and whether the other window stays usable. Separate simulated results from what needs the installed portal.

## Log

- 2026-12-27T12:22Z started: Tracing document identity and outstanding reads from Files through Preview. I will replay two views with generated data and delayed completions.
- 2026-12-27T12:23Z Following a document from Files to Preview. A pending decoder keeps its file open until it returns.
- 2026-12-27T12:24Z The real Files and Preview hooks ran against generated data and a controlled host. A simulated read error discarded the decoded picture.
  - The comparison showed that a picture needs to stay tied to its volume opening. Otherwise Preview could display another picture.
  - Closing the viewer canceled the old read. Its descriptor stayed open until completion, then its pixels were released once. The new picture and a resized peer both completed first.
- 2026-12-27T12:24Z checked: Trace the current document reference and read lifetime. Reproduce loss during a read and a retry or resize with a replacement at the same name.
- 2026-12-27T12:25Z One stalled read plus its pending resize occupied both shared slots. The other picture stayed available, but its requested enlargement waited until the canceled decoder returned.
  - The private trial rejected reads from an expired opening. Retiring only the affected viewer let the other picture and a fresh Open finish first.
- 2026-12-27T12:26Z Repeating with the reader from c6734c28a let the peer finish resizing while the first decoder was still held. On ff8fd0e96 it waited. Both readers kept the late result out of the fresh view.
  - Each run closed 19 descriptors and released 16 pictures exactly once. The other window displayed its picture at five sizes.
  - Check on the installed system that a grant for a file on an external disk ends when the volume closes. T844 still covers read-only grants on both routes.
- 2026-12-27T12:26Z Replay both readers with python3 -B build/t2049/replay. The private trial substitutes for the portal, decoder and native host. It made no product or design change.
- 2026-12-27T12:26Z checked: Check whether an old read can update a newly opened picture, when the old reference is released and whether the other window stays usable. Separate simulated results from what needs the installed portal.
- 2026-12-27T12:27Z Reviewed the controlled host and reran both readers. Each closed 19 files and released all 16 decoded pictures exactly once. A late result did not change the newly opened picture.
  - With the T2019 change the second viewer finished resizing while the canceled read in the first was still waiting.
- 2026-12-27T12:27Z done

## Result

In the trial, a picture stayed with its volume opening. An expired selection could no longer supply a picture. Closing a viewer canceled its request and the file closed when decoding ended.

OS T2034 and Kit T2035 will check that a grant for a file on an external disk ends when the volume closes. The installed viewer and its read-only access still need T844.
