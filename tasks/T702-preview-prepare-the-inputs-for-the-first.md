---
id: T702
title: Preview — Prepare the inputs for the first Flatpak trial
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T09:36Z
parent: T103
---

## Goal

Try Kit’s packaging command with an isolated copy of the Preview sample. Use the test id com.rougeos.Preview and the existing template icon. The real viewer, design approval and the OS image checks in T701 remain separate.

Check the generated metadata and desktop entry without registering an application or file type. The test declaration can name a JPEG and a PDF to exercise the handoff. It does not decide the list of supported formats.

## Done when

- [x] Prepare test folders for both architecture labels and compare their contents. Identify which metadata depends on the target.
- [x] Read the desktop entry and the requested permissions. Identify any mismatch with T701 and report it to Kit or OS.
- [x] Record what the trial proves and which work remains before packaging a real document viewer. Do not publish or install a sample.

## Log

- 2026-12-23T09:34Z started: Preparing a disposable copy of T643 with a template icon and test MIME declarations. Checking Kit package output for both architecture labels against T245 and T701.
- 2026-12-23T09:35Z Packaged the disposable T643 source twice with Kit from e5376fa44. Its CLI matches 4582bb74d. The isolated declaration added the template SVG, sample summary and description, and test types image/jpeg and application/pdf.
  - The framework manifest is a fixture reconstructed from os/elements/delivery/framework.bst and os/include/delivery.yml. The node-host and launcher pin 96c357391872 and freedesktop-sdk 26.08.6 give com.rougeos.Platform.Kit branch 96c357391872-26.08. No extension was built.
  - Both architecture folders contain 14 files each, with identical modes, six license files and the same 289,447-byte app bundle. Only the runtime and sdk values in metadata differ between x86_64 and aarch64.
- 2026-12-23T09:35Z checked: Prepare test folders for both architecture labels and compare their contents. Identify which metadata depends on the target.
- 2026-12-23T09:36Z The desktop entry is Exec=start --files %F. The start script passes arguments unchanged to the extension. The pinned declaration and argument readers accepted both folders, preserving zero, one and two generated paths, including a space.
  - Metadata asks only for Wayland and DRI. No Home, network or document write access is declared. As T701 found, ordinary Flatpak forwarding can still grant write access. The opener’s read-only portal route awaits the T625 decision. The test image also needs its per-app override to remove broad Home access.
- 2026-12-23T09:36Z checked: Read the desktop entry and the requested permissions. Identify any mismatch with T701 and report it to Kit or OS.
- 2026-12-23T09:36Z This proves the package inputs and argument parsing. The sample’s usePreview supplies no real document. Its MIME list and template icon are trial inputs.
  - A real package needs a reviewed viewer, launch handling including T661, the matching framework build and confined decoder through T681 and T675. PDF waits for Poppler commands in the extension. OS still needs to check actual access and opening on the image under T701.
  - No installation, export to a repository, file type registration, signing, publication, native compilation or launch took place. The registered design was unchanged.
- 2026-12-23T09:36Z checked: Record what the trial proves and which work remains before packaging a real document viewer. Do not publish or install a sample.
- 2026-12-23T09:36Z Reviewed the output trees, compared both bundles and checked the pinned readers against 96c357391872. The desktop command passes the original file list to the shared extension. No additional permission or packaging request emerged.
- 2026-12-23T09:36Z done

## Result

The Preview sample produced matching package inputs for both targets. Only the architecture names in runtime and SDK metadata differ. The launcher accepted zero, one and two test paths.

The test used a reconstructed framework manifest. No viewer was installed or published. T103 and T701 still need the real viewer on the image. T625 covers access to the original document.
