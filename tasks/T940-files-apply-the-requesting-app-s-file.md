---
id: T940
title: Files — Apply the requesting app’s file type filters in Open and Save
status: queued
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:27Z
parent: T659
---

## Goal

The current Files prototype refuses requests with filters. Applications commonly ask for only pictures, a particular document format or all files.

Use the shared chooser work in T935 and T936. Keep display filtering separate from granting access. First compare the existing type information with these requests, then try the missing pieces in isolation.

## Done when

- [ ] Agree with Kit T935 how filter identity, an initial filter, MIME types and name patterns are represented. Document the behavior for unsupported options and an absent or mismatched initial choice.
- [ ] Exercise common requests in a generated Home. Keep folder navigation and the Save draft when switching types. Verify file choices, byte names, cancellation and the filter sent back without a real grant.
- [ ] Review against the Kit contract. Keep the dialog design in T659 and verify any production change on both Linux targets before landing.
