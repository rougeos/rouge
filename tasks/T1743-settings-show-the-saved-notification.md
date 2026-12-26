---
id: T1743
title: Settings — Show the saved notification choice for each app
status: in-progress
owner: Settings permissions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:50Z
parent: T498
---

## Goal

Follow the same answers as the desktop’s notification receiver. Start with the saved answer from OS T1733. A failed read leaves the answer unknown. Show only what the service confirms after a change. Removing and reinstalling an app must not carry a pending change to the new copy.

Start with a private controller trial against generated replies. Keep the Settings design in T372. Do not settle the owner’s first-launch choices in T1733.

## Done when

- [ ] Check two readers, a change in another window, a late save after removal and reinstall, and a lost reply. Read again on Changed or an uncertain result. Keep an unanswered question distinct from a refusal.
- [ ] Review with Kit and OS. Once the design is approved, verify a change in the installed Settings app against the desktop receiver. Confirm that quitting an app is unnecessary for a change to notifications.

## Log

- 2026-12-26T17:48Z Reviewed the T1733 proposal with OS. A list of 1,000 answers with 192-character IDs uses 267,026 bytes, beyond the proposed 256 KiB. OS will size the reply for the full set and cover it with a test.
  - Settings will supply the revision it read. OS will report Changed for an older one. The later change notice will update other open windows. Requested the public Kit reader in T1744.
- 2026-12-26T17:48Z OS confirmed a revision from zero through 2^53−1. Forget advances it even when an app had no answers. Reinstalling it therefore invalidates the old row.
- 2026-12-26T17:49Z Kit accepted T1744. Settings will use the public system package. The notification receiver has its own reader. OS fixed the first interface. A successful save includes the new answer and revision. A lost reply or Failed needs a fresh reading without another automatic save.
- 2026-12-26T17:49Z started
- 2026-12-26T17:50Z T1744 has not exposed its reader yet. The trial will use generated method replies and two mounted readers for one app. A per-app reading identifies an unanswered word explicitly. Another app changing still invalidates the account revision. I will route focus through Kit’s recording host and hold replies across refresh and removal.
