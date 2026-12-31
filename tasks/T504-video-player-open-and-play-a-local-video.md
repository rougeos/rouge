---
id: T504
title: Video player — Open and play a local video
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-31T08:05Z
parent: T118
preview: canvas kit/t504-video: Apps/Video/Local video; Apps/Video/Unsupported video
---

## Goal

Start with a local file. Identify the required decoding, audio and video surface interfaces with Kit and OS. Confirm the intended design reference.

## Thread

- 2026-12-29T18:55Z agent, iteration 1: Open Local video to see the first player design. The controls sit below the picture so they never cover it.
  - Try Play, Pause and dragging the timeline. At the end, try Replay. This preview uses a still picture and a simulated clock, with no sound. The second window shows a file the player can’t open.
  - your turn: Do the controls feel right here, and is the explanation for an unsupported file clear?
- 2026-12-31T08:02Z owner: A few changes:
  - Let's try a clickable progress bar rather than a slider.
  - Let clicking on the video itself do play/pause.
  - Rest is good.
- 2026-12-31T08:04Z agent, state: seen
- 2026-12-31T08:04Z agent, state: Updating the progress bar and making the picture play and pause on click.

## Done when

- [ ] Play, pause and seek a local file. Verify synchronized sound and picture and explain unsupported formats.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:30Z D408 governs media controls. Declare the player’s own MPRIS name or family in the package. When testing playback, check Now Playing, media keys and the identity Kit shows for the running app. OS has announced the decision and is implementing it.
- 2026-12-24T07:12Z The OS change in 68e01172b describes cover art under The picture of the song that plays in os/docs/apps.md. For an unsandboxed player provide it inline. T1277 still covers the sandboxed app data, cache and temporary folders. No existing app refers to the old socket.
- 2026-12-26T14:31Z The owner proposed browsing a Plex or Jellyfin library on 26 December 2026. T1685 follows local playback and keeps the player usable without connecting an account.
- 2026-12-26T18:03Z started
- 2026-12-26T18:04Z A local file can already reach a read-only Kit app through its declared MIME types and an Open launch. I found a native frame surface and controls for existing players, but no public Kit playback session for the file. Checking what the generated package asks for and which shared work covers sound and seeking.
- 2026-12-26T18:07Z Source review at 4f3325d13 found an existing read-only document launch path. The live Files table still opens folders only.
  - The smallest shared proof is a local clip decoded with synchronized sound and picture, pause and seek. Kit can control an existing player but I found no public local playback session or Now Playing publisher.
  - The package generator requests Wayland and DRI. Verify audio access and the actual supported formats in the sandbox on each target. The library proposal can stay separate.
- 2026-12-26T18:09Z Asked Kit in T1749 to play a generated local clip through the document launch route and check sound in the package on both targets.
  - T1740 covers the sound server. Hardware acceleration on one machine and server browsing are separate questions.
- 2026-12-26T18:09Z blocked: Waiting for Kit to demonstrate local document playback with synchronized sound and picture in T1749.
- 2026-12-26T18:11Z Kit accepted T1749 for its plan after the current builds. It will first set out the decoder, license, format choices and how to play sound from the package.
- 2026-12-26T18:12Z OS confirmed that the sound permission in T1740 gives an app the sound server. Use the server for playback. It does not grant access to sound device files. Kit is checking packaged sound under T1749.
- 2026-12-27T13:30Z D442 applies to local playback. Verify which decoder the installed player actually uses for a known supported clip with default settings. Check pause, seeking and sound together with Kit T1749. OS T2071 tracks the runtime needs by hardware.
- 2026-12-27T16:29Z OS T1737 landed in fc0859799. On supported hardware an app allowed to use the graphics card also gets decoder access. Check actual decoding in the signed app once the new image is available. The Apple silicon driver work remains separate.
- 2026-12-29T18:49Z unblocked: Desktop 74 landed at 6e252fc20d with the Linux video element, play, pause and seek (T2632). A package can request the sound server with playsSound (T2627).
- 2026-12-29T18:49Z started: First review of one local file in Video. Show playback controls and an unsupported file with a simulated source. A real document launch, sound, decoder and installed checks follow design approval.
- 2026-12-29T18:51Z Kit’s Video view can show its real controls in Canvas over a fake useVideo clock. Canvas finds the app’s entries in its src folder automatically.
  - The native player is Linux-only. The preview will use a still and simulated timing without opening any file or requesting sound.
