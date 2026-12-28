---
id: T1922
title: Desktop: typing Chinese and Korean out of the box
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-28T03:06Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T193
priority: high
---

## Goal

A person types Chinese and Korean on a new computer without installing anything.

The owner, 2026-12-27, in the chat, on the languages of the first release: "I'd like to have Chinese and Korean out of the box too."

These languages are typed by composing: several keys make a syllable, or a list of words to choose from. That takes an engine for each language, our compositor between the engine and the apps, and a place in the menu bar and in Settings to switch.

- The way to the apps is the text-input protocol (T332). The same protocol is what the emoji question in T332 is about, with its effect on accents in GTK 4 apps, so the owner's answer there and this belong together.
- The engine is code of others with a license of its own: what ships is the owner's choice.
- An engine sees everything a person types: it runs apart, without the network, and both outside readers read our side.
- The base system's part (the packages, the fonts in the image, a person's own language) is agreed with its coordinator.

## Choice

Typing Chinese and Korean needs a program that turns keys into syllables or offers words to choose from. We looked at what exists. Nothing has been tried yet. Three choices, with my pick for each:

(1) What do we ship to do the typing?
My pick: fcitx5, an existing open program, with its Korean and Chinese engines, under our own look and our own page in Settings. It is the soonest and types best.
What it costs: its license is LGPL, not MIT. It stays a separate program, and we have to offer its source and our changes to it. It is a lot of other people's code that sees what you type, so it gets no network access, and it is never used in a field marked as a password, nor on the lock and sign-in screens.
The other ways: a small service of our own around the same kind of libraries, which is all ours in behavior but takes much longer and still uses LGPL libraries. Or IBus, the other known program, whose engines are GPL.

(2) Which Chinese can be typed in the first release?
My pick: Simplified and Traditional. Traditional is one more engine and some tables.
The other way: Simplified first, Traditional later.
This is only about typing. Which translations we ship is the question in T1923.

(3) How do you switch between Korean or Chinese and Latin letters?
My pick: as on a Mac. Once you have added Chinese or Korean, a tap on Caps Lock switches, and so does Control-Space, and the Korean key on keyboards that have one. A tap on Caps Lock then no longer locks capitals. Nothing changes for people who type only Latin letters.
The other way: Control-Space only, and Caps Lock stays as it is. Apps that use Control-Space lose it.

Open before we ship: one maker of a competing word list says the Chinese word list of fcitx5 comes from a commercial product. We settle where it comes from first.

The whole comparison is in kit/docs/proposals/typing-chinese-and-korean.md. Shall we go this way?

1. Yes to all three
2. Yes, except the ones I name
3. Explain more

Lean: 1

## Done when

- [x] A page compares the engines that could ship for Chinese and for Korean: what each types well, its license, its size, what it needs from the system, and where a word list comes from
- [ ] The owner has chosen the engines and how a person switches between typing methods
- [ ] Chinese and Korean are typed in our own apps, in the launcher and in GTK, Qt, Chromium and Electron apps, with the list of candidates beside the text
- [ ] What is typed stays on the computer and is in no log line, and no typing method runs in a password field

## Log

- 2026-12-27T03:09Z started
- 2026-12-27T03:09Z t1922-typing: started on branch kit/t1922-typing; reading the repository first.
- 2026-12-27T03:11Z Read the repository: no input code in the compositor yet; the renderer already composes through text-input-v3; freedesktop-sdk at our pin has only client libraries (libibus, fcitx5-gtk) and no engine. Plan sent to kit-coordinator; now researching engines from public pages.
- 2026-12-27T03:16Z The page is written: kit/docs/proposals/typing-chinese-and-korean.md, on kit/t1922-typing at b45476471, not landed. Research and reading only; no job run, no engine downloaded.
  - Open: memory use of the engines was not measured; where libime's word list comes from has to be settled before it ships (a third party calls it derived from a commercial one).
- 2026-12-27T03:19Z asked: Typing Chinese and Korean needs a program that turns keys into syllables or offers words to choose from. We looked at what exists. Nothing has been tried yet. Three choices, with my pick for each: (1) What do we ship to do the typing? My pick: fcitx5, an existing open program, with its Korean and Chinese engines, under our own look and our own page in Settings. It is the soonest and types best. What it costs: its license is LGPL, not MIT. It stays a separate program, and we have to offer its source and our changes to it. It is a lot of other people's code that sees what you type, so it gets no network access, and it is never used in a field marked as a password, nor on the lock and sign-in screens. The other ways: a small service of our own around the same kind of libraries, which is all ours in behavior but takes much longer and still uses LGPL libraries. Or IBus, the other known program, whose engines are GPL. (2) Which Chinese can be typed in the first release? My pick: Simplified and Traditional. Traditional is one more engine and some tables. The other way: Simplified first, Traditional later. This is only about typing. Which translations we ship is the question in T1923. (3) How do you switch between Korean or Chinese and Latin letters? My pick: as on a Mac. Once you have added Chinese or Korean, a tap on Caps Lock switches, and so does Control-Space, and the Korean key on keyboards that have one. A tap on Caps Lock then no longer locks capitals. Nothing changes for people who type only Latin letters. The other way: Control-Space only, and Caps Lock stays as it is. Apps that use Control-Space lose it. Open before we ship: one maker of a competing word list says the Chinese word list of fcitx5 comes from a commercial product. We settle where it comes from first. The whole comparison is in kit/docs/proposals/typing-chinese-and-korean.md. Shall we go this way? (1: Yes to all three; 2: Yes, except the ones I name; 3: Explain more)
- 2026-12-27T03:19Z checked: A page compares the engines that could ship for Chinese and for Korean: what each types well, its license, its size, what it needs from the system, and where a word list comes from
- 2026-12-27T03:19Z The page is on main (kit/docs/proposals/typing-chinese-and-korean.md). Its three choices are with the owner. Its idea for T332: the way into other makers' text fields is offered only to a person who has added Chinese or Korean, so that accents in GTK 4 apps stay as they are for everyone else. Not tried.
- 2026-12-28T03:06Z priority: high
