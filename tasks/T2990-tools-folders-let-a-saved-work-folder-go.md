---
id: T2990
title: tools/folders: let a saved work folder go after two idle days, though its task is open
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T03:12Z
---

## Goal

Free the disk of the owner's Mac from work folders that nobody uses and that lose nothing when they go.

On 2026-12-31 the folders held 306 GB and the disk was 98 % full. The tool keeps every folder of an open task, also after a week without use.

The lead coordinator approved the change and set its conditions. It is not the owner's word.

## Done when

- [x] A folder of an open task can go only when all of these hold: nothing changed or unknown to git, its commits are on origin, no open task's preview names its branch, it is not listed as kept, no agent or process is in it, and it was idle for 48 hours.
- [x] Previews of web pages protect their folder as canvas previews do.
- [x] Each condition has a test that fails without it.
- [x] The rule is in agents/machines.md, the change is on main, and the freed space is measured.

## Log

- 2027-01-01T03:07Z On main at 35193c0e47. 53 tests pass here and on GitHub (53079784275). With each of five conditions broken on purpose, a test failed.
  - Of about 700 folders 55 can go now, about 9 GB. Apps removes its 6; Kit, OS and Mac have their numbers.
  - 201 folders with 125 GB were used 12 to 48 hours ago. The clean and pushed ones come free by 2 January.
  - 151 older ones are held only by ignored files, 6.9 GB in all. The tool does not guess about those.
- 2027-01-01T03:07Z checked: A folder of an open task can go only when all of these hold: nothing changed or unknown to git, its commits are on origin, no open task's preview names its branch, it is not listed as kept, no agent or process is in it, and it was idle for 48 hours.
- 2027-01-01T03:07Z checked: Previews of web pages protect their folder as canvas previews do.
- 2027-01-01T03:07Z checked: Each condition has a test that fails without it.
- 2027-01-01T03:11Z checked: The rule is in agents/machines.md, the change is on main, and the freed space is measured.
- 2027-01-01T03:12Z done

## Result

tools/folders now lets the work folder of an open task go after two idle days, when nothing in it would be lost. It is on main at 35193c0e47.

On 31 December 55 folders with about 9 GB could go. Apps removed its 6, Mac its 1; Kit and OS have their lists. Another 201 folders with 125 GB were used in the two days before, and the saved ones among them follow by 2 January.

The disk had 64 GB free at the end, up from 46. Most of that came from test machines that OS removed.
