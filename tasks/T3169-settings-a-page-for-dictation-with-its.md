---
id: T3169
title: Settings: a page for dictation, with its model
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:53Z
parent: T3167
---

## Goal

Dictation (D146) needs a place in Settings: to turn it on, to get its model, and to see how far the download is.

The list of models and their states comes from the system’s models service (T3166). The desktop’s pill (T3167) only says a sentence and has a button that opens this page.

The page follows the owner’s rules for Settings: few words, few font sizes, the whole window in the preview.

It is designed once the pill’s design is settled and the interface of the models service is fixed.

## Done when

- [ ] The owner has judged the page in Open Preview, in the whole Settings window with the way there
- [ ] Each state of the model can be read and acted on: none yet, waiting and why, downloading, failed and why, installed, an update
- [ ] The page works against the models service on an installed image, on a computer that can run the model and on one that cannot

## Log

- 2027-01-02T00:52Z Kit agrees: the pill’s button opens this page by a Settings link, and the page asks the server what can be had (Check). Whether that happens on opening or when dictation is turned on goes with the interface (T3166).
- 2027-01-02T00:53Z The interface has what the page needs, by OS’s draft (T3166):
  - The model, its size and whether this computer can use it are known without asking a server. The server is asked when the person turns dictation on, never because the page was opened.
  - If a newer version is found then, the page shows the new size before the person’s yes.
  - A model has a name to show. Waiting for room says how much is needed.
  - Why it failed: not_signed, not_whole, server, disk, internal. Why it was withdrawn: security, wrong_results, license.
  - Remove and going back to the version before are offered only to those who may.
  - The installed model goes on working during an update. One that was withdrawn stops at once, and the page says why.
