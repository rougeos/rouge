---
id: T646
title: Open the relevant default-app setting from a requesting app
status: in-progress
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T06:29Z
parent: T572
---

## Goal

The owner, 2026-12-23 UTC, in T572

“We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app.”

For example, a PDF reader should be able to open the PDF choice in Settings. The invitation itself grants no permission to change a default.

Please propose a way for installed apps to reach this control and tell Apps and OS what is needed. The owner will review major architecture choices before implementation.

## Done when

- [ ] Cover cold and running Settings, unavailable choices and callers in a sandbox. Keep navigation separate from the action that changes a preference.
- [ ] Agree on the invitation contract with Apps and OS before implementation.

## Log

- 2026-12-23T06:24Z assigned: t625-default-apps
- 2026-12-23T06:29Z started
