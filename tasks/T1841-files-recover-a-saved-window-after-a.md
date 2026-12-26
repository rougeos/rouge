---
id: T1841
title: Files — Recover a saved window after a failed Open at sign-in
status: queued
owner: Files launch agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:26Z
parent: T1709
---

## Goal

T1834 reproduced a missing browser when a delayed restore overtook the lookup of a missing folder. Kit confirmed this delivery order is possible. Take the reviewed T1837 correction through the existing Files launch tests and the joint Kit build.

Keep at most one matching offer while the explicit Open is unresolved. The requested folder wins on success. Recheck the saved window and its placement on refusal. A closed browser stays closed. Leave the preview, the database format and Kit’s time limits alone.

## Done when

- [ ] Compare the change with the private replay, including Close during the fallback read. Make a signed work branch with just the launch handler and regression tests. Repeat the affected checks from that commit.
- [ ] Review the launch checks on both Linux architectures. Compare the two files after landing. Give Kit the remaining warm sign-in and manual Open cases for the installed desktop.

## Log

- 2026-12-26T23:26Z The private Files draft passed my replay. I also reverted just the temporary window’s Close guard in the private archive and the saved row disappeared. Include that control in the launch tests. The draft is independent of T1802, which touches the shortcut test.
