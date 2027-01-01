---
id: T2983
title: Accounts — Unify account layout under read-only Home (~/): files, apps, config, and visible trash (supersedes D415)
status: in-progress
owner: os-coordinator
area: os
created: 2027-01-01
updated: 2027-01-01T02:32Z
---

## Goal

Update the account volume layout so a person's read-only account root (~/, "Home") holds four visible sibling folders — files, apps, config, and trash — replacing ~/user and eliminating the hidden /home/.volume/<uid>/trash path (superseding D415).

Owner, 2026-12-31:

"For all this by the way: no need for complex migration scripts. We can just reset [the M1 Air] and [the test PC]."

"And let's call it files. Both the folder and in the UI. This way you have Apps and Files. Which makes sense. And Home is in the go menu, it's one level up and is the root of what the user can see. That also can't write anything in home, nor delete/rename anything."

Requirements:
- Rename ~/user to ~/files everywhere in the OS (account service, Flatpak grants/ceiling, dev environments, portals, tests, and specs).
- Place Trash visibly at ~/trash beside files/, apps/, and config/ under read-only /home/<user> (0750 root-owned so a user cannot create, write, rename, or delete top-level entries inside ~/).
- Preserve BOTH core guarantees: (1) sandboxed apps only ever receive ~/files (or subfolders) and their own ~/apps/<id> — never ~/ or ~/trash — so Trash remains 100% private from apps; (2) moving items between ~/files and ~/trash remains an instant same-volume rename (check whether mounting the user volume cleanly under /home/<user> or keeping the mount architecture lets ~/files <-> ~/trash rename atomically without hiding anything under /home/.volume).
- No legacy account migration script is required: the owner confirmed existing dev machines will be cleanly reset. Simplify/remove unneeded old-layout migration machinery where appropriate.
- Coordinate the exact paths, mount points, and cutover image with Kit and Apps, and write the decision record superseding D415.

## Done when

- [ ] Settle exact mount layout keeping ~/files and ~/trash visible under read-only ~/ with instant same-volume rename and strict app privacy (zero hidden /home/.volume)
- [ ] Replace ~/user with ~/files and update Trash to ~/trash across os/accounts, os/services/environments, Flatpak grants/ceiling, tests, and specs (no legacy migration needed)
- [ ] Record the decision superseding D415 and coordinate the paired cutover image with Kit and Apps

## Log

- 2027-01-01T02:26Z started
- 2027-01-01T02:26Z Settled and tried in a Linux machine: one mount at the person's Home, with files and trash as plain folders side by side in it.
  - A move to the Trash is one rename. Linux allows that only inside one mount and one volume, so two folders mounted beside each other would not do.
  - Home and the Trash's own folder are locked against any change of what stands in them, for the system's own programs too. This takes the place of the read-only mount.
  - A sandboxed app that is given the files sees no Trash.
  - An account of the old form is not moved and not touched: the sign-in says that an earlier version made it.
  - Kit, Apps and OS land together, with desktop 90. Images 37, 38 and the next one keep the old folders.
- 2027-01-01T02:32Z Step 1 (account service) in hand on base/home-layout.
