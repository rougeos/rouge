---
id: T2632
title: Video: useVideo and the Video element for apps
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T18:47Z
parent: T1749
---

## Goal

An app shows a video with one hook and one element: `useVideo(file)` and `<Video>`.

It is stage 3 of the study (kit/docs/proposals/video-playback.md), on top of the player of T2627. The picture fits its box with bars, whatever the size of the video, and opening a file never holds up the window.

## Done when

- [x] A hosted check plays a clip in a real window of ours: the picture is there and fits its box, a paused seek changes it, and after the end play begins again
- [x] An app that shows no video has nothing of GStreamer loaded, seen in a running app
- [x] Changing the file and closing the window end the sound and let the file go
- [x] A canvas entry shows each state over fake data

## Log

- 2026-12-29T15:40Z started
- 2026-12-29T15:40Z Built a first version on kit/t2632-video-element: the native calls (a thread a video), a surface drawn fitted by the backend for a producer of pictures alone, useVideo, Video, a canvas entry and the window check (part video). Trying it in hosted jobs.
- 2026-12-29T16:11Z First hosted run: the part video all 18 PASS, clippy clean, typecheck and the components' 288 tests PASS, canvas entry draws the six states (runs 52555034147, 52555065967, 52557314038). Faults seen red (52557295478, 52557314038); the pause check passed with pause broken, so it now looks at the sound stream and the picture.
- 2026-12-29T16:28Z All 18 checks of part video PASS with no fault and each seen red with one (run 52560615733 and 52557295478, 52557314038). macOS: the module builds and answers unsupported (52560620757). Pushed for a full kit run on kit/t2632-video-element.
- 2026-12-29T16:28Z checked: A hosted check plays a clip in a real window of ours: the picture is there and fits its box, a paused seek changes it, and after the end play begins again
- 2026-12-29T16:28Z checked: An app that shows no video has nothing of GStreamer loaded, seen in a running app
- 2026-12-29T16:28Z checked: Changing the file and closing the window end the sound and let the file go
- 2026-12-29T16:28Z checked: A canvas entry shows each state over fake data
- 2026-12-29T16:30Z Full kit run 52563962751 is running on 96a93fc1af (ends in about 30 min).
- 2026-12-29T17:00Z Kit run 52563962751 on 96a93fc1af passed: every arm64 job and macOS. Its x86_64 jobs, which do not decide it, were still running and are not read.
  - To do at landing: tell the apps coordinator (entry kit/docs/changes/2026-12-29-T2632.md). Not looked at by the owner: the element's look (black around the picture, no message for a file it cannot play).
- 2026-12-29T17:01Z Read by the coordinator and in the seventy-fourth's joint branch (96a93fc1af). The branch's own run was green on arm64 and macOS (52563962751).
- 2026-12-29T18:47Z done

## Result

On main with the desktop's 74th build (6e252fc20d): `useVideo` and `<Video>`, described in kit/docs/video.md.
