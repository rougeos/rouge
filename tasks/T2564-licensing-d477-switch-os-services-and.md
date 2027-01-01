---
id: T2564
title: Licensing (D477): switch os/ services and tools to GPL-3.0-only
status: done
owner: os coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T23:17Z
---

## Goal

Decision D477 (owner, 2026-12-29, superseding D122) sets the repository default license to `GPL-3.0-only` (`kit/` stays `MIT OR Apache-2.0`), while keeping external GPL/LGPL/MPL code strictly separate with its own `NOTICE`.

Once Kit lands the shared `settings-notices.toml` / `notices.py` / `spdx.py` update for D477:

- Update Rouge-authored `os/*/LICENSE`, `os/services/*/LICENSE`, and `os/**/Cargo.toml` license fields to `GPL-3.0-only`.
- Keep `os/system-programs/rule.bpf.c` (`MIT OR GPL-2.0-only`, D438) and external patches (`os/patches/`, D423) strictly separate with their existing `NOTICE` / `COPYING` files.
- Verify `os/tools/check-sources`, `os/tools/own-elements license-texts`, and `os/tools/service-check` stay green.

## Done when

- [x] Every Rouge-authored LICENSE file and Cargo.toml under os/ declares GPL-3.0-only
- [x] External GPL, LGPL, and MPL files and patches remain strictly separate with their own NOTICE and license texts (never mixed into Rouge-authored files)
- [x] settings-notices.toml, os/tools/check-sources, and os/tools/own-elements license-texts pass with the D477 split

## Log

- 2026-12-29T08:50Z Read. It waits for Kit's shared part (T2563), which comes after the seventieth desktop build, and goes into an image of its own turn after that.
  - Found beforehand: of the framework, only system programs of ours link code from os/ (the desktop's portal and the framework's system helper), and Kit's task already names the helper.
  - Two points for the split: a program of ours that is loaded into the kernel keeps its own terms, since the kernel's terms and version 3 do not go together. And the interface files of our services (.varlink) are also copied into the framework: which terms they carry is asked.
- 2026-12-29T08:50Z Settled by the lead coordinator on 2026-12-29, and to be recorded in D477:
  - the services' interface files (.varlink), and only those, are MIT OR Apache-2.0, each with a line that says so; the programs behind them are GPL-3.0-only; what is loaded into the kernel keeps MIT OR GPL-2.0-only (D438).
- 2026-12-29T08:56Z Owner (2026-12-29) explicitly confirmed os/**/*.varlink interface schema files stay MIT OR Apache-2.0 (with SPDX headers) while service implementations become GPL-3.0-only and kernel-loaded code like os/system-programs/rule.bpf.c stays MIT OR GPL-2.0-only (D438).
- 2026-12-29T19:01Z blocked: Waits for image 29 on main (T2622), which has the change
- 2026-12-29T23:17Z checked: Every Rouge-authored LICENSE file and Cargo.toml under os/ declares GPL-3.0-only
- 2026-12-29T23:17Z checked: External GPL, LGPL, and MPL files and patches remain strictly separate with their own NOTICE and license texts (never mixed into Rouge-authored files)
- 2026-12-29T23:17Z checked: settings-notices.toml, os/tools/check-sources, and os/tools/own-elements license-texts pass with the D477 split
- 2026-12-29T23:17Z done

## Result

On main with image 29: our own programs under os/ are GPL-3.0-only, the services' interface files stay MIT OR Apache-2.0, and what is loaded into the kernel keeps its own terms. The source checks hold the split.
