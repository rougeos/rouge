---
id: D478
title: The first release has a screen reader of the system's own, built on Orca and eSpeak NG
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D482]
refines: []
specs:
  - specs/02-desktop-environment.md
---

# D478: The first release has a screen reader

A person who cannot see the screen can set up the computer, sign in and use it from the first release on. The screen reader comes with the system. It is an existing one, Orca, with the voice eSpeak NG, and our own controls for it.

**Status:** decided on 2026-12-29 by the owner, answering task T2423. Nothing of it is in an image yet.

## Context

A screen reader is a program that reads the screen aloud: which button is selected, what a menu offers, the text in a window. Our apps and the desktop already say their names and states over the usual interface, and checks read them there. But the image had nothing that speaks them.

The owner answered: "let's make a built-in screenreader part of the launch goal. This way that screensreader will have priviledged access. We can re-use an existing thing and build a custom UI on top maybe."

## The options

1. **In the first release, turned on by either of two keys** (chosen).
2. In the first release, with Command+F5 only, as on a Mac.
3. In the first release, with Command+Option+S only, as on GNOME.
4. Later. The first release would openly not be for blind people.

## Why

- The owner wants it as part of the first release, and as a part of the system: a reader has to see and do what no app may.
- Going through the apps with a reader while they are being written costs less than repairing them afterwards.
- Orca is what most Linux desktops use. The one newer reader that we found says of itself that it is not ready for daily use, and a reader of our own is years of work.

## What it means

- Command+F5 is the key that we show, and Command+Option+S works too. No app can use either for something else. The lead coordinator set this; the owner may still choose Command+F5 alone.
- The key works on the setup, sign-in and locked screens and on the desktop.
- **Only the system's own reader has these rights.** It runs outside every sandbox, as a service of the signed-in person. The desktop gives keys to that service and to nothing else, whatever name another program takes.
- **The setup, sign-in and locked screens speak for themselves.** (Since [D482](D482-the-screen-reader-runs-in-setup.md) the reader itself runs in setup and the installer.) The reader is not started there, and it is stopped while the screen is locked, so that nothing behind the lock can be read or pressed. These screens never speak a password's characters.
- At the sign-in and setup screens there is sound only while the reader is on, and only for the voice.
- The person's choices are made in Settings, in a page of our own.

The points on rights, on the lock and on sound were decided by the lead coordinator on 2026-12-28, for the case that the owner wanted a reader.

## What it costs, and what is accepted

- About 80 MB on the installed system. That is a guess from another system's packages, to be measured.
- Working time of all three teams. The number was promised to the owner once Files and the desktop's menus have been gone through.
- This is an exception to the rule that such parts of our desktop are written by us.
- The voice sounds like a robot, and how good it is differs from language to language. A more natural one can follow.
- **What comes before the system has started has no voice in version 1.** Those are the question for a recovery key at start-up, the text sign-in for emergencies, and the screen of the installer's stick that says it cannot start. A person who cannot see needs somebody's help there. It is a known gap, for after version 1 (lead coordinator, 2026-12-29, T2650).
- Web pages and other makers' apps are read as well as on other Linux desktops, not better.
- Braille displays do not work at the screens that speak for themselves, and braille as a whole comes later.
- Orca, speech-dispatcher's library and the small library dasbus that Orca needs are under the LGPL, version 2.1 or later. speech-dispatcher's service itself is under the GPL, version 2 or later. All of it runs as programs of their own and no code of ours is linked with them; their licence texts are in the image (D423).
- eSpeak NG is under the GPL, version 3. Its rule for sold devices that let nobody change their software is looked at before anybody sells a computer with Rouge.

## Links

- [02-desktop-environment.md](../specs/02-desktop-environment.md)
- Tasks T2423 (the base), T2602, T2603 and T2604 (the desktop), T1105 (the apps)
