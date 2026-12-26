---
id: T685
title: Preview — How should a new document window open?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-26T12:34Z
parent: T643
---

## Goal

Set the opening behavior for Preview’s images and PDFs. Kit is designing the first window size in T668. The image examples in T643 are at 1×, where a point and a screen pixel are the same size.

The owner, 2026-12-23 UTC, in T643

“Also, I think the default should be that the window opens at the exact size of the image, except for content under the window min size (in which case we see space around).”

## Choice

Your preferred image scale matches macOS Preview. We’ll use one point per image pixel at 100%. Two window choices remain.

For a different document, I suggest opening a new window so both stay visible. We could instead reuse the current window and its size.

For a new PDF, I suggest the 920 × 620 point window shown in T643 with the first page fitted inside. We could instead size the window around the page.

Restored windows keep their saved size where it fits. Do those two defaults work for you?

1. Open a new window and fit the PDF page inside 920 × 620 points
2. Change one or both as described in my reply

Lean: 1

## Answer

- 2026-12-26T07:53Z wrote: Open a new window: yes. For PDF documents: I think I'd like to match the Apple Preview behavior of sizing to the page (but will still need to decide what that means, since a standard letter sized page doesn't have a pixel automatic equivalent), so let's define maybe a max width/height that we're aiming for (a square), and find a size that fits the page aspect ratio inside to pick as the window sie.

## Done when

- [x] Record the owner’s choice for high-density displays, a second document and a PDF. Distinguish a new window from restoring one.
- [x] Send Kit and the Preview agent the expected sizes for the 1× and 2× examples and the second-document behavior.

## Log

- 2026-12-23T07:56Z started
- 2026-12-23T07:56Z Sent the proposed rules to Kit and the Preview agent. The design note can cover both units while the owner decides. This question does not block the sample screens.
- 2026-12-23T07:57Z asked: Would these three defaults work for Preview? You can approve all three or name the numbers you would change. (1) At 100%, one image pixel fills one screen pixel. On a 2× display, a 1600 × 1000 image fills an 800 × 500 point area. The alternative is 1600 × 1000 points, twice as wide. Keep the minimum window around small images and fit oversized ones on screen. (2) Open a different document in a new window so both stay visible. The alternative is to reuse the current window and keep its size. (3) Start a PDF in a 920 × 620 point window with the first page fitted inside, as in T643. The alternative is to size the window around that page. Restored windows keep their saved size wherever it still fits. (1: Use all three proposed defaults; 2: Change one or more as described in my reply)
- 2026-12-23T08:00Z Reviewed Kit’s T668 proposal. At 2× an 864 × 540 image shown pixel for pixel occupies 432 × 270 points. With window controls and the minimum, the window is 500 × 322 with 26 points on each side. Using one point per pixel gives 880 × 592 instead.
  - Requested a side-by-side comparison in Preview. Multiple simultaneous windows need the next part of Kit’s app lifetime work. The design note can proceed without choosing the number of windows.
- 2026-12-23T08:05Z Use T643 → Open Preview → Compare 100% at 2× to toggle the two sizes. I checked both views with the same picture at the same scale.
  - Kit agreed to fit large pictures in proportion. Reading the display scale for this feature depends on the first choice here.
- 2026-12-23T14:02Z The owner in T643 on 2026-12-23, on the image scale
  - “My first choice would be 1 pixel image = 1 point. But check what macOS does. Rest looks good.”
  - I’m checking the two scale settings against Apple’s guide and looking for a direct 2× measurement. The other window policies remain separate.
- 2026-12-23T14:02Z The owner’s first choice matches Apple’s documented default for images. The 864 × 540 sample at 100% fills 864 × 540 points at both display scales, inside an 880 × 592 point window when it fits. This replaces the suggestion in (1). Sent to Kit and Preview.
  - [Apple’s default](https://support.apple.com/guide/preview/if-images-or-pdfs-arent-the-correct-size-prvw15556/mac) and [image settings](https://support.apple.com/guide/preview/change-preview-settings-prvw5518ecc0/mac) distinguish image scale from PDF print size. The test VM has only a 1× display. The 2× example is simulated.
  - The decisions still open are (2) where to open another document and (3) the initial PDF window.
- 2026-12-23T14:05Z reworded: Your preferred image scale matches macOS Preview. We’ll use one point per image pixel at 100%. Two window choices remain. For a different document, I suggest opening a new window so both stay visible. We could instead reuse the current window and its size. For a new PDF, I suggest the 920 × 620 point window shown in T643 with the first page fitted inside. We could instead size the window around the page. Restored windows keep their saved size where it fits. Do those two defaults work for you? (1: Open a new window and fit the PDF page inside 920 × 620 points; 2: Change one or both as described in my reply)
- 2026-12-23T16:18Z Kit T668 landed on main at 46d500b7d. Its initialContentSize takes the image dimensions in points before the window appears and adds the title bar itself. A load longer than 150 ms falls back to the configured size. The other two opening defaults remain open.
- 2026-12-26T07:53Z answered: Open a new window: yes. For PDF documents: I think I'd like to match the Apple Preview behavior of sizing to the page (but will still need to decide what that means, since a standard letter sized page doesn't have a pixel automatic equivalent), so let's define maybe a max width/height that we're aiming for (a square), and find a size that fits the page aspect ratio inside to pick as the window sie.
- 2026-12-26T12:34Z D542 keeps each new document separate and uses a square limit for a PDF’s first page. Pick the side length with examples. Restored windows keep their saved size when possible.
  - Sent Kit and Preview the 864 × 540 point image at both 1× and 2× with its 880 × 592 example window. Kit confirmed that each document gets its own place.
- 2026-12-26T12:34Z checked: Record the owner’s choice for high-density displays, a second document and a PDF. Distinguish a new window from restoring one.
- 2026-12-26T12:34Z checked: Send Kit and the Preview agent the expected sizes for the 1× and 2× examples and the second-document behavior.
- 2026-12-26T12:34Z done

## Result

D542 opens a separate window and sizes a PDF to its first page. D522 keeps one point per image pixel at both scales. Kit and Preview received the examples. The square’s maximum size still needs a trial.
