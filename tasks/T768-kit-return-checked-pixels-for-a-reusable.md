---
id: T768
title: Kit — Return checked pixels for a reusable Files thumbnail
status: done
owner: t102-quick-look
area: kit
created: 2026-12-23
updated: 2026-12-23T18:31Z
parent: T524
---

## Goal

Files needs to display and cache one thumbnail from a single decode. The current readPicture returns an opaque image. In T758 the trial used generated pixels, a real file opener on macOS and the in-memory queue.

Use the T681 helper and its existing checks. Consider the proposed readPixels(request) returning checked dimensions and RGBA for Files, with readPicture retaining its existing contract for Quick Look and Preview. Coordinate timing with OS T756 and Kit T757. This does not hold up the first T681 run.

## Done when

- [x] Agree a narrow interface with Apps. Keep the shared size checks, cancellation, time limits and error behavior. A caller displaying only a picture need not hold the raw bytes.
- [x] Demonstrate one decode can supply both a thumbnail and a reusable set of pixels. Check invalid output and cancellation. Verify the existing picture path remains compatible and tell Apps the tested revision.

## Log

- 2026-12-23T17:18Z assigned: t102-quick-look
- 2026-12-23T17:18Z started
- 2026-12-23T17:19Z The interface is with the Apps side, before any code: readPixels, with readPicture's request and answers, but the checked pixels in place of the picture
  - Files makes its picture of them with decodedImage, which copies them, and keeps the bytes for its store: one decode for both
  - The bytes are given once and held by nobody else; readPicture stays as it is
- 2026-12-23T17:19Z Agreed with the Apps side and the coordinator: one pixels object. Building on kit/t768-read-pixels, from kit/joint-j4
  - Two cases asked for by the Apps side: the buffer handed on after decodedImage, and a cancel from inside onFacts, which must make no picture
- 2026-12-23T17:22Z Built at 722be7335 on kit/t768-read-pixels: readPixels, and readPicture is now readPixels and decodedImage
  - Checked with a stand-in for the helper, on macOS: one start gives a picture and the bytes; the bytes' buffer goes to a worker, not copied; two answers share no bytes; broken, damaged and canceled answers as for a picture; an app that is full still gets the bytes
  - A cancel from inside onFacts makes no picture, also when the picture had answered first
  - 367 Node tests pass, 58 skipped; types clean
  - A hosted trial is running with the real native module: a picture is still drawn once its bytes are given away (gh-51393266876)
  - To do: the real helper with this commit
- 2026-12-23T17:25Z The Apps side ran 722be7335 with the real sandboxed JPEG decoder on arm64 (T934), the native module simulated: readPixels, then decodedImage, then the same pixels to a worker
  - 60 thumbnails given back with no decoding, at all four sizes; a changed file decoded once more; a missing one passed over
  - Quick Look started with both thumbnail places taken, in all 16 trials
- 2026-12-23T17:25Z checked: Agree a narrow interface with Apps. Keep the shared size checks, cancellation, time limits and error behavior. A caller displaying only a picture need not hold the raw bytes.
- 2026-12-23T17:28Z The trial with the real native module passes (gh-51394035078, Linux arm64): 18 of 18 lines. The picture is still drawn in its colors once its bytes are written over and their buffer is given away
  - Run twice: the first run's lines were cut off by its own command, so it was not counted
  - Not run on macOS or x86_64, nor in an app with a window of its own; the joint tree's run has the first two
- 2026-12-23T17:28Z checked: Demonstrate one decode can supply both a thumbnail and a reusable set of pixels. Check invalid output and cancellation. Verify the existing picture path remains compatible and tell Apps the tested revision.
- 2026-12-23T17:28Z Correction: the part decoded-pixels runs on Linux only, so the joint tree's run adds x86_64 and not macOS. On macOS the given-away buffer is checked with a stand-in for the native module; the copy itself is the same shared Rust code
- 2026-12-23T18:31Z done

## Result

On main (35dcfc101): an app reads a picture's checked pixels, for a thumbnail that is used again. Read in run 51398035679 on arm64 and macOS.
