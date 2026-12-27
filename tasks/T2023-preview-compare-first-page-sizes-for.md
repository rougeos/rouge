---
id: T2023
title: Preview — Compare first-page sizes for portrait and landscape PDFs
status: done
owner: Preview document agent
area: apps
created: 2026-12-27
updated: 2026-12-27T10:13Z
parent: T103
---

## Goal

D542 calls for a new PDF window to fit its first page inside a square limit. Compare possible side lengths on paper and trace what the current reader and window host know before a window appears.

Use generated page dimensions and the existing Preview layout. Leave the final size and the visual comparison with the owner. Keep the running T643 design, the app package and the installed system unchanged.

## Done when

- [x] Trace the first available page dimensions and handoff to Kit. Identify what a PDF can tell the window while loading, after it appears and when turning a page.
- [x] Compare at least two limits with portrait and landscape pages. Include the existing gutters, toolbar, minimum window and a small work area. Distinguish display points from decode pixels.
- [x] Independently check the numbers and the delivery constraints. Prepare the concrete choices for a design comparison without picking a limit.

## Log

- 2026-12-27T10:09Z started
- 2026-12-27T10:10Z The Linux page helper can report the first page in points, with the crop box and rotation applied. Kit races a facts read against the picture and reports one answer. It may arrive with the pixels.
  - The current Flatpak helper rejects PDF before either read. T701 still matters for an installed trial. Preview also filters PDF out of both paths that set a window size.
- 2026-12-27T10:10Z The unified frame adds 16 points across and 52 down at the current toolbar size. Each PDF edge has another 20 points inside the measured content.
  - Kit shrinks a proportional content box as one unit. I will compare that calculation with a square around the whole window and show the usable page after the fixed margins are applied again.
- 2026-12-27T10:11Z Preview starts at page 1. An image gives the window one display point per upright pixel. PDF dimensions only reach the fitted page and zoom controls, so no PDF size reaches initialContentSize even on a fast read. A page change can ask for facts again.
  - Kit waits once for up to 150 ms after the first loading content. With no size it uses the normal opening size and ignores later hints. A new page must stay inside that window.
  - T912 measured PDF dimensions after 15.5 ms and pixels after 113 ms in one direct Linux helper run on idle x86_64. Its fixture was page 2 and allowed either result first. This is earlier evidence, not a new window measurement.
- 2026-12-27T10:11Z checked: Trace the first available page dimensions and handoff to Kit. Identify what a PDF can tell the window while loading, after it appears and when turning a page.
- 2026-12-27T10:12Z For the 720 and 864 point page limits, portrait Letter windows on 1440 × 900 would be 613 × 812 and 680 × 900. Landscape would be 776 × 649 and 920 × 760.
  - On 1280 × 720, both portrait windows reach the available height. The larger limit leaves two fewer points of width because Kit scales the padded box before Preview applies its fixed margins.
  - A narrow strip reaches the 500 point minimum width and a wide one reaches the 320 point minimum height. At 2× the layout stays the same and the pixel bounds double.
  - A square around the whole window gives different portrait and landscape page limits. These are arithmetic examples only. No window or decoder ran and neither limit was chosen.
- 2026-12-27T10:12Z checked: Compare at least two limits with portrait and landscape pages. Include the existing gutters, toolbar, minimum window and a small work area. Distinguish display points from decode pixels.
- 2026-12-27T10:13Z I reproduced the table and independently checked all 16 examples with exact fractions, including the 1× and 2× fit projections. The padded size gives portrait windows of 541 × 720 and 539 × 720 in the shorter work area.
  - Kit accepts a nested content marker. If it measures the paper area inside the fixed margins, the arithmetic gives 542 × 720 at either limit. Try that approach with the margins present before the first frame. A display check is still needed.
  - Use the first upright page for the size and the current page and display for the pixels. Late facts and page turns should leave the window alone. I confirmed the PDF exclusion in Preview and the packaged helper refusal in T701.
- 2026-12-27T10:13Z checked: Independently check the numbers and the delivery constraints. Prepare the concrete choices for a design comparison without picking a limit.
- 2026-12-27T10:13Z done

## Result

Compared 720 and 864 point page limits in 16 calculated cases. Try measuring the page inside fixed margins. Both portrait Letter examples would then open at 542 × 720 in a 1280 × 720 work area.

Preview currently skips PDF size hints. The packaged reader refuses PDFs. T103 carries the visual comparison after delivery work in T701. No size was selected and no app changed.
