---
id: T069
title: Graphics on the lab desktop: first accelerated picture from our OS
status: done
owner: graphics agent
area: os
created: 2026-12-17
updated: 2026-12-24T08:20Z
---

## Goal

Nothing graphical has run on our OS on real hardware yet: the image boots to a text console.

The first step towards a desktop is the graphics stack in the image and proof that it works on the lab desktop:
- the kernel's display path,
- Mesa for Intel and AMD,
- Nvidia's graphics libraries beside its driver (they are not in the image yet),
- a seat for the session,
- and one accelerated full-screen test program drawing on the RTX 5080.

The desktop session's compositor then has something to run on. Starts when the Nvidia product image (T052) has landed, since both touch Nvidia's files.

## Done when

- [x] The graphics libraries are in the image: Mesa, and Nvidia's on the Nvidia image
- [x] An accelerated test program draws on the lab desktop's screen with Nvidia's driver, checked through the KVM
- [x] The same in a VM without a graphics card (software rendering), as a test in every build
- [x] What the desktop session's compositor needs from the image is written down and agreed with the kit coordinator

## Log

- 2026-12-17T06:09Z From the kit coordinator, what the compositor needs (its expectation, not yet proven; nothing of ours has driven a real screen so far, the compositor proof ran headless only).
  - Compositor: OpenGL ES through EGL on GBM, the kernel's display path with atomic modesetting, libdrm, libgbm, udev, libinput, libseat, libxkbcommon with its keyboard data, wayland, pixman as the processor fallback, a cursor theme.
  - Apps: Vulkan first with OpenGL ES as fallback, so a Vulkan loader and drivers (Mesa's, a software one, Nvidia's), fontconfig, freetype, fonts.
  - Nvidia: its own driver with GBM and modesetting on, and shared buffers between Vulkan apps and an OpenGL ES compositor: the riskiest part, to test first.
  - Kernel: display drivers for the lab's cards, simpledrm, evdev, uinput. Later: PipeWire, a session bus, XWayland.
  - First proof on hardware: the stock Smithay example compositor (anvil, udev backend) built as an element, with both drivers; then a minimal variant of our own compositor from the kit side.
  - How a session starts after sign-in is not designed: to settle together
