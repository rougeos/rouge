---
id: T871
title: Table — Allow an action in an empty listing
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
parent: T866
---

## Goal

At 680 × 360, a Files folder that failed to load needs a Retry button and a search with no matches needs Clear Search. Table accepts only emptyText. Keep the headers, columns and focus behavior while showing an explanation and a standard action in the empty table body.

## Done when

- [x] Show a failed read, no results and a successful retry with the original column widths and headers. Reach and activate the action by keyboard. Keep the simple text case for existing callers.
- [x] Tell Apps how to use the shared control in T866 and check focus after the action disappears.

## Log

- 2026-12-23T14:52Z assigned: t642-table-pictures
- 2026-12-23T14:57Z started: On it, on branch kit/t871-empty-content.
- 2026-12-23T14:57Z The prop is settled with the Files agent: emptyContent beside emptyText.
  - The table keeps its header and widths, claims no keys while the content is shown, and takes the focus when a button that has it goes or is disabled, whatever comes next (a message with no button, a text, rows).
  - Written, with a canvas entry looked at in light and dark; the behavior check is next, on a hosted run.
- 2026-12-23T14:58Z Pushed with main merged in (head d315f9e58) and the hosted run started by hand.
  - Before it: types clean, the package's plain tests pass, among them a new one for the focus going back.
- 2026-12-23T15:30Z checked: Show a failed read, no results and a successful retry with the original column widths and headers. Reach and activate the action by keyboard. Keep the simple text case for existing callers.
- 2026-12-23T15:30Z checked: Tell Apps how to use the shared control in T866 and check focus after the action disappears.
- 2026-12-23T15:30Z Ready to land: kit/t871-empty-content, 187bca53c.
  - The hosted run 51362426530 on d315f9e58 is green on arm64. The new part table-empty ran there: 29 checks pass, 0 fail, 17 s.
  - After it main was merged in, with the inline editing of T754 in the same file: one line there now has both reasons for the table to claim no keys. Types and the package's plain tests pass on the merged head; its behavior checks have not run.
  - Files' agent has the prop, how to use it, and one correction: Space presses the button, Return does not.
- 2026-12-23T16:54Z done

## Result

On main with 829a6291c. Read by the coordinator: kit run 51380399829 (arm64 and macOS), desktop run 51382890128; the landed tree is the tested one.
