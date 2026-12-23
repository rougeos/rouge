# Text the compositor inserts into an app: the emoji picker (T876)

Security design, for review before anything is built. Nothing here is built.

The desktop's coordinator accepted it as the design to try, and the OS coordinator has no objection to building it once
the owner has answered on the protocol for apps (both 2026-12-23). Their points are in the text.

A key opens the emoji picker over any app, and the chosen emoji lands in the text field in use (D147). For that, the
compositor does something new: it puts text into an app that the person did not type there. This page says who may cause
that, where the text can land, and what each side learns.

The panel's look is settled (T616, `kit/docs/proposals/emoji-picker.md`). The owner's four choices (the key, no text
field, apps that can't receive text, the data) are asked on T876; this page assumes the answers recommended there.

**What it rests on.** Our compositor's code on `main`; Smithay and our renderer at our pins; the text of the
text-input-v3 protocol. All of it was read. The parts most in doubt were then tried on 2026-12-23, with throwaway code
that never lands: section 10 has what was seen.

## 1. The answer in short

- **One opening gives at most one emoji.** The person's key opens the picker, and one insert ends it.
- **What bounds it is the compositor's own checks, not who may ask.** The picker shares a program with the menu bar, the
  dock and the notifications (D236), and the compositor can't tell them apart. So each rule here holds against that whole
  program.
- **Only the compositor inserts.** The picker asks; the compositor checks and does it. No app has a request for it.
- **Only an emoji can be inserted**, one from a fixed list the compositor holds. Never other text, a space or a new line.
- **Only into the window that had the keyboard when the picker opened.** If the keyboard would go elsewhere, the picker
  closes and nothing is inserted anywhere.
- **Not promised: the same field within that window.** The protocol does not name fields, and our own renderer does not
  tell of a move between two ordinary fields (section 5).
- **An app learns** that its keys paused, and the emoji it was given. Not the search, the recents or the picker's name.
- **The desktop speaks to an app's text field only while the picker is open.** Ordinary typing does not pass through any
  of this.
- **Apps built with GTK 4 get the emoji on the clipboard instead.** Offering them the protocol breaks their accents
  (section 3).

## 2. The parts

| Part | What it is | New |
| --- | --- | --- |
| The key | Decided in the compositor's `key_input`, as the system keys are. No app sees it | yes |
| The picker | A part of the desktop's one program (D236), which the compositor starts from root's folders | the part |
| `rouge_text_insert_v1` | Private protocol between the compositor and the picker | yes |
| `zwp_text_input_manager_v3` | The standard protocol between the compositor and apps, all but GTK 4's | yes, for us |

**Who gets the private protocol.** The desktop's one program: the menu bar, the dock, the notifications, the overlays, the
launcher and the picker share a process (D236). Its piece file says `inserts = emoji`, as `keys = system` does today
(T555), and only the first piece that asks has it. It is decided by how the process was started, never by a name (D183).

**So the bar and the dock hold it too.** The compositor knows processes, not the parts inside one. A fault in any part can
do what a fault in the picker can, and the notifications will show text that any app wrote. What bounds the harm is the
compositor's own checks: one emoji from the list, once for each time the person presses the key, into the window in use.
They were written not to trust the picker, so they hold for the whole program.

**Nothing from a stranger is decoded in that program.** A fault anywhere in it could use this protocol. So a picture, a
font or a sound that an app or the network supplies, such as a notification's icon, is decoded in another process, and
the program gets only the plain result.

**What goes over it.**

- To the picker: `open(session, mode, caret)` and `closed(session)`. The caret is a rectangle on the screen. The mode is
  `insert` or `copy` (section 7).
- From the picker: `insert(session, text)`, `copy(session, text)`, `close(session)`, and an answer to each key it was
  given (section 6).
- A session number is good once. A request with another number is ignored: it can be an honest race. A request that is
  wrong in itself (text that is not in the list, a copy in a session opened to insert) ends the session. It is
  logged, with a count of such requests since the program started and without the text it carried. It is not a protocol
  error: that ends the connection, and the bar and the dock would go with it.
- The picker's part makes the protocol's object when it is mounted, and destroys it when it goes. That is how the
  compositor knows that there is a picker.

**When the picker isn't running.** The program may be between two starts: it is started again after 100 ms, then twice as
long each time, 30 s at most. Or it runs without the picker: a part that fails is mounted again, and left out after its
fifth failure in a minute (T809).

- A press of the key while it is away opens nothing. The compositor writes one line in its log, and starts the program at
  once if it was waiting for its next try, so that the next press finds it. The first press is not kept for later: a
  panel that opens by itself some seconds on would take keys meant for the app.
- The app does not get that press either, so that the key never means one thing now and another later.
- If no piece declares `inserts = emoji`, or the one that does is left stopped, the key is an ordinary key again and goes
  to the app. The system keys work the same way.
- The person is told nothing on the screen in the first version. Notifications are decided (D207) but not built; once
  they are, a picker that keeps ending can say so there.

**Between openings it sleeps.** The panel is not mounted, and there is no timer and no frame. The engine, the drawing code
and the driver's memory are there once for the whole program (D236). What the picker adds to them, asleep and after its
first opening, is measured and written here before it lands. That needs several surfaces in one program first (T808).

**A limit of the first version: the desktop's own fields.** When one of them has the keyboard, such as the launcher's
search, the key opens nothing. The picker and that field would be one client, and a client can't be told that two of its
surfaces have the keyboard. What lifts it: the program moves its own keys from the field to the picker, and puts the
emoji in by itself, with no insert by the compositor. The launcher's search will want it.

**Why not the two standard ways to type for someone.** An input method (input-method-v2) reads the text around the caret
in every field, and a virtual keyboard types anything anywhere. Both are more than a picker needs.

## 3. Which apps are offered text input, and when it is used

**Not GTK 4's.** Once the protocol is offered, GTK 4 leaves dead keys and the Compose key to the desktop. Typing an accent
in such an app then gives the bare letter. The offer alone does it, before a text field is spoken to (section 10). The
other toolkits tried keep doing accents by themselves.

- **How a GTK 4 app is known:** its library is among the files its process has mapped. The touchpad's scroll finds the
  toolkit the same way (T755), at the app's first window. Here it must be known earlier, before the app is told what there
  is: of the toolkits tried, only Qt takes an offer that comes later.
- **So it is read when the app connects.** The read is on a thread of its own, since a process can hold it up. The
  connection waits for it, 100 ms at most. With no answer the protocol is not offered.
- **A false mark** changes only the app that has it: it loses its own emoji, or its own accents.
- In a GTK 4 app the picker opens in mode `copy` (section 7).

**For the others, only while the picker is open.** An app begins to say where its caret is, and often sends the text
around it, once the compositor tells it that text input is on a window (`enter`). The compositor sends that when the key
is pressed, and takes it back (`leave`) at the close. At any other time GTK 3, Qt and Firefox sent nothing about their
text, and Chromium one place of its caret as it started. What an app sends then is dropped as it arrives.

1. The key is pressed. The grab starts, and the app's window gets `enter`.
2. The app answers with its field, or does not, within 100 ms. In the trials it took 0.3 to 4 ms.
3. With a field that may receive, the picker opens. With none, or one that refuses, nothing opens.

Keys typed during that wait are held. They go to the picker if it opens, and else to the app.

An input method, once there is one (T332), needs `enter` all the time. That is a change to how every app is typed in, and
is decided and tried there.

**Why the desktop does not do the accents itself**, which would give GTK 4 its emoji: it was tried, and GTK 4 is right
again at a person's pace. But an accent then reaches the app as inserted text and the letters around it as keys, and an
app that is behind handles the two in another order. Section 10 has the figures. I would not build it for the picker.

## 4. The insert, step by step

When `insert` arrives, the compositor checks all of this in one turn of its loop, then sends. Nothing else it handles can
come between a check and the insert.

1. The request comes from the picker's connection, and the session is the open one, in mode `insert`.
2. The keyboard's focus is still the window it was at the opening, alive and shown.
3. That app's text input is still enabled, and was neither enabled again nor disabled since the opening.
4. The field is not one that refuses (below), judged now and not only at the opening.
5. The text is in the list.
6. The screen is not locked and the session is not paused.

Then it sends the text (`commit_string`, `done`), ends the session and gives the keys back to the app, in that order.

If a check fails, the picker closes and nothing is inserted. The emoji is not put on the clipboard instead: the person
did not ask for that.

**Fields that refuse.** The key does nothing in a field that says it is a password or a PIN, that its text is hidden or
sensitive, or that it takes no emoji (`no_emoji`, in the protocol's version 2). A terminal's field is accepted.

**The list.** The emoji sequences of the Unicode release the picker is built with. The compositor and the picker get it
from one file in one build, so they cannot disagree.

- A rule by character class is not enough: the digits, `#` and `*` count as emoji characters in Unicode's data, because
  of the keycaps.
- With a list, a picker that was taken over cannot type a command into a terminal. At worst it types one wrong emoji
  each time the person opens it.

## 5. When the focus moves before the insert

While the picker is open, the app keeps the keyboard's focus and its window stays active; only the keys go to the picker.
The picker is a grab, like an open menu, so the rules menus have today hold: a new window does not take the keyboard.

| What happens while it is open | What the compositor does |
| --- | --- |
| The key is pressed while a menu, a move or a resize holds the input | Nothing opens |
| A press outside the picker | Closes it and consumes the press, as for a menu |
| Another app opens a window | The window opens without the keyboard. The picker stays |
| An app uses an activation token | It gets no focus. The opening key must count as a press here, unlike the volume keys, so that older tokens are void |
| The app's window closes, or the app ends | Closes the picker. Nothing is inserted, and the next window gets no emoji |
| The app disables its text input, or enables it again | Closes the picker |
| The field starts to say it is a password | Closes the picker |
| The caret moves, or the text changes | Nothing. The emoji goes where the caret is at the insert. The panel does not move |
| The opening key is pressed again | Closes the picker, by the compositor alone |
| The screen locks (there is no lock yet), or the session is paused | Closes the picker |
| The picker's part fails, or its panel goes away, and the program goes on | The session is over, as below |
| The program ends or is started again | The session is over. New keys are the app's again at once |

**The app gets no serial out of it.** With the serial of a key or a press, an app shows that the person acted in it, and
some requests are granted only for one, such as coming forward or opening a menu that holds the keyboard. The opening
key, the keys in the picker, a press on the panel and the insert itself give the app none. The number that comes with an
insert is text input's own count and names no press. This gets a test of its own.

**The rule for menus must change with it.** Today, when the keyboard is held, the compositor takes the client that has
its focus for the one that holds it, and lets that client open a further menu with any serial (`popup_grab_allowed`).
That is true of every grab there is today. The picker's is the first where it is not: the app keeps the focus and does
not hold the keyboard. It could then open a menu by itself, which would end the picker and take the keys that follow. So
the rule must ask whose grab it is, and refuse every such menu while the picker is open. Found by reading the code; it
gets a test, seen to fail first.

**Within one window there is a gap, and it stays open in a first version.**

- The protocol names no field. It asks a client to send `enable` each time its field changes, which is what lets the
  compositor notice.
- Our own renderer does not send it for a move between two ordinary fields. That is on purpose: its source says that
  turning text input off and on there resets an input method's layout. Qt 6 does not send it either. GTK, Firefox and
  Chromium do.
- So an app that moves its own focus while the picker is open gets the emoji in the field it moved to. It is the same
  app and window, and the person sees it. A press cannot cause it, since a press closes the picker.
- A move to a password field is noticed in our apps: the renderer turns text input off for it.
- There is also a moment after the insert is sent in which any app may change its field. The compositor cannot see that.
  An app may drop such a late insert, and our renderer does when text input was enabled again meanwhile.

Closing the gap would take a change in our renderer: send `enable` again without `disable`. Whether an input method then
keeps its layout must be tried first. I propose to leave it until input methods are built (T332).

**Why the app keeps the focus.** The simpler way is to give the picker the keyboard for real, and to give it back for the
insert. The app would then be told that it lost the keyboard. Many fields act on that: our own rename field commits its
text when it loses the focus, and a web page is told too. Opening the picker must not end a rename.

## 6. The keys

- While the picker is open, every key goes to it and none to the app. A release goes where its press went, by the record
  the compositor keeps today.
- The system keys and the console switches work as always.
- **When the picker closes, the app is told the state of the modifiers again.** It was told of none while the picker had
  the keys. Caps Lock turned on in the search would else leave the app typing in the old case (seen).
- **Escape** goes to the picker, which clears the search first and then closes.
- **A picker that hangs** cannot keep the keyboard. It answers each key; with no answer for 1 s, the compositor ends the
  session and hides the panel. The opening key always closes it, with no help from the picker.
- **Keys typed right after the choice** belong to the app: someone picks an emoji with Return and goes on writing. Until
  the insert, the picker still has the keys, and would take them as a search. So after a Return, or a press on the panel,
  the compositor holds the keys that follow until the picker has answered, 250 ms at most. Then it gives them to the
  session's window, and to no other. The app gets the emoji first, then the keys, in order.
- **Keys are dropped, never replayed, in every other case.** If the session's window no longer has the keyboard, the held
  keys go nowhere. If the picker hangs, or the session ends for any other reason, the keys it was given and did not
  answer are gone. They were typed for a search, and must not turn up in someone's document.

## 7. An app that can't receive text

That is a GTK 4 app, which is not offered text input (section 3), and any app that was offered it and never asked for it.
The picker then opens in mode `copy`: it says so, and a choice goes to the clipboard.

- The compositor itself offers the emoji as the clipboard's content, plain text only, checked against the same list. The
  picker gets no access to the clipboard, and never reads it.
- It replaces what was copied before. The panel says "Copied", so the person knows.
- Any app that has the keyboard afterwards can read it, as anything copied.
- An app that asked for text input but has no field active is the other case: the key does nothing.

The copy form has no drawing yet. It needs a short round with the owner before it is built. One more question belongs in
that round: in an app that takes text but has no field active, the key does nothing, which may read as broken. Should it
say something there?

## 8. Who could misuse it

| Who | Could | Could not |
| --- | --- | --- |
| An app, in a sandbox or not | Say that its caret is somewhere false: the panel opens elsewhere, within that app's own window. Notice that its keys paused | Open the picker, ask for an insert, learn the search or the recents, or get an emoji meant for another window |
| An app that lies about its field | Say a field is active when none is, or call a password field an ordinary one. It then gets the emoji the person chose while in that app | Harm another app this way: the emoji only ever goes to the app that lied |
| A program of the person, in no sandbox | Read or change the picker's file of recents. If the system lets it look into the picker's process: see what is typed there, and insert one emoji when the person opens it | Start a picker of its own that has the protocol: pieces come from root's folders only |
| The desktop's program, taken over through any of its parts | Insert one emoji of its choice per opening. See the search, and where the caret is | Insert other text, insert when the person did not open it, choose the window, or read a field |
| Another piece of the shell, outside that program | What it can do today | Bind the protocol, unless its file asks and it is the first |

**A program outside a sandbox is the person** (D183). It can already do more than this gives it, such as change the
person's files. The design gives it nothing new, and does not claim to stop it. The feed's limit in the compositor's
README is the same one.

**A false picker.** Any app can draw a panel that looks like ours in its own window. It gains nothing: what is typed there
was typed into that app, and the picker never asks for anything secret.

**The caret an app gives** is cut to that app's own window before the panel is placed. It is read once, at the opening, so
an app cannot move the panel under the pointer. An app that gives none gets the panel in the middle of its window.

## 9. What each side learns, and what is kept

- **The app** tells the compositor its caret's place, its field's kind and, if it wants, the text around the caret. It
  does so only while the picker is open (section 3).
  - The compositor drops that text as it arrives. It does not store it, log it or hand it on. If an input method needs it
    later (T332), that is a decision of its own.
- **The picker** gets one rectangle and a mode. Not the field's kind or its text. The app's name and title are not in the
  protocol either, but its program knows them: the bar is told which window is in front.
- **The log** never holds an emoji, a search, a caret's place or a field's kind. It says that a session opened, how it
  ended and which check failed. The control socket says the same.
- **Recents** are a history of what the person writes. They stay in the picker's own file, without the app's name or the
  time, and a command clears them. What the picker reads back is checked against the list, since a program of the person
  can change the file.
- **The picker answers no one else.** It takes no request from the session bus and opens no socket. Other parts of the
  program do answer on the bus, such as the notifications, and nothing there may reach it. The compositor passes a piece
  only a fixed set of variables, so the developer's inspect interface cannot be turned on through the environment.

**Bounds on an app.** At most 32 text inputs a client; more are made but stay silent. Of each, only the latest state is
kept. Only the client with the keyboard is listened to.

## 10. What must be built, and what was tried

**Our own handling of text-input-v3, not Smithay's.** At our pin, Smithay lets a compositor insert text without an input
method (`set_compositor_input_method`), which is close. Four things are missing for the checks above:

- It passes a field's kind on only when the field is enabled. A field that becomes a password later is not noticed.
- It has no public way to read the caret's rectangle, except through an input method's popup.
- It speaks version 1, which has no `no_emoji`.
- An app that makes its text input when its window already has the keyboard is not told so, unless an input method runs.

So it is a module of our own, a few hundred lines by my estimate, and not a change to Smithay (the desktop's coordinator).
Input methods use the same one (T332), so it is a file by itself that knows nothing of the picker.

**What was tried, 2026-12-23.** Throwaway code on hosted arm64 runners, under the compositor with no screen. The versions:
GTK 4.22.5, GTK 3.24.52, Qt 6.11.3 (its Widgets), Firefox 162, Chromium 159.

*Two receivers of the keyboard: it works, with the picker's keys sent by the compositor itself.* A second seat is not
needed.

- The app was told no leave and got none of the keys typed in the picker. Its window stayed active and its field focused.
  It typed again at once after the close.
- A new window took no keyboard. A press on another window closed the picker. When the app ended, the picker closed and
  the next window got the keys.
- The field in the panel takes the focus if the panel is shown when it is needed, as planned. In a surface that never
  takes the keyboard and is there from the program's first frame, it does not.
- As a program of its own the picker held 232 MB, used no processor time in 5 s of rest, and drew its first picture 9 ms
  after it was shown again. In the one program it will add less (section 2).

*Ordinary typing.* Plain letters, Shift, a dead key with a letter and with a space, Compose, AltGr, Backspace, Ctrl+A,
the caret moved, 35 letters at once, and a key held for 0.9 s; the same keys with nothing offered to compare with.

| | GTK 3, Firefox, Chromium | Qt 6 | GTK 4 |
| --- | --- | --- | --- |
| Offered, and used all the time | as before | as before | **dead keys and Compose stop working** |
| Offered, and used only for an insert | as before | as before | **dead keys and Compose stop working** |
| The desktop does the accents | as before | as before | as before |

*Accents among letters, typed fast:* how often the eleven keys of "étésa©b" came out in another order. With 5, 15 and
30 ms between keys it was never, in 4 tries of each. With all the keys at once, of 8 tries:

| | GTK 3 | Firefox | Chromium | Qt 6 | GTK 4 |
| --- | --- | --- | --- | --- | --- |
| Nothing offered | 0 | 0 | 0 | 2 | 0 |
| Offered, and used only for an insert | 0 | 0 | 0 | 2 | accents lost |
| Offered, and used all the time | 0 | 0 | 0 | 6 | accents lost |
| The desktop does the accents | 4 | 7 | 0 | 8 | 8 |

- Nobody types that fast. But an app that is busy for a moment finds its keys waiting all at once, and I expect the same
  of it. That was not tried.
- **For T332:** using text input all the time makes this worse in Qt, even with no accents done by the desktop.

*The insert.* It landed right in all five: between two letters, over a selection, in a second field, after a dead key, and
as one sign made of several. While someone types, no app sent `enable` again, so check 3 of section 4 can stay strict. All
five say which field is a password.

*Where GTK 4 stands.* What it does with the offer was read in its source, on its main branch, and agrees with what was
seen in 4.22.5. A fix belongs there: GTK 3 does its own accents with the same protocol. Whether its makers know of it was
not looked up.

**Checks, each written first and seen to fail:** one for each row of section 5 and each check of section 4; a picker
that sends a word, two emoji, an old session and nothing at all; an app that lies about its caret; a picker that hangs;
keys typed right after Return, and typed when the window has changed meanwhile; an insert and a press on the panel whose
serial the app then tries to use; an app that opens a menu by itself while the picker is open; the key with no picker
running, with the picker's part left out, and with the launcher's field in use; an ordinary app, and a piece of the
shell that does not ask, refused the private protocol.

**In the image's test of globals (T611):** the name and the version of each, in a row for each kind of client: an
ordinary app, a GTK 4 app, an app in a sandbox, the desktop's program, and any piece of the shell that is not in it. The
image's build also checks that exactly one piece file says `inserts = emoji`.

**In the compositor's README when it is built:** the gap inside one window (section 5), which stays open in the first
version.

## 11. What is not decided here

**For the owner,** asked by the desktop's coordinator on T332 (D184): may every app have `zwp_text_input_manager_v3`? The
answer the trials support is narrower than the question: every app but GTK 4's, and used only while the picker is open.
Ordinary typing is then as it is today in every toolkit tried. What it costs: in a GTK 4 app the emoji is copied, and the
person pastes it. An app learns nothing from the protocol but the text it is given.

**For the coordinators:**

- The order with input methods and dictation (T332, D146). All three put text into a field, and only one can at a time. I
  propose that the compositor stays the only one that inserts, and that an engine becomes a second source with rules of
  its own. The picker's search field will want the engine too, to search in Japanese for example.
- The Edit menu's "Emoji & Symbols" item is left out of the first version. An app would need a request that opens the
  picker, which this design does without. If it comes, the rule for coming forward fits: only for the person's last
  press, once (`docs/activation.md`).
- Apps made for X11 are not covered: there is no XWayland yet (D118).
- Both outside readers read this page before code is written, and the code before it merges
  (`agents/outside-reviews.md`).
