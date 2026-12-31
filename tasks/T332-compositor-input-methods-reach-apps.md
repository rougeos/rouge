---
id: T332
title: Compositor: input methods reach apps through the text-input protocol (no IBus portal)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-21
updated: 2026-12-30T03:23Z
priority: high
---

## Goal

Input methods (for Chinese, Japanese, Korean and other languages typed through a composing step) reach apps through our compositor, not through a portal.

The OS coordinator's ruling on the Flatpak permission ceiling (2026-12-21): the IBus portal stays off the list, because the image has no IBus and input methods should reach apps through the compositor's text-input protocol. Seen in its audit: GTK 4, Qt and Electron apps start fine without that portal.

So the compositor carries the text-input protocol toward apps and an input-method side toward the engine, and the framework's own text fields speak it too. Which engine ships, and how a layout or method is chosen, is a later question for the owner.

Not a first brick: nothing is blocked on it until a language that needs it is supported. It waits behind the session's bar, dock and settings.

## Choice

You are right: accents are the desktop's job, and GTK 4 leaving them to us is a good thing. Yes, we can offer both ways.

It has also become easier since I last asked. For Chinese and Korean typing, the desktop learned to make accents itself and to keep fast typing in the right order, GTK 4 apps included. Today that is on only for somebody who added Chinese or Korean.

**What I take from your answer**

- The desktop offers to put text into apps (text-input-v3) for everybody, and makes the accents in every app that takes it. So accents work the same everywhere.
- The emoji picker hands its emoji over that way too, in Chromium, Electron and GTK 4 apps as well. Typing it like a key stays only for programs that do not take text this way, some terminals and games among them.
- It is switched on for everybody only once a trial in each kind of app shows that ordinary and very fast typing stay right.

**The two ways to type an accent**

- **Accent key, then the letter.** ´ then e gives é. This works on every keyboard layout that has such keys, and can stay on for everybody.
- **Hold the letter, as on the Mac.** Hold e, and a small menu opens beside the text with é è ê ë, each with a number. Press the number, or click.

They do not get in each other's way, so a person can have both at once. The only thing that changes is what a held letter does: it opens the menu, and no longer repeats (eeeee).

In terminals, games and password fields a held key goes on repeating as today. Arrows, Backspace and the other keys that are no letters repeat everywhere.

Settings has the choice in either case. What should a held letter do on a new computer?

1. Open the accent menu, as on the Mac; Settings can turn it back to repeating
2. Repeat the letter, as on GNOME; Settings can turn the accent menu on

Lean: 1

## Answer

- 2026-12-30T03:22Z option 1: Open the accent menu, as on the Mac; Settings can turn it back to repeating

## Thread

- 2026-12-26T08:59Z agent: You are right, and here is the plain version. GTK 4 is the toolkit GNOME's newer apps are built with. If the desktop merely offers to put finished text into an app's field, GTK 4 stops making accents itself: the accent key and then e gives a plain e, in the whole app, all the time. That is why I had left those apps out, and you said no to that. The way around it is what you suggested yourself: send the emoji as if it were a key on the keyboard. Nothing is offered to the app, so its accents stay as they are. This is being tried with real apps now (T1594). If it works in all of them, the picker writes straight into every app and nobody has to paste.

## Done when