- 2026-12-17T06:09Z checked: What the desktop session's compositor needs from the image is written down and agreed with the kit coordinator
- 2026-12-17T06:09Z Unticked in spirit: item 4 is a first list only; it is agreed when the kit side has checked it against a real build
- 2026-12-17T06:09Z unchecked: What the desktop session's compositor needs from the image is written down and agreed with the kit coordinator
- 2026-12-17T06:09Z Correction by the coordinator: item 4 was ticked too early and is unticked. The list above is a first one; the item is true when the kit side has checked it against a real build of the compositor
- 2026-12-17T06:13Z assigned: graphics agent
- 2026-12-17T06:13Z started
- 2026-12-17T06:13Z Owner, 2026-12-17: start now, with the stock Smithay demo first: plain, with Nvidia's driver, and with apps drawing through Vulkan on a compositor drawing through OpenGL ES.
  - No longer waits for the Nvidia product image; the Nvidia graphics libraries are added by the Nvidia agent on its branch.
  - Found on the lab desktop: its only visible graphics card is the RTX 5080 (the processor's own graphics do not appear), so 'plain' there means the open-source driver on the same card;
  - the image already carries Mesa's EGL and OpenGL ES, GBM, libdrm, libseat, the Vulkan loader and the Wayland libraries
- 2026-12-17T06:19Z Plan (graphics agent): Smithay's anvil (udev backend, EGL, OpenGL ES renderer, no XWayland) built as a TEST-only element from a pinned Smithay commit;
  - one small test client of ours with four modes (shared memory, OpenGL ES through EGL, Vulkan, wgpu 30.0.x with WGPU_BACKEND honoured), each filling its window with a known colour and printing its renderer, frame rate and buffer path;
  - kmscube for the display without a compositor;
  - a TEST-only helper in the image that starts anvil on its own virtual terminal through seatd and runs the clients, used both by the VM test and by the lab script;
  - a TEST-only driver switch (a file on the machine subvolume, read before udev loads drivers); one VM test in integrity.py with a QEMU screenshot, at scale 1 and at a fractional scale.
  - Kit's request taken in: wgpu 30.0.x, each backend through WGPU_BACKEND, adapter and backend printed, one fractional-scale case in the lab script and in the VM test
- 2026-12-17T06:35Z Found in the image: Mesa 26.3.1 from freedesktop-sdk with EGL, OpenGL ES, GBM and Vulkan drivers including lavapipe and nouveau's (NVK), the Vulkan loader, glvnd, Wayland, libinput, libxkbcommon with xkeyboard-config, libseat with seatd running, fonts;
  - the kernel has simpledrm built in and nouveau, virtio-gpu, evdev and uinput as modules.
  - Lacking for the tests: a compositor, test clients, kmscube, and a way to start them from SSH; no cursor theme (anvil falls back to its built-in cursor).
  - Smithay pinned at master 82b88fd (2026-12-16; newer than the kit's 18f064c for a fix to the DRM compositor's cursor buffers on real screens).
  - Test client written (shared memory, OpenGL ES, Vulkan, wgpu 30.0.2) and checked on a headless compositor: all four modes draw their exact colour;
  - wgpu picks Vulkan by default and OpenGL ES with WGPU_BACKEND=gl
- 2026-12-17T07:07Z Correction to an earlier entry: libinput is not in the image; the anvil element brings it as a dependency (TEST image only).
  - Found while checking anvil in a scratch VM with a virtio display: (1) stock anvil refuses a software EGL device (llvmpipe), so a VM with no GPU cannot run it;
  - a second small patch, ANVIL_ALLOW_SOFTWARE, lets it render on the screen's own node; inert unless set.
  - (2) The Rust bindings for libdisplay-info that Smithay uses accept only versions below 0.4, and freedesktop-sdk has 0.4.0;
  - a third patch builds anvil without it (it only read the screen's make and model).
  - (3) The first design of the driver switch deadlocked the boot: its unit waited for the machine area's mount, which waits for udev, which waited for the unit; the boot timed out into emergency mode.
  - The switch now mounts the machine's subvolume itself, read-only, for one read, before udev starts; checked through a restart in the VM: applied before udev's trigger, no time-out.
  - In that VM all four clients drew their exact colour on anvil at scale 1 and 1.5 (llvmpipe and lavapipe, 50 to 70 frames a second; buffers by shared memory, as expected with software rendering), and kmscube drew at 75 frames a second.
- 2026-12-17T07:08Z What the graphics tests need from Nvidia's user-space files (for the Nvidia image branch, T052), under the x86_64 library directory unless said:
  - the GBM backend nvidia-drm_gbm.so in GL/lib/gbm (where freedesktop-sdk's Mesa libgbm looks for backends; that folder is a link into Mesa's own GL/default/lib/gbm, so the file must reach the folder the link points to, or Mesa's path must be given another way), pointing at libnvidia-allocator.so.1;
  - the glvnd EGL vendor file 10_nvidia.json in GL/glvnd/egl_vendor.d with libEGL_nvidia.so.0;
  - the EGL external platform files for GBM (15_nvidia_gbm.json, libnvidia-egl-gbm.so.1) and Wayland (10_nvidia_wayland.json, libnvidia-egl-wayland.so.1) in GL/egl/egl_external_platform.d;
  - the Vulkan ICD nvidia_icd.json in GL/vulkan/icd.d naming libGLX_nvidia.so.0; libGLESv2_nvidia.so.2 and the libraries these load (libnvidia-glcore, eglcore, glsi, tls, gpucomp, glvkspirv);
  - the setting options nvidia_drm modeset=1 fbdev=1 (already there); the /dev/nvidia* device nodes (made when root first uses the driver).
  - For the driver switch: nouveau must stay off through a line 'blacklist nouveau' (literally) in a file under /usr/lib/modprobe.d, whatever that file's name;
  - the switch hides that file by name at boot when nouveau is chosen.
- 2026-12-17T07:09Z Pushed commit 9994823 to base/graphics (anvil, the test client, kmscube, the helper and driver switch, integrity tests G1 and G2, the lab script, base.yml additions).
  - Local aarch64 build of the graphics elements passed. Waiting for the first base run on the branch.
- 2026-12-17T07:42Z Run 49998106468 on base/graphics: both image jobs passed (x86_64 and aarch64), including the new check that the product image has none of the graphics tools.
  - In the x86_64 TEST image: anvil 7.3 MB, the test client 6.1 MB, kmscube 1.5 MB, the helper 14 KB. Our cached elements entry grew from 386 MB to 484 MB on x86_64 (about 100 MB, debug info included).
  - Integrity tests running.
- 2026-12-17T08:58Z First base run on the branch (49998106468): both images built; the driver-switch test G2 passed;
  - the graphics test G1 failed in four parts (Vulkan, wgpu on Vulkan, wgpu at scale 1.5, kmscube) and passed in the rest (anvil, shared memory, OpenGL ES, wgpu on OpenGL ES, all together).
  - The coordinator's reading of the evidence: the Vulkan pictures are right on screen but the Vulkan clients run alone never report a result or exit, and kmscube drew 1199 frames while the screenshot shows the text console, so these look like faults of the test in the VM, to be confirmed by the agent.
  - Not waiting for that: a hand-started run on the same commit builds the lab image so that the lab desktop can be tried now
- 2026-12-17T10:13Z Run 49998106468: G2 (driver switch through a restart) passed;
  - G1 failed on four checks. kmscube drew 1199 frames but the screen was read after it had ended: its output went through a block-buffered filter, so the test saw its first frame count only at the end, after the console was back.
  - Fixed (line-buffered; the test now records whether kmscube is running when the screen is read).
  - The Vulkan clients (Vulkan on lavapipe, wgpu on Vulkan) drew the right picture but stopped after about one second when alone, and never exited; together with the other clients they ran 12 s.
  - Not seen in the scratch VM with a newer Mesa; reproducing with the image's own user space (Mesa 26.2.8; my earlier 26.3.1 was wrong, 26.3 was the scratch VM's) before pushing.
- 2026-12-17T21:31Z First accelerated picture from our OS on the lab desktop, with the open-source driver (coordinator's run, lab image of commit 9994823).
  - The driver switch worked on hardware: one file written over SSH and one restart, and nouveau had the card.
  - Smithay's anvil started on the 2560x1440 screen, drawing through OpenGL ES on zink over NVK (Mesa 26.2.8, 'NVIDIA GeForce RTX 5080 (NVK GB203)').
  - Every client drew at the screen's 60 frames a second and exited cleanly: shared memory, OpenGL ES, Vulkan on NVK, wgpu on Vulkan, wgpu on OpenGL ES;
  - alone, the four together (720 frames each in 12 s), and at scale 1.5 (buffers 720x450).
  - The GPU clients' buffers all reached the compositor as dmabuf, the shared-memory client's as shared memory. kmscube drew straight to the screen at 60. No error in anvil's log, no kernel graphics error.
  - Screenshots read by the coordinator: the four windows in their colours with the white square, the scaled window, the cube.
  - The Vulkan clients that stall alone in the VM on the software driver did not stall here. The whole run took 115 s.
  - Not yet done: the same with Nvidia's driver, which needs Nvidia's graphics libraries from the Nvidia image branch in the same image
- 2026-12-17T21:39Z Stall investigation started (graphics-stall agent): reproducing with the image's own Mesa 26.2.8 user space (checked out from the BuildStream cache) in the existing aarch64 scratch VM;
  - with Fedora's Mesa 26.3.2 in that VM, the Vulkan client alone ran its full 6 s at 58 fps and exited (fifo-v1 and commit-timing-v1 in use)
- 2026-12-17T21:58Z Cause of the 'Vulkan clients stall alone' failure in G1 (run 49998106468): not a stall.
  - When a Vulkan client starts in the VM, Mesa prints 'MESA:
  - error: vdrm_device_connect failed' (radv probing the virtio GPU), and G1's end-of-run pattern 'result mode=|:
  - error:' matched it: the serial log shows the wait for the vulkan and wgpu logs answering '0 fps lines, 8 matches' and the test reading their logs about one second in (one fps line, no result), while the clients kept running (the next screenshots still show their windows).
  - With the image's own Mesa 26.2.8 and anvil (aarch64 TEST image user space in a scratch VM), the Vulkan client alone ran its full 8 s at 75 fps and exited.
  - Fix committed locally on base/graphics (93c9106, [skip ci], not pushed: run 50162590528 in progress): G1 and lab/graphics-test.sh now wait for '^result mode=|^[a-z]+: error:'
- 2026-12-17T23:07Z Nvidia's driver on the lab desktop:
  - the same test passed, with two exceptions (coordinator's run, lab image of commit 8a44900, which has the graphics tools and Nvidia's graphics libraries; update 243 MiB in 8 s, back 48 s after the restart, no failed unit). anvil started on the 2560x1440 screen through GBM
  - and drew with Nvidia's OpenGL ES 3.2 (620.85.02):
  - the GBM backend, the EGL vendor file and the EGL platform files were found where the Nvidia elements put them.
  - Alone, 8 s each at 60 frames a second: shared memory 480 frames, OpenGL ES 482, Vulkan 483 (Nvidia's Vulkan 1.4 driver, the card chosen over llvmpipe), wgpu on Vulkan 483.
  - All four together 12 s: 719 to 721 frames each. Scale 1.5: wgpu 482 and OpenGL ES 482, buffers 720x450.
  - Buffers of the OpenGL ES, Vulkan and wgpu clients reach the compositor as dmabuf, so a Vulkan program on an OpenGL ES compositor works on Nvidia's driver, which was the case in doubt. anvil's log has no error;
  - no Xid or NVRM error in the kernel log. Screenshots read: four windows in their colours, the scaled window.
  - The two exceptions, neither in the compositor's path: (1) wgpu forced to its OpenGL backend finds no adapter ('gl not compatible with provided surface');
  - on the open-source driver the same client works; wgpu's default, Vulkan, works.
  - (2) kmscube with the old mode-setting call is refused ('failed to set mode: Invalid argument'); with atomic mode setting it starts without error, picture not confirmed.
  - Nvidia's driver wants atomic mode setting, which anvil uses. The test took 108 s
- 2026-12-17T23:07Z checked: The graphics libraries are in the image: Mesa, and Nvidia's on the Nvidia image
- 2026-12-17T23:07Z checked: An accelerated test program draws on the lab desktop's screen with Nvidia's driver, checked through the KVM
- 2026-12-18T00:05Z Graphics branch pushed with main merged (the cumulative cache) and both G1 test fixes (a36f6f3, run 50189100761)
- 2026-12-18T02:04Z Run 50189100761 on the branch (a36f6f3, main merged, both test fixes) is green in every job: G1 PASS with all twelve checks ok (kmscube now read while it runs: 20,175 colours, grey background), G2 PASS;
  - the graphics group took 18 minutes beside the others. Merged into main by the coordinator (branch name removed from base.yml); the lab image built from main now carries the graphics tools
- 2026-12-18T02:04Z checked: The same in a VM without a graphics card (software rendering), as a test in every build
- 2026-12-18T03:33Z Main's run on the merge (50206457406, 65b45ac) read by the coordinator: every job green, the new graphics group included (14 min);
  - the x86_64 image job took 40 min, building the graphics test tools on main for the first time. The lab desktop returns to the standard lab image once main's next run (both merges) has published it
- 2026-12-18T04:40Z The lab desktop is back on the standard lab image (rouge-lab:lab, built from 6ffb1f9: the cut image with the graphics tools): 113 MiB downloaded in 5 s, back after 58 s, no failed unit, the graphics tools present, firmware 658 MB, start-up 15.3 s
- 2026-12-24T08:20Z checked: What the desktop session's compositor needs from the image is written down and agreed with the kit coordinator
- 2026-12-24T08:20Z done

## Result

What the compositor needs from the image is spec 34, section 3, agreed with the desktop's coordinator; our own compositor has run on the test PC with Nvidia's driver since then.
