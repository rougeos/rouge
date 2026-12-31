---
id: T2196
title: Files — Keep the minutes readable in the Korean Modified column
status: done
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T21:10Z
parent: T1924
---

## Goal

In the T2194 drawings, 10:00 and 10:04 on the same day look the same in Korean. The 123 point Modified column fades the time at both window widths. Sorting cannot tell someone which time they are reading.

Use generated dates and real Files rows in a private design comparison. Compare a compact local date with the current label and a wider column. Check the cost to names and other columns. Keep the existing owner previews unchanged.

## Done when

- [x] Compare English, German and Korean at both 680 and 980 points with adjacent minutes, including a two-digit hour, and a date in another year. Check the actual displayed text.
- [x] Give Apps a short recommendation with pictures and any tradeoff at minimum width. Leave the visual choice and behavior checks for the design round.

## Log

- 2026-12-27T21:03Z started
- 2026-12-27T21:04Z Each Modified cell has 123 points with eight points of padding on each side. I am comparing it with a numeric local month and with a wider column using the original label.
  - The narrow drawing keeps the 160 point sidebar from T2194. Other years retain the original medium date.
- 2026-12-27T21:05Z blocked: The offscreen runner deferred with memory pressure at level 2. The independent presets are staged. Waiting for normal pressure for the draws.
- 2026-12-27T21:06Z unblocked
- 2026-12-27T21:06Z The first Korean drawing shows the same faded minutes as T2194. Both the numeric date at 123 points and the original wording at 152 points keep the minutes and day period visible. The wider column shortens Harbor navigation map.pdf.
- 2026-12-27T21:07Z I inspected the rows in all 18 combinations of language, width and date format. The Korean minutes fade at both widths with the current label. English and German keep the minutes in the dates shown.
  - At 680 points, widening Modified to 152 points shortens two more names. At 980 points all seven names fit. Size, Kind and the previous year retain their readings.
- 2026-12-27T21:07Z checked: Compare English, German and Korean at both 680 and 980 points with adjacent minutes, including a two-digit hour, and a date in another year. Check the actual displayed text.
- 2026-12-27T21:08Z I sent Apps the comparison in both themes. For review, try a numeric month in Korean at 123 points and retain the short month names in English and German where they fit.
  - The private presets passed type checking. Design approval and behavior checks remain for a later round. No product or existing preview changed.
- 2026-12-27T21:08Z checked: Give Apps a short recommendation with pictures and any tradeoff at minimum width. Leave the visual choice and behavior checks for the design round.
- 2026-12-27T21:10Z I checked the Korean rows at both widths. A numeric month kept adjacent minutes and the morning and evening markers legible in 123 points.
  - Widening Modified instead shortened two more names in the small window. The English and German samples fit at the original width.
- 2026-12-27T21:10Z done

## Result

Try a numeric month in Korean at the next Files design review. The comparison was offscreen only and the active previews are unchanged.
