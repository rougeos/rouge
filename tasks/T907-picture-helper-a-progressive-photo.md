---
id: T907
title: Picture helper: a progressive photo without the passes that are not shown
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T16:34Z
parent: T675
---

## Goal

A progressive JPEG opens in Quick Look about as fast as a usual one.

Measured on the lab PC on 2026-12-23 (T102): a photo of 24 megapixels takes 91 ms, and the same one saved as progressive 236 to 242 ms. The helper already decodes to a reduced size, so that is not the missing piece.

A progressive file holds the picture in passes, coarse first. For an eighth of each side only the first kind of pass is used (one value for each block), yet all of them are read. Quick Look's panel at scale 1, and every thumbnail of a large photo, are this case.

The idea: before the decoder sees the file, leave out the passes that the asked size cannot use. It is a small walk over the file's markers, inside the sandbox.

To find out first: libjpeg-turbo smooths a picture whose finer passes are missing, and may then change the values themselves. The result has to look the same as today's.

## Done when

- [ ] At an eighth of each side, a progressive photo of 24 megapixels takes less than 100 ms on the lab PC
- [ ] The picture differs from today's by no more than a person can see: the largest difference is measured and written down
- [ ] Files cut short and files with thousands of passes end as they do today

## Log

- 2026-12-23T16:34Z OS coordinator: measured on the lab PC for Quick Look's size (1040 by 650, scale 2), middle of 12:
  - A progressive photo of 12 megapixels takes 100 ms where the same photo stored the ordinary way takes 41; one of 48 megapixels takes 325 where the ordinary one takes 100.
  - The size alone is known after 4 to 8 ms, also when asked beside the picture, which it slows by 1 to 3 ms. So Preview asks for both at once (T912), and the helper needs no new option.
