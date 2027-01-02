---
id: T3169
title: Settings: a page for dictation, with its model
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T00:52Z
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
