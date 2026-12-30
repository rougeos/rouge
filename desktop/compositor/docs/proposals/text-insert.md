# Text the compositor inserts into an app: the emoji picker (T876)

Security design, for review before anything is built. Nothing here is built.

Two outside readers read a first version, and it was rewritten from what they found: section 12 is the list. The
desktop's coordinator then accepted it as the design to build, once the owner has answered on T876 and on the protocol
for apps (T332). The OS coordinator has no objection to that (all 2026-12-23).

A key opens the emoji picker over any app, and the chosen emoji lands in the text field in use (D147). For that, the
compositor does something new: it puts text into an app that the person did not type there. This page says who may cause
that, where the text can land, and what each side learns.

The panel's look is settled (T616, `kit/docs/proposals/emoji-picker.md`). The owner's four choices (the key, no text
field, apps that can't receive text, the data) are asked on T876; this page assumes the answers recommended there.

**What it rests on.** Our compositor's code on `main`; Smithay and our renderer at our pins; the text of the
text-input-v3 protocol. All of it was read. The parts most in doubt were then tried on 2026-12-23, with throwaway code
that never lands: section 10 has what was seen, and what was not tried.

**Changed since:** section 13 tried typing the emoji as a keyboard would (T1594). It proposes another way to insert than
sections 1, 3 and 7 describe: typing for every app, text input for Chromium's engine alone, and no copy. Where they
differ, section 13 is the newer. The checks of sections 4 to 6 stand.

## 1. The answer in short

- **One opening gives at most one emoji.** The person's key opens the picker, and one insert ends it.
- **What bounds it is the compositor's own checks, not who may ask.** The picker shares a program with the menu bar, the
  dock and the notifications (D236), and the compositor can't tell them apart. So each rule here holds against that whole
  program.
- **Only the compositor inserts.** The picker asks; the compositor checks and does it. No app has a request for it.
- **Only an emoji can be inserted**, one from a fixed list the compositor holds. Never other text, a space or a new line.
- **Only into the window that had the keyboard when the picker opened.** If the keyboard would go elsewhere, or another
  window covers the place written to, the picker closes and nothing is inserted anywhere.
- **Not promised: the same field within that window.** The protocol does not name fields (section 5).
- **Only apps known to take it are offered the protocol**: those drawn with GTK 3, Qt 6, Firefox, Chromium or our own
  framework. Any other app gets the emoji on the clipboard. Offering it blindly breaks accents in some apps for as long
  as they run (section 3).
- **The desktop speaks to an app's text field only while the picker is open.** Ordinary typing does not pass through any
  of this.
- **An app learns** that it was asked for its field, for how long, and the emoji it was given. Section 9 has what
  everyone learns.

## 2. The parts

| Part | What it is | New |
| --- | --- | --- |
| The key | Decided in the compositor's `key_input`, as the system keys are. No app sees it | yes |
| The picker | A part of the desktop's one program (D236), which the compositor starts from root's folders | the part |
| `rouge_text_insert_v1` | Private protocol between the compositor and the picker | yes |
| `zwp_text_input_manager_v3` | The standard protocol between the compositor and the apps of section 3 | yes, for us |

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

- To the picker: `open(session, mode, caret)`, `key(session, number, symbol, text, modifiers)` and `closed(session)`. The
  caret is a rectangle on the screen. The mode is `insert` or `copy` (section 7).
- From the picker: `shown(session)` with its panel's first frame, `answered(session, number)` for each key,
  `insert(session, text, number)` or `copy(session, text)`, where the number is the key that chose, and `close(session)`.
- A session number is good once. A request with another number is ignored: it can be an honest race. A request that is
  wrong in itself (text that is not in the list, a copy in a session opened to insert) ends the session. It is
  logged, with a count of such requests since the program started and without the text it carried. It is not a protocol
  error: that ends the connection, and the bar and the dock would go with it.
- The picker's part makes the protocol's object when it is mounted, and destroys it when it goes. That is how the
  compositor knows that there is a picker.

**The keys come this way too, and the picker never gets the keyboard's focus.** The app keeps it (section 5), and the
picker's surface is told nothing by the ordinary keyboard. Both this way and another were tried (section 10). The other
tells a second client that it has the keyboard: it works, but needs an `enter`, a `leave` and serials made up for it, and
it fails when the keyboard is with another surface of the same program.

- The compositor does what a client does with keys elsewhere: it repeats a held key, as it does today for the system
  keys, and puts dead keys and Compose together for the search.
- The framework needs two small things: a call that gives a surface a key as if it were typed, and to tell the renderer
  that the surface never takes the keyboard, so that its caret blinks. The renderer has both and is not changed.
- **The compositor keeps the first keys until the panel is shown.** Sent earlier, they are lost: the field is not there
  yet (seen).
- A paste and an input method in the search field do not work this way, nor did they the other way. Both come with input
  methods (T332).

**The desktop's own fields work like any app's.** With the launcher's search in use, the picker opens over it. The emoji
is put in by the program itself, in its own field, and the compositor inserts nothing.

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

**Why not the two standard ways to type for someone.** An input method (input-method-v2) reads the text around the caret
in every field, and a virtual keyboard types anything anywhere. Both are more than a picker needs.

## 3. Which apps are offered text input, and when it is used

**Why not every app.** Once the protocol is offered, GTK 4 leaves dead keys and the Compose key to the desktop. Typing an
accent in such an app then gives the bare letter. The offer alone does it, before a text field is spoken to (section 10).
A toolkit nobody tried may do the same. So the offer goes only to what was tried.

| The app's connection was made by | It is offered |
| --- | --- |
| GTK 3 and Electron (`libgdk-3`), Qt 6 (`libQt6WaylandClient`), Firefox (`libxul`), Chromium (`chrome_100_percent.pak`), our framework (its native module) | text input |
| Anything with GTK 4 (`libgtk-4`), SDL (`libSDL`) or `libdecor` in it, whatever else is there | nothing: a copy (section 7) |
| Anything else, and an app whose files can't be read or not in time | nothing: a copy |

GTK 4 is offered text input once the person has added a typing method: from then on the compositor makes its accents
([input methods](input-methods.md), section 5).

- **How it is known:** the files its process has mapped, read as it connects. The touchpad's scroll finds the toolkit the
  same way (T755), at the app's first window. Here it must be known before the app is told what there is: of the
  toolkits tried, only Qt takes an offer that comes later.
- **The mark is the library that makes the connection**, so it is there by the time there is one. A program that loads
  GTK 4 later connects again through it, and that connection is judged by itself. Chromium's engine is in the program and
  has no library, so its data file stands for it.
- **A wrong answer mostly costs a paste:** an app that could take the emoji gets it on the clipboard. The other mistake, an
  app of an unknown kind taken for a known one, could cost it its accents. The next points are there to prevent that.
- **SDL and `libdecor` rule out** because they draw windows of their own and may bring GTK 3 only for a title bar. One real
  program was taken for a GTK 3 app that way (section 10).
- **Electron is known by its GTK 3**, which it has from the start. Its data file is not there yet as it connects. One that
  runs with GTK 4 gets a copy.
- **What it costs to read:** 0.1 to 1.2 ms for each connection of 31 real programs, in the background.
- **An app that lies** about its files changes only what it is offered itself.
- **One is added** after the typing trial of section 10 passes with it: one mark, and a row in the table.

**What the reading may cost.** A process can hold up the reading of its own files, for as long as it likes.

- It is done on threads of their own, never in the compositor's loop. At most 32 readings are in progress, at most 4 of
  them for one app. One more is not started: its app gets nothing offered. (These are T755's bounds.)
- A list is read up to 4 MiB; the largest seen was under 200 KB.
- The connection waits a second at most. A reading that goes on after that is left alone, counts among the 32 until it
  ends, and its answer is not used.
- So one app can use up its own 4 places. To fill all 32, it takes eight apps that hold up their readings, or
  eight processes of one program outside a sandbox. The apps that start then get a copy instead of an insert until they
  are started again. No emoji is lost by it.

**Used only while the picker is open.** An app begins to say where its caret is, and often sends the text around it, once
the compositor tells it that text input is on a window (`enter`). The compositor sends that when the key is pressed, and
takes it back (`leave`) at the close. At any other time GTK 3, Qt and Firefox sent nothing about their text, and Chromium
one place of its caret as it started. What an app sends then is dropped as it arrives.

**An app's text inputs.** An app may make several, late, or none.

- One made while the app already has the keyboard counts from then on, as one made before.
- `enter` goes to each one the app has when the key is pressed, up to 32.
- The one that answers with a field is the one written to. If more than one says it has a field, the compositor does not
  guess: the picker opens in mode `copy`.
- One removed while the picker is open closes it, if it is the one written to. One made while it is open is not used.
- An app that was offered the protocol and has made no text input when the key is pressed gets a copy.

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

Then it sends the text (`commit_string`, `done`). A `copy` passes checks 1, 2, 5 and 6.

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

## 5. The states, and what ends them

One session at a time, for the one keyboard there is. The compositor alone holds its state.

| State | Keys go | It goes on when | It ends by itself after |
| --- | --- | --- | --- |
| **At rest** | to the app | the opening key is pressed | |
| **Asking the field**: `enter` is sent | kept | a field answers: `open` is sent | 100 ms: nothing opens |
| **Waiting for the panel** | kept | `shown`: the kept keys go to the picker | 1 s |
| **Open** | to the picker | `insert` or `copy` | 1 s with a key unanswered |

**There is one way out**, whatever ends it, in one turn of the loop: the session's number is void, the panel is taken off
the screen by the compositor, the app's text input gets `leave`, the app is told the modifiers as they are, and the state
is at rest. An insert is sent just before that, and the keys that are the app's (section 6) just after `leave`, in the
same turn. So giving the emoji is no state of its own, and nothing can come between.

**An app that is busy as the key is pressed** may not answer within the 100 ms. Then nothing opens, in the first version,
and the person presses the key again. An app that is not busy took 12 ms at most (section 10). What the key should say
when it can't open is for the design round of section 7.

**The caret's place** is the one the app gave at the opening, the same that placed the panel. For an app that gave none,
only a cover over the whole window closes the picker.

**Each press of the key leaves one line in the log**, with its time: that a session opened, or why none did (no window,
no field that takes it, no answer in time, a held button, no picker). A field that refuses is written as no field, so
that the log tells nobody where a password was asked for.

**What closes it, in every state but the first.** A row is as true in the 100 ms of asking as while the panel is up.

| What happens | What the compositor does |
| --- | --- |
| The opening key is pressed again | Closes, by the compositor alone |
| A press outside the picker | Closes, and consumes the press, as for a menu |
| The window closes, is hidden or the app ends | Closes. Nothing is inserted, and the next window gets no emoji |
| Another window, or a piece of the shell, comes to lie over the caret's place, or over the whole window | Closes: the emoji would go where the person can't see it |
| A notification or an overlay shows up elsewhere over the window | The picker stays open |
| Another app opens a window beside it | The window opens without the keyboard. The picker stays |
| The launcher, the overview or a change of workspace, by a key or not | Closes first, and then that happens |
| An app uses an activation token | It gets no focus. Tokens from before the opening are void |
| The app disables its text input, enables it again, or removes it | Closes |
| The field starts to say it is a password | Closes |
| The caret moves, or the text changes | Nothing. The emoji goes where the caret is at the insert. The panel does not move |
| The screen locks (there is no lock yet), or the session is paused | Closes |
| The picker's part fails, its panel goes away, or the program ends | Closes |

**When the key opens nothing:** when no window has the keyboard, and when a menu, a move, a resize or any held button of
the pointer has the input. The key is kept from the app all the same.

**The app gets no serial out of it.** With the serial of a key or a press, an app shows that the person acted in it, and
some requests are granted only for one. The opening key, the keys in the picker, a press on the panel and the insert give
the app none. The number that comes with an insert is text input's own count and names no press.

- **An older serial does not work either.** The opening key counts as the last press for whatever is judged by one:
  coming forward, and a menu that holds the keyboard.
- **A move, a resize and a drag** are started only for a button that is still held, by that press's own serial. With a
  button held the picker does not open, and a press while it is open goes to the panel or closes it. So none can start.
- **Pointer constraints** are never activated today. When they are, they are refused while the picker is open.

**The rule for menus** asks whose grab it is (T890, done). Before, an app that had the focus while something held the
keyboard could open a further menu with any serial. The picker is the first thing for which that would have been wrong.

**Within one window there is a gap, and it stays open in a first version.**

- The protocol names no field. It asks a client to send `enable` each time its field changes, which is what lets the
  compositor notice. GTK, Firefox and Chromium do. Qt 6 and our own renderer do not, for a move between two ordinary
  fields.
- So an app that moves its own focus while the picker is open gets the emoji in the field it moved to. It is the same
  app and window. A press cannot cause it, since a press closes the picker.
- A move to a password field is noticed in our apps: the renderer turns text input off for it.
- There is also a moment after the insert is sent in which any app may change its field. The compositor cannot see that.
- **In our own apps it can be closed:** the renderer sends `enable` again without `disable`. Its source says that turning
  text input off and on there resets an input method's layout, which is why it sends nothing today. Whether `enable`
  alone does so is tried with input methods (T332). In Qt 6 it stays.

**Why the app keeps the focus.** The simpler way is to give the picker the keyboard for real, and to give it back for the
insert. The app would then be told that it lost the keyboard. Many fields act on that: our own rename field commits its
text when it loses the focus, and a web page is told too. Opening the picker must not end a rename.

## 6. The keys

- While the picker is open, every key goes to it and none to the app. The system keys and the console switches work as
  always.
- **A key that is held when the picker opens** is released for the app at that moment. The app is not told that it lost
  the keyboard, and would go on repeating the key.
- **A release goes where its press went**, by the record the compositor keeps today.
- **The app is told every change of the modifiers while no picker is open**, whoever gets the key. After a close it is
  told the state at once: Caps Lock turned on in the search would else leave it typing in the old case (seen). If Shift is
  held at the close, its release belongs to the picker, but the app is told that Shift is up.
- **Escape** goes to the picker, which clears the search first and then closes.
- **A picker that hangs** cannot keep the keyboard: `shown` within 1 s, and each key answered within 1 s, or the session
  ends. A press on the panel starts no clock, and keeps no keys. The opening key closes at any time, with no help from
  the picker.

**Which keys the app gets, of those pressed in between.** Someone picks an emoji with Return and goes on writing, before
the picker has answered. Those keys are the app's. All others were typed for a search, and must never turn up in someone's
document.

- `insert` names the key that chose. The keys the picker was sent after that one go to the app, after the emoji, each
  with the modifiers it was typed with, and with its release if it was let go by then. The picker does nothing with a key
  that comes after its choice.
- With a choice by a press on the panel there is no such key: it names the last key before the press.
- In every other case the keys are dropped: the field does not answer or refuses, the picker closes or hangs, a check
  fails, or the window no longer has the keyboard.
- A program that was taken over could name an earlier key than the one that chose. Then what the person typed in the last
  second goes to the window they are in, beside the emoji. It cannot go anywhere else, and no other text can.

**Nothing waits for the app to take the emoji.** The keys follow it at once. In four toolkits and Electron, 240 tries of
an emoji with keys right behind it all came out in order, also in an app that stood still (section 10). A wait would
only be one more thing that can hang.

## 7. An app that can't receive text

That is every app that is not offered text input (section 3), one that was offered it and has made no text input, and one
that says it has several fields at once. The picker then opens in mode `copy`: it says so before anything is chosen, and a
choice goes to the clipboard.

- The compositor itself offers the emoji as the clipboard's content, plain text only, checked against the same list. The
  picker gets no access to the clipboard, and never reads it.
- **The keyboard goes back at once**, so that a paste typed right away works. "Copied" is then shown for a moment without
  the keyboard, and takes no presses.
- It replaces what was copied before, and stays until something else is copied, as any copy.
- **Any app that has the keyboard afterwards can read it**, as anything copied. The app that owned the clipboard before
  is told that it no longer does. So a copy promises less than an insert: the emoji is not kept from other apps.
- An app that asked for text input but has no field active is the other case: the key does nothing.

The copy form has no drawing yet. It needs a short round with the owner before it is built. One more question belongs in
that round: **what does the key say when it can't open here?** Today's answer is nothing, and a silent key reads as
broken. It is the same question in two cases: an app that takes text but has no field active, and an app that is too busy
to answer in time (section 5).

## 8. Who could misuse it

| Who | Could | Could not |
| --- | --- | --- |
| An app, in a sandbox or not | Say that its caret is somewhere false: the panel opens elsewhere, within that app's own window. Notice that it was asked. Keep the person's keys waiting for 100 ms after the opening key, in its own window | Open the picker, ask for an insert, learn the search or the recents, or get an emoji meant to be inserted in another window |
| An app that lies about its field | Say a field is active when none is, or call a password field an ordinary one. It then gets the emoji the person chose while in that app | Harm another app this way: the emoji only ever goes to the app that lied |
| Apps that hold up the reading of their files | Make other apps that start at that time get a copy instead of an insert | Make the compositor or another app wait more than 100 ms, once, as it connects |
| A program of the person, in no sandbox | Read or change the picker's file of recents. If the system lets it look into the picker's process: see what is typed there, and insert one emoji when the person opens it | Start a picker of its own that has the protocol: pieces come from root's folders only |
| The desktop's program, taken over through any of its parts | Insert one emoji of its choice per opening, and let the keys of the last second follow it. See the search, and where the caret is | Insert other text, insert when the person did not open it, choose the window, or read a field |
| Another piece of the shell, outside that program | What it can do today | Bind the protocol, unless its file asks and it is the first |

**A program outside a sandbox is the person** (D183). It can already do more than this gives it, such as change the
person's files. The design gives it nothing new, and does not claim to stop it. The feed's limit in the compositor's
README is the same one.

**A false picker.** Any app can draw a panel that looks like ours in its own window. It gains nothing: what is typed there
was typed into that app, and the picker never asks for anything secret.

**The caret an app gives** is cut to that app's own window before the panel is placed. It is read once, at the opening, so
an app cannot move the panel under the pointer. An app that gives none gets the panel in the middle of its window. Its
numbers may be anything: they are added and cut with sums that stop at the largest number, and the protocol's count of
commits is one that starts again at zero.

## 9. What each side learns, and what is kept

| Who | Learns | Never |
| --- | --- | --- |
| The app with the keyboard, offered text input | That it was asked for its field (`enter`), until when (`leave`), and the emoji inserted, if any | The search, the recents, an emoji that was looked at |
| The same, not offered it | By an insert nothing. In mode `copy`, that the clipboard changed, as every app that has the keyboard later | The same |
| The app that owned the clipboard before a copy | That it no longer does, and when | The emoji, until it has the keyboard |
| An app whose window lies under the panel | That the pointer left its window, as for any panel of the desktop | Why |
| The picker, and so the desktop's program | One rectangle, the mode, the keys typed for it. The program knows the app in front from elsewhere: the bar shows it | The field's kind or its text |
| A program of the person, in no sandbox | The file of recents | |
| Who reads the log or the control socket | That the key was pressed and when, whether a session opened or why not, how it ended, and which check failed | An emoji, a search, a caret's place, a field's kind |

- **The text around the caret**, if an app sends it, is dropped by the compositor as it arrives. It is not stored, logged
  or handed on. If an input method needs it later (T332), that is a decision of its own.
- **Recents** are a history of what the person writes. They stay in the picker's own file, without the app's name or the
  time, and a command clears them. What the picker reads back is checked against the list, since a program of the person
  can change the file.
- **The picker answers no one else.** It takes no request from the session bus and opens no socket. Other parts of the
  program do answer on the bus, such as the notifications, and nothing there may reach it. The compositor passes a piece
  only a fixed set of variables, so the developer's inspect interface cannot be turned on through the environment.

**Bounds on an app.** At most 32 text inputs a client; more are made but stay silent. Of each, only the latest state is
kept, a few numbers and no text. Only the client with the keyboard is listened to.

## 10. What must be built, and what was tried

**Our own handling of text-input-v3, not Smithay's.** At our pin, Smithay lets a compositor insert text without an input
method (`set_compositor_input_method`), which is close. Four things are missing for the checks above:

- It passes a field's kind on only when the field is enabled. A field that becomes a password later is not noticed.
- It has no public way to read the caret's rectangle, except through an input method's popup.
- It speaks version 1, which has no `no_emoji`.
- An app that makes its text input when its window already has the keyboard is not told so, unless an input method runs.

So it is a module of our own, a few hundred lines by my estimate, and not a change to Smithay (the desktop's coordinator).
Input methods use the same one (T332), so it is a file by itself that knows nothing of the picker. What an app sent
counts only from its `commit`, as the protocol says: until then it is kept apart.

**What was tried, 2026-12-23.** Throwaway code on hosted arm64 runners, under the compositor with no screen. The versions:
GTK 4.22.5, GTK 3.24.52, Qt 6.11.3 (its Widgets), Firefox 162, Chromium 159, Electron 45.8.2.

*Two receivers of the keyboard: it works.* The app keeps the keyboard's focus while the keys go to the picker.

- The app was told no leave and got none of the keys typed in the picker. Its window stayed active and its field focused.
  It typed again at once after the close.
- A new window took no keyboard. A press on another window closed the picker. When the app ended, the picker closed and
  the next window got the keys.
- The field in the panel takes the focus if the panel is made when it is needed, as planned. In a surface that never
  takes the keyboard and is there from the program's first frame, it does not.
- As a program of its own the picker held 232 MB, used no processor time in 5 s of rest, and drew its first picture 9 ms
  after it was shown again. This says little of what it adds inside the one program (section 2).

*A field that is given its keys, and never has the keyboard: it works*, and is the way chosen. A panel of ours over an
app of ours, beside the same panel with the real keyboard.

- Its field is drawn the same to the pixel, with the caret and with a selection. The caret blinks once the renderer is
  told that the surface never takes the keyboard; without that it is drawn and stands still.
- Letters, accents put together elsewhere, arrows, Home, End, Backspace, select all, a selection typed over, Return, Tab
  and Space did what they do from the keyboard. So did a press on a button and in the field. Twelve repeats of a letter,
  and four letters with Return right behind them, came out right in a panel that was slow.
- Keys on the real keyboard went to the app meanwhile. It was told of nothing else, and its window stayed active.
- A letter reached the panel's code in 0.4 ms, as from the keyboard.
- **Three keys sent as the panel is asked to open:** one to three were lost, 28 times of 28. Sent from its first picture
  on: none, 24 times of 24. That picture took 6 ms at most, and 21 ms until it was on the screen (drawn on the
  processor, on a hosted runner).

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

- Electron, tried after the others: 0 in each row, as Chromium.
- Eight tries are few. They show that it happens, not how often.
- **For T332:** using text input all the time may make this worse in Qt, even with no accents done by the desktop.

*The insert.* It landed right in all five, and in Electron: between two letters, over a selection, in a second field,
after a dead key, and as one sign made of several. While someone types, no app sent `enable` again, so check 3 of
section 4 can stay strict. All six say which field is a password.

*Electron* was tried last: the same keys with nothing offered and with both kinds of offer, and the insert. It gave what
Chromium gives in each. With the desktop doing the accents, only the fast letters were tried in it.

*An emoji, and keys right behind it.* "ab" was typed, the field asked, an emoji inserted and "cde" sent at once, with no
wait for the app. Three ways, 8 tries each: letters at a person's pace; all of it at once; the app stopped for 0.4 s
from the emoji on. Then the same in an app that stands still for 0.4 s after each "b".

- GTK 3, Qt 6, Firefox, Chromium and Electron: all 240 tries gave "ab", the emoji, "cde".
- Holding the keys until the app's next `commit` was tried beside it, 160 times. It gave the same, so it is not done.
- The field answered in 0.1 to 12 ms. In the app that stood still, GTK 3 and Qt took 220 to 400 ms: there the picker would
  not open. Firefox, Chromium and Electron answered in 7 ms at most, though the page's script stood still.
- **Accents done by the desktop came out in another order (above), and this does not.** What was typed before the inserted
  text seems to be the trouble there, not what comes after it. Here the app has answered for its field in between.
- Not tried: an app that is still behind with letters from before the key was pressed when the emoji arrives.

*Knowing the toolkit, in real programs.* 33 programs, not written for this: in C, Vala, Rust and Python, with six
terminals, two programs that run old games, an office suite and Electron. 31 made a connection, and 29 of them opened a
window. The files of each were read as it connected.

| Drawn with | Programs | Taken for |
| --- | --- | --- |
| GTK 4 | 8 | GTK 4, all of them |
| GTK 3 | 7 | GTK 3, all of them |
| Qt 6 | 7 | Qt 6, all of them |
| Firefox, Chromium | 2 | themselves |
| Electron | 1 | GTK 3, which it loads itself |
| Code of their own: `foot`, Alacritty, kitty, `mpv` | 4 | unknown |
| SDL | 2 | one unknown, **one GTK 3: wrong** |

- The wrong one had GTK 3 in it only for `libdecor`'s title bar. With the rule that SDL and `libdecor` rule out, all 31 come
  out right. That is the same list read again, not a second trial.
- **No GTK 4 program was missed.** That is the mistake that would cost accents.
- Many terminals draw with code of their own, so they get a copy until each is tried and has a mark.
- Not judged: a GJS script and Emacs did not start for want of a package.

*Where GTK 4 stands.* What it does with the offer was read in its source, on its main branch, and agrees with what was
seen in 4.22.5. A fix belongs there: GTK 3 does its own accents with the same protocol. Whether its makers know of it was
not looked up.

**Not tried yet, and tried before the part that rests on it is built:**

- Our own framework's apps under the offer.
- What a screen reader says of a field that is focused in a surface without the keyboard.
- The picker's surface beside others of the same program, the launcher's with the keyboard among them (T808).
- Apps in a sandbox, and Flathub's own copies of GTK and Qt. Qt's other kind of window (Quick).
- A field that turns into a password while the picker is open, in each toolkit.
- Web pages that change themselves while the picker is open: whether they send `enable` again and close it.
- Twenty openings in a row, and typing accents after them.
- What the picker adds to the one program (T808).

**Checks, each written first and seen to fail:**

- Each row of section 5's tables, the closing ones both while the field is asked and while the panel is up. Each check of
  section 4.
- A notification that slides in beside the caret's place, which leaves the picker open, and one over it, which closes it.
- A picker that sends a word, two emoji, an old session, a key that was not the choice, and nothing at all; one that never
  shows its panel; one that hangs.
- Three keys typed as the picker opens: each arrives, in order.
- Keys right after the choice, in an app that is slow. Keys while the field is asked, and then no field: none arrives.
- A key held as the picker opens. Shift held at the close, let go after it, then a letter. Caps Lock in the search.
- An app that has two fields at once, makes its text input late, removes it, or gives its caret numbers of any size.
- An app that uses an older serial, and one of the opening, for a move, a resize, a drag, a menu and an activation. The
  same for a pointer constraint, once there are any.
- An app that holds up the reading of its files, and one that does it in many connections, beside one that starts normally.
- The key with no picker running, with the picker's part left out, with no window, and with the launcher's field in use.
- An ordinary app, and a piece of the shell that does not ask, refused the private protocol.

**In the image's test of globals (T611):** the name and the version of each, in a row for each kind of client: an app
that is offered text input, one that is not, an app in a sandbox, the desktop's program, and any piece of the shell that
is not in it. The image's build also checks that exactly one piece file says `inserts = emoji`.

**In the compositor's README when it is built:** the gap inside one window (section 5), which stays open in the first
version.

## 11. What is not decided here

**For the owner,** asked by the desktop's coordinator on T332 (D184): may apps have `zwp_text_input_manager_v3`? The
answer the trials support is narrower than the question: only apps known to take it, and used only while the picker is
open. What it costs: in every other app the emoji is copied, and the person pastes it.

**For the coordinators:**

- The order with input methods and dictation (T332, D146). All three put text into a field, and only one can at a time. I
  propose that the compositor stays the only one that inserts, and that an engine becomes a second source with rules of
  its own. The picker's search field will want the engine too, to search in Japanese for example.
- If input methods find an answer for GTK 4's accents, the reading of an app's files (section 3) can go. It is made so
  that taking it out changes one place.
- The Edit menu's "Emoji & Symbols" item is left out of the first version. An app would need a request that opens the
  picker, which this design does without. If it comes, the rule for coming forward fits: only for the person's last
  press, once (`docs/activation.md`).
- Apps made for X11 are not covered: there is no XWayland yet (D118).
- Both outside readers read the code before it merges (`agents/outside-reviews.md`).

## 12. What the two readers found

Both read the page on 2026-12-23. "Holds" means that the finding was right.

| Finding | Holds | What was done |
| --- | --- | --- |
| The hold of keys after a Return or a press on the panel could hand search keys to the app | yes | Gone. `insert` names the key that chose, and only later keys go to the app (6) |
| Keys typed while the field is asked reached the app when nothing opened | yes | Dropped (6) |
| It was claimed, not shown, that the emoji comes before the keys after it | yes | Tried: 240 times in four toolkits and Electron, slow apps among them, never in another order. So no key waits for the app (6, 10) |
| What happens to the keys in each outcome was not said | yes | A table of states, one way out (5) and one rule for the keys (6) |
| No deadline for the panel's first frame | yes | `shown` within 1 s (5) |
| The rules for closing did not cover the 100 ms before the opening, or no window in use | yes | They do; with no window the key opens nothing (5) |
| Another window or the launcher could cover the window written to | yes | Each closes the picker, a window once it covers the caret's place or the whole window (5) |
| The picker and the launcher are one client, which can't have the keyboard twice | yes | The picker's keys come by the private protocol, so it never has it (2) |
| A modifier let go after the close could stay down in the app | yes | The app is told every change while no picker is open (6) |
| A key held at the opening goes on repeating in the app | yes | Released for the app at the opening (6) |
| Older serials could start a move, a resize or a drag | no: each needs a button still held | Said, and checked (5). With a button held nothing opens |
| An app may have several text inputs, make one late or remove one | yes | Said for each; several fields at once give a copy (3) |
| Numbers of any size from an app could end the compositor | yes, a risk to build against | Sums that stop at the largest number (8), with a check |
| Finding out the toolkit: a miss costs an app its accents | yes | Turned round: offered only to what is known (3) |
| An app that loads GTK 4 after it connected | no: GTK 4 makes a connection of its own | Said (3) |
| Holding up the reading of an app's files could take text input from others | yes, for a time | Bounds said, and the harm is now a copy (3, 8) |
| Only five toolkits were tried | yes | 31 real programs were looked at, one was taken wrongly, and the rule was mended (3, 10). Only toolkits that were tried for typing are offered it |
| A copy can be read by other apps later | yes | Said (7, 9). Not cleared after a while: a copy is the person's |
| "Copied" on the screen while a paste is typed | yes | The keyboard goes back first (7) |
| An app learns more than the first section said | yes | A table of who learns what (9) |
| The same field is not certain within a window | yes, known | Stays in Qt 6. In our apps `enable` again is tried (5) |
| After five failures the key stays dead with nothing said | yes, known | Stays until there are notifications (2) |
| GTK 4 could be patched, or input methods built first | a choice | Not now (11) |

## 13. Typing the emoji instead (T1594)

The owner refused a copy for apps that are not offered text input (T332, 2026-12-26). This is the other way. For one
choice, the compositor gives the app with the keyboard a keymap that has the emoji on a key, sends the press and the
release, and gives the ordinary keymap back. Nothing is offered to the app, and no program gets a way to type.

### The answer

- **Typing works in every app tried but Chromium's engine**, GTK 4 among them, and ordinary typing stays as it was.
  The one exception is an accent left half typed (below).
- **So text input need not be offered to other makers' apps, with one exception:** Chromium and Electron. Offering it to
  them does no harm to their accents (section 10, and again here), and takes every emoji.
- **GTK 4 is offered nothing**, and still gets the emoji, so its accents are safe.
- **A copy is not needed** for any app tried. A sent paste key works too, but I would not use it (below).

### What was tried, and how

Throwaway code on hosted arm64 runners, under the compositor with no screen, with Fedora 44's packages: GTK 4.22.5, GTK
3.24.52, Qt 6.11.3, Firefox 162, Chromium 159, Electron 45.8.2, LibreOffice Writer, our framework's text field, the
terminals `foot`, Alacritty, kitty, Konsole and Xfce's (VTE), small SDL 2 and SDL 3 programs, ScummVM and DOSBox
Staging. Ptyxis did not start. X11 programs share one client and were not tried.

The keyboard was "US, international", with German as a second layout. Each case ran with nothing sent and then with the
emoji: what arrived had to be the same text, with the emoji in it once. Field contents were read back from the program,
a terminal's from the bytes its program was given.

**Emoji:** one sign, one with a variation selector, a skin tone, a flag, a family of four and a kiss with two skin tones
(several signs joined, up to seven different ones). Each sign is a key of its own in the one keymap, and they arrive as
the one emoji.

**Around it:** letters right before and after with no pause, and at a person's pace; a key held; Shift held; Caps Lock
on; the second layout in use; a shortcut right after; an app stopped while all of it was sent.

### By app

| App | By default | Seen |
| --- | --- | --- |
| GTK 4 | typed | every emoji; all around it as before, but a half-typed accent |
| GTK 3 (and VTE terminals) | typed | the same |
| Qt 6 (and Konsole) | typed | the same |
| Firefox | typed | the same |
| LibreOffice Writer | typed | the same |
| Our framework | typed | the same |
| `foot`, Alacritty, kitty | typed | the same |
| SDL 2 and 3 | typed | the same; in ScummVM the emoji arrives and its font has no sign for it |
| DOSBox Staging | typed | it ignores the emoji; typing after it is as before |
| Chromium, Electron | **text input** | typing fails (below); text input takes every emoji, with and without Chromium's flag |

### Chromium's engine

Typing does not work in it, and cannot be made to:

- A key on a code that no keyboard key is named for is ignored.
- On the code of a named key, only the low 16 bits of the character arrive: U+1F399 (a party popper) arrives as U+F399,
  another character. Emoji below U+10000 arrive right.
- The two halves of the sign cannot be sent as two keys: xkbcommon takes a half for no character.

So the codes used must be unnamed ones. Then an engine that is not recognized gets nothing, and never a wrong character.

It gets the text-input insert of section 4 instead. It is known as in section 3, by `chrome_100_percent.pak`. Electron
has only GTK 3 when it connects, so GTK 3 is offered too: it was tried and keeps its accents. A connection that has an
active field is written to by text input, any other is typed to. **Not tried:** Chromium's engine with GTK 4, and other
programs built on it.

### What typing gets wrong

**A dead key or Compose begun just before.** The person types a dead key, opens the picker and chooses before finishing
the accent. One of the two is lost, and which depends on the toolkit:

| After dead acute, the emoji, then `e` | |
| --- | --- |
| GTK 4 | the accented letter arrives, the emoji is lost |
| GTK 3, Firefox, LibreOffice, VTE | the accent mark and `e` arrive, the emoji is lost |
| `foot`, Alacritty | a bare `e`, both lost |
| Qt 6, kitty, SDL, our framework | the emoji and a bare `e`, the accent is lost |

The compositor cannot see the app's half-finished sequence. It is rare, and I would leave it.

**A held key** stops repeating in the app once the emoji is typed, as when another key is pressed. With the second kind
of keymap below, some apps go on repeating it. The picker releases held keys as it opens (section 6), so this does not
come up.

### No text field, and passwords

Typing is a key press like any other, so the compositor does not know whether a field is in use:

- vim in its command mode, a Qt list and a GTK 3 list did nothing with it.
- A web page in Firefox is told of a key whose value is the emoji. A page in Chromium is told nothing.
- A game gets a key press with a symbol it does not know and no scancode, and the text if it asked for text.
- **A password field takes it.** The compositor cannot refuse here, as it does with text input (section 4). The person
  chose the emoji with that field in front of them.
- **Where the caret is stays unknown.** The picker opens in the middle of the window, as section 8 has it for an app
  that gives no place.

### The rules

- The keymap, the keys and the ordinary keymap are **sent to the app with the keyboard and to no other**. A program
  beside it received no keymap.
- **All of it goes out in one turn of the compositor's loop**, so no key of the person's comes between. Keys sent with no
  pause before and after arrived in order.
- **After each keymap the app is told the modifiers again**: none after the emoji's, the person's after the ordinary one.
  Without the second, Shift, Caps Lock and the second layout were lost in the app until the next modifier changed.
- **The typed key's serial is not remembered**, so it opens no menu and makes no activation token. A drag needs a held
  button. The clipboard asks for the keyboard's focus and no serial, so nothing changes there.
- The checks of section 4 hold as they are, but for those about the field.

### One keymap or the person's own with a spare key

Two kinds were tried, with the same results in every app:

| | A keymap with only the emoji | The person's, with keys added |
| --- | --- | --- |
| Until the text is there, GTK and Qt | 3.4 ms (a plain key: 2.4) | 4 to 6 ms |
| The same, slowest seen | SDL, 14 ms | SDL, 17 ms |
| The compositor's own time | 1 ms | 1.5 ms |
| A held key afterwards | stops | goes on in some apps |

Keeping one spare key in the ordinary keymap saves nothing: Wayland has no way to change one key, so a new meaning is a
new keymap sent either way. **I propose the small one:** it is quicker and depends on nothing of the person's layout.

### What an app can notice

Two new keymaps, two changes of modifiers and a key on a code no keyboard uses. So it can tell that an emoji was typed
and not pressed, and reads it in the keymap, which it was about to be given anyway.

### Why not a paste

The compositor put the emoji on the clipboard and sent Control+V. It arrived in Chromium, Electron, Firefox, Qt and GTK
4, but:

- the person's clipboard is replaced, and putting it back means reading all of it from its owner first;
- in GTK 4 a letter typed right after came before the emoji, as the paste is read later;
- a terminal takes Control+V as a character of its own, and needs another chord.
