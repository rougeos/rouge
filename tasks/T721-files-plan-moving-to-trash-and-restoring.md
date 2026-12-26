---
id: T721
title: Files — Plan moving to Trash and restoring an item
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:27Z
parent: T118
---

## Goal

Identify what Files, the desktop and the OS already provide for reversible removal and putting an item back. Read T081, D196 and Q179 first. Keep the user’s ability to undo an action distinct from snapshot recovery.

Prepare a recommendation for the owner on where Trash belongs and what to do if moving an item is not possible. Research only. Do not delete, move or restore files or change the system.

## Done when

- [x] Trace the existing Files, Kit, OS and portal boundaries from the repository. Separate established behavior from open decisions.
- [x] Compare the viable storage and restore models for Home, repeated names, missing parents and other volumes. Include what an app or another account can see.
- [x] Report a recommendation, implications and remaining owner decisions. Record major choices in Tasks before implementation.

## Log

- 2026-12-23T10:25Z started
- 2026-12-23T10:26Z T081 observed Finder’s Command+Delete for Move to Trash. It gives a comparison only. Files has no such command or restore store in the current tree.
  - FolderCache checks Home-relative byte keys and pins the listed directory. Kit fs only renames within one open directory. Moving out and putting back need a supported no-replace move between two open directories.
  - D196 records a coordinator interpretation for a file an app already has. OS still has Q179 and T345 open. The TEST Flatpak ceiling lists org.freedesktop.portal.Trash under #open. Spec 34 §110 describes a frontend and document portal. I found no end-to-end Trash trial or restore contract in our tree.
- 2026-12-23T10:26Z Spec 34 §4, line 110, is the session evidence. Missing desktop backends alone do not establish whether the frontend can move an item. Verify its actual destination on the image before promising compatibility.
  - The host XDG data directory under config and the Files database under apps both sit outside the user mount in specs 03 §4 and 04 §§1,9. A rename from Home to either cannot be assumed atomic. A hidden folder inside user can accept a same-mount rename, but Files currently lists dotfiles and a program with the Files permission can read and alter that folder and its origin records. Owner-only permissions distinguish local accounts, not processes of the same account.
  - A protected location outside the shared view on the same mount would preserve cheap moves while limiting that access. This requires an OS isolation design and proof on the image. A separate mount or central store adds copy and recovery costs, especially for a nonempty tree. An external device would need its own local bin and account separation, with recovery unavailable while unplugged.
- 2026-12-23T10:26Z checked: Trace the existing Files, Kit, OS and portal boundaries from the repository. Separate established behavior from open decisions.
- 2026-12-23T10:26Z checked: Compare the viable storage and restore models for Home, repeated names, missing parents and other volumes. Include what an app or another account can see.
- 2026-12-23T10:26Z Recommend one Trash view in Files with Put Back and Undo targeting the same individual entry. Limit the first version to Home, in an account-only location on the user mount with OS protection from ordinary app grants. Require one compatible destination for Files and any future portal.
  - Record exact relative name bytes, original parent identity and deletion time under a unique entry ID. Repeated names stay separate even within one second. Prepare a recoverable record before moving. Reconcile interruptions without removing an unmatched payload or trusting an arbitrary path.
  - Put Back uses the original parent only if unchanged and reachable without following links. Never overwrite. Offer another name or a folder in Home on conflict, missing parent or redirected path. Cancellation leaves the item in Trash. Move a selected link itself or refuse it.
  - If the source volume, permissions or storage cannot support that move, leave the item alone and explain. Defer external volumes, permanent deletion and automatic emptying. Undo targets the exact move. Spec 09 describes separate history and agent-task undo that may lack this version and may retain older copies after emptying.
- 2026-12-23T10:26Z For the owner before design or implementation, decide whether to require the protected Home bin or accept visibility to apps granted Files access, whether refusal on unsupported storage and manual conflict resolution fit, and when an explicit Empty action should exist.
  - OS and desktop should test the current portal on a disposable image, account separation and the storage arrangement. Q179 still covers whether an app can move a file it already has. This proposal grants no portal listing, restoration, emptying or new file access. Kit should review a two-parent no-replace operation once storage is chosen.
- 2026-12-23T10:26Z checked: Report a recommendation, implications and remaining owner decisions. Record major choices in Tasks before implementation.
- 2026-12-23T10:27Z Checked D196, T345 and the account layout. T723 asks the owner about access and proposes a reversible Home-only first scope. OS T724 checks the actual image behavior. The portal permission in Q179 remains separate.
- 2026-12-23T10:27Z done

## Result

Proposed a single Files Trash view with Undo and Put Back. Review the owner’s answer in T723 and the image results from OS T724 before choosing storage or implementing file moves.
