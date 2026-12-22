---
id: T537
title: Compositor: the control socket lists a display's color properties
status: in-progress
owner: display scale agent
area: kit
created: 2026-12-22
updated: 2026-12-22T16:47Z
---

## Goal

The OS coordinator's table for wide gamut (T529) and the desktop's color study (T531) both need to know what a screen and its driver offer: the image has no tool that lists a connector's display properties, and the compositor already holds the device.

So the compositor's control socket answers one more question: for each connector, its properties as the kernel gives them (name, kind, value, range or choices), the same for its CRTC and primary plane, and what the screen's EDID says of its gamut and bit depth.

It reads and changes nothing. It is for the control socket only, which is a development and test interface; nothing a client of the session can ask.

## Done when

- [ ] The request and its answer, documented in the compositor's README beside the other control requests
- [ ] A step of the headless check on the virtual device, with its measured time; what a real device adds is read on a machine by the OS coordinator
- [ ] No device's name, id or figure in a tracked file or a task log

## Log

- 2026-12-22T16:08Z assigned: display scale agent
- 2026-12-22T16:08Z started
- 2026-12-22T16:11Z Started from origin/main on kit/t537-display-properties.
  - The request: display_properties (src/display_props.rs, through backend.rs and udev.rs). On a screen: each connector's properties as the kernel gives them, its CRTC's and its primary plane's, blobs by size, and the EDID decoded for colour (version, bits a colour and interface, sRGB default, chromaticity; CTA-861 colorimetry, HDR static metadata, HDMI deep colour; other extensions by tag). Queries only, no forced probe. Headless: no connector, and why.
  - No crate added: the EDID's colour fields are decoded in our own code, with unit tests on an EDID made in the test (not a screen's).
  - A step of the headless check, display_props.
- 2026-12-22T16:18Z The first remote job failed to build (a partly moved value in the property reading; fixed). One batched job now waits for a slot on the remote machine (build, clippy, the unit tests, the step on both renderers): the queue is long today, and T537 is among the work that waits last.
- 2026-12-22T16:46Z Merged main (the remote tool's first-come queue, T540) and started one batched job on the remote machine with the new tool: run 20261222-164618-0d1b, waiting in line. (My earlier attempts never reached the machine: it was unreachable.)
- 2026-12-22T16:47Z Two duplicate jobs of mine were waiting on the remote machine: the old copy of the tool said the machine could not be reached while it had queued them, and my retry loop submitted again. Both stopped at the coordinator's word; one job remains (20261222-164618-0d1b).
