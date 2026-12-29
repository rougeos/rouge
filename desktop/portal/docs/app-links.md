# An app's own kind of link

An app can have a kind of link of its own, such as `example://` ([D473](../../../decisions/D473-a-browser-may-lead-back-into-an-app.md)). Signing in through the browser ends in one, and it can carry the secret of the sign-in, so the wrong app must never get it. This page says who decides what (task T2596). The code is [`src/links/app.rs`](../src/links/app.rs).

**Nothing is opened yet.** The question is not drawn and nothing keeps a choice, so the real program answers no.

## Who decides what

| Who | What |
| --- | --- |
| The portal's front end (the base's patch) | takes a web link or a link of an app's own kind from a sandboxed app, refuses the system's own kinds, names the entries that could take it, and starts the one that is answered |
| The compositor | whether the person has just pressed something in the caller (`rouge_press_v1`) |
| `rouge-apps` (`Links`) | which installed apps declare the kind, and from where each is |
| This program | who may ask, which app, whether the person is asked, and what a kept choice still holds for |
| The question card (to come) | asks the person |
| The store (to come) | keeps the choice where no app can write |

## The steps

The call is `org.freedesktop.impl.portal.AppChooser.ChooseApplication`, with `content_type` `x-scheme-handler/SCHEME`. Whatever fails ends in "canceled", and nothing opens.

1. **Looked at first, with nothing asked:** the caller is the front end, the app that it names has an id, the kind is well formed and none of `http`, `https`, `mailto` and `file` (web links have their own way), an entry is offered, and the bounds below are kept.
2. **The press**, at once, as for a web link: the last key or button press went to the caller, typed letters none. One press is told once, so it opens one link. At the same time, **who asks**: the browser that the image's list of default apps names for `https`, or the one the person chose for web links. That an app declares web links is not enough, also when it is the only one.
3. **Which apps:** `Links(scheme)`, asked for this request. The answer is taken whole or not at all. `kind: system`, an error, an unknown word, an entry that is not named for its app, too much, too late: nothing opens. A link can only go to an entry that is both offered by the front end and listed by `Links` for an app.
4. **A kept choice** is used when the app has the same id, source and installation, and every app that now declares the kind declared it when the person chose. Otherwise the person is asked, and told of all of them.
5. **The question:** "Open Example?" for one app, which app for more. Nothing is opened without the answer.
6. **After a question, `Links` again:** the chosen app has to be what it was, and no further app may be there. Then the choice is kept. For a copy of the person's that names no install nothing is kept: it could be any install.
7. **The screen** has to be unlocked, asked last. Then the entry and the token are answered. The token is the card's for the person's answer, or else the one for the press.

A kept choice is for one kind of link: an app with two kinds is asked about twice.

## Bounds

| What | How much |
| --- | --- |
| Requests of one caller, web links counted | 1 |
| Requests for apps' own links, in all | 4, beside the 8 for web links |
| The compositor, the look for the browser | 2 s, 3 s |
| `rouge-apps`, the store, the card's word about the screen | 5 s, 2 s, 1 s |
| The question | 2 minutes |
| Apps in an answer of `Links`, its size | 32, 256 KiB |

A `Close` of the request ends it, and so does the front end's going: the question is then taken down.

## The link

It is in the call's options, and nothing takes it out: it is in no log, error, question or kept record of this program. The question has the kind of link, never the link. The log has fixed sentences.

## What the question card has to do

It implements `Card`:

- `ask(question)` answers with the app's place in `question.apps` and a fresh activation token, or with nothing: for no, for a locked screen, and where it cannot ask. It takes only an app with `can_open`.
- **When the future is dropped** the card takes the question down.
- One app: "Open NAME?". More: which of them, with none chosen beforehand. It shows each app's source, and its id where two names are alike: a name is the app's own word, and can be another's.
- `name` and `source` come as one line, without marks of direction, 64 characters at most. They are drawn as plain text. The kind of link can be 255 characters and is cut by the card.
- It takes the keyboard only as the other questions of the desktop do: a Return that was on its way elsewhere answers nothing.
- A question that stands when the screen locks ends with no.
- `is_unlocked()` says whether the screen is unlocked now.

## What the store has to be

It implements `Store`: for one person and one kind of link, the chosen app's `id`, `source` and `installation`, and the `id` and `source` of every app that declared the kind then. **No app may write it**, also not one that may read and change the person's files. What is not there or cannot be read is "nothing kept". The plan is `rouge-answers`, which has no such record yet. Settings reads and changes the same record.

## Checks

`cargo test` has a test for each promise, `promise_1` to `promise_7`, with stand-ins for the computer, the card and the store; one for who counts as a browser; and one for reading `Links`. `test/links.py`, step `own`, runs the built program with a stand-in for `rouge-apps`: who is refused before what is asked, the press, the answers that hand over nothing, and the bounds.
