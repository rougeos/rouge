---
id: T3231
title: Preview: a name that matches no entry is refused when it is set
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:57Z
---

## Goal

A preview never opens empty for the owner because of a wrong name.

On 2027-01-02 the owner pressed Open Preview on T2985 and wrote “the preview is broken”. The task named a group (Apps/Files/Places) and no entry; the focused canvas looks for an id, a Group/Title or a title, found nothing, and showed an empty window. T3201 had the same fault.

The smallest example: tools/task preview ID --branch <branch> --entry "Apps/Files/Places", where that is the group of three entries. It is accepted today without a word.

## Done when

- [ ] tools/task preview refuses an entry that the branch's canvas files do not hold, and names the nearest ones; or a group's name opens all its entries
- [ ] The focused canvas says in words which name it did not find, when it has nothing else to show
