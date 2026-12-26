---
id: T857
title: Fonts: the first Korean line reads a 38 MB font it does not draw
status: done
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-24T05:05Z
---

## Goal

Showing the first line of Korean text makes the renderer read 38.6 MB: the system's font of Han characters is opened, though our own Korean file is the one that is drawn.

Measured by the font work (T251), with our file and without it: the read is not new. On the image it should cost less, because system fonts are mapped there and not read; that is not measured.

Find which step opens the font, and open it only when a character needs it.

## Done when

- [x] The step that opens the font is named, with a measurement
- [x] The first Korean line reads our file alone, or the reason why it cannot is written down
- [x] Memory of an app with Korean on screen, measured on Linux before and after

## Log

- 2026-12-23T14:59Z started
- 2026-12-23T15:05Z The step is found by reading, and a fix with its check is pushed: kit/t857-korean-first-line, 8497f89e3, one commit on T251's branch. Not run yet.
  - Why: the first text of a script tells the renderer two things, the script's font by name and its file. The layout of the same frame takes up the name at once, but the file only at the next frame. So it does not know our font yet, asks the system for one, and opens its Han fonts.
  - The fix: one question to the text system while the view is built makes it take up both. No change of the renderer is needed.
  - The check: fallback-fonts.own-file reads which font files the app opens with its first Korean line. It must be ours alone.
  - Written and waiting for the build machine: the stack at the moment the font is opened, and the memory and processor time of the line, before and after.
- 2026-12-23T15:47Z Measured on the Linux build machine, 10 starts each, before and after 8497f89e3. The first Korean line now opens our file alone.
  - The step, from the stack at the moment each font was opened: the first layout of the text, in the same frame that readied our file, looks for a fallback font (load_fallbacks, then load_cjk_fallback_maybe_async) and opens every weight of the system's Han font, seven there. With the change it opens none.
  - Memory the line adds, with the system's fonts mapped, as in the image: 14.3 MB before, 6.5 after. The app with Korean on screen holds 144 MB before, 136 after.
  - The same with fonts in a folder that the renderer reads whole: 132 MB before, 6.5 after. The app holds 262 MB before, 136 after.
  - Processor time of the line: 10 ms before and 0 after with mapped fonts, 30 and 10 with read ones. The clock counts in steps of 10 ms, so these are rough.
  - The Korean text is drawn the same: one picture in all 40 starts.
  - The check fails without the change (0 of 12 starts with our file alone) and passes with it (12 of 12). fallback-fonts.first-frame passes with both.
  - The figures depend on how many weights of the Han font a system has. The image's own were not measured.
- 2026-12-23T15:48Z checked: The step that opens the font is named, with a measurement
- 2026-12-23T15:48Z checked: The first Korean line reads our file alone, or the reason why it cannot is written down
- 2026-12-23T15:48Z checked: Memory of an app with Korean on screen, measured on Linux before and after
- 2026-12-23T17:28Z Coordinator: ready since 15:48Z at 8497f89e3. It lands with T251, which waits for the owner's answer on the Thai letters. Nothing to do here until then.
- 2026-12-23T19:08Z blocked: Ready; it lands with T251, which waits for the owner's answer on the Thai letters.
- 2026-12-24T05:05Z done

## Result

On main in dedf563d5: the first Korean line reads our own file, 6.5 MB instead of 14.3; kit run 51506102329 and desktop run 51506106486, read job by job (Linux on both processors, macOS).
