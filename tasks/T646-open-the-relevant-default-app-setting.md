---
id: T646
title: Open the relevant default-app setting from a requesting app
status: in-progress
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T06:38Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T572
---

## Goal

The owner, 2026-12-23 UTC, in T572

“We will need to make sure that settings can be deeplinked by apps that want to invite the user to change a default app.”

For example, a PDF reader should be able to open the PDF choice in Settings. The invitation itself grants no permission to change a default.

Please propose a way for installed apps to reach this control and tell Apps and OS what is needed. The owner will review major architecture choices before implementation.

## Choice

An app may show a button such as "Change the default app", which opens Settings at the right page. It only opens the page: it carries no choice and changes nothing, and nothing happens without a press by the person. May every installed app do this?

1. Yes, every installed app, with no question first, and only on a press by the person
2. Yes, but the person is asked the first time each app does it
3. Only the apps we ship

Lean: 1

## Done when

- [ ] Cover cold and running Settings, unavailable choices and callers in a sandbox. Keep navigation separate from the action that changes a preference.
- [ ] Agree on the invitation contract with Apps and OS before implementation.

## Log

- 2026-12-23T06:24Z assigned: t625-default-apps
- 2026-12-23T06:29Z started
- 2026-12-23T06:37Z The invitation is designed, on kit/t625-default-apps at 1377cb6ad: kit/docs/proposals/settings-links.md (a document only).
  - Two routes compared: an action Settings declares, and a link scheme Settings declares. The link is recommended, because an app that is not ours is sandboxed and can already ask the portal to open a link, while an action would need a portal of our own.
  - The general form is "open Settings at a named page, about one thing"; the first name is apps.defaults, with a file kind or a link kind. It only navigates.
  - Four questions for the owner are listed and not settled. Apps and OS have not agreed to anything yet.
- 2026-12-23T06:38Z asked: An app may show a button such as "Change the default app", which opens Settings at the right page. It only opens the page: it carries no choice and changes nothing, and nothing happens without a press by the person. May every installed app do this? (1: Yes, every installed app, with no question first, and only on a press by the person; 2: Yes, but the person is asked the first time each app does it; 3: Only the apps we ship)
