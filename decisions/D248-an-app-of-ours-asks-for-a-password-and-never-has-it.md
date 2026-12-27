---
id: D248
title: An app of ours asks for a password and never has it
status: decided
date: 2026-12-26
decided_by: kit coordinator
supersedes: []
superseded_by: []
refined_by: []
refines: [D237]
specs:
  - specs/13-app-framework.md
---

# D248: An app of ours asks for a password and never has it

Where one of our apps asks for the password of an account, what is typed stays in the framework's native part. The app learns whether the field is empty, whether two fields hold the same, and what the service answered. It never gets the text or its length.

**Status:** decided on 2026-12-26 by the coordinator of the framework, with the coordinators of the base system and of the apps, on task T1825. Nothing is built yet. The owner may change it.

## Context

Settings will let a person change their password, add a person to the computer and hand out the administrator's rights (T1813). Each of these asks for a password that opens an account and the encrypted folder that belongs to it.

Our apps are written in JavaScript. With the secure field as it is today, the whole text goes to the app again at every key. JavaScript cannot wipe a text, and it is easy to pass one on by mistake: into a log, a saved draft or an error report.

It was measured. A word of 12 letters was typed into today's secure field, and the app's memory was searched for it. There were 19 copies while the field was open, 16 when it had closed, and 6 after 20 seconds of other typing.

## What was considered

1. **The framework keeps the text in JavaScript,** and the app has only a handle to it. It is one file of code. The text of every key stays in memory all the same, until that memory is used again.
2. **The framework keeps the text in its native part,** which also writes it into the call to the service. Chosen.
3. **A process of its own owns the field.** The app's memory then never holds the text at all. It means another program's surface inside a window, with its own focus, reading aloud and look, and there would be none of it on macOS.

## Decision and reasons

The second. A rough trial of it left two copies while the field was open and none once it was closed, and the service got exactly what was typed.

- **A fixed list says which call may carry a password:** the service, the method and the names of its parameters. It is in this repository's Rust, and no app can add to it. A password put anywhere else, or sent to another address, is refused.
- **The text goes** when the call is done, when the field leaves the window, when the app clears it, and after five minutes without a key in it. After a refusal it stays, so that a person corrects one field and not three.
- **While a field holds text, a crash of the app saves no picture of its memory.**
- **A new recovery key goes through JavaScript,** closed in an object that prints and saves as nothing. It comes once, and it has to be drawn and read aloud. Keeping it native as well can come later without a change in any app.

The third is better for the desktop's own question for an administrator (T933), which is typed into the desktop's program and not into an app.

## What it costs

- More code in Rust, and a check that searches a program's memory for what was typed.
- A password cannot be typed with an input method, for the field takes no text from one.
- There is no button that shows the password at first. It would draw letters, which is one more place to wipe.
- A crash while a password is being typed leaves nothing to look into.

## What it does not cover

- **It guards against our own mistakes and is no wall against a program that means harm.** An app can draw a field of its own that looks the same.
- The first account of a new computer (T1817) keeps its own way: its program runs once, before there is any account, and ends right after.
- An app that needs the text itself, for the password of a mail server for example, goes on using the ordinary secure field.
- The clipboard keeps a password that was pasted.
- Once memory may be written to the disk (D165), the text could be written there before it is wiped. It is not locked in memory while it is being typed.

## Links

- [The design](../kit/docs/proposals/password-field.md): where the text is at each step, and what was measured
- [D237](D237-apps-call-our-services-through-one-client.md): how an app calls our services
- [specs/13-app-framework.md](../specs/13-app-framework.md)
