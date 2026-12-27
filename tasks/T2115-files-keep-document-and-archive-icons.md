---
id: T2115
title: Files — Keep document and archive icons when two filenames look alike
status: in-progress
owner: apps-list-kind
area: apps
created: 2026-12-27
updated: 2026-12-27T16:18Z
parent: T2112
---

## Goal

T2112 found that a disambiguated label can hide a file extension from the icon picker. A raw byte followed by .PDF and a literal escape spelling get different icons despite having the same kind.

Use the stored name for classification in the landed List. Keep display labels, selection and thumbnail eligibility unchanged.

## Done when

- [ ] Check pairs for PDF, TXT, md, ZIP, gz and tar alongside image, mixed case, unknown, folder and symbolic link controls.
- [ ] Review the focused table and thumbnail checks and the normal combined runs. Check the result on main.

## Log

- 2026-12-27T15:39Z blocked: Waiting for the List and shared thumbnail cache in Kit build 42. Base the change on those files after landing.
- 2026-12-27T15:47Z blocked: Waiting for the List after the first-frame correction. Keep the icon change separate from that repair.
- 2026-12-27T16:17Z unblocked: Build 43 now has the full List patch. Prepare and test the icon correction on an isolated copy of that combination. Apply it to main only after those files land.
- 2026-12-27T16:17Z assigned: apps-list-kind
- 2026-12-27T16:18Z started: Checking the combined List and thumbnail cache against generated filenames with the same visible spelling.
