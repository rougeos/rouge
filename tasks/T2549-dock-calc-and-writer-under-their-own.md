---
id: T2549
title: Dock: Calc and Writer under their own icons, not LibreOffice's
status: queued
owner: t2549-part-icons
area: kit
created: 2026-12-29
updated: 2026-12-29T05:51Z
---

## Goal

LibreOffice Calc and Writer are parts of one package. Started from its icon, Calc's icon looks as if it were opening for up to ten seconds, and then only LibreOffice's own icon shows as running (found with T2545, 2026-12-29).

The windows do say which part they are. The compositor passes that over on purpose: a sandboxed window counts under its package's id, so that no app can pass for another.

A package may name its launcher entries only below its own id. So a window's word can be believed where it names an entry of its own package, and nowhere else.

## Done when

- [ ] The window of an app that is a part of a package (LibreOffice Calc) shows under that part's own icon in the dock, the switcher and the launcher, and the icon stops opening as the window comes.
- [ ] A window that names an entry of another package, or one that is not there, counts as before; a check has each case, and an outside reading has looked at the rule.
- [ ] Checked by the coordinator with LibreOffice on the test computer.

## Log

- 2026-12-29T05:48Z assigned: t2549-part-icons
- 2026-12-29T05:51Z Read the code; nothing changed. The piece needs about 16 files (7 compositor, 4 shell, tests, a change note), over the brief's limit of about ten, so the plan goes to kit-coordinator.
  - The shell must change with the compositor: left to itself, the part that ends starts with no window could end LibreOffice while another of its windows is open.
- 2026-12-29T05:51Z The plan is read and accepted: the compositor's rule and the shell's part come together, since one without the other could close Writer with Calc.
  - The package's id goes on deciding what an app may do; only what is shown follows the part's entry.
