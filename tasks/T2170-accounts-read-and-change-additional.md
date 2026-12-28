---
id: T2170
title: Accounts — Read and change additional languages and regional formats
status: done
owner: apps-disk-queue
area: kit
created: 2026-12-27
updated: 2026-12-27T20:51Z
parent: T2144
---

## Goal

Integrate the two optional fields in OS T172 with the account reader and Change. Keep the saved language order, and distinguish a reset from an omitted edit. Use the same examples as T1607.

Kit and OS requested this with T2144 in OS group 14. Check the service contract and generated calls here. The Settings screen and installed sign-in are separate.

## Done when

- [x] Read the optional fields with the new service and keep older records usable. Check language order, a distinct format locale and resets, including in the generated service.
- [x] Compare the exact account and Change fields and shared examples with the OS candidate. Rerun the account and watcher suites, document the API and give Kit and OS the combined branch for review.

## Log

- 2026-12-27T19:01Z started
- 2026-12-27T19:03Z The shared examples already match the OS candidate byte for byte. Additional languages follow a saved primary language. Formats can be set separately. An omitted edit preserves the saved setting.
- 2026-12-27T19:04Z The reader now exposes moreLanguages in saved order and formats on the person’s own row. Change can send either alone, reset them, or leave them out. The generated service checks the resulting language choices together and keeps the revision when nothing changed.
- 2026-12-27T19:05Z Removed the exception that added unsent fields to the Change test. A real generated request now has to match all six parameters. Tests cover older and malformed lists, both reset values, unrelated edits, a reorder and a refused change.
- 2026-12-27T19:06Z System types passed against a124b262c. All 82 checks passed locally with none skipped. The account and Change fields match the OS interface and the examples match byte for byte.
  - The account list and calls passed 24 checks each, the service passed 10, the file watcher passed 2 and Network passed 22. The late folder test passed in 692 ms with its existing timeout.
  - The System guide and Kit change note describe both resets and next sign-in. The generated service uses test data only. Settings and installed sign-in remain separate.
- 2026-12-27T19:06Z checked: Read the optional fields with the new service and keep older records usable. Check language order, a distinct format locale and resets, including in the generated service.
- 2026-12-27T19:06Z The combined work on kit/t2144-app-data is with the Apps coordinator for independent replay and signing. Handoff to Kit and OS remains open.
- 2026-12-27T19:07Z Signed b4426fca6 on kit/t2144-app-data includes T2144 and T2154. In the local merge with a124b262c I took the two conflicting Kit test files from b4426fca6. The service examples and Kit copy were identical.
  - I repeated the type check and all 82 tests on that combined tree without skips. Recreating the empty account folder took 697 ms. Sent the branch and conflict resolution to OS and Kit for OS group 14.
- 2026-12-27T19:07Z checked: Compare the exact account and Change fields and shared examples with the OS candidate. Rerun the account and watcher suites, document the API and give Kit and OS the combined branch for review.
- 2026-12-27T20:47Z The base's fourteenth build is green in all its jobs (base run 52159072118, framework run 52162628015). It lands next; then this is closed.
- 2026-12-27T20:51Z done

## Result

On `main` with the base's fourteenth version (8cfe21dde). A person's further languages and regional formats can be read and changed. A language the image does not carry is left out in a session.
