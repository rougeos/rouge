---
id: T1014
title: Preview — Package the first image window with a real entry point
status: done
owner: Preview delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:14Z
parent: T103
---

## Goal

The previous package trial exported the viewer with no way to start it. Rehearse a single generated image launch through the Kit app entry point with T910 and the current Kit package generator. Keep the T643 design intact.

## Done when

- [x] Generate trial and distribution inputs for both Linux targets. Check the read-only declaration, app identity, window minimum and exact path through a controlled first invitation. Distinguish generated metadata from executable behavior.
- [x] Account for no document, a later request and several documents without choosing a new window policy or launching a real app. Report the gaps to Kit. No install, desktop registration, grant or publication.

## Log

- 2026-12-23T20:09Z started
- 2026-12-23T20:10Z Found a separate decoding blocker. Kit readPicture chooses no helper inside Flatpak or on macOS. Reported to Apps for Kit. Testing the actual generated bundle separately from a positive control with a simulated decoder.
- 2026-12-23T20:11Z Regenerated with current Kit 8297f3d5e after the initial 56ba3bf8f run. T910 source 05a258eee type checked with the isolated entry. Both IDs and both target labels passed package and service checks. The 500 × 320 minimum, read-only flag and one image/png type agree. All four generated bundles are byte-identical. The declaration and T702 framework descriptor remain trial fixtures.
- 2026-12-23T20:12Z All four generated bundles reached the correct synthetic PNG through Kit’s parser, launch queue, actual viewer and controlled file host. Verified parent identity, exact UTF-8 filename, one read-only open and one close. The unaltered package reported unsupported, with no pixels. The trial ID emits a namespace warning but is accepted.
  - A separate positive control substituting a picture response requested 320 × 200 proportional content and emitted one image operation. No-document, two-path and later launches were observed without choosing multi-window behavior. Sent Apps the T681 gap and warning for Kit.
- 2026-12-23T20:13Z Fresh generation matched all 68 retained files byte for byte including modes. The package bundle is 329,860 bytes with digest 3d46358ed512. Replayed all four variants and verified separate positive-control cleanup. This Mac check used generated files and a controlled host. Native MIME validation, bus, installed grants, actual decoding and window geometry remain open.
  - The coordinator requested scheduling the packaged decoder in Kit T681. T685 holds additional documents. The isolated entry is not a proposed policy.
- 2026-12-23T20:13Z checked: Generate trial and distribution inputs for both Linux targets. Check the read-only declaration, app identity, window minimum and exact path through a controlled first invitation. Distinguish generated metadata from executable behavior.
- 2026-12-23T20:13Z checked: Account for no document, a later request and several documents without choosing a new window policy or launching a real app. Report the gaps to Kit. No install, desktop registration, grant or publication.
- 2026-12-23T20:13Z blocked: Waiting for Apps review. Installed delivery remains with T103, T681 and T844.
- 2026-12-23T20:14Z unblocked: Reviewed both package identities and both target labels, the unchanged viewer and the separate control. The delivery blockers are recorded under T103.
- 2026-12-23T20:14Z done

## Result

The generated entry reached the T910 viewer and closed its one document. The unchanged package returned unsupported. Only the separate control produced pixels.

Kit T1016 and OS T1017 cover the missing image reader. This trial did not install Preview or decide how to handle additional documents.
