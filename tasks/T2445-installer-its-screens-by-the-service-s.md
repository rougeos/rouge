---
id: T2445
title: Installer: its screens, by the service's fields
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T18:11Z
parent: T1558
---

## Goal

A person starts a computer from our stick and puts Rouge on it. The service that does the work exists; the pages that a person sees do not.

They are the system's own screens, drawn before there is a desktop, from the same pieces as the setup of a new computer.

**What is there to build on**

- The interface: `com.rougeos.Installer.varlink` on `base/protect-screens`, on GitHub with the twenty-second joint branch.
- A stand-in service that sends every case without a disk: `os/tests/installer-standin.py`.
- Words for each field and refusal, as a proposal; they come with that branch.

**What the pages must be able to say**

- Which disk, what is on it, and what is lost. Installing beside Windows is a choice of its own.
- Why it cannot go somewhere, and what helps. A refusal ends with nothing changed.
- How far it is, how it ended, and what to do next.
- Whether the computer will be protected at its start.

**Two sentences to settle in the design**

- Before the start is protected beside Windows, for example: "This computer will then start only software signed by Microsoft or by Rouge. You can change that later in the computer's own settings." It is true in this form: what Microsoft signed keeps starting, which is more than Windows alone.
- Before somebody deletes a computer's keys beside an encrypted Windows: "Without this key you cannot open Windows or its files again." comes first, then what will happen and where to find the key. The person goes on only after ticking that they have it.

**Order**

- Nothing beside Windows is offered to a person before it can also be taken away again.
- No agent is needed on it before the pages of the first start are through.

## Done when

- [ ] Every state, refusal and ending that the stand-in service sends has its page or its sentence
- [ ] The owner has seen the pages and said that the design is right
- [ ] The pages run on the stick's own mode with the real service, in a virtual machine

## Log

- 2026-12-28T17:48Z Two additions for the words.
  - Where a person finds the key: "Find it now, on your phone or another computer: aka.ms/myrecoverykey. If your work or school set up this computer, look at aka.ms/aadrecoverykey or ask them." Microsoft's own help page gives these addresses.
  - The line to tick shows the first 8 characters of the key's ID, as that page has people compare them.
  - The sentence on protection beside Windows is for later: today the service protects the start only where Rouge has the disk for itself.
- 2026-12-28T18:11Z From the base (T1619), for when these screens are begun; the words are in the untracked build/t1619/words/installer-words.md:
  - The recovery key of Windows has a shorter address, and the tick shows the first 8 digits of its Key ID.
  - One refusal more is coming in the plan: Windows on two disks. The way beside Windows is then not offered in this first stage. The field and its example come with the interface.
