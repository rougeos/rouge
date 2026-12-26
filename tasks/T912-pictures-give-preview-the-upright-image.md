---
id: T912
title: Pictures — Give Preview the upright image size before decoding finishes
status: done
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T19:48Z
parent: T668
---

## Goal

Preview T910 needs the original image dimensions in time for Window.initialContentSize. Kit waits up to 150 ms. The current public readPicture returns dimensions with the pixels. The T102 progressive example took about 240 ms on the lab machine.

Can Kit provide upright dimensions early from the same read-only file, without a second full decode? An early callback on the existing request could also work. Keep untrusted parsing in the confined helper, preserve cancellation and let a late or unavailable answer leave an already visible window alone.

## Done when

- [x] Document an app-facing path for early dimensions, including orientation, cancellation and unavailable data. Coordinate any required helper support with OS.
- [x] Measure when dimensions reach Preview relative to the 150 ms first-window budget for an ordinary and a progressive picture. Verify that superseded results cannot resize another document.

## Log

- 2026-12-23T16:32Z started
- 2026-12-23T16:32Z The interface is with the coordinator, before any build: one more field of readPicture's request, onFacts, told once with the upright size, the pages and the format, before the picture
  - Nothing is told once the request is canceled, so an old document cannot size a new one's window; a size that comes late is already ignored by the window (T668)
  - Read, not run: the helper writes nothing before the picture is finished today, but every decoder knows the size before it decodes, so an early line for a caller that asks is a small change. The OS side is asked
  - The other way is a second process for the facts beside the first; it works with today's image
  - A measure of both is written (kit/t912-early-facts) and asked for on the lab machine
- 2026-12-23T16:37Z Built at f90a98a79 on kit/t912-early-facts: onFacts, with a second run of the helper beside the first
  - The OS side measured it on the lab's machine and keeps the helper as it is. Middle of 12 rounds, both together: the size after 4 to 8 ms, against 150
  - 12 megapixels: ordinary 4.0 ms (picture 41.8), progressive 7.8 (101.9)
  - 48 megapixels: ordinary 7.1 ms (picture 103.4), progressive 7.8 (327.5)
  - It costs the picture 1 to 3 ms, and the app's thread 0.6 to 1.0 ms for the start
  - Checked with a stand-in on macOS: told once and before the picture; told from the picture if the facts are late or fail; nothing after a cancel, so a replaced document sizes nothing; a mistake in the callback rejects the call
  - One change from what was agreed: should the two answers differ, the picture is shown and its own size holds, where it was to be "failed". They are two reads now, and a file can change between them
  - Not run: the new code with the real helper. Its check on the image has two more lines (facts-first-png, facts-first-pdf)
  - Not measured: a slow disk, a machine under load, arm64, and the time to the size in Preview's own window
- 2026-12-23T16:37Z checked: Document an app-facing path for early dimensions, including orientation, cancellation and unavailable data. Coordinate any required helper support with OS.
- 2026-12-23T16:37Z The new code passes with the real helper: 17 of 17 checks at f90a98a79, run by the OS side on the lab's machine (x86_64, idle)
  - A PNG of 48 megapixels: its size after 9.9 ms, while its picture still runs; the picture after 626 ms, 612 without onFacts
  - A page of a PDF: its size after 15.5 ms, the picture after 113
  - Still not measured: the time to the size in Preview's own window, arm64, a sandboxed app
- 2026-12-23T16:38Z Two sentences added at the request of the Apps side, no change of behavior: 5498b114d
  - The early size is a hint for the window; where the picture's own differs, the picture's is right
  - The times are of the helper started directly, not of an app installed as a Flatpak, which has no decoder yet and pays 20 to 37 ms more for a start
- 2026-12-23T16:42Z Accepted by the coordinator at 5498b114d, for the next joint tree
  - Asked by the Apps side: one accurate picture when the first guess of its size is wrong. Answered: cancel at the facts and ask again with the right size; no pixels are held for the canceled one. Read and partly tested, the pair not measured
  - What size the window will get while it loads is with T865 and T668
- 2026-12-23T16:47Z One accurate picture after a wrong first guess of its size: canceling at the facts and asking again costs 5 to 9 ms (the Apps side's probe, run by the OS side on the lab's machine, x86_64, idle, 12 pairs in turn)
  - To checked pixels at 1600 by 1200, against a size known from the start: 12 megapixels 68.1 ms against 61.5, progressive 125.5 against 119.5; 48 megapixels 134.2 against 127.4, progressive 350.8 against 342.4
  - The size is known after 6.1 to 9.4 ms, and the second request starts 0.3 to 0.6 ms later. So a public read of the facts alone would gain next to nothing, and none is proposed
  - Not in it: the window's layout and frame, a Flatpak's start, arm64
- 2026-12-23T16:53Z Main merged with no conflict, for the joint tree: 1c55566b4. Types clean, 336 Node tests pass and 58 are skipped, on macOS
- 2026-12-23T17:21Z From the Apps side (T910), arm64, a real sandboxed JPEG of 12 megapixels, with a simulated layout and no native frame: when the box is larger than first guessed, the right picture after 95 ms with early facts, 150 without (medians, scale 2)
  - Nothing more is asked of this call. The time in Preview's own window is still not measured
- 2026-12-23T18:08Z Landed on main in 171946f81's train. What the open items name is left.
- 2026-12-23T19:48Z What T910's trials in a real window add (its log, gh-51419339790 for x86_64; read there, not run here)
  - From the size told to the layout: 7.3 to 7.8 ms on arm64, 8.7 to 9.7 on x86_64, with a controlled picture reader
  - A size that came late left the shown window as it was
  - With the real helper the size is known after 4 to 9.4 ms on the lab's machine for photos of 12 and 48 megapixels, ordinary and progressive. The two parts together are far below 150 ms, but they were measured apart
  - Left: both at once, with a real document opened in the installed Preview
- 2026-12-23T19:48Z blocked: One measurement with a real photo in the installed Preview, which waits for document grants (T844) through T910. The code is on main; both parts were measured apart and are far below 150 ms. The coordinator may judge that enough
- 2026-12-23T19:48Z unblocked
- 2026-12-23T19:48Z checked: Measure when dimensions reach Preview relative to the 150 ms first-window budget for an ordinary and a progressive picture. Verify that superseded results cannot resize another document.
- 2026-12-23T19:48Z done

## Result

On main since the first joint tree of 2026-12-23. The picture's size is known 4 to 9.4 ms after the file is opened (the real helper, 12 and 48 MP, ordinary and progressive), and Preview's window is laid out 7.3 to 9.7 ms later (its real window on both architectures, with a stand-in for the reader): far below the 150 ms.

A late size leaves an open window alone, and a canceled request tells nothing.

Both at once with a real photo in the installed Preview is T910's own item; it waits for the document grants (T844).
