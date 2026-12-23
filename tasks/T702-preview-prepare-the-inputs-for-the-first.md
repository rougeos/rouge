---
id: T702
title: Preview — Prepare the inputs for the first Flatpak trial
status: queued
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T09:32Z
parent: T103
---

## Goal

Try Kit’s packaging command with an isolated copy of the Preview sample. Use the test id com.rougeos.Preview and the existing template icon. The real viewer, design approval and the OS image checks in T701 remain separate.

Check the generated metadata and desktop entry without registering an application or file type. The test declaration can name a JPEG and a PDF to exercise the handoff. It does not decide the list of supported formats.

## Done when

- [ ] Prepare test folders for both architecture labels and compare their contents. Identify which metadata depends on the target.
- [ ] Read the desktop entry and the requested permissions. Identify any mismatch with T701 and report it to Kit or OS.
- [ ] Record what the trial proves and which work remains before packaging a real document viewer. Do not publish or install a sample.
