---
id: T504
title: Video player — Open and play a local video
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-22
updated: 2026-12-31T17:04Z
blocked: Does the bar start moving as soon as you press Play, and does the spacing under “Can’t play this video” look right? In “Local video”, click the picture to play, pause and resume. The bar no longer waits for the first clock update. The picture stays still and there’s no sound. In “Unsupported video”, the title and description now use the same layout as other apps.
waiting: the owner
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
- 2026-12-31T08:07Z agent, iteration 2: Click the picture to play or pause. Click anywhere on the progress bar to jump there, or drag along it and release.
  - Try clicking three quarters of the way across while paused. The time should move to 1:12 and stay there. Click the picture and watch the time advance. The preview still uses a silent, still picture.
  - your turn: Do these two changes feel right?
- 2026-12-31T09:07Z owner: Looks good! Can we smoothly animate the progress bar as we play? File transfers already so that, so I believe it's a builtin feature no?
- 2026-12-31T09:08Z agent, state: seen
- 2026-12-31T09:09Z agent, state: Yes. Files already uses Kit’s built-in animation to move the fill smoothly between updates. I’ll use that motion during playback and keep clicks, dragging and pausing immediate.
- 2026-12-31T09:13Z agent, iteration 3: Does the progress bar move smoothly enough during playback?
  - Open “Local video” and click the picture to start the clock. Watch the bar move, then click the picture again to pause. The bar should stop immediately.
  - Click or drag on the bar to change the time. It should follow the pointer without delay. The preview uses a still picture with no sound.
- 2026-12-31T09:15Z owner: Yes, but now there's a delay before it starts moving. Couldn't we interpolate or something so that there's no delay?
- 2026-12-31T09:15Z agent, state: seen
- 2026-12-31T09:16Z agent, state: Yes. The bar waits a quarter of a second for the first clock update. I’ll start it from the instant you press Play, using the playback speed to fill in the time between updates.
- 2026-12-31T09:16Z owner: And for the "unsupported video" screen, is that the standard control? The description looks too close to the title. If it's not the standard, then let's use the standard, if it is already, then let's start another task for me to review spacing across use cases.
- 2026-12-31T09:17Z agent, state: seen
- 2026-12-31T09:17Z agent, state: I checked the unsupported screen. Video sets its own spacing there. I’ll switch it to Kit’s standard EmptyState so you can see the same spacing other apps use.
- 2026-12-31T09:19Z agent, iteration 4: Does the bar start moving as soon as you press Play, and does the spacing under “Can’t play this video” look right?
  - In “Local video”, click the picture to play, pause and resume. The bar no longer waits for the first clock update. The picture stays still and there’s no sound.
  - In “Unsupported video”, the title and description now use the same layout as other apps.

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
- 2026-12-31T08:06Z The Now Playing panel already lets people click or drag a line, then release to seek. The Video preview will use the same gesture, with keyboard access and spoken times.
- 2026-12-31T08:06Z Kit confirmed that Video and Now Playing will use PlaybackBar in T2902. The preview will use the existing track and adjustment events until the shared control is available.
  - I brought the preview’s Canvas and its controls up to date with main. Their types passed on the local branch at 53ed63393c.
- 2026-12-31T08:07Z In the preview, the picture and the button now share Play, Pause and Replay. The bar shows the time under the pointer and requests one seek on release. Escape cancels it.
  - The keyboard can move five seconds at a time or jump to either end. An unknown length leaves the line empty and inactive.
  - The bar is separate so Kit’s shared control can replace it in T2902. Type checking, rendering and trying the controls are with the Apps coordinator.
- 2026-12-31T08:07Z Iteration 2 is local on kit/t504-video at 0bc252a864. I reviewed the click, drag, cancel and keyboard handlers. Video and Canvas passed type checking and both entries rendered in light and dark.
  - The accessibility tree shows Play Video over the full picture and a 22-point target around the 6-point bar. Playback Position reads 0:34 of 1:36. Actual input, playback and synchronization still need checking after design approval.
- 2026-12-31T08:07Z blocked: Waiting for the owner to try clicking the picture and the progress bar in iteration 2. The shared playback bar is in T2902.
- 2026-12-31T08:34Z blocked: Can you play, pause and jump to a new time by clicking where you expect? Open the “Local video” preview. Click the picture to start the clock, then click again to pause. Click halfway along the progress bar to jump to 0:48 of 1:36. The picture stays still and there’s no sound.
- 2026-12-31T09:08Z unblocked: The owner approved the two controls and requested smooth progress during playback.
- 2026-12-31T09:08Z Owner, 2026-12-31 at 09:07 UTC
  - “Looks good! Can we smoothly animate the progress bar as we play? File transfers already so that, so I believe it\x27s a builtin feature no?”.replace
- 2026-12-31T09:09Z Correction to my transcription above. Owner, 2026-12-31 at 09:07 UTC
  - “Looks good! Can we smoothly animate the progress bar as we play? File transfers already so that, so I believe it's a builtin feature no?”
