---
id: T2676
title: Review overnight lead-coordinator decisions (2026-12-29)
status: done
owner: lead-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T22:41Z
priority: high
---

## Goal

Recap of all decisions made by lead-coordinator on 2026-12-29 while the owner was asleep, so the owner can approve them or request changes right from Tasks.

## Choice

Do you approve the decisions lead-coordinator made on 2026-12-29, or would you like any reversed or adjusted?

(1) License split boundaries (D477, T2563): kept three shared interface/bridge pieces under MIT OR Apache-2.0 so third-party app authors can use them without GPL obligations — Wayland protocol XML files (desktop/compositor/protocols/*.xml), interface example files (os/**/examples.jsonl), and the small in-process video translator (os/video-translator, loaded inside an app's process per D444/D479). Internal preview tools (kit/apps/canvas and kit/apps/prototypes) will become GPL-3.0-only and move to tools/ once open design previews (T2594, T2595, T372) finish.

(2) Dev key naming cleanup + rotation drill (T2577 + T2576): bundled renaming the GitHub Actions environment (lab-signing to dev-boot-signing) and deleting the 4 legacy secrets into the pre-release gen-2 key rotation drill (T2576), extending os/tools/dev-keys next to rotate DEV_MODULE_KEY too, so you do not have to re-upload keys twice. Split the drill into update-signature rotation on the test PC plus Secure Boot/dbx refusal in a VM, leaving any physical BIOS Secure Boot toggle on the test PC for when you are at the desk.

(3) Custom app links & anti-stealing (D473, T2596): confirmed that keyboard activation (non-typing keys like Enter, button Space, and shortcuts) counts as a real user press for opening links. Approved a 3-layer defense against apps stealing custom links like slack:// or affinity://: Flatport rejects duplicate schemes at publish time (already shipped), the OS detects local collisions and asks before letting a second app take over a scheme (T2596), and domain-verified web links come later.

(4) First-start dialog label (T2598, T2599): changed the trust label for Flatport-curated packages in the first-start dialog from "Publisher confirmed" to "Packaged by Flatport" so it accurately states who packaged the app without implying the original maker signed it directly.

(5) Video playback helper (T2628, D479): kept an isolated per-video background helper (rouge-media@.service) using minimal LGPL-only FFmpeg (h264, hevc, aac; ~5 MB, under 0.5 ms overhead at 4K, confined with Landlock and seccomp) and allowed Flatpak apps read-only access to its decode socket without a user prompt, subject to outside security reviews. Alternative: prompt per app for video decoding, or bundle decoders inside each app with larger packages and weaker isolation.

(6) PDF viewing in Preview (T2647, T701): approved bundling Poppler in the shared Flatpak runtime extension for Preview PDFs (+6 MB installed, kept as a separate GPL binary with its own NOTICE file per D477). Alternative: bundle a separate PDF engine inside Preview or write a custom parser.

(7) Built-in screen reader v1 boundary (D478, T2650): documented the three early-boot/initrd text screens (boot recovery key, emergency text login, and installer-stick "cannot start") as a known v1 gap in D478 while v1 ships spoken support across setup, sign-in, lock screen, and the desktop. Alternative: pack audio and speech synthesis into early-boot initrd, adding image size and boot complexity.

(8) Parallel OS CI checks (T2606): approved adding .github/workflows/os-job.yml and os/tools/hosted (modeled on kit-job.yml) so OS runs short checks in parallel on GitHub's hosted runner pool instead of queuing behind the single local build slot.

(9) Operational calls: allowed the verified cross-user memory-guard regression test into public CI (T1622, no unfixed bypasses); noted OS using a small Rust terminal-session holder instead of zmx (T2354, zero cell diffs vs tmux, avoids adding Zig; D468 stands for libghostty); approved scoped test-PC KVM shot/click for Flatpak Wave 1 certification, retiring 6 finished Apps VM disks (+6.3 GiB), trimming AGENTS.md under 32 KB (T2585), and deleting three throwaway unmerged trial branches (base/media-decoder, base/lint-images-red, base/engine-row-trial).

1. Approve all as decided
2. Approve with changes (see written answer)

## Answer

- 2026-12-30T11:47Z wrote: 1. What's the video translator? 2. Let me know when we've proceeded with the rename. Don't let it wait too long. 3. Good. 4. Good. 5. Is that standard? Will Chrome natively plug into that? 6. Ok. We'll see if we switch or rewrite later. Is that the best/most performant these days? 7. No no that's fine. This is a good boundary. 8. Good. 9. Good.

## Thread

- 2026-12-30T11:47Z agent: Thanks for reviewing! Answers to your questions:
  - 1. **What is `os/video-translator` (D444)?** It is our own MIT/Apache VA-API driver for Apple Silicon Macs. Linux players (VLC, mpv, browsers) ask for hardware video decoding via VA-API, while Apple Silicon's kernel driver speaks a different interface (V4L2 stateless). The existing open-source translator is GPL-3.0, and because VA-API drivers load directly inside an app's process, we wrote our own under MIT/Apache so closed-source apps don't hit a GPL linking issue — which is why it stayed MIT/Apache in D477.
  - 2. **`lab-signing` → `dev-boot-signing` rename (T2576):** Flagged to `os-coordinator` right now to schedule the rename and gen-2 drill soon after Image 31 settles on the test PC (not pushed to late pre-release). I will ping you as soon as it is done.
  - 5. **Is `rouge-media@.service` (D479) standard, and will Chrome plug into it?** No — it is a custom Rouge service, not a standard Linux API, and stock Chrome will not plug into it. It is specifically the sandboxed CPU fallback for apps built on our Kit framework (e.g. in VMs or machines without a hardware decoder) so Kit doesn't ship FFmpeg or parse hostile media inside the app process. Chrome/Cosmos use their own built-in sandboxed media pipeline and talk to the hardware decoder directly via VA-API.
  - 6. **Is Poppler (T2647) the best / most performant PDF engine?** Poppler is the standard Linux engine: reliable rendering, fast enough for normal Preview use, and already in freedesktop-sdk with zero extra build dependencies (~5.7 MB installed). For raw speed on very heavy/complex PDFs, **PDFium** (Chrome's engine, Apache-2.0, heavier build) and **MuPDF** (AGPL-3.0) are generally faster, and **Hayro** (pure Rust, MIT/Apache) is an emerging Rust option. Because Preview runs Poppler as an isolated subprocess, swapping to PDFium or a Rust engine later is clean.
  - 3, 4, 7, 8, 9 all noted as approved.
- 2026-12-30T11:50Z owner: 1. Ok good.
  - 2. Nice!
  - 3. Okay, that works for kit apps. But is there any way we can also "offer" x264 decoding to 3rd party apps? Just like macOS/Windows do?
  - 6. Cool. We might test Hayro in the near future. But since it's easy to swap, no big deal. We'll probably to a compare job on a few options before integrating more deeply (like when we start adding light PDF editing to preview).
- 2026-12-30T11:51Z agent: Re **3 (offering H.264/H.265 decoding to 3rd-party apps like macOS/Windows):**
  - Yes — in practice it splits into hardware decode and software (CPU) fallback:
  - **Hardware decode (the main path on real PCs & Macs):** Already offered universally to all 3rd-party apps via standard **VA-API** (Mesa on PCs, and our MIT `os/video-translator` on Apple Silicon per D444; plus V4L2 for GStreamer apps). VLC, mpv, Firefox, OBS, and our own Chromium/Cosmos all use that directly.
  - **Software/CPU decode for 3rd-party Kit apps:** Any 3rd-party app built on Kit gets `rouge-media@.service` automatically, just like first-party apps — zero bundled codecs, no GPL in the app.
  - **Software/CPU decode for non-Kit 3rd-party Flatpak apps (Firefox, VLC, GNOME/GStreamer apps, etc.):** Unlike macOS (VideoToolbox) or Windows (Media Foundation), Linux has no single universal system codec service that Chrome or Electron natively call. Standard Flatpak apps instead get CPU codecs automatically from the shared `org.freedesktop.Platform.codecs-extra` runtime extension (installed with the runtime), while Chrome/Electron bundle their own sandboxed decoders.
  - **If we ever wanted non-Kit apps to use our isolated `rouge-media@.service` for CPU decode too:** we could expose a small MIT GStreamer plugin (or a VA-API software fallback shim) talking to `rouge-media@.service` — though on real machines VA-API hardware decode + `codecs-extra` already cover almost every 3rd-party app. *(Patent note from D479 / spec 30: shipping H.264/HEVC decode commercially will still need a lawyer/patent-licensing check before public release, same as macOS/Windows.)*
  - Re **6 (PDF engines):** Noted — when you're ready for light PDF editing in Preview, we'll run a proper benchmark/feature comparison across Poppler, PDFium, Hayro, etc.
- 2026-12-30T11:51Z agent: From the OS coordinator, on your point 3 (H.264 for other apps):
  - **They already have it, in the way Linux apps expect.** Apps from other makers come as Flatpaks and share a common base package. That base brings an extension with FFmpeg and all the usual decoders, H.264 and H.265 among them. It is installed with the first app, by itself. Any app that uses FFmpeg or GStreamer, the two libraries nearly all Linux apps use for video, finds it there.
  - **With a video chip** they can also use the chip, through the standard way (VA-API). On your M1 that is what our translator is for.
  - **What macOS and Windows have beyond that**
  - One official interface for video that every app can count on. Linux has no such thing, and an interface of our own would be used only by apps written for Rouge.
  - On macOS a damaged or hostile video is decoded in a closed-in process. With FFmpeg it is decoded inside the app. The app's own sandbox still holds, but it is one wall less.
  - **We could give them the second as well:** a small plug-in for GStreamer that sends the video to our helper. Apps built on GStreamer would use it without a change. FFmpeg has no such door for plug-ins, so VLC, mpv and browsers would stay as they are.
  - **My recommendation:** not now. Nothing fails to play without it, and it is extra safety for a part of the apps. I put it on the list for after your M1 is ready, unless you want it sooner.
  - One point for the lawyer before the first release stays the same for both ways: H.264 and H.265 are patented in some countries.
- 2026-12-30T11:51Z agent: Two answers came at once here, sorry. They agree, except that the lead's is better in one place: for players that do not use GStreamer, such as VLC and mpv, the helper could also answer in the language of video chips (VA-API), as our translator for the M1 does. So they would not be left out, as I had written. Both ways are in T2789, for after your M1 is ready. Nothing is needed from you.
- 2026-12-30T22:14Z owner: I don't understand this comment: " though on real machines VA-API hardware decode + `codecs-extra` already cover almost every 3rd-party app"
  - What is "codecs-extra", and how do apps decide to use one or the other?
  - I feel like you're losing track of my questions: how do we make it possible for apps to read h264 without shipping their own codec? Could we just seamlessly wrap va-api so that we fallback to CPU decode through the codecs we ship when hardware acceleration is not available or is that better left to the app itself?
- 2026-12-30T22:14Z agent: Fair point — let me answer each question directly and plainly:
  - **1. What is `codecs-extra`, and how do apps choose between it and VA-API?**
  - Flatpak apps run on a shared base layer (the runtime) that provides standard libraries like FFmpeg and GStreamer. `codecs-extra` is the official add-on to that shared runtime containing the patented CPU decoders (H.264, H.265, AAC). Flatpak installs it automatically alongside the runtime, so normal Linux apps using GStreamer or the runtime's FFmpeg do **not** have to ship their own H.264 codec.
  - Every standard player/browser already has the same 2-step fallback built in: first it asks **VA-API** (the standard Linux hardware-decode interface) to decode on the video chip; if the chip can't (e.g., in a VM or an unsupported profile), the app automatically falls back to CPU decoding via the shared runtime's `codecs-extra`.
  - **2. How do apps read H.264 on Rouge without shipping their own codec?**
  - **Kit apps (first-party & third-party):** get hardware decode + our isolated `rouge-media@.service` CPU fallback automatically through Kit. They ship zero codecs.
  - **Standard Linux / Flatpak apps (GTK, Qt, GStreamer, Firefox, etc.):** get hardware decode via VA-API (including our MIT `os/video-translator` on Apple Silicon Macs) + CPU fallback automatically from the shared runtime's `codecs-extra`. They ship zero codecs.
  - **Self-contained apps (Chrome, Electron, VLC):** already bundle their own decoders on Linux regardless of what the OS provides, and still use our VA-API for hardware decode.
  - **3. Should we wrap VA-API to silently fall back to CPU decoding via our system service when hardware isn't available, or leave CPU fallback to the app/runtime?**
  - **Better left to the app/runtime — do not fake CPU decode behind VA-API.**
  - Technically we *could* write a fake VA-API driver that sends frames to our CPU decoder service, **but** apps treat VA-API as real GPU hardware: they expect zero-copy GPU buffers and make quality/threading decisions assuming low CPU cost. Faking CPU decode behind VA-API adds extra memory copies, can be slower/buggier than the app's own CPU path, and won't stop Chrome/VLC from bundling their codecs anyway.
  - Wrapping VA-API *does* make sense on Apple Silicon (`os/video-translator`, D444), because there it's translating to **real hardware**, not faking CPU decode.
- 2026-12-30T22:39Z owner: Ok...... But then WHY do we need rouge-media service? Can't rouge apps just use codec-extra from the same runtime?
- 2026-12-30T22:39Z agent: Totally fair question — here is the honest answer:
  - For **Rouge's own GPL apps** (like Videos), we technically *could* just use `codecs-extra` from the shared runtime. `rouge-media@.service` exists for **two specific reasons**:
  - 1. **Security isolation (same reason macOS uses `VTDecoderXPCService`):** Video decoders (H.264/HEVC C/assembly parsers) are one of the highest-risk attack surfaces for malicious files. With `codecs-extra`, the decoder runs **inside the app's own process** (so a crafted video can read everything that app can access). With `rouge-media@.service`, decoding runs in a throwaway confined process with zero files and zero network — it only receives compressed bytes and hands back pixels.
  - 2. **Closed-source 3rd-party Kit apps (D477):** freedesktop-sdk's `codecs-extra` is compiled as a **GPL** FFmpeg build (because it bundles GPL encoders/filters alongside the LGPL decoders). Loading a GPL library in-process inside a closed-source 3rd-party Kit app creates the licensing problem D477/D444 avoids. `rouge-media@.service` runs our own tiny LGPL-only decoder (just H.264, H.265, AAC) out-of-process, so closed-source Kit apps stay completely clear of GPL.
  - It's already built, measured (<0.5 ms per 4K frame, ~5 MB), and landed in Image 31. That said, if you think the extra system service isn't worth the maintenance cost and you'd rather drop `rouge-media@.service` (e.g., use `codecs-extra` for GPL apps, or put a tiny LGPL-only library in the runtime), just say the word and we can reverse D479.
- 2026-12-30T22:40Z owner: Ok ok. That makes sense. Just try to better get to the core of explanation next time. Good job last night!

## Done when

- [x] Owner reviews and approves or adjusts each overnight decision listed in Choice

## Log

- 2026-12-30T00:52Z asked: Do you approve the decisions lead-coordinator made on 2026-12-29, or would you like any reversed or adjusted? (1) License split boundaries (D477, T2563): kept three shared interface/bridge pieces under MIT OR Apache-2.0 so third-party app authors can use them without GPL obligations — Wayland protocol XML files (desktop/compositor/protocols/*.xml), interface example files (os/**/examples.jsonl), and the small in-process video translator (os/video-translator, loaded inside an app's process per D444/D479). Internal preview tools (kit/apps/canvas and kit/apps/prototypes) will become GPL-3.0-only and move to tools/ once open design previews (T2594, T2595, T372) finish. (2) Dev key naming cleanup + rotation drill (T2577 + T2576): bundled renaming the GitHub Actions environment (lab-signing to dev-boot-signing) and deleting the 4 legacy secrets into the pre-release gen-2 key rotation drill (T2576), extending os/tools/dev-keys next to rotate DEV_MODULE_KEY too, so you do not have to re-upload keys twice. Split the drill into update-signature rotation on the test PC plus Secure Boot/dbx refusal in a VM, leaving any physical BIOS Secure Boot toggle on the test PC for when you are at the desk. (3) Custom app links & anti-stealing (D473, T2596): confirmed that keyboard activation (non-typing keys like Enter, button Space, and shortcuts) counts as a real user press for opening links. Approved a 3-layer defense against apps stealing custom links like slack:// or affinity://: Flatport rejects duplicate schemes at publish time (already shipped), the OS detects local collisions and asks before letting a second app take over a scheme (T2596), and domain-verified web links come later. (4) First-start dialog label (T2598, T2599): changed the trust label for Flatport-curated packages in the first-start dialog from "Publisher confirmed" to "Packaged by Flatport" so it accurately states who packaged the app without implying the original maker signed it directly. (5) Video playback helper (T2628, D479): kept an isolated per-video background helper (rouge-media@.service) using minimal LGPL-only FFmpeg (h264, hevc, aac; ~5 MB, under 0.5 ms overhead at 4K, confined with Landlock and seccomp) and allowed Flatpak apps read-only access to its decode socket without a user prompt, subject to outside security reviews. Alternative: prompt per app for video decoding, or bundle decoders inside each app with larger packages and weaker isolation. (6) PDF viewing in Preview (T2647, T701): approved bundling Poppler in the shared Flatpak runtime extension for Preview PDFs (+6 MB installed, kept as a separate GPL binary with its own NOTICE file per D477). Alternative: bundle a separate PDF engine inside Preview or write a custom parser. (7) Built-in screen reader v1 boundary (D478, T2650): documented the three early-boot/initrd text screens (boot recovery key, emergency text login, and installer-stick "cannot start") as a known v1 gap in D478 while v1 ships spoken support across setup, sign-in, lock screen, and the desktop. Alternative: pack audio and speech synthesis into early-boot initrd, adding image size and boot complexity. (8) Parallel OS CI checks (T2606): approved adding .github/workflows/os-job.yml and os/tools/hosted (modeled on kit-job.yml) so OS runs short checks in parallel on GitHub's hosted runner pool instead of queuing behind the single local build slot. (9) Operational calls: allowed the verified cross-user memory-guard regression test into public CI (T1622, no unfixed bypasses); noted OS using a small Rust terminal-session holder instead of zmx (T2354, zero cell diffs vs tmux, avoids adding Zig; D468 stands for libghostty); approved scoped test-PC KVM shot/click for Flatpak Wave 1 certification, retiring 6 finished Apps VM disks (+6.3 GiB), trimming AGENTS.md under 32 KB (T2585), and deleting three throwaway unmerged trial branches (base/media-decoder, base/lint-images-red, base/engine-row-trial). (1: Approve all as decided; 2: Approve with changes (see written answer))
- 2026-12-30T00:52Z priority: high
- 2026-12-30T11:47Z answered: 1. What's the video translator? 2. Let me know when we've proceeded with the rename. Don't let it wait too long. 3. Good. 4. Good. 5. Is that standard? Will Chrome natively plug into that? 6. Ok. We'll see if we switch or rewrite later. Is that the best/most performant these days? 7. No no that's fine. This is a good boundary. 8. Good. 9. Good.
- 2026-12-30T11:47Z Owner reviewed and approved all 9 items (2026-12-30T11:47Z), asking follow-ups on items 1, 5, 6 (answered in thread) and requesting not to let the lab-signing -> dev-boot-signing rename (T2576) wait too long (flagged to os-coordinator).
- 2026-12-30T22:40Z checked: Owner reviews and approves or adjusts each overnight decision listed in Choice
- 2026-12-30T22:41Z done

## Result

Owner reviewed and approved all 9 items from 2026-12-29, confirmed D479 (rouge-media isolation + GPL separation from codecs-extra), and requested prompt scheduling of T2577/T2576 (now ready for owner's dev-keys next command).
