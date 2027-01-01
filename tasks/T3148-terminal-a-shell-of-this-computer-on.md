---
id: T3148
title: Terminal: a shell of this computer, on test images only
status: done
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T23:47Z
parent: T3146
---

## Goal

On a test image a person can open a shell of the computer itself in Terminal, to look for a fault when there is no network and no development environment.

The owner, 2027-01-01: "Which makes me thing: dev images should allow a system terminal for debugging. I can't create a dev env because I don't have internet. So I can't access the command."

- A row of its own under the environments: “This Computer”, with “Only in test images” beside it, and New Shell.
- The system offers it in a field of its own in its answer, apart from the environments. OS writes its form in T3146.
- The product never has it (D502): what starts the shell is not in a product image, and Terminal then shows nothing.

The lead coordinator, Kit and Apps agree on this; OS has not answered yet. It starts when the field’s form is settled.

## Done when

- [ ] On a test image Terminal’s list shows This Computer in a place of its own, and New Shell there opens a shell with no network, no environment and Developer Mode off
- [ ] It opens only for a press: never as the first shell of a window and never in place of an environment, each with a test
- [ ] Where the system does not offer it nothing of it shows, and Settings never lists it
- [ ] The owner has seen the row in a preview
- [ ] Seen on an installed test image on both processors

## Log

- 2027-01-01T23:47Z done

## Result

Not built, by the owner’s word, as the lead coordinator relayed it on 2027-01-01: “Yeah actually, we might not need the terminal app to support the dev terminal, we might just need to support that key combination on dev image.”

The key combination and a sign-in on the text console of test images belong to T3146 (OS and Kit). Terminal stays as it is.
