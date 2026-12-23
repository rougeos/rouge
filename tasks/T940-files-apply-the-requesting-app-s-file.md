---
id: T940
title: Files — Apply the requesting app’s file type filters in Open and Save
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:33Z
parent: T659
---

## Goal

The current Files prototype refuses requests with filters. Applications commonly ask for only pictures, a particular document format or all files.

Use the shared chooser work in T935 and T936. Keep display filtering separate from granting access. First compare the existing type information with these requests, then try the missing pieces in isolation.

## Done when

- [ ] Agree with Kit T935 how filter identity, an initial filter, MIME types and name patterns are represented. Document the behavior for unsupported options and an absent or mismatched initial choice.
- [ ] Exercise common requests in a generated Home. Keep folder navigation and the Save draft when switching types. Verify file choices, byte names, cancellation and the filter sent back without a real grant.
- [ ] Review against the Kit contract. Keep the dialog design in T659 and verify any production change on both Linux targets before landing.

## Log

- 2026-12-23T17:31Z started
- 2026-12-23T17:32Z Kit confirmed separate declarations for filters, several files and several folders. Until Files can handle filters, the framework will refuse a nonempty filter list before invoking the chooser. The trial can exercise matching independently.
- 2026-12-23T17:33Z T936 rejects filters before listing. Files previewMime does not classify note.txt. The Kit Open With lookup is path-based and its answer carries a single fileKind.
  - Trying Kit’s existing Rust name and pattern matchers from e22e9b211 in scratch, with a generated ambiguity fixture and the T936 request code. T935 makes filters advisory.
- 2026-12-23T17:33Z Updated the trial to T935 at 72a0a39a9 and Kit e75a26b10. A nonempty list requires the filters capability. Omitted or mismatched hints start at index zero. A sole current filter arrives as one item at zero.
  - A choice with no active filter carries undefined. The service ignores invalid answer indices. Keep the local answer in range.
- 2026-12-23T17:33Z Kit T942 tracks matching names and MIME types for a whole batch without opening the files. T935 starts with the requested filter, or the first one if omitted. No filter is in use if there are none. A type is a hint, so the person can still choose other files.
