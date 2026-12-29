# An app's own kind of link

An app can have a kind of link of its own, such as `example://` ([D473](../../../decisions/D473-a-browser-may-lead-back-into-an-app.md)). Signing in through the browser ends in one, and it can carry the secret of the sign-in, so the wrong app must never get it. This page says who decides what (task T2596). The code is [`src/links/app.rs`](../src/links/app.rs).

**Nothing is opened yet.** The question is not drawn and nothing keeps a choice, so the real program answers no.

## Who decides what

| Who | What |
| --- | --- |
| The portal's front end (the base's patch) | takes a web link or a link of an app's own kind from a sandboxed app, refuses the system's own kinds, and starts the entry that is answered |
| The compositor | whether the person has just pressed something in the caller (`rouge_press_v1`) |
| `rouge-apps` (`Links`, `List`) | which installed apps declare the kind, from where each is, and whether a copy is the system's |
| This program | who may ask, which app, whether the person is asked, and what a kept choice holds for |
| The question card (to come) | asks the person |
| The store (in `rouge-answers`; not called yet) | keeps the choice where no app can write |

## The steps

The call is `org.freedesktop.impl.portal.AppChooser.ChooseApplication`, with `content_type` `x-scheme-handler/SCHEME`. Whatever fails ends in "canceled", and nothing opens.

1. **Looked at first, with nothing asked:** the caller is the front end, the app that it names has an id, the link is of the kind that `content_type` names (below), the kind is well formed and none of `http`, `https`, `mailto` and `file` (web links have their own way), and the bounds below are kept. What the front end offers is not looked at: the app goes by `Links` alone.
2. **The press**, at once, as for a web link: the last key or button press went to the caller, typed letters none. One press is told once, so it opens one link.
3. **Who asks** has to be a browser: the one the person chose for web links, or the one that the image's list of default apps names for `https`, while the copy of it that runs is the system's. That an app declares web links is not enough, also when it is the only one. The person's choice is read in one function (`persons_browser`).
4. **A place** among the 4 for browsers' requests.
5. **Which apps:** `Links(scheme)`, asked for this request. `kind: system`, an error, an unknown word, an app without an id or one twice, too long, too late: nothing opens. An app of which something else does not fit is still named to the person, and cannot be chosen. An entry that is not named for its app is not looked at.
6. **A kept choice** holds while the chosen app declares the kind with the same id and source, and is the system's copy as it was, or the very same install of the person's. It stays when another app comes to declare the kind, and that one gets nothing. It is a choice for the kind, the same for every browser. Where it does not hold, the person is asked.
7. **The question:** "Open Example?" for one app, which app for more. Nothing is opened without a yes, and nothing but a yes is kept.
8. **After a question, `Links` again:** a yes is kept only while the chosen app is what it was, and the screen unlocked.
9. **Right before the answer, `Links` once more**, also with a kept choice: the app has to be the same by id, source and installation, or the system's copy as it was. **The screen** has to be unlocked, asked last. Then the entry and the token are answered: the entry with the app's own name, or else the first that declares the kind. The token is the card's for the person's answer, or else the one for the press.

A copy of the person's whose install is not recorded cannot be told from any other: it is named, and never chosen.

A kept choice is for one kind of link: an app with two kinds is asked about twice.

**An answer says that the start was begun**, and no more: not that the app is there, or that it took the link.

`last_choice` in the call, and `UpdateChoices`, are not looked at.

## Bounds

| What | How much |
| --- | --- |
| Requests of one caller, web links counted | 1 |
| Requests for apps' own links, as they come | 32 |
| Of those from a browser, waiting for `rouge-apps` or the person | 4 |
| Requests for web links | 8, which those above never take from |
| The compositor, the look for the browser | 2 s, 3 s |
| `rouge-apps`, the store, the card's word about the screen | 5 s, 2 s, 1 s |
| The question | 2 minutes |
| An answer of `rouge-apps` | 1 MiB |

A `Close` of the request ends it, and so does the front end's going: the question is then taken down.

## The link

It is in the call's options. One function looks at it (`is_of_kind`), for web links and apps' own alike: what stands before its first colon has to be the kind that `content_type` names, without regard to capitals. It answers yes or no, and a call with no link, or a link with no kind, is canceled. Nothing else takes the link: it is in no log, error, question or kept record of this program, and the call itself is not held while a request waits. The question has the kind of link, never the link. The log has fixed sentences.

## What the question card has to do

It implements `Card`.

**The answer**

- `ask(question)` answers with the app's place in `question.apps` and a fresh activation token from the press that answered, or with nothing: for no, for a closed question, for a locked screen, and where it cannot ask. It takes only an app with `can_open`, and shows the others as not to be chosen.
- An answer belongs to the question it was given on, and to the list that question showed. It can be asked up to 4 questions at once: it shows them one at a time, or so that none can be taken for another.
- **When the future is dropped** the card takes the question down, also one that is not on screen yet.

**What it shows**

- One app: "Open NAME?". More: which of them, with none chosen beforehand.
- **Every app's id**, always, and its source. A name is the app's own word and can be another's.
- `name` and `source` come as one line of characters that are all seen, 64 at most. They are drawn as plain text, each in an element of its own, so that the direction of one turns nothing beside it. The kind of link and the id can be 255 characters and are cut by the card, without pushing a button or an app's identity off it.

**Input and the screen**

- Only a press made once the question is on screen answers it: a key or a click that was on its way elsewhere answers nothing. The keyboard comes as to the other questions of the desktop.
- The app that asks cannot draw over it.
- A question that stands when the screen locks ends with nothing.
- `is_unlocked()` says how the screen is now, and no where that is not known.

## What the store has to be

It implements `Store`: **one choice for each kind of link for one person**: the chosen app's `id`, `source` and `installation`, or that it is the system's copy.

- **No app may write it**, also not one that may read and change the person's files.
- The kind is its key, exactly as written, up to 255 characters.
- A new choice takes the old one's place whole. A record that is cut short, or lacks a field, is none. So is a store that does not answer: the person is asked.
- A write that is given up half way leaves the old record or the new.
- Only a yes is written. Where the store is full nothing is kept, and the person is asked each time.
- It goes when the person's account goes.
- Settings reads and changes the same record, with the same fields.

## Checks

`cargo test` has the tests `promise_1` to `promise_7` for the steps above, with stand-ins for the computer, the card and the store; one for who counts as a browser, with a stand-in for `rouge-apps`; and two for reading `Links`. `test/links.py` runs the built program with a stand-in for `rouge-apps`: the step `own` for who is refused before what is asked, the press and the bounds, and a step for each answer that hands over nothing.
