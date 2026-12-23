---
id: T632
title: Files — Declare the Home folder limit for desktop requests
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T08:44Z
blocked: The declaration and regression are staged for Apps review. Exercising the updated launch fixture needs Kit T630 and a Linux files-home run.
parent: T594
---

## Goal

Use the Kit launch contract for the refusal chosen in T594. Keep the existing folder checks in Files.

A person using Show in Files outside Home should get feedback from the requesting app without disturbing Files.

## Done when

- [x] Adopt the Kit declaration and keep the existing checks for readable folders in Home.
- [ ] Verify the error reaches a caller and the current window, folder, selection and saved state stay intact. Verify a valid folder still opens.
- [ ] Land on main and tell OS which revision to test.

## Log

- 2026-12-23T06:06Z blocked: Waiting for the Kit declaration in T630
- 2026-12-23T06:10Z Kit agreed to opensWithin set to home, resolved as the user folder. The caller error will be com.rougeos.Launch.NotInHome with no path. Kit has not shipped this yet. OS will verify the result over the session bus.
- 2026-12-23T06:10Z blocked: Waiting for the Kit implementation of the agreed launch check in T630
- 2026-12-23T08:40Z unblocked: Kit published the implementation candidate 761af390e for T630. Stage the Files declaration and caller checks locally while Kit finishes its reviews and workflow. Landing still depends on T630.
- 2026-12-23T08:40Z started: Prepare the existing Home-only launch policy on the Kit candidate in an isolated checkout. Preserve the Files validation and keep the running window, selection and saved state unchanged on refusal.
- 2026-12-23T08:40Z assigned: Files actions agent
- 2026-12-23T08:40Z Read D504, T630 and T631. Staging the Files declaration at the Kit 761af390e candidate. Checking existing launch and window-state fixtures before adding focused coverage. No change to the system image.
- 2026-12-23T08:44Z Staged opensWithin home beside the existing directory declaration in the Files package. Its folder and readability checks are unchanged. Updated the Files README and the existing Linux launch fixture.
  - The fixture now calls org.freedesktop.Application.Open at com.rougeos.Files, /com/rougeos/Files. It expects com.rougeos.Launch.NotInHome without the path. The windowless branch checks this before its first valid Work open, preserving the bus owner with no window or saved row. The visible checks compare the active process, rows, selection and complete saved record including sort direction after bus and command-line refusals.
  - The Kit candidate accepted the declaration and applied the expected app ID, type and scope. Focused typechecking and whitespace passed. Eight nonvisual startup checks and four folder and saved-state checks passed. The Python fixture parses. The new bus assertions need the Linux files-home part once T630 is ready. The installed image check belongs to T631.
- 2026-12-23T08:44Z checked: Adopt the Kit declaration and keep the existing checks for readable folders in Home.
- 2026-12-23T08:44Z blocked: The declaration and regression are staged for Apps review. Exercising the updated launch fixture needs Kit T630 and a Linux files-home run.
- 2026-12-23T08:44Z Reviewed the three-file change against 761af390e. The declaration leaves the Files implementation unchanged. The new checks cover an existing window and a running Files with no window, then follow each refusal with a valid open.
  - Asked Kit about including this in the T630 workflow after its reviews. The actual Linux calls and the installed check on T631 are still pending.
