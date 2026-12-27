---
id: T1930
title: Files — Check late Quick Look pages when the selection changes
status: done
owner: Files reader agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:05Z
parent: T1062
---

## Goal

Extend the T1057 first-page check to requests for later pages of a generated PDF. Check the existing shared reader for cancellation, replacing the document and requesting a different page before the older reply arrives.

Keep this a private replay. T102 owns the panel and T650 the image motion review.

## Done when

- [x] Demonstrate page identity, bounds and out-of-order results using the existing reader interface. Identify the current limit on retained work after closing.
- [x] Separate behavior checked with the reader from simulated responses. Give Kit any missing capability with a small reproducible case.

## Log

- 2026-12-27T02:57Z started: Checking the shared PDF reader with generated pages, including a change of file and late requests. This replay has no window.
- 2026-12-27T02:58Z The current Quick Look hook declines PDF before opening. T1057 applied a private change to request page one. I will use the current reader, which has changed since then.
  - T1057’s temporary Linux decoder packages were removed. The guest check did not respond within 20 seconds. I will check the JS reader with controlled helper output and provide a separate generated stand-in for T102.
- 2026-12-27T03:00Z The separate T102 sample in build/t1930/samplePages.ts passed the small replay. It has 12 numbered pages, page 4 landscape and page 7 damaged. The extra item returns locked.
  - Page 5 took 1,302 ms or canceled in 16 ms. The test host saw 11 distinct images and none remained after release. This was simulated output. I sent the file and T1010 fixture locations to the Apps coordinator.
- 2026-12-27T03:00Z I repeated the T102 sample replay. Page five took 1,301 ms or canceled in 18 ms. The test host held no image after release. Kit T102 has the sample and the one and 24 page Linux inputs.
- 2026-12-27T03:02Z The Linux guest responded on retry. Neither the installed picture helper nor the previous Poppler tools are available there. The Mac reader returns unsupported without a helper. I am testing the shared reader through its existing test entry point using generated replies.
- 2026-12-27T03:02Z The unchanged JS reader checked protocol replies for T1057’s 24-page file through readWith. It accepted pages 1 (default), 2 and 24, rejected 0 and 1.5, reported noSuchPage with 24 pages for page 25 and rejected a mismatched reply before pixel registration. The helper supplied tiny markers in place of decoded pixels.
- 2026-12-27T03:03Z The shipping hook declined a PDF before opening. In a private PDF trial, requesting page 3 while the answer for page 2 was held caused no second read with the same item ID. Page 2 then reached the hook for page 3.
  - With an item and page key, only page 5 appeared after a delayed 4. Renaming a one-page document over the same name gave a new row and ID. Only the replacement appeared after a delayed 6 of 24.
- 2026-12-27T03:03Z Closing during an active fixture helper request canceled it in 5 ms. Three artificial holds after the reader returned retained three handles and three images at close. Each pair was released when its promise settled.
  - The replay ended with all 9 files closed and all 11 images released. The helper deadline of 15 seconds covers a started helper only. It does not bound those artificial holds. I sent the example to the coordinator for Kit.
- 2026-12-27T03:03Z checked: Demonstrate page identity, bounds and out-of-order results using the existing reader interface. Identify the current limit on retained work after closing.
- 2026-12-27T03:04Z Two simultaneous readWith calls on the same open file finished in reverse order, page 22 then 21. Each carried the correct page and count. The caller chooses the latest request.
  - The final run closed all 9 Files handles and released all 13 images including these two. The native caller controls concurrency. The four-helper queue applies only to Flatpak. The private steps, limits and separate sample are in build/t1930/README.md and final.log.
- 2026-12-27T03:04Z checked: Separate behavior checked with the reader from simulated responses. Give Kit any missing capability with a small reproducible case.
- 2026-12-27T03:05Z I repeated the private replay with two reads on the same handle. Page 22 arrived before 21 and both matched. All 9 files and 13 images were released. I sent the stale-page example to Kit.
  - I read the new T102 page reader at 865172727. It checks the reply’s page, keeps locked and missing-page results, and awaits each read before starting another.
- 2026-12-27T03:05Z done

## Result

The original picture hook refuses PDFs. Giving the trial only a file key let page 2 appear for page 3. Using file and page together fixed the replay. Kit has the sample and the results.
Real JavaScript reader, file handles, watch and cancellation with controlled helper replies. Native decoding and the panel are separate T102 work.
