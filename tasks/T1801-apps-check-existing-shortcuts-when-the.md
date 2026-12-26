---
id: T1801
title: Apps — Check existing shortcuts when the desktop uses Command
status: done
owner: Apps shortcut review
area: apps
created: 2026-12-26
updated: 2026-12-26T21:46Z
parent: T1796
---

## Goal

Kit reproduced Command-C replacing selected text on the desktop. T1796 is correcting the platform mapping. Check our existing apps for shortcuts and tests that would still expect Control or select the wrong action.

Use the current command tables and generated inputs. Keep the PC key and other applications’ behavior open. Leave changes to shared controls to Kit.

## Done when

- [x] Compare the command declarations, raw key handlers and relevant tests in the current apps with the proposed desktop mapping. Show which behavior follows Kit automatically and which needs an app change.
- [x] Exercise the affected cases with generated events where possible. Report the smallest corrections with source locations and distinguish these checks from real text input in the installed desktop.

## Log

- 2026-12-26T21:39Z started
- 2026-12-26T21:41Z I checked filesTable.test.mjs against Kit’s stroke matcher. The Close and Back/Forward fixtures consult the host OS and send both Command and Control on Linux. The Command table rejects that combination. The earlier table test explicitly selects the other platform.
  - Kit confirmed that Apps owns these tests. Compare with its first T1796 revision when available. The field implementation and the keyboard choices stay with Kit.
- 2026-12-26T21:41Z I found portable shortcut declarations in Files and Preview. Preview forwards its table to the layout. Files Search uses Kit SearchField.
  - I am checking the application commands against both registry mappings and preparing a test-only change for the two host-dependent events.
- 2026-12-26T21:44Z 146 generated registry checks on f2573161b confirmed the old Linux fixture misses Close, Back and Forward under the Command mapping. The corrected three keys reached their expected handlers under both mappings.
  - A focused field claimed Select All and an unavailable field prevented fall-through to the rows. Neither app table claimed C, V or X. I will replay the actual Files tests with Kit bbb462095.
- 2026-12-26T21:44Z I checked the published Kit code at bbb462095 with a clean offline install. The candidate passed all six Files table checks on the Mac. Modeling Linux only at the shortcut inputs reproduced missed Close and navigation with the original tests under Command. The candidate passed all six in each mode.
  - An ordinary Node run lacks the native desktop flag. Give the recording host that flag explicitly to keep Command covered under Linux.
- 2026-12-26T21:44Z Checked all five apps at f2573161b. Their sources are identical on Kit bbb462095. Files and Preview use Mod, no app hardcodes Control labels or intercepts field edits. The other three apps have no shortcut table or raw modifier handler.
  - The two test fixtures need Kit’s public currentPlatform and the embedded registry’s platform. Other platform checks for operating-system and byte-name behavior must stay.
- 2026-12-26T21:44Z checked: Compare the command declarations, raw key handlers and relevant tests in the current apps with the proposed desktop mapping. Show which behavior follows Kit automatically and which needs an app change.
- 2026-12-26T21:46Z Replayed unchanged Kit bbb462095 three times with the recording host reporting Command on or off. Only the platform reader and original shortcut event builders saw Linux. File handling stayed native to the Mac.
  - Original Command run missed Close at filesTable.test.mjs:350 and Forward at 426. Original Control and both corrected runs passed all five targeted tests. The corrected test still checks retired and embedded windows, Back, Forward and another Open.
  - The test-only candidate and replay are in build/t1801. These checks used generated events. Native editing, clipboard, keyboard layout and installed desktop input remain with Kit.
- 2026-12-26T21:46Z checked: Exercise the affected cases with generated events where possible. Report the smallest corrections with source locations and distinguish these checks from real text input in the installed desktop.
- 2026-12-26T21:46Z I reran the registry comparison and the five targeted checks on bbb462095. The original Command run recorded no Close and failed Forward. The original Control run and both corrected runs passed. The 146 routes include a focused field that cannot select all and must not fall through to the rows.
  - Kit confirmed how the desktop flag reaches the registry. I sent the results to Kit and opened T1802 to keep the desktop case in the regular Files suite.
- 2026-12-26T21:46Z done

## Result

Files and Preview already use Kit’s portable shortcuts. Neither app intercepts Copy, Cut or Paste. Store, Settings and Task Manager have no custom modifier handlers on this revision.

Two Files tests assumed Linux always used Control. Generated events reproduced the failures with Kit’s desktop mapping. T1802 covers the recording host and embedded navigation. The comparison did not exercise an installed keyboard or native text input. Those remain with T1796.
