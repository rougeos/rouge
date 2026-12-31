---
id: T1610
title: Preview: sign a document
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-30T23:19Z
parent: T103
---

## Goal

A person can sign a document in Preview.

The owner, 2026-12-26: "Random: One feature we'll need in preview is signature support."

It is a feature for after the first version, which only views (T103).

How the OS coordinator reads it, not confirmed by the owner: as in Preview on macOS. A person makes a signature once, by drawing it on the trackpad or by holding a signed paper up to the camera. It is kept, and is then placed on any PDF.

Another thing has the same name: a digital signature made with a certificate, which proves who signed and that nothing was changed since. Whether that is wanted too is a question for the owner when the design starts.

Points for the design:

- Preview's reader only draws pages today. Signing needs something that writes a PDF, which is a new part to choose, with its license.
- The document has to reach Preview for writing. The way it is handed over now is read-only (T701, T844).
- A signature is a private thing. It is kept where no other app can read it, and it is the person's own, one account's not another's.
- The camera is asked for only when the person chooses that way.
- Kit has a drawing area to provide, if the trackpad is one of the ways.

## Done when

- [ ] The owner has said what signing covers: a drawn signature, one made with a certificate, or both
- [ ] A signed PDF opens with its signature in place in Preview and in two other readers
- [ ] The kept signature cannot be read by another app, seen in the image test

## Log

- 2026-12-30T23:19Z assigned: apps-coordinator
- 2026-12-30T23:19Z Placed after Preview’s first release. Keep the form of signature open until the design round. T643 and T103 cover viewing first.
