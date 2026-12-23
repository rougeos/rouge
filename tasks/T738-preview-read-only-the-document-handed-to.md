---
id: T738
title: Preview — Read only the document handed to the viewer
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:59Z
parent: T710
---

## Goal

Give the T710 controller a real, read-only source for the path handed to the viewer. Use Kit’s regular-file operation where supported and ask Kit or OS about any gap in reading an already granted document. A page change must not silently substitute another document under the same name.

Keep the source independent of the window count, initial size, installation and general grant policy. Use only generated files in an isolated trial. No changes to a launch route or a sandbox.

## Done when

- [ ] Check the exact granted name, regular files, an unavailable or changed document and cancellation. Do not enumerate siblings, edit the document, or request access to a broader folder.
- [ ] Use generated inputs with T710 to check two documents, a page change and closing while a read is pending. Count open handles and verify every handoff and release.
- [ ] Identify what can be checked with the actual Kit operation and what requires the T701 image trial. Review the source before integration and land only verified code.

## Log

- 2026-12-23T10:59Z started: Checking whether Kit can read and pin the exact document handed to Preview, including portal and byte names, using only generated inputs. No launch or grant changes.
