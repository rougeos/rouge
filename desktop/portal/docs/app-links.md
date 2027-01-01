# An app's own kind of link

An app can have a kind of link of its own, such as `example://` ([D473](../../../decisions/D473-a-browser-may-lead-back-into-an-app.md)). Signing in through the browser ends in one, and it can carry the secret of the sign-in, so the wrong app must never get it. This page says who decides what (task T2596). The code is [`src/links/app.rs`](../src/links/app.rs).

The question is drawn by the desktop's program (task T2813). It is the desktop's one Open With dialog, for files and for links (T2658).

## Who decides what

| Who | What |
| --- | --- |
| The portal's front end (the base's patch) | takes a web link or a link of an app's own kind from a sandboxed app, refuses the system's own kinds, and starts the entry that is answered |
| The compositor | whether the person has just pressed something in the caller (`rouge_press_v1`) |
| `rouge-apps` (`Links`, `List`) | which installed apps declare the kind, from where each is, and whether a copy is the system's |
| This program | who may ask, which app, whether the person is asked, and what a kept choice holds for |
| The question card (the desktop's program, `shell-questions`) | asks the person, and says how the screen is |
| The store (`rouge-answers`: `ReadLink`, `SaveLink`) | keeps the choice where no app can write |

## The steps

The call is `org.freedesktop.impl.portal.AppChooser.ChooseApplication`, with `content_type` `x-scheme-handler/SCHEME`. Whatever fails ends in "canceled", and nothing opens.

1. **Looked at first, with nothing asked:** the caller is the front end, the app that it names has an id, the link is of the kind that `content_type` names (below), the kind is well formed and none of `http`, `https`, `mailto` and `file` (web links have their own way), and the bounds below are kept. What the front end offers is not looked at: the app goes by `Links` alone.
2. **The press**, at once, as for a web link: the last key or button press went to the caller, typed letters none. One press is told once, so it opens one link.
3. **Who asks** has to be a browser: the one the person chose for web links, or the one that the image's list of default apps names for `https`, while the copy of it that runs is the system's. The image has no browser of its own today, so only the person's choice counts. That an app declares web links is not enough, also when it is the only one. The person's choice is read in one function (`persons_browser`).
4. **A place** among the 4 for browsers' requests.
5. **Which apps:** `Links(scheme)`, asked for this request. `kind: system`, an error, an unknown word, an app without an id or one twice, more than 50 apps, too long, too late: nothing opens. An app of which something else does not fit is still named to the person, and cannot be chosen. An entry that is not named for its app is not looked at.
6. **A kept choice** is read from the store (`ReadLink`) after `Links`, at each press. It holds while the chosen app declares the kind with the same id and source, and is the system's copy (a choice with no install), or the very same install of the person's. It stays when another app comes to declare the kind, and that one gets nothing. It is a choice for the kind, the same for every browser. Where it does not hold, the person is asked, and their yes takes its place.
7. **No question for the system's own app alone.** Where one app declares the kind, that copy comes with the system, and no choice at all is kept for the kind, it is opened at once and nothing is kept. `Links` is asked once more before the answer, and has to name that copy alone; the screen has to be unlocked. Why no other app: [below](#who-is-opened-without-a-question).
8. **The question:** whether to open it, and with which app where several declare the kind. Nothing else is opened without a yes, and nothing but a yes is kept (`SaveLink`). Where the store is full, what the person chose is handed over all the same, and they are asked again next time; the next question says so to the card (`kept`), which then promises nothing, and a yes to such a question is not kept. It is said once, whatever is answered: the question after it says that it will be, and the store is tried again. Where it cannot be read or written otherwise, or does not answer, nothing opens.
9. **After a question, `Links` again:** a yes is kept only while the chosen app is what it was, and the screen unlocked.
10. **Right before the answer, `Links` once more**, also with a kept choice: the app has to be the same by id, source and installation, or the system's copy as it was. **The screen** has to be unlocked, asked last. Then the entry and the token are answered: the entry with the app's own name, or else the first that declares the kind. The token is the card's for the person's answer, or else the one for the press: the card waits a little over a second for its own, and answers without it then, as the yes was already counted.

A copy of the person's whose install is not recorded cannot be told from any other: it is named, and never chosen.

A kept choice is for one kind of link: an app with two kinds is asked about twice.

**An answer says that the choice was handed to the front end**, and no more: not that the app was started, or that it took the link.

No question is shown when none of the apps can be opened.

`last_choice` in the call, and `UpdateChoices`, are not looked at.

## Who is opened without a question

The owner, 2026-12-31: "in the case where only one app fits, and the scheme is verified by either the rouge repo or flatport, then no need to ask. If the app is not, then let's ask."

Today only one thing says that for sure: the app is the copy that comes with the system. We build it, `Links` says so (`place: image`) from the image's own installation, which is read-only. No app and no web page can put an app there.

Every other app is asked about, also one from Flatport or from a source of ours. Neither publishes that a kind of link was verified for an app, and the source that `Links` names is what the account's installation records: by itself it does not show that the source's configuration was still the image's, or that this very build came from it. That needs a fact from the base (task T2658).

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

**What it is handed**

The question is the dialog of Files; an ID is shown when names are the same.

- The browser that asks, by its id, and the kind of link. Never the link.
- Every app that declares the kind, each with **its name, its id and its source**, always all three, and whether it can be opened (`can_open`). A name is the app's own word and can be another's.
- `name` is the app's own, or none: the portal makes up no name, and the dialog says the id in its place.
- `name` and `source` come as one line of characters that are all seen, 64 at most (a name that is the id is left whole, so that the dialog sees that the two are the same). They are drawn as plain text, each in an element of its own, so that the direction of one turns nothing beside it. The kind of link and the id can be 255 characters: however they are shortened, they push no button off the screen.
- `kept`: whether a yes will be remembered. It is false for the one question after the store was found full; a yes to it is not kept. The question that found it full could not know.
- Where one app declares the kind it is asked about too, unless it is the system's own; where several do, none is chosen beforehand.

**Input and the screen**

- Only a press made once the question is on screen answers it: a key or a click that was on its way elsewhere answers nothing. The keyboard comes as to the other questions of the desktop.
- The app that asks cannot draw over it.
- A question that stands when the screen locks ends with nothing.
- `is_unlocked()` says how the screen is now, and no where that is not known.

## Between the portal and the desktop

The card goes the way the desktop's other questions go: the portal serves a socket, and the desktop's program follows it and draws. The portal's part is [`src/links/card.rs`](../src/links/card.rs); the desktop's is `desktop/apps/shell-questions/src/webLinkFlow.ts`, over `@rouge-kit/system/web-link-questions`.

- The socket is `rouge-portal/links` in the person's runtime folder, varlink, interface `com.rougeos.LinkQuestions`. It lets in the person's own programs outside a sandbox.
- `Watch` tells, at once and at each change, the question to show or none, and the number of an asking about the screen or none. One program follows; a new one takes its place.
- `Answer {number, app, token}` is the yes: an app of that question that can open, and the token of the press that answered. `Close {number}` is the no. Both say `Gone` for any question but the one shown.
- `Screen {locked, check}` says how the screen is, at each change, and with its number to each asking. A lock ends every question, and answers every asking that waits with no. The desktop tells these one at a time, in order, and again until they are taken, as it does a no. Without the compositor's feed it tells a locked screen.
- The portal numbers each question once, holds those that wait and shows one at a time. Where no program follows, nobody is asked and the screen counts as locked.

The desktop shows it on the surface of the system's other questions, so the compositor gives it the keyboard by itself only while the person's press in the browser is the last one, leaves it out behind the lock, and says of each press on it whether it counts: one that began half a second or more after the question was up. The activation token of the answer is asked for after that word. It does not name the chosen app, so an app that looks at no token and was not running opens behind the browser.

## The store

`rouge-answers` keeps one choice for each kind of link for one person: `id`, `source`, and `installation` or, for the system's copy, none (os/services/answers). This program calls `ReadLink` and `SaveLink`; Settings lists and forgets them.

## Checks

`cargo test` has the tests `promise_1` to `promise_8` for the steps above, with stand-ins for the computer, the card and the store; one for who counts as a browser, with a stand-in for `rouge-apps`; and two for reading `Links`. `cargo test` also has the card's own rules (`links::card`), and with the feature `any-caller` the calls on its socket. `test/links.py` runs the built program with a stand-in for `rouge-apps`: the step `own` for who is refused before what is asked, the press and the bounds, and a step for each answer that hands over nothing. The step `asked` goes the whole way with the real front end, a stand-in browser, two stand-in apps, a stand-in store and the check in the desktop's place; `shut` shows that the shipped build refuses a program that is in no login session. In the desktop, `test/webLinkFlow.test.mjs` has the rules of who may answer and when, `test/web_link_question.py` the dialog under our compositor, over a stand-in for the portal's socket, and `test/webLinkQuestions.test.mjs` of `@rouge-kit/system` the calls; the portal and the desktop read the same example (`test/link-question.json`).
