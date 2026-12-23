---
id: T784
title: Files — Move to Trash and put back without overwriting
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T12:05Z
parent: T723
---

## Goal

For the Home-only proposal in T721, Files needs a reversible move to the protected Home Trash from T724. Agree on the smallest operation with Apps. Start with generated files in a disposable Home.

Two items can have identical names. An occupied name, a changed original folder or an unsupported volume must never destroy either item.

## Done when

- [ ] Cover exact filename bytes, same-volume moves, repeated names, links and conflicts. Preserve the source on refusal.
- [ ] Expose failures and recovery information to Files for Undo and Put Back. Leave UI, permanent deletion and the portal permission separate.
