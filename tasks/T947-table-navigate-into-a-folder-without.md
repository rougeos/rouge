---
id: T947
title: Table — Navigate into a folder without choosing it for Open
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T19:34Z
parent: T935
---

## Goal

A file chooser can enter a folder but can only give the caller a file. In particular, T943 can take the user to the destination of a folder link. The link itself cannot be chosen as a file or a folder.

A Table with report.txt, a folder link to Projects and an unavailable file link is enough to show this. A disabled row is skipped in selection. The public onOpen contract expects selected rows. Relying on the second mouse press leaves no obvious way to use the keyboard or assistive technology.

## Done when

- [x] Agree a supported pattern with Apps. Explain how selection, focus, activation and Select All behave. Reuse existing Table behavior if it already covers this.
- [x] Exercise mouse, keyboard and accessible activation. The user can enter Projects, but neither link is confirmed. A disabled file stays inert. Tell Apps T943 how to wire it.

## Log

- 2026-12-23T17:46Z assigned: t642-table-pictures
- 2026-12-23T17:48Z started: Checking the pattern for folder links against the table's code on main.
- 2026-12-23T17:48Z Read the table's code on main against the pattern proposed for folder links. Nothing has been run yet.
  - It holds: a folder link is a normal, selectable row and Files decides what opening it means. A double press opens; disabled rows are skipped by presses, arrows, typing and the table's Select All.
  - Return never reaches the table's onOpen. In a dialog it presses the default button, so the button must walk into a selected folder link.
  - A press by assistive technology only selects the row: a gap. Letting that press open the row is not the mend, because both platforms send 'select this row' as the same press.
  - Proposed to the coordinator: rows of a table with onOpen offer a named accessible action, Open.
  - Told Apps: Files' own Select All command gives every row's key, disabled rows too.
- 2026-12-23T17:52Z Correction, after a trial with an assistive client on Linux (gh-51398985002, main's code): 'select this row' does not reach a table's row as a press today. The table declines it, because an unselected row does not say that it can be selected. The entry before this one had that from the renderer's source alone.
  - Shown: a client's press selects and opens nothing; a double press opens; Return presses the default button and enters the folder link; arrows and Select All pass the disabled row over; a link among several selected rows is never chosen.
  - Failing, as expected before the mend: no row offers an action named Open.
  - Two more gaps: an unselected row does not say it can be selected, and a disabled row does not say it is disabled and offers a press that does nothing. The coordinator is asked whether they belong here.
  - One check of mine passed on an empty case (the request was declined). It is being made to fail there.
- 2026-12-23T17:54Z Second trial, with the stricter check (gh-51399470170, a0d0c9cda, still main's table). Four checks of the assistive client fail, each for a gap that is there today:
  - asked to select an unselected row, the table declines;
  - a disabled row reads as enabled;
  - a disabled row offers a press, which does nothing;
  - no row offers an action named Open.
  - Not tried: taking a selected row out of the selection from outside, and anything on macOS.
  - The mend adds named actions to what an element can say, in the core and the backend. It waits for the kit coordinator's answer (asked at 17:48Z and 17:52Z). The check is on kit/t947-row-actions.
- 2026-12-23T17:56Z The kit coordinator agreed to all three parts in one change: a named action Open, rows that say they can be selected, and disabled rows that say so and offer nothing.
  - Two conditions: a request to take a row out of the selection does only that, never a press; and with no assistive client there, a list of 12,000 rows sends nothing more than today, counted.
  - The work moves to kit/t947-open-action, cut from the joint branch as asked.
- 2026-12-23T18:01Z Written and pushed: kit/t947-open-action, one commit over the check's two. It has not run on Linux yet; hosted job started for that.
  - Two props on any element, in template rows too: accessibleActions (named actions for assistive technology) and pressSelects (a press only selects). aria-disabled may now depend on a row's field.
  - Table offers Open where it has onOpen. List has no onOpen, so its rows get the states only.
  - No change to the renderer. It turns a request to deselect into a press, so a selected row offers a client no press: the request is refused, not carried out.
  - Counted, a table of 12,000 rows with no client: no row sends a byte more (2,353,485 bytes of records before and after); the table's template is 100 bytes longer, once.
  - Types clean; plain tests of the components (159) and of the React package (137) pass.
- 2026-12-23T18:02Z The kit coordinator accepted it as written: a request to deselect is refused, never a press, and goes into the docs as a known limit with no renderer change; Open as a selected row's only action is right.
  - One full run with the Mac follows once the hosted job is green.
- 2026-12-23T18:16Z Hosted job gh-51401291053 on e07bc2bab (arm64) is green: the native module builds, the core's template and protocol tests pass (21), and 11 behavior parts give 293 pass, 0 fail, among them all of table-open.
  - The stored tree of the tables changed and was read line by line: enabled rows of a table can be selected; the disabled rows, one in a table and one in a list, read as disabled and offer nothing. The other two trees are the same.
  - Head is d5a37a796, with the tree and the known limit in the docs. One full run with the Mac is started on it.
  - A second hosted job takes out the line that keeps a deselect from acting as a press, to see the check fail.
- 2026-12-23T18:24Z The check of a refused deselect was seen failing (hosted job gh-51404456735, Linux arm64).
  - With the line taken out that keeps a selected row from offering its press, 12 checks pass and 2 fail: client-deselect-is-no-press and client-actions. As written, all 14 pass.
  - The full run with the Mac on d5a37a796 is still going.
- 2026-12-23T18:49Z The full run is green on d5a37a796: run 51404439871, every Linux arm64 job and the macOS job. Its x86_64 build was still going at 18:47Z.
  - Behavior parts: 2,985 pass, none fails. The new part, table-open, passes 14 of 14.
  - Four cases about launching apps could not be judged on that runner, and two about the display's scale on the Mac. None of them is about tables.
  - Compared with the same pictures of the base branch's run: no picture changed but the emoji picker's page, which draws a time it measured.
  - The accessibility trees changed only in rows that now say unselected or disabled.
  - Apps is told how to wire folder links in T943 (message 7758).
  - Not verified: VoiceOver, x86_64, and Files itself.
  - Ready for the coordinator: kit/t947-open-action, d5a37a796.
- 2026-12-23T18:49Z checked: Agree a supported pattern with Apps. Explain how selection, focus, activation and Select All behave. Reuse existing Table behavior if it already covers this.
- 2026-12-23T18:49Z checked: Exercise mouse, keyboard and accessible activation. The user can enter Projects, but neither link is confirmed. A disabled file stays inert. Tell Apps T943 how to wire it.
- 2026-12-23T19:16Z The x86_64 half of run 51404439871: the build, conformance and all four behavior shards are green, the new part among them.
  - unit-pictures is red there on four checks of the installed apps' list. The base's own run without this change (51398035679) fails the same four, so they are not this work's. The coordinator is told.
- 2026-12-23T19:34Z done

## Result

On main in f82de69ee; kit run 51407557066 and desktop run 51407565533, read job by job (Linux arm64 and macOS).