- [ ] A proposal: the protocols carried (text-input-v3 toward apps, an input-method protocol toward the engine), where the candidate window is drawn (ours, as a shell surface), what the framework's text fields need, the engines that exist with their licences, and what the image must carry; the choices for the owner listed
- [x] The owner's choices recorded
- [ ] Built in stages, each with checks: a GTK app and one of ours composing text through a test engine

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T15:17Z asked: May every app be offered the standard way for the desktop to put text into its text field? This is what lets the emoji picker work in other makers' apps, not only in ours. Later, typing in Japanese or Chinese and dictation use the same path. On Linux it is a standard (text-input-v3), which GTK, Qt and recent browsers are built to use. What an app gets from it: the text you chose to insert, nothing else. It does not learn what you searched for or typed elsewhere. What the desktop gets from an app: where its text cursor is, and what kind of field it is (a password field, for instance). Some apps also send the words around the cursor; the desktop throws those away as they arrive. What it cannot do: an app cannot ask for text or open the picker. Password fields never receive anything. Before it is switched on for every app, we test that ordinary typing (accents, held keys, shortcuts) stays the same in GTK, Qt, Chromium and Firefox. If it does not, I come back to you. I recommend yes: without it, the picker would only work in our own apps. (1: Yes, every app, once ordinary typing is shown to be unchanged; 2: Only our own apps for now; 3: Not yet: I will say more in the thread)
- 2026-12-23T15:56Z Found by T876's trial (run 51373092804), before the answer to the question here: offering the protocol to every app changes ordinary typing in GTK 4 apps. An accent made with a dead key and the Compose key stop working (dead key, then e, gives e). GTK 3, Qt 6, Firefox and Chromium type as before in all ten cases.
  - GTK 4 leaves accents to the desktop as soon as the protocol is offered (read in its source). So the condition in option 1, ordinary typing shown to be unchanged, does not hold yet. Tried now: the desktop makes the accents itself for the field in use.
  - Nothing is offered to any app before both are settled: the owner's answer and this.
- 2026-12-23T16:18Z For whoever builds input methods, from T876's trials (desktop/compositor/docs/proposals/text-insert.md, section 10, on kit/t876-text-insert).
  - An input method needs text input to be used all the time. In Qt 6 that makes letters change places when keys come all at once: 6 of 8 tries with accents among the letters, against 2 of 8 with nothing offered. From 5 ms between keys on, none did.
  - GTK 3, Firefox and Chromium kept the order: 0 of 8.
  - GTK 4 loses dead keys and Compose as soon as text input is offered. It leaves them to the desktop, so an input method for GTK 4 apps has to do them.
- 2026-12-23T16:34Z reworded: May the emoji picker put its emoji straight into other makers' apps? This question replaces an earlier one, because we have now tried it with real apps. It works in GTK 3, Qt, Firefox and Chromium. The desktop speaks to an app's text field only while the picker is open, so ordinary typing in these apps did not change. It does not work well in GTK 4 apps, which GNOME's newer apps are. As soon as the desktop offers it to them, typing an accent gives the bare letter. So they would not be offered it. There the picker copies the emoji, and you paste it. An app gets the one emoji you chose, nothing else. It can tell that the picker was opened over it, but not what you searched for. Password fields never receive anything. Typing in Japanese or Chinese needs more than this. It stays a question for later. I recommend yes. With no, the picker inserts only in our own apps and copies everywhere else. (1: Yes: straight into every app that can take it, and a copy in GTK 4 apps; 2: Only into our own apps, and a copy in all others; 3: Not yet: I will say more in the thread)
- 2026-12-23T16:34Z The question was reworded after T876's trials with real apps: used only while the picker is open, and not offered to GTK 4 apps, whose accents it breaks.
- 2026-12-26T08:50Z answered: No. This is not an acceptable compromise. I understand 0% of what you wrote about GTK4, explain better. But I don't see why we couldn't manage to insert text in an input field.
- 2026-12-26T08:59Z The owner said no to the copy in GTK 4 apps (2026-12-26, 08:50Z): "This is not an acceptable compromise. I understand 0% of what you wrote about GTK4, explain better. But I don't see why we couldn't manage to insert text in an input field."
  - What GTK 4 does, in plain words: GTK 4 is the toolkit that GNOME's newer apps are built with. As soon as a desktop offers to put finished text into fields, GTK 4 stops making accents itself and leaves them to the desktop. So the dead key and then e gives a plain e in the whole app, whether the emoji picker is ever opened or not.
  - The way out is the owner's own idea on T876: send the emoji as if it were a key of the keyboard. Nothing new is offered to an app, so its accents stay as they are. T1594 tries it with real apps now.
  - If it works in all of them, it becomes the one way for every app, and no app gets a copy. This task is then again only about typing in Japanese, Chinese and other languages that need a composing step.
