---
id: T537
title: Compositor: the control socket lists a display's color properties
status: done
owner: display scale agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:45Z
---

## Goal

The OS coordinator's table for wide gamut (T529) and the desktop's color study (T531) both need to know what a screen and its driver offer: the image has no tool that lists a connector's display properties, and the compositor already holds the device.

So the compositor's control socket answers one more question: for each connector, its properties as the kernel gives them (name, kind, value, range or choices), the same for its CRTC and primary plane, and what the screen's EDID says of its gamut and bit depth.

It reads and changes nothing. It is for the control socket only, which is a development and test interface; nothing a client of the session can ask.

## Done when

- [x] The request and its answer, documented in the compositor's README beside the other control requests
- [x] A step of the headless check on the virtual device, with its measured time; what a real device adds is read on a machine by the OS coordinator
- [x] No device's name, id or figure in a tracked file or a task log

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
- 2026-12-22T17:06Z The batched job on the remote machine (run 20261222-165407-36ec, at 3ca5e465):
  - Build and clippy with -D warnings clean.
  - Unit tests: the EDID decoded (an EDID made in the test: version, 10 bits a colour, DisplayPort, sRGB default, BT.709 primaries and D65 white, a CTA colorimetry block with BT2020RGB and DCI-P3, an HDR block with SDR and PQ and its luminance) and broken blobs (empty, no header, truncated at every length, a block past its end) read without a panic: both pass.
  - Step display_props on both renderers: the answer headless is no connector and why, with no other field, and the output is unchanged by asking. 0.1 s each (table: 1 s).
  - One line of the step assumed an unknown field is refused; the control socket accepts extra fields on requests that take none (as for every such request), so the line was wrong and is removed (35e3c05f).
  - Not verified: a real device (connectors, properties, an EDID). That is the OS coordinator's reading on a machine.
- 2026-12-22T17:06Z checked: The request and its answer, documented in the compositor's README beside the other control requests
- 2026-12-22T17:06Z checked: A step of the headless check on the virtual device, with its measured time; what a real device adds is read on a machine by the OS coordinator
- 2026-12-22T17:06Z checked: No device's name, id or figure in a tracked file or a task log
- 2026-12-22T17:07Z Ready on kit/t537-display-properties (35e3c05f): a read-only request on the control socket listing each connector's, its CRTC's and its primary plane's properties, and what the EDID says of color, by about 150 lines of our own. Remote job: build and clippy clean, the decoder's tests pass (a made-up EDID, and broken ones cut at every length with no panic), the new step passes on both renderers. Not verified: a real screen, which is the OS coordinator's to read. The coordinator skimmed the diff (nothing that names a screen is answered) and gave the go for the one workflow run.
- 2026-12-22T17:08Z The coordinator's reading: read-only, nothing that names a screen. That is now a rule in display_props.rs's header (no serial, maker, model, date or monitor name; the EDID by its size only).
  - Merged main; pushed 5537db23 for the one workflow run, at the coordinator's word: desktop run 51118572849.
- 2026-12-22T17:20Z Desktop run 51118572849 on 5537db23: success, every job green (plan, compositor parts 1 to 4, touchpad).
  - Step display_props, part 3: 3 PASS on pixman and 3 PASS on gles, 0 failed, 0.1 s each.
  - The three checks: the empty answer with its reason, exactly the fields ok, connectors and why, and the output unchanged after asking.
  - This run is also the rerun of the step without the unknown-field line.
- 2026-12-22T17:22Z done
- 2026-12-22T17:24Z Result: landed by the coordinator as b5a4aa8a, on desktop run 51118572849.
  - It adds the control request display_properties, read-only, which names no screen.
  - Its headless check step passes on pixman and gles.
  - Its unit tests decode an EDID built in the test and refuse broken EDIDs without a panic.
  - Clean-up: one remote job removes the patch files I left on the remote machine.
- 2026-12-22T17:37Z Clean-up done: remote job 20261222-172425-f2c9 removed the patch folder and the applied diffs, and checked both are gone.
- 2026-12-22T17:45Z Clean-up, second part: remote job 20261222-174323-80f4 removed build/t292-sys and build/t292-target from every slot (948 MB); a listing found none left. My own scratch files are removed. The branch stays, as the coordinator ruled.

## Result

On main as b5a4aa8a: the compositor's control socket answers a read-only display properties request (connector, CRTC and primary plane properties, and the screen's color data from its EDID), with nothing that names a screen.
Checked: desktop run 51118572849 on the landed head, every job green; the coordinator read the step's lines on both renderers (3 checks each, 0.1 s). The compositor's files on main did not change between the branch's base and the landing.
Not checked: a real screen. That reading is the OS coordinator's (T529), who is told.
