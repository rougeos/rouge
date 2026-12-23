---
id: T849
title: Preview — Connect the reviewed viewer to the read-only document reader
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:28Z
blocked: Ready for Apps review. Live launch needs the enforced read-only handoff and current viewport measurements. Linux and installed opening remain outstanding.
parent: T643
---

## Goal

Use the T643 design with the T738 and T765 reader on a separate branch. The owner selected the wider title spacing and prefers one point per image pixel. Work with the shared toolbar and Kit’s read-only viewer declaration. A document should be viewable without access to its siblings.

Keep the sample preview available. A second document’s window policy, the first PDF window size and restoring a window are separate from this viewer.

## Done when

- [x] Draw the shared viewer from the document controller. Verify image dimensions and zoom at 1× and 2×, small pictures, PDF page changes, unreadable files and late replies.
- [ ] Check the read-only declaration and launch requirements with Kit and OS. Report missing integration explicitly. Verify both Linux targets before landing and keep installed opening checks in T643.

## Log

- 2026-12-23T14:06Z started: Comparing the owner-reviewed design against the Files-independent document reader and Kit’s current title, sizing and read-only launch support. Preserving all T643 sample entries.
- 2026-12-23T14:07Z The current Kit on main can draw decoded pixels, but lacks T668 initialContentSize, T667 title spacing and the D239 read-only declaration. Requested the checked revisions for independent integration checks. Keeping launch policy separate from the viewer.
- 2026-12-23T14:11Z The single-document viewer now reads generated paths through documentSource and useDocument and displays decoded pixels with the shared controls. A first integration check preserved 864 × 540 points at 1× and 2×, despite different requested pixel boxes. Non-text paths are explicitly rejected by the current text-only source.
  - Seven light and dark scenes drew offscreen against a matching existing Kit host in scratch with the T667 title source. They use generated pixels in a fake controller. No native build, launch registration or change to T643.
- 2026-12-23T14:13Z Correction after checking Kit openRegularFile: it accepts a non-text entry name. The source now copies a mutable path once and keeps the parent and entry in bytes, with explicit path validation. Kit confirmed the current D239 key is only documented and cannot enforce viewing yet, so this work registers no MIME types.
- 2026-12-23T14:15Z Signed and verified cbcdab702 on kit/t849-preview-viewer from d725bb519. Mac passed 21 checks, including native generated file opens, one Linux byte-parent check skipped. Seven scenes drew at both densities in light and dark with generated pixels, using the existing f0c1236a6 host and T667 candidate in scratch.
  - Strict types passed on the branch, and separately against T668 fd797299a and T762 joint 5f027db1a. The older standalone scale branch predates current component types. Kit confirmed D239 and OS confirmed the installed key. A disposable declaration preserved the MIME types but dropped opensReadOnly. Preview therefore declares none. No launch, persistence, second window policy or PDF window size.
- 2026-12-23T14:15Z checked: Draw the shared viewer from the document controller. Verify image dimensions and zoom at 1× and 2×, small pictures, PDF page changes, unreadable files and late replies.
- 2026-12-23T14:15Z blocked: Ready for Apps review. Live launch needs the enforced read-only handoff and current viewport measurements. Linux and installed opening remain outstanding.
- 2026-12-23T14:23Z Reviewed one read-only document, byte paths, missing and damaged files, image sizes and PDF drawing. Published signed cbcdab702 for the next shared Kit check. Local results were 21 passes with the Linux byte name case skipped.
- 2026-12-23T14:28Z Kit T865 will expose the content size on first draw and resize. Keep a fixed example until then. The shared check will follow 1223z.