- 2026-12-26T10:49Z asked: You asked why we couldn't put the emoji into the field ourselves. We can, and it needs no copy and paste. The desktop types it, as if it came from the keyboard. In the trial it arrived in GNOME's apps old and new, KDE's apps, Firefox, LibreOffice, our own apps and the terminals, and typing accents stayed as it was. One family does not take it: Chromium, and apps built with Electron, which is how VS Code, Slack and Discord are made. They cut such a key short, so a wrong character or nothing arrives. That is in their code, and we cannot change it from outside. For them there is a second way: the desktop hands over the finished text, as it does for Japanese or Chinese typing. In the trial both took every emoji that way, and their accents still worked. What needs your word is offering that second way to apps that are not ours. The app gets the emoji you chose and nothing else. It can tell the desktop where its text cursor is, which helps us place the picker. GNOME's older apps (GTK 3) look the same to the desktop as Electron does, so they would be offered it too. They worked as before in the trial. GNOME's newer apps would not be: they are the ones it broke accents in, and typing works there. Two small limits stay either way. An accent you began and did not finish is lost if you pick an emoji in between. And a password field takes an emoji if you choose one there. May the desktop hand the emoji to Chromium and Electron apps this way? (1: Yes: typed into every app, handed over as text in Chromium and Electron apps; 2: No: typed everywhere else, and no emoji from the picker in Chromium and Electron apps)
- 2026-12-26T10:49Z assigned: kit-coordinator
- 2026-12-27T02:10Z answered: I still don't have a good understanding of my choice here. Explain clearly what the different ways to do this are, and give pros and cons for each. Explain the underlying APIs it relies on, and what apps are compatible with each.
- 2026-12-27T02:13Z asked: You pick an emoji in the picker, and it should land in the text field of the app in front. That works in every app we tried, with no copy and paste for you to do. There are three ways to do it. The one that suits most apps fails in Chromium and Electron apps, so the choice is what we do in those. **A. Type it, like a key on the keyboard** The desktop gives the app a keyboard layout that has the emoji on a key, presses that key, and gives the normal layout back. It takes a few milliseconds. - Relies on: the keyboard part of Wayland (`wl_keyboard`). Every app that takes typing already uses it. - Works in: GNOME's apps (GTK 3 and GTK 4), KDE's apps (Qt 6), Firefox, LibreOffice, five terminals, small SDL game programs, and our own apps. - Fails in: Chromium, and apps built with Electron, such as VS Code, Slack and Discord. They cut the emoji's code short, so a wrong character arrives, or nothing. - For it: the app needs nothing special and is told nothing new. Accents keep working. - Against it: the desktop can't see where the text cursor is, so the picker opens in the middle of the window. It can't tell a password field from another. An accent you began and didn't finish is lost, or the emoji is. **B. Hand over the finished text** The app says that a text field is in use, and the desktop answers "insert this". - Relies on: a part of Wayland made for this, `text-input-v3`. Typing in Japanese or Chinese and on-screen keyboards use it too. - Works in: Chromium, Electron, Firefox, GTK 3 and Qt 6. In GTK 4 the emoji arrives too, but accents break. Not tried in terminals and games. - For it: it is made for the job. The app says where its text cursor is, so the picker can open beside it. It also says which field is a password, so we can refuse there. - Against it: once a desktop offers this, GTK 4 stops making accents itself and leaves them to the desktop. The accent key and then e gives a plain e, in the whole app, even if you never open the picker. We tried making the accents for it, and very fast typing then came out in the wrong order. - What the app learns: the emoji you chose, and that the picker was opened. What the desktop learns: the place of the cursor and the kind of field. Some apps also send the words around the cursor. The desktop throws those away. **C. Paste it for you** The desktop puts the emoji on the clipboard and presses Control-V in the app. - Relies on: the clipboard (`wl_data_device`) and the app's own paste key. - Works in: Chromium, Electron, Firefox, Qt 6 and GTK 4. Not in terminals, where Control-V means something else. - For it: the app needs nothing new. - Against it: it replaces what you had copied. In GTK 4, a letter typed right after it landed before the emoji. **What I would do** A in every app, and B only in Chromium and Electron. Then the emoji arrives in every app we tried, accents keep working, and what you copied stays. One side effect: when an app starts, the desktop can't tell an Electron app from an older GNOME app (GTK 3), so those are offered B as well. Their accents kept working in the trial. Not tried yet: programs that still use the older window system, X11. This is about the emoji picker alone. Typing in Japanese or Chinese needs B in every app, GTK 4 included, and I will bring that to you separately when we get there. How should the emoji get into Chromium and Electron apps? (1: B, hand over the text: it arrives, and what you copied stays; 2: C, paste it: it arrives, and replaces what you had copied; 3: Neither: no emoji from the picker in those apps)
- 2026-12-30T00:54Z priority: high
- 2026-12-30T02:48Z answered: For the text-input-3 approach, arguably the "right" approach: we will want to handle accents regardless no? That sounds like more of an OS concern than an app concern, so it's maybe a good thing that GTK4 give it up in that case. Could we offer the user two options then, the Gnome approach of accent + key, and the mac approach of key long press with floating menu (+ number key press)?
- 2026-12-30T02:48Z asked: You are right: accents are the desktop's job, and GTK 4 leaving them to us is a good thing. Yes, we can offer both ways. It has also become easier since I last asked. For Chinese and Korean typing, the desktop learned to make accents itself and to keep fast typing in the right order, GTK 4 apps included. Today that is on only for somebody who added Chinese or Korean. **What I take from your answer** - The desktop offers to put text into apps (text-input-v3) for everybody, and makes the accents in every app that takes it. So accents work the same everywhere. - The emoji picker hands its emoji over that way too, in Chromium, Electron and GTK 4 apps as well. Typing it like a key stays only for programs that do not take text this way, some terminals and games among them. - It is switched on for everybody only once a trial in each kind of app shows that ordinary and very fast typing stay right. **The two ways to type an accent** - **Accent key, then the letter.** ´ then e gives é. This works on every keyboard layout that has such keys, and can stay on for everybody. - **Hold the letter, as on the Mac.** Hold e, and a small menu opens beside the text with é è ê ë, each with a number. Press the number, or click. They do not get in each other's way, so a person can have both at once. The only thing that changes is what a held letter does: it opens the menu, and no longer repeats (eeeee). In terminals, games and password fields a held key goes on repeating as today. Arrows, Backspace and the other keys that are no letters repeat everywhere. Settings has the choice in either case. What should a held letter do on a new computer? (1: Open the accent menu, as on the Mac; Settings can turn it back to repeating; 2: Repeat the letter, as on GNOME; Settings can turn the accent menu on)
- 2026-12-30T02:48Z The owner, 2026-12-30: the text-input way is "arguably the \"right\" approach", accents are "more of an OS concern than an app concern", and two ways to type one could be offered: accent key and letter, and a held letter with a floating menu and number keys.
  - What changed since the question was asked: the desktop makes accents itself for a person who has a typing method (T1922), GTK 4 included. The trials that spoke against it are older.
  - One question goes back: what a held letter does on a new computer. The trials begin now, since they are needed for either answer.
- 2026-12-30T03:22Z answered: option 1 (Open the accent menu, as on the Mac; Settings can turn it back to repeating)
- 2026-12-30T03:23Z checked: The owner's choices recorded
- 2026-12-30T03:23Z The owner, 2026-12-30, option 1: a held letter opens the accent menu on a new computer, as on the Mac; Settings can turn it back to repeating. Accent key and then letter works beside it.
  - Next: the trial with real apps (T2693), and the look of the menu with the owner.