- 2026-12-31T09:11Z The built-in motion used by Files can animate the played part of the bar. Trying it in the existing preview with the same simulated clock. Kit confirmed that T2902 will supply smooth movement from the player’s time and rate for both Video and Now Playing.
- 2026-12-31T09:11Z Kit’s transfer bar moves the fill at a constant speed between readings. The preview can use that same native motion with its four clock updates a second.
  - I’ll reset just the fill when playback stops or the user seeks, including a seek shorter than one clock tick.
- 2026-12-31T09:12Z The preview now moves the fill evenly over 275 ms per 250 ms tick. The bar follows the clock by about one reading. The displayed and spoken times still use the clock or the position under the pointer.
  - Pausing, ending, replaying, dragging, cancelling and seeking reset the fill while the seek control keeps focus. I reviewed these paths in the source. The coordinator is checking types and rendering.
- 2026-12-31T09:13Z Iteration 3 is local at 8ee8a222aa on kit/t504-video. Video and Canvas passed type checking. I reviewed the light and dark renders of Local video and Unsupported video. Playback Position still reads 0:34 of 1:36 in the opening scene.
  - The still renders cannot show the motion. The preview uses a simulated clock. Real input, playback and sound synchronization remain for verification after approval.
- 2026-12-31T09:13Z blocked: Does the progress bar move smoothly enough during playback? Open “Local video” and click the picture to start the clock. Watch the bar move, then click the picture again to pause. The bar should stop immediately. Click or drag on the bar to change the time. It should follow the pointer without delay. The preview uses a still picture with no sound.
- 2026-12-31T09:16Z unblocked: The owner confirmed the motion and noticed the delay after Play.
- 2026-12-31T09:16Z Owner, 2026-12-31 at 09:15 UTC
  - “Yes, but now there's a delay before it starts moving. Couldn't we interpolate or something so that there's no delay?”
- 2026-12-31T09:16Z The transfer bar waits for a new measurement. For Video that meant no motion for 250 ms after Play. Kit’s T2902 bar can start with the current time, position and speed. I’ll use that bar in the preview now and preserve the elapsed time and total duration.
- 2026-12-31T09:17Z Owner, 2026-12-31 at 09:16 UTC
  - “And for the "unsupported video" screen, is that the standard control? The description looks too close to the title. If it's not the standard, then let's use the standard, if it is already, then let's start another task for me to review spacing across use cases.”
- 2026-12-31T09:17Z Video laid out the error icon, title and description itself. Switching the unsupported and unreadable messages to Kit’s EmptyState. Its shared spacing has not been reviewed in Video yet.
- 2026-12-31T09:17Z The earlier fill waited for the first 250 ms tick. Kit’s new PlaybackBar can move from a timestamp and playback rate as soon as Play is pressed. I’ll use it in the preview and let the simulated player time only the end of the clip.
  - The unsupported and unreadable screens had custom spacing. I’ll move both to Kit’s EmptyState.
- 2026-12-31T09:19Z Video now uses Kit’s PlaybackBar from 7ae9959c9f. The preview clock starts at Play, samples the exact elapsed time at Pause and sets just one timer for the end. The time on the right is the full duration.
  - The unsupported and unreadable screens use Kit’s EmptyState with the original advice. Opening still has a spoken status. The coordinator is checking both entries.
- 2026-12-31T09:19Z Iteration 4 is local at 44fd66372c on kit/t504-video. The PlaybackBar file matches Kit’s 7ae9959c9f exactly. Play supplies a start time, a position and a speed. The simulated clip has one timer for the end.
  - Video and Canvas passed type checking. I reviewed both scenes in light and dark. The seek target still measures 644 × 22 points and reads 0:34 of 1:36. EmptyState leaves 6 points between the title and description. The still renders cannot show startup timing.
- 2026-12-31T09:19Z blocked: Does the bar start moving as soon as you press Play, and does the spacing under “Can’t play this video” look right? In “Local video”, click the picture to play, pause and resume. The bar no longer waits for the first clock update. The picture stays still and there’s no sound. In “Unsupported video”, the title and description now use the same layout as other apps.
- 2026-12-31T10:49Z Compared Kit’s accepted PlaybackBar at d96463bd24 with the fourth preview’s 7ae9959c9f. The props and drawing are the same. The shared control now sets its binding once instead of asking React again on every pixel.
  - Use the shared version from desktop 86 when this goes live. Keep the clock stable between changes to playback position and speed, with speed zero during loading. Timing and the unsupported message are still in review.
- 2026-12-31T17:04Z I compared the PlaybackBar in desktop 86 on main at 77bfc5ef59 with Kit’s first-frame repair at 10a8c659a0. The files match. Video uses the window bar with elapsed and total time. The fourth preview’s 644-point seek target is wider than the changed range. I left that review unchanged.
  - When integrating Video, check a narrow window on the first frame and after resizing. Below the width for either time the bar keeps 16 points of height. From about 135 to 191 points the line leaves more space for short times.
