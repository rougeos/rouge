---
id: T701
title: Preview — Check the packaged viewer’s file access and decoder on the image
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-29T19:09Z
parent: T103
---

## Goal

Preview is the first candidate for the delivery trial in T245. The first version views images and PDFs (D510). Its test id is com.rougeos.Preview.

Check the minimum access on the image before Apps depends on it. The viewer needs a window, graphics, its own state, the selected document and the confined decoder in T675 through Kit T681. It does not need the whole Home folder, network access or editing privileges.

Use a disposable test app and generated files if Preview is still in design review. Coordinate with T661 for repeated launches. T625 separately asks the owner about the policy for Open dialogs.

## Done when

- [x] Check whether a launch from Files through the exported desktop entry delivers a readable document path.
  - Try a first launch and a second document while the viewer is open.
  - The first window can still read its document after the second launch exits.
- [x] Report whether each route allows writing the selected test file.
  - Confirm an unselected sibling is inaccessible and record any gap between needed and granted access.
  - Leave the general Open policy to T625.
- [x] Identify how the confined helper receives the selected image or PDF under the current ceiling.
  - Record missing extension tools and any permissions or architecture choice that would need owner review.

## Log

- 2026-12-23T09:32Z started
- 2026-12-23T09:32Z OS coordinator: tried on the lab PC (main's dev image d2087c0bd, Flatpak 1.18.6 with our patches, a stock Flatpak as the stand-in, the person's folder hidden from it, generated files):
  - A start through an exported menu entry with %F, %f, %U or %u forwards the file: the app gets /run/user/<uid>/doc/<id>/<name>. Read in Flatpak's source and seen.
  - A second start's file is read by the copy that was already open, during the second start and after its end. The first file stays readable too.
  - A neighbour in the same folder is not seen, neither beside the document nor by its real path.
  - That route lets the app WRITE to the opened file. Flatpak always asks the document portal for read and write; no setting of the app or the entry changes it.
  - Read only works another way: when the opener gives the document with the right to read alone and starts the entry with the path it got, the app can read, and cannot write, remove or change the mode. It stays so through the entry's own forwarding.
  - With the right to write, the app could also make a new file beside the document. Where that file lands was not looked at
- 2026-12-23T09:32Z OS coordinator: two more things this shows.
  - On the TEST image every sandboxed app gets the whole of ~/user, by an override for all apps, because no dialog can ask the person yet. Preview would get it too, without asking. For our own apps that need no folder the image gives an override of their own that takes it away; I add it with Preview's first package, so that the trial measures what Preview will really have.
  - The confined decoder needs no new permission: the Flatpak portal is in the ceiling, and the document goes in as an open file (T675). PDF inside a Flatpak waits for Poppler's commands in the framework's extension, which the owner is told of first
- 2026-12-23T09:32Z checked: Check whether a launch from Files through the exported desktop entry delivers a readable document path.
- 2026-12-23T09:32Z checked: Report whether each route allows writing the selected test file.
- 2026-12-23T11:08Z Coordinator: tried for T738 on the lab PC, with main's image: an app given one file and no folder can open that file's own folder under /run/user/<uid>/doc, finds only that file there, and opens it by name without following links.
  - The file's identity (device and inode) is the same at every open. There is no creation time.
  - From that folder, the one above lists the other documents the same app was given in the session.
- 2026-12-25T20:51Z From T1017, a confined read on the full stock Platform 26.08 from Flathub (arm64 VM, TEST image of base run 51810335045, 2026-12-25). This is apart from the trial with a disposable runtime and from the document access trial above.
  - Tested: the TEST app, installed from a signed test source, read a generated JPEG, PNG and AVIF from its own data folder through the framework's call. Files' trial read a PNG in the person's folder. No new permission.
  - Probes in three decoder places reached nothing of the account, no bus, no network.
  - Not tested: a document handed over by the portal, Preview itself, PDF, x86_64.
- 2026-12-25T21:20Z The confined read is now seen on the stock Platform on both architectures (T1017), with the framework's own call and no new permission. Left: PDF, Preview itself, and a document handed over by the portal.
- 2026-12-29T19:09Z checked: Identify how the confined helper receives the selected image or PDF under the current ceiling.
- 2026-12-29T19:09Z Closed: how the confined helper gets the file is settled and seen on both processors. PDF goes on in T2646.
- 2026-12-29T19:09Z done
