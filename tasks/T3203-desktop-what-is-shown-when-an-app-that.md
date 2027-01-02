---
id: T3203
title: Desktop: what is shown when an app that needs the computer's commands is not linked
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:43Z
blocked: The form of the refused start, from the base system (T3202).
parent: T2980
---

## Goal

An app that cannot work without running commands on the computer says so as it is opened, and offers the way on.

The owner's rule (D585, answering T2980): with Developer Mode on such an app can be installed, and it opens only once it is linked. Without the mode it does not open.

- The system refuses the start with an answer of its own (T3202), and the desktop turns that into a question or a message
- With the mode on: the dialog that links the app
- With the mode off: a message that an administrator can turn it on

Waits for the form of the answer, which the base system sends first.

## Done when

- [ ] An app that needs the computer's commands and is not linked, started from the Dock, the launcher, a file or a link, brings up the question to link it, and opens once that is answered with yes
- [ ] Without Developer Mode the message says plainly what is missing and who can turn it on
- [ ] An app that works without the commands opens as always, with nothing in between
- [ ] Checked on both processors with the service's own examples, and looked at on an image

## Log

- 2027-01-02T07:43Z blocked: The form of the refused start, from the base system (T3202).
