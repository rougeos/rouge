---
id: D469
title: A program may take text from the typing method a person has added
status: decided
date: 2026-12-28
decided_by: lead-coordinator
supersedes: []
superseded_by: []
refined_by: [D481]
refines: [D240, D263]
specs:
  - os/docs/apps.md
---

# D469: Text from a typing method

Languages such as Chinese and Korean are typed with a typing method: a program that turns the keys a person presses into the characters they mean. The desktop puts those characters into the field a person is typing in.

For that, a program may be offered the Wayland protocol for text input (`zwp_text_input_manager_v3`). Apps in a sandbox are offered it too.

**Status:** decided on 2026-12-28 by the lead coordinator, who decides such points for the owner. Built in the desktop (T1922); no typing method can be added yet.

## Context

Every program sees only those parts of the desktop that are on a list, and who may have a new one is decided before it goes on that list ([D240](D240-what-every-app-may-do-on-the-desktop.md)). The owner had chosen the typing methods themselves in [D263](D263-chinese-and-korean-are-typed-with-fcitx5-in-our-look.md). Without this protocol the characters could not reach the apps.

## What a program gets, and what it does not

- The characters meant for its own field, while that field has the keyboard.
- It tells the desktop where the cursor is and what kind of field it is. A field for a password or a PIN gets nothing but what the keys themselves type.
- It cannot read what is typed into another program, and it cannot send keys.
- It is offered only once a person has added a typing method, and only to a program whose toolkit was tried with it. Such a program can tell when the method is turned on or off while it has the keyboard.

## Options

- **Every program that was tried, once a method is added.** Chosen.
- **Only programs outside a sandbox.** Then nobody could type Chinese or Korean in most apps, which come as sandboxed Flatpaks.
- **Not at all.** Then the typing methods of D263 would have no way into an app.

## Cost

The desktop reads which toolkit a program uses as it connects, for those who have added a method. A program can lie about that, but only about itself. A new version of the protocol is looked at again before the list allows it: version 2 is the one that was looked at.
