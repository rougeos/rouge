---
id: T694
title: The apps menu shows an entry that starts nothing
status: done
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T12:51Z
---

## Goal

Every entry in the apps menu starts something.

The image carries cups.desktop, 'Manage Printing', from freedesktop-sdk. It runs htmlview, a program that is not in the image, so a click does nothing. Printing itself is not affected.

## Done when

- [x] cups.desktop is not in any image
- [x] The lint job refuses an image with a visible app entry whose program is not in it

## Log

- 2026-12-23T08:59Z started
- 2026-12-23T08:59Z Delegated agent: started, on base/scope-and-entries from main.
- 2026-12-23T09:09Z The entry is taken out by an integration command of the images' common stack (oci/stack.bst), our way of leaving a file out; the compose's exclusion only knows whole split domains.
  - It declares no kind of file, so the MIME cache built before it stays the same; the lint compares the two.
  - The lint now refuses a visible entry whose program or TryExec is not in the image, with 16 self-test cases.
- 2026-12-23T09:10Z Pushed to base/scope-and-entries; the run's lint shows it in every image.
- 2026-12-23T10:03Z Seen in run 51294640484's lint: each x86_64 image has one entry fewer (2 in the products, 3 in the TEST image), none without its program, and the MIME cache matches.
- 2026-12-23T10:56Z The full run 51304843662 is green: the entry is in no image, on both architectures, and the lint's new check passes in each. Ready for the coordinator.
- 2026-12-23T12:51Z checked: cups.desktop is not in any image
- 2026-12-23T12:51Z checked: The lint job refuses an image with a visible app entry whose program is not in it
- 2026-12-23T12:51Z Coordinator: landed on main in 5f90945bc; cups.desktop is removed in the image's last layer, and the lint job checks the entries of the built image
- 2026-12-23T12:51Z done
