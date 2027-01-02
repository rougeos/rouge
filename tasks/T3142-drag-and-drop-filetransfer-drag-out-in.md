---
id: T3142
title: Drag-and-drop: FileTransfer drag-out in Files + compositor drop-only text/uri-list portal rewriting for sandboxed apps
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T23:44Z
parent: T1627
---

## Goal

Make dragging files from Files into strictly sandboxed Flatpaks work universally — both for standard portal-aware toolkits (GTK, Qt, Electron) AND for text/uri-list-only Wayland/XWayland apps (such as winit/ArtCraft, SDL, Java, custom Rust/C++ apps) without requiring app patches or relaxing app folder permissions.

The owner, 2027-01-01 (approving FileTransfer drag-out + compositor drop-only text/uri-list rewriting): "Yeah that could work. Go."

Two coordinated parts (coordinate design & security review with os-coordinator before coding):
1. Standard FileTransfer drag-out (Kit + Files): register dragged files with org.freedesktop.portal.FileTransfer and offer both application/vnd.portal.filetransfer and text/uri-list on the Wayland drag source so GTK/Qt/Electron Flatpaks work natively through the standard portal path.
2. Compositor drop-only text/uri-list rewriting (desktop/compositor + portal bridge): when a real user drop (wl_data_device.drop) lands on a sandboxed Flatpak window (identified by its Wayland security context in sandbox.rs) and the receiving app reads text/uri-list instead of application/vnd.portal.filetransfer, mint per-app document-portal paths for ONLY that receiving Flatpak app ID and rewrite the text/uri-list pipe on the fly from host file:// paths to file:///run/user/<uid>/doc/<hash>/...

Hard security invariants (OS review mandatory):
- Drop-only grant: NEVER mint document-portal access (and never leak host paths) during drag hover/enter/motion — only on a real physical drop over the target window.
- Source authority: only register files the drag source itself is authorized to share (e.g. unsandboxed Files or paths/doc-portal fds already owned by the source — a sandboxed drag source must never trick the compositor into exposing arbitrary host paths).
- Compositor safety: non-blocking helper/async bridge with bounded URI count/bytes so a slow portal or stalled client never freezes the compositor.

## Done when

- [ ] Design and security boundary reviewed and approved by os-coordinator (drop-only grants, source authority, no hover leakage, non-blocking compositor bridge)
- [ ] Files and Kit offer FileTransfer (application/vnd.portal.filetransfer + text/uri-list) when dragging files out of Files
- [ ] Compositor transparently rewrites text/uri-list on real drop onto sandboxed Flatpaks to per-app /run/user/<uid>/doc/... document-portal paths
- [ ] Verified end-to-end on both architectures: dragging a file from Files into both a FileTransfer-aware Flatpak (GTK) and a text/uri-list-only sandboxed Flatpak (e.g. winit/ArtCraft) opens the dropped file with zero extra folder grants, while hover-only across another sandboxed window leaks/grants nothing

## Log

- 2027-01-01T23:44Z started
- 2027-01-01T23:44Z Stage 1 design written, no product code; for OS's security reading.
  - A sandboxed app gets no byte of another app's drag before the drop; reads are held until then. Then read-only, for that app alone, and only from a source that handed over its files itself (FileTransfer).
  - Paste: a grant only for the paste keys or the desktop's Paste; an app's own right-click Paste cannot be told from another click, so it gets no files.
  - One bound, all or nothing: 500 items.
- 2027-01-01T23:44Z The design is read by Kit's coordinator and with OS for its security reading. The compositor's part comes first, before Files lets files be dragged out (T3143)
