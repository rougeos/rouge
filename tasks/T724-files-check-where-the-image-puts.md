---
id: T724
title: Files — Check where the image puts discarded files and who can see them
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T10:30Z
parent: T345
---

## Goal

Apps T721 needs a storage recommendation for reversible moves. Check the current Trash portal on a disposable account in a test image and identify what Files can rely on. Coordinate with the existing Q179 permissions review.

Use generated fixtures only. This is a feasibility check. Leave the product permissions and user volume layout unchanged.

## Done when

- [x] Report whether the current image can move a generated item from Home through the portal. Identify where the item and original location are kept, or what is missing.
- [x] Check whether an ordinary app with the standard Files permission can see those items and whether a same-mount move can coexist with keeping Trash private from that grant.
- [x] Report the result, limitations and any required Kit work to Apps for T721. Leave policy changes for the owner.

## Log

- 2026-12-23T10:29Z started
- 2026-12-23T10:29Z OS coordinator: tried on the lab PC (dev image c972fac7a, the test account, generated files, a stock Flatpak), everything removed after.
  - Today nothing can be moved to a trash. A plain program (GLib) gets 'Trashing on system internal mounts is not supported', and the Trash portal, which is in the image, fails for a sandboxed app the same way. The file stays where it is
  - The reason: the person's folder ~/user is a mount of its own, a subvolume, and GLib refuses such a mount unless it carries the option x-gvfs-trash
  - With that option set for the trial, the standard place works: ~/user/.Trash-<uid>, files/ and info/, with the original path and the time in a .trashinfo file. A plain program and a sandboxed app that has ~/user both landed there
- 2026-12-23T10:29Z OS coordinator: can a fast move and a private trash be had together: yes, tried.
  - A move inside ~/user is one rename: under 0.1 ms for a small file, a 300 MB file and a folder of 2,000 files. To ~/config or ~/apps it is refused (another mount), so it would be a copy
  - An app with ~/user reads the trash today. With one more line in the image's override for all apps (the trash's folder taken away again) it sees an empty folder there and the rest of ~/user as before. It could not rename or remove the folder, nor reach a file in it by a link
  - That app can still move a file to the trash through the portal, and does not see it afterwards
- 2026-12-23T10:29Z OS coordinator: limits.
  - The folder must be there before an app starts: an app opened earlier sees it once it is made. The account service would make it at the account's creation and at sign-in
  - What such an app writes into that folder itself is accepted and lost: it goes to an empty folder in memory
  - A file an app was only given (by the file dialog, or opened from Files) cannot go to the trash through the portal: the document's path is on a mount GLib refuses. That needs a change in the portal, or our own
  - Programs outside a sandbox see the trash. The folder's name carries the account's number
  - GLib's own list and restore (trash:) did not work in the trial, so Files reads the folder itself. Other disks were not looked at
- 2026-12-23T10:29Z checked: Report whether the current image can move a generated item from Home through the portal. Identify where the item and original location are kept, or what is missing.
- 2026-12-23T10:29Z checked: Check whether an ordinary app with the standard Files permission can see those items and whether a same-mount move can coexist with keeping Trash private from that grant.
- 2026-12-23T10:29Z checked: Report the result, limitations and any required Kit work to Apps for T721. Leave policy changes for the owner.
- 2026-12-23T10:29Z done
- 2026-12-23T10:30Z OS coordinator: the apps coordinator asks that an app's own writes into the hidden trash be refused visibly, and not accepted and lost. Flatpak covers a hidden folder with an empty writable one and has no setting for that; it would be a few lines more in our patch of Flatpak (the cover made read-only). Decided when the owner has answered T723
