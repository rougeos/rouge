---
id: T849
title: Preview — Connect the reviewed viewer to the read-only document reader
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T643
---

## Goal

Use the T643 design with the T738 and T765 reader on a separate branch. The owner selected the wider title spacing and prefers one point per image pixel. Work with the shared toolbar and Kit’s read-only viewer declaration. A document should be viewable without access to its siblings.

Keep the sample preview available. A second document’s window policy, the first PDF window size and restoring a window are separate from this viewer.

## Done when

- [x] Draw the shared viewer from the document controller. Verify image dimensions and zoom at 1× and 2×, small pictures, PDF page changes, unreadable files and late replies.
- [x] Check the read-only declaration and launch requirements with Kit and OS. Report missing integration explicitly. Verify both Linux targets before landing and keep installed opening checks in T643.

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
- 2026-12-23T15:05Z Read-only review of cbcdab702 in a870cf48c. Exact byte paths, a changed document, cancellation and late frames have test coverage. Document identity starts with the first successful open. No live read-only launch is declared here.
  - A later page or zoom error removes the toolbar and the commands for returning to a working view. The noRoom controller test requests the next page directly. Recommend exercising that recovery through the viewer, keeping navigation available without drawing an old picture.
- 2026-12-23T15:08Z unblocked
- 2026-12-23T15:08Z Resuming the reviewed viewer in isolation on cbcdab702. Tracing zoom and page failures through the toolbar and controller with generated inputs, including document replacement. No change to launch registration or the design sample.
- 2026-12-23T15:09Z The first viewer is in Kit 51361676102 at a870cf48c. Check by 16:04 UTC. Recovery after an individual page fails is separate and still under review.
- 2026-12-23T15:12Z Reproduced lost Previous Page and Zoom to Fit through the actual command registry on the reviewed branch. Three generated recovery cases failed before changes.
  - The toolbar is mounted only when there are pixels. I will keep just the verified page count and document kind after a render failure, and clear them on a changed source or file version.
- 2026-12-23T15:12Z The four focused cases now pass with the real source, page controller and command registry around generated files. Previous Page returned to page one of the same PDF. Two explicit Zoom to Fit commands made one read each, including at the same size. A same-name selection started at page one, and an in-place file change discarded recovery.
  - All 24 controlled document checks passed. Rechecking the changed document on a later recovery request and comparing with the current shared Kit.
- 2026-12-23T15:13Z Staged four Preview files on kit/t849-preview-recovery for Apps review. All 25 generated document checks and the typecheck passed on the branch and with main 765ed2c13 Kit sources including T667. The last case replaced the file at its original path before Fit. The source refused the replacement and no fresh decode, old page count or pixels reached the viewer.
  - Recovery is available only after an earlier successful page and another verified read of the same version. No automatic retry. The reader and native file-open boundary used generated stand-ins. No design sample, native build, window, publication or installed handoff.
- 2026-12-23T15:13Z blocked: Waiting for Apps review of the recovery patch. Installed viewing still needs the read-only handoff, viewport measurements and both Linux checks.
- 2026-12-23T15:14Z Signed and verified local 3b974249b on kit/t849-preview-recovery. The four-file diff matches the reviewed patch and the worktree is clean. No push.
- 2026-12-23T15:15Z Reviewed 3b974249b against cbcdab702, including three failing command checks before the fix and 25 passes after. Sent the signed replacement for a joint check. OS T844 now checks the spelling of the read-only declaration. This does not enforce the grant.
- 2026-12-23T15:15Z blocked: Waiting for both Linux targets with 3b974249b. The earlier a870cf48c run covers the original viewer only. Live launch still requires a read-only grant and T865 viewport measurement.
- 2026-12-23T15:20Z The original viewer passed 21 checks on arm64 in 51361676102. The missing-helper case skipped. The pictures job failed on an unrelated emoji picker check. The new recovery command cases still need the next shared run.
- 2026-12-23T15:25Z Run 51361676102 ended with x86_64 skipped after the arm64 pictures failure. Keep 3b974249b in the next shared check.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
- 2026-12-23T16:30Z blocked: Kit 51375569159 passed the Apps suites on arm64. A Quick Look failure in Kit prevented x86_64. Waiting for both targets in 51380399829 at 2b074cd70 with the T102 fix. Check by 17:28 UTC.
- 2026-12-23T16:54Z blocked: On main in ea221dfb0. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Check the read-only declaration and launch requirements with Kit and OS. Report missing integration explicitly. Verify both Linux targets before landing and keep installed opening checks in T643.
- 2026-12-23T17:23Z done

## Result

The Preview document reader landed at ea221dfb0. Both Linux targets opened a selected document and refused a replacement or directory.

T910 covers the window, T844 the grant and T643 the installed viewer.