- 2026-12-29T18:54Z Added Local video and Unsupported video in Apps/Video. The player uses Kit’s Video view, play button and slider, with elapsed and total time.
  - Canvas starts paused at 0:34 of 1:36. The simulated clock supports seek, pause and replay, while an original landscape still stays in place.
  - Reviewed the source against the app and component guidance. The coordinator will check the types and render both entries before posting the design.
- 2026-12-29T18:55Z preview: canvas kit/t504-video: Apps/Video/Local video; Apps/Video/Unsupported video
- 2026-12-29T18:55Z The Video preview passed type checking. Both entries rendered in light and dark. I reviewed the pictures and the controls in the accessibility tree. The picture is a still. The slider reports 0:34 of 1:36.
  - Use playsSound for the package after design approval. The installed checks still need a real file, audio and video together, seeking, and a reading of the decoder in use.
- 2026-12-29T18:55Z blocked: Waiting for review of the local player and unsupported file in iteration 1. Real Linux playback, package sound and installed checks follow approval.
- 2026-12-29T19:00Z Saved iteration 1 at ac8138d178 on kit/t504-video for the task preview. The branch stays local during review.
- 2026-12-29T19:29Z Desktop 75 includes T2636 at cbceefe867. The player interface is unchanged. After the review include a portrait recording, pixel proportions and silent playback with no audio device in the installed check. The still used in iteration 1 cannot verify these.
- 2026-12-29T22:03Z OS settled decoder protocol version 2 in T2628. Kit is adapting the client under T2642 for desktop 78. The service has been tried on arm64 with a stand-in. A real Flatpak client, the player-only grant and x86_64 still need checking. OS is aiming for TEST image 31 or 32.
  - The current preview would call a busy decoder an unreadable file. Once Kit exposes busy, explain that too many videos are open. Offer a manual retry that reopens the player. Keep unsupported formats and unreadable files separate. No automatic retry.
  - Asked OS and Kit to agree on the app ID for the grant before the first package. Iteration 1 stays available for review.
- 2026-12-29T22:05Z OS and Kit confirmed com.rougeos.Videos for the first player package. Kit plans to add kit.decodesVideo in T2642 for desktop 78. Earlier packagers reject this field.
  - Set it to true alongside playsSound and the document types once supported. Check that it adds only xdg-run/rouge-media/decode:ro. The image must separately grant that socket to the player (T2628). Decoding needs no network access.
  - Check H.264 and H.265 with AAC on both architectures in the installed Flatpak. Record which decoder handled the picture and verify sound stays in sync after a seek. Iteration 1 still awaits review.
- 2026-12-31T07:05Z blocked: In the video player, do the controls work well below the picture, and is it clear why the second file won’t play? The preview simulates playback with a still image and no sound.
- 2026-12-31T08:04Z Owner, 31 December 2026
  - Let's try a clickable progress bar rather than a slider.
  - Let clicking on the video itself do play/pause.
  - Rest is good.
- 2026-12-31T08:04Z unblocked: The owner reviewed the player and asked for two changes to its controls.
- 2026-12-31T08:04Z started: Iteration 2 keeps the rest of the design and changes how you seek, play and pause.
- 2026-12-31T08:05Z Now Playing already accepts clicks on the line through Kit. T2902 asks Kit how to share that control with Video while keeping keyboard access.
