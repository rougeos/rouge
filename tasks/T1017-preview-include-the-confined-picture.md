---
id: T1017
title: Preview — Include the confined picture helper in the shared Flatpak extension
status: done
owner: t1017-stock
area: os
created: 2026-12-23
updated: 2026-12-25T21:20Z
parent: T245
---

## Goal

T1014 found that Preview inside a Flatpak cannot read even one PNG. Kit needs a fixed path to the T675 helper and its image decoders in the extension built for T245.

Start with images. Keep the PDF programs a separate decision as recorded in T701. The reader must work without granting Preview access to a folder.

## Done when

- [x] Agree on a fixed path with Kit and verify that the shared extension carries the helper and its image decoders on both architectures. Record the added size.
- [x] Check a confined read from a generated image on the full platform with Kit. Record what was tested in T701, separately from a disposable runtime and the document access trial.

## Log

- 2026-12-23T22:30Z From T1016: Kit's one call for pictures is the only thing that starts the extension's helper, at /app/lib/kit/libexec/rouge/picture-helper with its decoders beside it. Nothing else is needed from the extension for pictures.
- 2026-12-23T23:45Z Written on base/desktop-pin5 (T1110), not pushed and not run on an image yet.
  - The extension carries the helper and its decoders at the agreed path, the image's own files. The PDF decoder is left out until Poppler's two programs come (T701).
  - The build stops if a decoder links a library that is neither in the stock platform's list nor brought by one that is. It prints the added size.
  - DL1 starts it from inside the TEST app with the framework's own command: a JPEG, a PNG, and a refusal without a sandbox of its own. The platform there is a stand-in, with the stock platform's own flatpak-spawn.
  - The image test runs on x86_64 alone; on aarch64 the build is what is checked.
- 2026-12-24T11:46Z Apps T1419 decoded a real JPEG and PNG with the saved Preview bundle, image helper and native module in a fresh arm64 TEST account on 51564225700. Pixel hashes matched and each image was released.
  - This headless process used the image directly, outside Flatpak. A confined read through /app/lib/kit/libexec/rouge/picture-helper and flatpak-spawn on the stock Platform still needs verification. T1422 prepares Preview for the matching extension.
- 2026-12-25T20:30Z assigned: t1017-stock
- 2026-12-25T20:30Z Handed out. What is left is one thing: the delivery test runs on the stock Platform from Flathub instead of our stand-in, with an app of ours, the framework's extension and a picture read in its own sandbox. First on arm64 in a virtual machine, then on the x86_64 test PC by the OS coordinator. It also answers what T245 and T701 still ask about the platform.
- 2026-12-25T20:30Z started
- 2026-12-25T20:32Z Took the newest green base run on main: 51810335045 (commit c4fd385c8). Making a VM of its aarch64 TEST image.
- 2026-12-25T20:36Z Written, not yet run: a --stock-platform option for the delivery test (mac-vm test-delivery, integrity.py), its checks in os/tests/stock-platform.py, and lab/stock-platform.sh for the test PC.
  - Read for x86_64 on the stock Platform 26.08 (Flathub, commit 55c0997eecae, 724.5 MB installed): every library in the closure of Node, the module, the helper, its decoders and the picture loaders is there, but libcares, which the extension carries.
  - Extension's helper with decoders: 1,850,496 bytes on x86_64, 1,872,136 on arm64 (base run 51810335045).
- 2026-12-25T20:46Z Run on arm64 (VM, TEST image of base run 51810335045) with the stock Platform 26.08 from Flathub, signature checked (commit c7ee145b703a, 770.7 MB): all 32 checks of the new command pass.
  - The TEST app installs, opens its window; JPEG, PNG and AVIF read with right size and pixels through the framework's own call; broken file damaged; no pixels without the right sandbox.
  - A probe in three decoder places reaches no account file, bus or network. All libraries are in the Platform or the extension (libcares only).
  - Files' trial shows the folder and reads the picture from its sandbox with no new permission. It draws no thumbnail in its own window at this commit (the picture readers are not wired to it), so that was not seen.
  - Now running DL1 to DL5 both on the stock Platform and on the stand-in.
- 2026-12-25T20:51Z DL1 to DL5 passed on arm64 both ways: on the stock Platform (87 checks) and on the stand-in (70). Pushed base/stock-platform (60e02c6e6, signed): --stock-platform option, os/tests/stock-platform.py, lab/stock-platform.sh for the x86_64 test PC, docs. Waiting for run 51846230060 (DL1 on x86_64, stand-in).
- 2026-12-25T20:51Z checked: Agree on a fixed path with Kit and verify that the shared extension carries the helper and its image decoders on both architectures. Record the added size.
- 2026-12-25T20:51Z checked: Check a confined read from a generated image on the full platform with Kit. Record what was tested in T701, separately from a disposable runtime and the document access trial.
- 2026-12-25T21:17Z Run 51846230060 on base/stock-platform passed (DL1 to DL5 on x86_64 with the stand-in). Ready for the coordinator: review and merge, then on the test PC: lab/stock-platform.sh 51810335045. Open: Files draws no thumbnail in its own window yet.
- 2026-12-25T21:20Z Run by the OS coordinator on the x86_64 test PC: all 32 checks pass on the stock Platform from Flathub, with the machine's own graphics card. JPEG, PNG and AVIF come out right, a broken file gives an error, and a probe in each decoder's place reaches nothing of the account, no bus and no network. The machine was left clean.
  - Files as a sandboxed app shows the person's folder there. Its window draws no thumbnail yet: that is Apps' (T524, T711).
  - Lands on main with the test's option and the lab script.
- 2026-12-25T21:20Z done

## Result

Our apps run on the stock Freedesktop Platform from Flathub, on arm64 and x86_64. The framework's shared piece carries the picture helper (1.9 MB), and an app reads a JPEG, a PNG and an AVIF through it, each in a sandbox of its own with no file of the account, no bus and no network.
