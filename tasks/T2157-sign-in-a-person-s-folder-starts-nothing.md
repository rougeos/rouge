---
id: T2157
title: Sign-in: a person's folder starts nothing that nobody needs
status: done
owner: os-start-places
area: os
created: 2026-12-27
updated: 2026-12-28T01:45Z
parent: T114
---

## Goal

Some folders of a person's are read at sign-in though nothing of ours needs them. Stop reading them, by configuration, one place at a time, each with a check on the image.

- Container unit files of a person's: the generator reads the image's folders only.
- A person's temporary-file rules.
- D-Bus service files: the image's win, the person's data folder is not read, Flatpak's exports stay, after the image's.
- Linger: a person does not turn it on for themselves.
- PipeWire and WirePlumber files of a person's, if nothing of ours uses them and the change is small.

Units in the runtime folder and the windows that come back stay as they are.

## Done when

- [x] Each closed place has a check that puts a harmless file there and finds it not read after the next sign-in
- [x] The desktop comes up unchanged: the play group and the groups of the new checks are green
- [x] Spec 32 section 3.2 text handed to the coordinator

## Log

- 2026-12-27T18:09Z Started on base/start-places-2; reading the sources of dbus, podman, pipewire and wireplumber for the image's versions
- 2026-12-27T18:25Z Each place closed by a commit of its own on base/start-places-2 and checked in G33 on a running image here: every closed-place check fails on the old image and holds with the new files laid over it; the desktop of the test account came up with no failed unit. Pushed for the run.
- 2026-12-27T18:57Z Run 52152125255: the graphics part failed because the sound tools' server never answered with the first way of closing the sound settings. Fixed with another setting of PipeWire's own, G33 now asks the server to answer; verified on a running image. The fix is pushed once the run's remaining parts have given their result.
- 2026-12-27T19:14Z Run 52152125255, the rest: every accounts part but one green; that one failed on the check's own name matching, and the play part on a sign-out made slow by the same stuck sound server. Both fixed; pushed again.
- 2026-12-27T19:57Z Run 52158127114 on base/start-places-2 (802afefcd) is green: the sign-in check, the F16 check, the play and graphics parts and every accounts part. Spec 32 section 3.2 text goes to the coordinator with the report; not merged.
- 2026-12-27T19:57Z checked: Each closed place has a check that puts a harmless file there and finds it not read after the next sign-in
- 2026-12-27T19:57Z checked: The desktop comes up unchanged: the play group and the groups of the new checks are green
- 2026-12-27T19:57Z checked: Spec 32 section 3.2 text handed to the coordinator
- 2026-12-27T20:10Z Merged the fourteenth joint branch into base/start-places-2; G32 now gets its sound settings from a copy of the image's folder that a drop-in of its own names. On a running image here G32 is green with the rule and red without it. Pushed for the run.
- 2026-12-27T20:41Z Waiting on run 52164728723: its two image builds have run for over an hour.
- 2026-12-27T21:23Z Run 52164728723 (graphics, boot with the sign-in check, lint) and accounts-root run 52164728623 are green on base/start-places-2 at c103eea89. Ready for the fifteenth joint branch.
- 2026-12-27T23:08Z blocked: Accepted; in the fifteenth joint branch, whose full run is going. The spec's text is in the branch.
- 2026-12-28T01:45Z done

## Result

On main with the fifteenth joint branch: nothing starts at a sign-in from the places that nobody needs (G33).
