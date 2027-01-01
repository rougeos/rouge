---
id: T2997
title: Kit: a double click on a row of a plain List opens it
status: done
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T07:52Z
parent: T2992
---

## Goal

A plain `List` has no `onOpen` (only `variant="framed"` has one), so an app cannot act on a double press on a row.

It blocks T2992: in Files' Columns view a double click does not open a document. Keyboard Open and the row's menu do.

Smallest case: `<List items={items} selectionMode="multiple" selected={selected} onSelectionChange={select} onOpen={ids => open(ids)} />`, where `onOpen` comes on a double press and from assistive technology's Open, as a Table's does. The list needs an `isOpenable` too, so that a folder row offers no Open there.

## Done when

- [x] A plain List calls onOpen on a double press, and offers Open to assistive technology
- [x] Return stays the window's

## Log

- 2027-01-01T04:58Z assigned: t-list-open
- 2027-01-01T05:04Z started
- 2027-01-01T05:23Z Landing head 7e5333e48f on kit/list-open (holds T2998's 07956ff4ac): a plain List has onOpen and isOpenable.
  - Unit tests 430 pass, 1 skipped, also with TZ=UTC; red before the change. Type check and notices pass.
  - Window part table-open with the List passes on arm64 (gh-53092849159) and x86_64 (gh-53092859559); seen red with each of two faults put in.
  - Not checked: a double tap by touch, a screen reader on a real desktop, Files' Columns view itself.
- 2027-01-01T05:23Z Coordinator: read and joined into the small build after the 89th (kit/joint-89b). Left: seen in Files' Columns view, by Apps.
- 2027-01-01T05:23Z assigned: kit-coordinator
- 2027-01-01T07:52Z checked: A plain List calls onOpen on a double press, and offers Open to assistive technology
- 2027-01-01T07:52Z checked: Return stays the window's
- 2027-01-01T07:52Z done

## Result

On main in the small build after the 89th (58d9383cfd), green on both processors. A plain List has onOpen and isOpenable, and offers Open to assistive technology. Return stays the window's. Left to Apps: the Columns view of Files uses it.
