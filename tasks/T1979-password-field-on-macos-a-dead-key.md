---
id: T1979
title: Password field: on macOS a dead key leaves no letter of its own
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T06:23Z
parent: T1825
---

## Goal

On macOS, an accent typed with a dead key leaves a letter too many in our password fields. Option-E and then E types "ee".

The system's own password field does not join the accent either: it types "e". So an é by a dead key is not to be had in either, but the extra letter is ours. A person who types blind does not see why the password is wrong.

Tried once on a virtual machine with macOS 27 and the U.S. layout (T1825). An accented letter with a key of its own, such as Option-C for ç, is right.

By reading, the cause is in the renderer: with the text input off, a dead key comes without characters, and the letter without Option is then taken as typed. An ordinary field is not touched by it.

## Done when

- [ ] On macOS a dead key types nothing in a secure field, and the letter after it types itself, as in the system's own
- [ ] The same for every secure field, not only the password field of T1825
- [ ] An ordinary field joins accents as before; a check on macOS holds both, seen red
