# rouge-permissions: the questions about what an app may do

One small service for each person (tasks T1733, T2299). It puts the question about an app to the desktop, and tells the starts that wait for the answer when they may go on. It also says who records from the microphone now. It keeps nothing: the answers are in `rouge-answers` ([os/services/answers](../answers/README.md)), and Flatpak reads them there itself. It never says what an app gets.

Varlink on `$XDG_RUNTIME_DIR/rouge-permissions/questions`, one call a connection, but for `Tell`. The names, the types and the errors are in [com.rougeos.Permissions.varlink](com.rougeos.Permissions.varlink), and the tests hold the code to that file.

## Who calls it

| Who | Calls | For |
| --- | --- | --- |
| Our Flatpak, at a start (patch 0014, [os/docs/flatpak-ceiling.md](../../docs/flatpak-ceiling.md)) | `Start` | may this app start? |
| The desktop's piece that draws the questions | `Watch`, `Shown`, `Answer`, `Close` | the one question to show now, and what became of it |
| The rule beside the sound server ([os/files/microphone](../../files/microphone/README.md)) | `Tell` | each program that records from the microphone, as that begins, changes and ends |
| The desktop's sign | `Uses` | who records now, who waits for an answer, who was refused |

The TEST image asks: its ceiling has the `ask` lines that make Flatpak call, and the desktop draws the questions. Integrity G38 presses through them, and tries [the way back](../../docs/flatpak-ceiling.md#when-the-question-fails-the-way-back). A product image has no ceiling yet, so nothing calls there.

## What a start gets

"First" is an app that the person was never asked about, in this install of it. "Later" is one that they were, and a new build of it asks for more.

| The start | First | Later |
| --- | --- | --- |
| There is nothing to ask and nothing to warn of | goes, and that is kept | the same |
| The person answers | goes | goes |
| The person closes the question | `closed` | goes with what it had, and the next start asks again |
| The question is not on the screen within 10 seconds: no desktop, a locked screen, another person in front | `nobody-to-ask` | goes with what it had |
| It must not ask (`may_ask` false) | `nobody-to-ask`, at once | goes with what it had, at once |
| `rouge-answers` does not say what was answered | goes: Flatpak reads the same, and gives nothing | the same |
| `rouge-apps` does not say who the app is from | asked, with a warning and every switch off | asked, with every switch off |

- **What is asked:** each word that the app declares and that has no answer yet. An answer counts only for the install that it names: the first start of an install asks for everything.
- **Folders one by one** (T2882, [os/docs/flatpak-ceiling.md](../../docs/flatpak-ceiling.md#folders-one-by-one)): Flatpak names a word for each in the place of `files`. They are one row, `files`, with `folders`, and its answer is kept for each of them in the one `Save`. Not asked: a folder that another yes holds already (itself or one above, at its level or higher), any after a yes to `files`, and any after a no to `files` where no folder was ever answered. A dialog that does not know `folders` says "your folders"; a yes keeps the named ones alone.
- **A risk is asked about too, once.** An app that declares nothing, and that nobody confirmed or whose source is not known, has a question without a switch at its first start. An app that comes with the image is ours, from no source, and has none.
- **Who made the package** (`is_packaged_by_source`, as `rouge-apps`' `About` says it) changes only what the question says, never a switch.
- **Where a switch starts:** on when the app is ours or its source confirmed who publishes it, else off. The microphone's starts off always. `reauthentication`'s (may the app ask whether it is you, D475) starts on for every app.
- **A word that the dialog leaves out is a no.** The journal then says which word, since it may be one that the dialog does not know.
- **Two starts of one app** share a question, when they ask for the same and are of the same build. When one is answered, every other question about that app is looked at again: there may be nothing left to ask.
- **Questions come one after the other.** Each has its own 10 seconds from when it is its turn, and 10 again when another dialog takes the place of the old. One that waits its turn is taken back after 2 minutes, and so is one that is never shown while dialogs come and go. With no dialog at all no start waits longer than 10 seconds.
- **On the screen a question has no limit.** It ends with an answer, when it is closed, or when no start waits for it any more: the app was removed, or whoever started it gave up. Time never makes a yes.
- **`Answer` and `Close` count only after `Shown`,** so that nothing answers what nobody has seen, and `Shown` only while a dialog has its `Watch` open. Another `Watch` takes the place of the old one, and its question has to be shown anew.
- **A start that waits** hears `waiting` at least every 10 seconds, so that Flatpak can tell a long question from a broken service.

## The question about one thing: `alone`

An app wants to record, and the person has not said the last word on its microphone: nothing yet. The service would also ask after a no that was one switch among others in the first dialog, but no first dialog has the microphone today: Flatpak does not send it at a start.

- **When it comes.** Once the app has waited 300 ms, so that a look at the sound devices asks nothing. The app hears silence meanwhile, and nothing about it waits: no start, no call.
- **One word, once.** Its switch starts off, for our own apps too. The answer is kept as the last word (`rouge-answers`' `alone`), also when the person closes the question: that is a no. After it only Settings changes it.
- **Why** is the app's own line, if its package has one (D450; `reasons` in `rouge-apps`' `About`).
- **How long it stands.** As long as the app goes on recording. It has no limit of 2 minutes: behind a locked screen it keeps its place and its number, and lets others go first.
- **One at a time.** When one ends, an app that was not asked about yet comes before one that was, whether the person saw that question or not.
- **When it cannot be put or kept** (`rouge-answers` does not say what was answered, or does not keep the answer), it goes, and is tried again after 30 seconds, if the app still records.
- **When the rule begins anew,** nobody says for a moment who waits. A question that stands stays for 5 seconds, and longer if the app is told of again.
- **Not for** a program outside a sandbox, nor for one whose app cannot be named: there is nobody to keep an answer for.

## Who records now: `Tell` and `Uses`

The rule tells of each program that records, on one connection that stays open. `Uses` has one entry for each program and word, by its strongest state, and gives the list again at each change.

- **Every change is told,** also a recording of a few milliseconds. The last 64 lists are kept for a caller that is slower; one that is further behind gets the newest, and misses some between.
- **One that records is never left out** for others that wait or were refused. The list has 64.
- **A connection that ends means "not known",** on both sides. Without the rule's connection `Uses` answers nothing, and an open one is closed.
- **`refused` is told for 10 seconds.**
- **A name is what the program says of itself.** It is cut to 128 characters, on one line, without control characters and those that turn the direction of writing.

## Threat list

- **Who can reach the socket.** The person's own programs: the folder is 0700 and the socket 0600. A Flatpak app does not see it. One that was given the folder is refused by `rouge-peer`'s check, before anything it sent is read.
- **What it can do that its caller cannot.** Nothing. It runs as the person, and any unsandboxed program of theirs can call `rouge-answers` itself ([D183](../../../decisions/D183-an-apps-name-only-restricts.md)).
- **What it cannot tell.** The desktop from another unsandboxed program of the person. Such a program can take the dialog's place, or answer. It already has what a yes gives.
- **What `Uses` is worth.** It is as true as its source: a program of the person can take the rule's place and tell of recordings that are not there, or of none. It opens nothing: the rule reads the answers from `rouge-answers` itself. An app in a sandbox can do neither.
- **What an app can do.** Choose its own name, and the words it declares. The name is marked as the app's own (`name_from`) when the source's signed catalogue has none. Who publishes it comes from that catalogue alone, never from the app.
- **What it reads that others control.** One call of at most 4,096 bytes within 10 s, into its type; the replies of the two services, at most 64 KiB. An app's id is held to Flatpak's rule, and an install and a build to the one of `rouge-answers`. `Tell` is held to 1,024 recordings at once, far more than there can be programs at the sound server, and each of its calls to the same 4,096 bytes; a call that is not as the interface says ends the connection.
- **Too many callers.** 24 connections, of them 16 starts and 3 `Uses`, on 48 threads made at the start. One more is closed without an answer, and Flatpak tries again for 10 seconds. The two services that it asks may be full too: it tries again for 5 seconds, and the start that waits is told so meanwhile and may leave. A program of the person that holds them all keeps questions from being asked: apps then start with less, or not at all.
- **When it fails** an app gets less. It says `go` only when there is nothing to ask, when the answer is kept, or for an app that then gets what it had. What an app gets is what `rouge-answers` says after that.

## Tests

The unit tests run in the element's build, with a `rouge-answers` and a `rouge-apps` that the tests play. On the image: part `RP` of the accounts test (`os/tests/permissions-guest.py`), with our Flatpak, the two real services, a small signed repository, a dialog that the test plays, and a ceiling with the `ask` lines. And integrity test G39 (`os/tests/microphone-guest.py`), with the sound servers and a made-up microphone.
