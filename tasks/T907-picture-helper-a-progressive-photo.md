---
id: T907
title: Picture helper: a progressive photo without the passes that are not shown
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-30T14:39Z
parent: T675
---

## Goal

A progressive JPEG opens in Quick Look about as fast as a usual one.

Measured on the lab PC on 2026-12-23 (T102): a photo of 24 megapixels takes 91 ms, and the same one saved as progressive 236 to 242 ms. The helper already decodes to a reduced size, so that is not the missing piece.

A progressive file holds the picture in passes, coarse first. For an eighth of each side only the first kind of pass is used (one value for each block), yet all of them are read. Quick Look's panel at scale 1, and every thumbnail of a large photo, are this case.

The idea: before the decoder sees the file, leave out the passes that the asked size cannot use. It is a small walk over the file's markers, inside the sandbox.

To find out first: libjpeg-turbo smooths a picture whose finer passes are missing, and may then change the values themselves. The result has to look the same as today's.

## Done when

- [x] At an eighth of each side, a progressive photo of 24 megapixels takes less than 100 ms on the lab PC
- [x] The picture differs from today's by no more than a person can see: the largest difference is measured and written down
- [x] Files cut short and files with thousands of passes end as they do today

## Log

- 2026-12-23T16:34Z OS coordinator: measured on the lab PC for Quick Look's size (1040 by 650, scale 2), middle of 12:
  - A progressive photo of 12 megapixels takes 100 ms where the same photo stored the ordinary way takes 41; one of 48 megapixels takes 325 where the ordinary one takes 100.
  - The size alone is known after 4 to 8 ms, also when asked beside the picture, which it slows by 1 to 3 ms. So Preview asks for both at once (T912), and the helper needs no new option.
- 2026-12-29T23:25Z started
- 2026-12-29T23:34Z Built on base/progressive: at an eighth of each side, the passes an eighth does not use are left out; same pixels to the last bit.
  - Build machine (aarch64), 24 MP, whole request: progressive 338 ms before, 73 ms after (usual 126 ms). A quarter and a half are unchanged. Not yet measured on the test PC.
- 2026-12-29T23:35Z Read by the coordinator line by line, and accepted for image 31. A generated photo of 24 megapixels, saved as progressive, takes 73 ms at an eighth in place of 338 ms, with the same pixels to the last bit.
  - Nothing changes at a quarter and a half: there every pass is needed.
  - Left: the time on the test PC, and the tests on x86_64, which run when the image is built.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T04:53Z assigned: os-coordinator
- 2026-12-30T04:53Z In image 31, whose full run goes since 04:35Z. Nobody works on it meanwhile.
- 2026-12-30T14:38Z checked: At an eighth of each side, a progressive photo of 24 megapixels takes less than 100 ms on the lab PC
- 2026-12-30T14:39Z checked: The picture differs from today's by no more than a person can see: the largest difference is measured and written down
- 2026-12-30T14:39Z checked: Files cut short and files with thousands of passes end as they do today
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392). On the test PC a progressive photo of 24 megapixels takes 60 ms at an eighth (middle of 12), before 236 to 242 ms, with the same pixels.
