---
id: T2549
title: Dock: Calc and Writer under their own icons, not LibreOffice's
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T10:59Z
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
- 2026-12-29T06:25Z Built on kit/t2549-part-icons: compositor and shell together.
  - Hosted: unit 704 pass, behaviour 134 pass, shell tests 35 pass, types clean on both processors (gh-52461725524, gh-52461753109). Real LibreOffice shows Calc and Writer under their own ids (gh-52461789727).
- 2026-12-29T06:31Z Done on the branch, head 62b271d4f4. With the real LibreOffice, Quit on Calc closed Calc's window and Writer went on (gh-52464255564). Faults seen red. Left: the outside reading of the rule, landing, and the check on the test computer.
- 2026-12-29T06:33Z Calc and Writer show under their own icons, with the real LibreOffice too: Quit on Calc closed Calc and left Writer open. Code read by the coordinator; two points for the repair round: the cost of the look-up with many windows, and what Force Quit on one of them says, since it ends the other too.
  - Both outside readings are running.
- 2026-12-29T06:38Z Both outside readings received, judged. One repair round on the branch, then it joins the 71st build.
- 2026-12-29T08:32Z Repair round after the two readings built on the branch, head a955c16b2e; last hosted runs under way.
- 2026-12-29T09:05Z Head a955c16b2e is green on both processors (gh-52482438968 aarch64, gh-52482456730 x86_64): 711 unit, 156 behavior steps, 58 Node tests, types and locale check; each repair's fault seen red on aarch64. Handed to the Kit coordinator; not landed.
- 2026-12-29T10:59Z On main with the desktop's 71st build (7fa4482bd6). Left: the coordinator's look with LibreOffice on the test computer, once an image has it.
- 2026-12-29T10:59Z assigned: kit-coordinator
